//! The original's new-game choices that concern civilizations (#567): barbarian activity, tribes,
//! the human's leader, gender and city style. The native meanings (dialog writes at `0x415b74`,
//! rival slots at `0x417258`, the rival leader pick inside `0x488499`, the city-picture row at
//! `0x5381a5`) are read in the disassembly, not executed by a probe; the design is in
//! `docs/tracks/fragments/L.md`.
//!
//! **Engine policy:** the rival slot and leader draws use their own stream seeded from the
//! gameplay seed, so placement and combat draws do not move; a game without tribes keeps the
//! labels `Civilization N`.

use tot_kit::Rules;

use crate::combat::CrtRand;
use crate::kinds::Kind;
use crate::newgame::NewGameConfig;
use crate::restart::{leader_rows, LeaderRow, LEADERS};
use crate::worldgen::Shape;
use crate::{Civ, WorldState};

/// The original's name box holds 23 characters (one byte each in its Latin-1 text).
pub const NAME_CHARS: usize = 23;
/// What 23 characters can take in UTF-8.
const NAME_BYTES: usize = 4 * NAME_CHARS;

/// City styles the original's dialog offers (rows of the `Cities` sheet).
pub const CITY_STYLES: u8 = 4;

const STREAM: u32 = 0x7269_6265;

/// A leader name typed by the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Name {
    len: u8,
    bytes: [u8; NAME_BYTES],
}

impl Name {
    /// 1 to 23 characters, no control characters, not only blanks.
    pub fn new(text: &str) -> Result<Self, String> {
        if text.trim().is_empty()
            || text.chars().count() > NAME_CHARS
            || text.chars().any(char::is_control)
        {
            return Err(format!(
                "a name is 1 to {NAME_CHARS} characters without control characters"
            ));
        }
        let mut bytes = [0; NAME_BYTES];
        bytes[..text.len()].copy_from_slice(text.as_bytes());
        Ok(Self {
            len: text.len() as u8,
            bytes,
        })
    }

    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.bytes[..usize::from(self.len)]).unwrap_or_default()
    }
}

/// The human's choice of tribe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Player {
    /// Leader record 0..=20; its colour is the civ slot the player takes.
    pub leader: u8,
    pub female: bool,
    /// `None`: the leader's own style.
    pub style: Option<u8>,
    /// `None`: the leader's own name for the gender.
    pub name: Option<Name>,
    /// What the people are called ("Romans") and what is theirs ("Roman"); `None`: as in the leader's row. Their cities
    /// are named from the row's list all the same.
    pub people: Option<Name>,
    pub adjective: Option<Name>,
    /// The leader's title under each government, Anarchy first; `None`: that of the Rules. Only shown.
    pub titles: [Option<Name>; TITLES],
    /// The leaders of the other civs, by their slots ascending; `None` is one by lot.
    pub rivals: [Option<u8>; RIVALS],
}

/// The most civs there are beside the player's.
pub const RIVALS: usize = 6;

/// The governments that have a title each.
pub const TITLES: usize = 7;

impl Player {
    /// The leader's row as it is.
    pub fn of(leader: u8) -> Self {
        Self {
            leader,
            female: false,
            style: None,
            name: None,
            people: None,
            adjective: None,
            titles: [None; TITLES],
            rivals: [None; RIVALS],
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[expect(
    clippy::large_enum_variant,
    reason = "a setup is made once a game and copied a few times; a box would cost it `Copy`"
)]
pub enum Tribes {
    /// Today's labels `Civilization N`.
    #[default]
    None,
    /// Every civilization gets a tribe, in slots 1..=n.
    Rivals,
    /// The player's tribe takes its colour's slot; rivals get tribes in other slots.
    Player(Player),
}

/// A modpack that a new game is played with: its name here, and the mark of those of its files that decide the game, 0 where
/// it brings none of them but pictures and sounds alone. The engine only keeps it, for the saved games and the records.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pack {
    pub mark: u64,
    pub name: Name,
}

impl Pack {
    /// Whether it has rules of its own.
    pub fn rules(&self) -> bool {
        self.mark != 0
    }

    fn word(&self) -> String {
        format!("{:016x}:{}", self.mark, encode(self.name.as_str()))
    }

    fn parse(word: &str) -> Result<Self, String> {
        let (mark, name) = word
            .split_once(':')
            .ok_or("the word of a modpack is none")?;
        let mark = Some(mark).filter(|m| m.len() == 16 && m.bytes().all(|b| b.is_ascii_hexdigit()));
        let mark = mark.and_then(|m| u64::from_str_radix(m, 16).ok());
        Ok(Self {
            mark: mark.ok_or("the mark of a modpack is none")?,
            name: Name::new(&decode(name)?)?,
        })
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Options {
    /// Which of the original's four games it is.
    pub kind: Kind,
    pub pack: Option<Pack>,
    /// The original's barbarian activity 0..=3.
    pub barbarians: u8,
    pub tribes: Tribes,
    pub shape: Shape,
    /// The original's "Bloodlust (No spaceships allowed)": a game without the space race.
    pub bloodlust: bool,
    /// The original's "Simplified Combat": one round decides a battle, and nobody stays wounded.
    pub simple_combat: bool,
    /// The original's "Don't Restart Eliminated Players".
    pub no_restart: bool,
    /// The original's "Accelerated Startup": 0 for none, 1 and 2 to begin on turn 21 or 41 ([`crate::accelerated`]).
    pub start: u8,
}

impl Options {
    pub fn validate(&self) -> Result<(), String> {
        self.shape.validate()?;
        let own_rules = self.pack.is_some_and(|p| p.rules());
        if (self.kind != Kind::Original || own_rules) && self.tribes == Tribes::None {
            return Err("this kind of game needs its peoples: tribes=1 or tribe=".into());
        }
        if (self.kind.family() != 0 || own_rules) && self.start != 0 {
            return Err(
                "the accelerated startup is for the two original games and their rules".into(),
            );
        }
        if self.barbarians > 3 {
            return Err("barbarian activity is 0..3".into());
        }
        if self.start > 2 {
            return Err("the accelerated startup is 0..2".into());
        }
        if let Tribes::Player(p) = self.tribes {
            if usize::from(p.leader) >= LEADERS {
                return Err("the leader id is 0..20".into());
            }
            if p.style.is_some_and(|s| s >= CITY_STYLES) {
                return Err("the city style is 0..3".into());
            }
            if p.rivals
                .iter()
                .flatten()
                .any(|&l| usize::from(l) >= LEADERS)
            {
                return Err("the leader id is 0..20".into());
            }
        }
        Ok(())
    }

    /// The options word `0x607638` of a new game.
    pub(crate) fn game_flags(&self) -> u16 {
        let bit = |on: bool, bit: u16| if on { bit } else { 0 };
        bit(
            !self.simple_combat,
            crate::combat::GAME_FLAG_PERSISTENT_DAMAGE,
        ) | bit(self.shape.flat, crate::movement::GAME_FLAG_FLAT)
            | bit(self.bloodlust, crate::spaceship::NO_RACE)
            | bit(self.no_restart, crate::new_civ::NO_RESTART)
    }

    /// The descriptor words for the options that differ from neutral, in canonical order.
    pub(crate) fn words(&self) -> Vec<String> {
        let mut words = Vec::new();
        if self.kind != Kind::Original {
            words.push(format!("kind={}", self.kind.word()));
        }
        words.extend(self.pack.map(|p| format!("pack={}", p.word())));
        if self.barbarians != 0 {
            words.push(format!("barbarians={}", self.barbarians));
        }
        match self.tribes {
            Tribes::None => {}
            Tribes::Rivals => words.push("tribes=1".into()),
            Tribes::Player(p) => {
                words.push(format!("tribe={}", p.leader));
                if p.female {
                    words.push("female=1".into());
                }
                if let Some(s) = p.style {
                    words.push(format!("style={s}"));
                }
                if let Some(name) = p.name {
                    words.push(format!("name={}", encode(name.as_str())));
                }
                for (key, name) in [("people", p.people), ("adjective", p.adjective)] {
                    words.extend(name.map(|n| format!("{key}={}", encode(n.as_str()))));
                }
                if p.titles.iter().any(Option::is_some) {
                    let titles = p.titles.iter().map(|t| {
                        let title = t.as_ref().map_or("", Name::as_str);
                        encode(title)
                    });
                    words.push(format!("titles={}", titles.collect::<Vec<_>>().join(",")));
                }
                if let Some(last) = p.rivals.iter().rposition(Option::is_some) {
                    let rival = |r: &Option<u8>| r.map_or_else(|| "-".into(), |l| l.to_string());
                    let rivals: Vec<String> = p.rivals[..=last].iter().map(rival).collect();
                    words.push(format!("rivals={}", rivals.join(",")));
                }
            }
        }
        let s = self.shape;
        for (key, value) in [
            ("form", s.form),
            ("climate", s.climate),
            ("temperature", s.temperature),
            ("age", s.age),
        ] {
            if value != 0 {
                words.push(format!("{key}={value}"));
            }
        }
        if self.bloodlust {
            words.push("race=0".into());
        }
        for (on, word) in [
            (self.simple_combat, "combat=simple"),
            (self.shape.flat, "world=flat"),
            (self.no_restart, "restart=0"),
        ] {
            if on {
                words.push(word.into());
            }
        }
        if self.start != 0 {
            words.push(format!("start={}", self.start));
        }
        words
    }

    /// Set one descriptor word; false when the key is not an option of this group.
    pub(crate) fn set(&mut self, key: &str, value: &str) -> Result<bool, String> {
        let number = || {
            value
                .parse::<u8>()
                .map_err(|_| "invalid generated-game setup".to_string())
        };
        let setting = || {
            value
                .parse::<i8>()
                .map_err(|_| "invalid generated-game setup".to_string())
        };
        match key {
            "kind" => {
                let kinds = Kind::ALL.into_iter().skip(1);
                let kind = kinds.into_iter().find(|k| k.word() == value);
                self.kind = kind.ok_or("there is no such kind of game")?;
            }
            "pack" => self.pack = Some(Pack::parse(value)?),
            "form" => self.shape.form = setting()?,
            "climate" => self.shape.climate = setting()?,
            "temperature" => self.shape.temperature = setting()?,
            "age" => self.shape.age = setting()?,
            "barbarians" => self.barbarians = number()?,
            "race" if value == "0" => self.bloodlust = true,
            "combat" if value == "simple" => self.simple_combat = true,
            "world" if value == "flat" => self.shape.flat = true,
            "restart" if value == "0" => self.no_restart = true,
            "start" if value != "0" => self.start = number()?,
            "tribes" if value == "1" => self.tribes = Tribes::Rivals,
            "tribe" => {
                self.tribes = Tribes::Player(Player::of(number()?));
            }
            "female" | "style" | "name" | "people" | "adjective" | "titles" | "rivals" => {
                let Tribes::Player(mut p) = self.tribes else {
                    return Err("invalid generated-game setup".into());
                };
                match key {
                    "female" => p.female = value == "1",
                    "style" => p.style = Some(number()?),
                    "people" => p.people = Some(Name::new(&decode(value)?)?),
                    "adjective" => p.adjective = Some(Name::new(&decode(value)?)?),
                    "titles" => {
                        let given: Vec<&str> = value.split(',').collect();
                        if given.len() != TITLES || given.iter().all(|t| t.is_empty()) {
                            return Err("invalid generated-game setup".into());
                        }
                        for (title, text) in p.titles.iter_mut().zip(given) {
                            if !text.is_empty() {
                                *title = Some(Name::new(&decode(text)?)?);
                            }
                        }
                    }
                    "rivals" => {
                        let given: Vec<&str> = value.split(',').collect();
                        if given.len() > RIVALS {
                            return Err("invalid generated-game setup".into());
                        }
                        p.rivals = [None; RIVALS];
                        for (rival, leader) in p.rivals.iter_mut().zip(given) {
                            if leader != "-" {
                                let leader = leader.parse();
                                *rival = Some(leader.map_err(|_| "invalid generated-game setup")?);
                            }
                        }
                    }
                    _ => p.name = Some(Name::new(&decode(value)?)?),
                }
                self.tribes = Tribes::Player(p);
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}

fn plain(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-')
}

pub(crate) fn encode(text: &str) -> String {
    let mut out = String::new();
    for &b in text.as_bytes() {
        if plain(b) {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub(crate) fn decode(text: &str) -> Result<String, String> {
    let bad = || "invalid generated-game setup".to_string();
    let mut out = Vec::new();
    let mut rest = text.as_bytes();
    while let Some((&b, tail)) = rest.split_first() {
        if b == b'%' {
            let hex = tail.get(..2).ok_or_else(bad)?;
            let hex = std::str::from_utf8(hex).map_err(|_| bad())?;
            out.push(u8::from_str_radix(hex, 16).map_err(|_| bad())?);
            rest = &tail[2..];
        } else {
            out.push(b);
            rest = tail;
        }
    }
    String::from_utf8(out).map_err(|_| bad())
}

/// What the dialogs show of one leader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tribe {
    pub leader: u8,
    /// The civ slot the tribe takes.
    pub slot: u8,
    pub female: bool,
    pub style: u8,
    pub male_name: String,
    pub female_name: String,
    pub plural: String,
    pub adjective: String,
}

/// The leader table as tribe games read it. A table that leaves a civ slot without any leader
/// (the open demo's gives every leader colour 1) is read with leader `i` in slot `i % 7 + 1`.
pub(crate) fn tribe_rows(rules: &Rules) -> [LeaderRow; LEADERS] {
    let mut rows = leader_rows(rules);
    if (1..8).any(|c| rows.iter().all(|r| r.colour != c)) {
        for (i, row) in rows.iter_mut().enumerate() {
            row.colour = (i % 7 + 1) as i16;
        }
    }
    rows
}

/// The 21 tribes of the rules, or nothing when the rules have no full leader table.
pub fn tribes(rules: &Rules) -> Vec<Tribe> {
    if rules
        .section("LEADERS")
        .is_none_or(|s| s.rows.len() < LEADERS)
    {
        return Vec::new();
    }
    let rows = tribe_rows(rules);
    if rows.iter().any(|r| r.names[2].is_empty()) {
        return Vec::new();
    }
    rows.into_iter()
        .enumerate()
        .map(|(i, r)| {
            let [male_name, female_name, plural, adjective] = r.names;
            Tribe {
                leader: i as u8,
                slot: r.colour as u8,
                female: r.female,
                style: r.style,
                male_name,
                female_name,
                plural,
                adjective,
            }
        })
        .collect()
}

fn warmed(seed: u32) -> CrtRand {
    let mut rng = CrtRand::new(seed ^ STREAM);
    rng.rand();
    rng
}

/// An opponent to choose: its slot, and the tribes that can take it.
pub type Opponent = (u8, Vec<Tribe>);

impl NewGameConfig {
    /// The civs beside the player's, in the order of [`Player::rivals`] (`0x4172e8`).
    pub fn opponents(&self, rules: &Rules) -> Result<Vec<Opponent>, String> {
        let human = self
            .tribe_slot(rules)
            .ok_or("choose your own tribe first")?;
        let all = tribes(rules);
        let of = |slot| {
            all.iter()
                .filter(move |t| t.slot == slot)
                .cloned()
                .collect()
        };
        let slots = self.slots(rules)?.into_iter().filter(|&c| c != human);
        Ok(slots.map(|slot| (slot, of(slot))).collect())
    }

    /// The civ slot of the player's tribe, when one is chosen.
    pub fn tribe_slot(&self, rules: &Rules) -> Option<u8> {
        match self.options.tribes {
            Tribes::Player(p) => tribes(rules).get(usize::from(p.leader)).map(|t| t.slot),
            _ => None,
        }
    }

    /// The civ slots in play, ascending.
    pub fn slots(&self, rules: &Rules) -> Result<Vec<u8>, String> {
        if self.options.tribes == Tribes::None {
            return Ok((1..=self.civilizations).collect());
        }
        if tribes(rules).is_empty() {
            return Err("tribes need the 21-row leader table of the rules".into());
        }
        // Refused here too, with `generate`'s words: the sessions ask for the slots before they
        // generate, and the draw below never ends with more civilizations than slots.
        if !(2..=7).contains(&self.civilizations) {
            return Err(crate::newgame::SETUP_RANGE.into());
        }
        let Some(human) = self.tribe_slot(rules) else {
            return Ok((1..=self.civilizations).collect());
        };
        // `0x417258..0x4172d5`: the human's bit, then `rand() & 7` until every rival has a slot.
        let mut rng = warmed(self.gameplay_seed);
        let mut mask = 1u8 | 1 << human;
        for _ in 1..self.civilizations {
            loop {
                let slot = rng.rand() & 7;
                if mask >> slot & 1 == 0 {
                    mask |= 1 << slot;
                    break;
                }
            }
        }
        Ok((1..8).filter(|c| mask >> c & 1 != 0).collect())
    }
}

/// Put a tribe in slot `civ`: names, leader id, gender flag and city style.
fn seat(world: &mut WorldState, civ: u8, leader: u8, row: &LeaderRow, female: bool, name: &str) {
    let c = usize::from(civ);
    world.ai_state.leader_ids[c] = i16::from(leader);
    world.ai_state.civ_flags[c] =
        (world.ai_state.civ_flags[c] & !0x200) | if female { 0x200 } else { 0 };
    let [_, _, plural, adjective] = &row.names;
    let entry = Civ {
        id: civ,
        names: vec![name.to_string(), plural.clone(), adjective.clone()],
        plural: plural.clone(),
        unit_count: world.units.iter().filter(|u| u.owner == civ).count(),
        style: Some(row.style),
    };
    insert(world, entry);
}

fn leader_name(row: &LeaderRow, female: bool) -> &str {
    &row.names[usize::from(female)]
}

/// The new-civ initializer's pick (`0x488f02..0x489127`): the slot's colour, one draw among its leaders, and
/// the default gender flipped one time in three. A `chosen` leader (`0x489034`) takes the place of the drawn one.
fn pick_leader(
    rows: &[LeaderRow; LEADERS],
    civ: u8,
    chosen: Option<u8>,
    rng: &mut CrtRand,
) -> Option<(usize, bool)> {
    let list: Vec<usize> = (0..LEADERS)
        .filter(|&l| rows[l].colour == i16::from(civ))
        .collect();
    if list.is_empty() {
        return None;
    }
    let drawn = list[rng.rand() as usize % list.len()];
    let leader = chosen.map_or(drawn, usize::from);
    let female = rows[leader].female != (rng.rand().is_multiple_of(3));
    Some((leader, female))
}

/// Give every civilization of a new generated world its tribe.
pub(crate) fn apply(
    world: &mut WorldState,
    rules: &Rules,
    config: &NewGameConfig,
    slots: &[u8],
) -> Result<(), String> {
    if config.options.tribes == Tribes::None {
        // The names stay labels, but the original has no civ without a leader: its bent for expansion
        // is read by the strategy pass, the Settlers and the city production.
        let rows = leader_rows(rules);
        let mut rng = warmed(!config.gameplay_seed);
        for &civ in slots {
            if let Some((leader, _)) = pick_leader(&rows, civ, None, &mut rng) {
                world.ai_state.leader_ids[usize::from(civ)] = leader as i16;
            }
        }
        return Ok(());
    }
    let rows = tribe_rows(rules);
    let human = config.tribe_slot(rules);
    if let (Some(slot), Tribes::Player(p)) = (human, config.options.tribes) {
        let row = &rows[usize::from(p.leader)];
        let name = p.name.map_or_else(
            || leader_name(row, p.female).into(),
            |n| n.as_str().to_string(),
        );
        seat(world, slot, p.leader, row, p.female, &name);
        if let Some(style) = p.style {
            if let Some(e) = world.civs.iter_mut().find(|e| e.id == slot) {
                e.style = Some(style);
            }
        }
        if let Some(e) = world.civs.iter_mut().find(|e| e.id == slot) {
            if let Some(people) = p.people {
                e.names[1] = people.as_str().into();
                e.plural = people.as_str().into();
            }
            if let Some(adjective) = p.adjective {
                e.names[2] = adjective.as_str().into();
            }
        }
    }
    let mut chosen = match config.options.tribes {
        Tribes::Player(p) => p.rivals,
        _ => [None; RIVALS],
    }
    .into_iter();
    let mut rng = warmed(!config.gameplay_seed);
    for &civ in slots.iter().filter(|&&c| Some(c) != human) {
        let chosen = chosen.next().flatten();
        if chosen.is_some_and(|l| rows[usize::from(l)].colour != i16::from(civ)) {
            return Err(format!(
                "the opponent in slot {civ} must be a leader of that slot"
            ));
        }
        let Some((leader, female)) = pick_leader(&rows, civ, chosen, &mut rng) else {
            continue;
        };
        let row = &rows[leader];
        seat(
            world,
            civ,
            leader as u8,
            row,
            female,
            leader_name(row, female),
        );
    }
    if chosen.flatten().next().is_some() {
        return Err("more opponents are chosen than there are".into());
    }
    Ok(())
}

/// Name the civil war's new civ: in a game with tribes after its leader id and gender flag; else,
/// when the slot has no entry (#771), `Civilization N` like the others. A save or scenario has an
/// entry for every slot, so this changes nothing there.
pub(crate) fn name_new_civ(world: &mut WorldState, rules: &Rules, civ: u8) {
    let c = usize::from(civ);
    if world.has_tribes() {
        let rows = tribe_rows(rules);
        if let Some(leader) = usize::try_from(world.ai_state.leader_ids[c])
            .ok()
            .filter(|&l| l < LEADERS && !rows[l].names[2].is_empty())
        {
            let female = world.ai_state.civ_flags[c] & 0x200 != 0;
            let row = &rows[leader];
            let name = leader_name(row, female);
            seat(world, civ, leader as u8, row, female, name);
            return;
        }
    }
    if world.civs.iter().all(|e| e.id != civ) {
        let label = format!("Civilization {civ}");
        let unit_count = world.units.iter().filter(|u| u.owner == civ).count();
        insert(
            world,
            Civ {
                id: civ,
                names: vec![label.clone()],
                plural: label,
                unit_count,
                style: None,
            },
        );
    }
}

/// Replace the entry of its slot, or add one; the list stays in slot order.
fn insert(world: &mut WorldState, entry: Civ) {
    match world.civs.iter_mut().find(|e| e.id == entry.id) {
        Some(e) => *e = entry,
        None => {
            let at = world.civs.partition_point(|e| e.id < entry.id);
            world.civs.insert(at, entry);
        }
    }
}

impl WorldState {
    /// Whether this is a generated game with tribes.
    pub fn has_tribes(&self) -> bool {
        self.civs.iter().any(|c| c.style.is_some())
    }

    /// The row of the `Cities` sheet for `civ`'s cities, in a game with tribes: the style, then
    /// Invention, Industrialization and Automobile with Electronics, each replacing the last.
    pub fn city_row(&self, civ: u8) -> Option<u8> {
        let style = self.civs.iter().find(|c| c.id == civ)?.style?;
        let techs = self.techs.get(usize::from(civ))?;
        let row = crate::city_look::row(civ, style, self.game_mode == 2, techs);
        Some(row)
    }
}

#[cfg(test)]
pub(crate) mod tests;
