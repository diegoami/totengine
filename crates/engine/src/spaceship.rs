//! The spaceship (#97): its parts and figures, who may build it, the launch, and its loss with the capital. Re-derived
//! from unpatched `civ2.bak` and checked against `tools/spaceship_check.py`.
//!
//! * **Parts.** Structurals, propulsion, fuel, habitation, life support, solar panels; at most 39, 8, 8, 4, 4 and 4
//!   (`0x5dd41c`), with a mass of 1, 4, 4, 16, 16 and 16. A part counts only as far as structurals carry it (`0x5515d0`);
//!   of a module kind a computer's ship carries one at most.
//! * **Figures** (`0x5519b3`). The flight takes the mass times the Mass/Thrust paradigm (`@COSMIC` row 20) through the
//!   thrust, in tenths of a year; a kind of part that is missing counts once for the date that is told. Life support for
//!   habitation and solar panels for both are parts in a hundred of the chance, and each year beyond fifteen takes one.
//!   Fusion Power, known before the launch, makes three quarters of the paradigm.
//! * **The race** (`0x55376f`) is on when Apollo has been built or a person knows Space Flight, unless the game leaves it
//!   out (option `0x80`).
use tot_kit::{Rules, SavedShip};

use crate::WorldState;

/// The correction ([`WorldState::corrections`]) by which a person may build a ship and ships arrive. Older games have
/// none, whatever their files say.
pub(crate) const SPACESHIP: u64 = 4_294_967_296;
/// The correction by which computers that play as the original build and launch ships, and fear those of the people
/// ([`crate::native_ai`]). It says nothing without [`SPACESHIP`].
pub(crate) const COMPUTERS_SHIPS: u64 = 8_589_934_592;

pub const LIMITS: [i16; 6] = [39, 8, 8, 4, 4, 4];
const MASSES: [i32; 6] = [1, 4, 4, 16, 16, 16];
const PARADIGM_ROW: usize = 20;
const FUSION_POWER: usize = 32;
/// The rows of `@IMPROVE` whose parts these are: structural, component, module.
pub const ROWS: [usize; 3] = [36, 37, 38];

pub const BEGUN: u8 = 1;
pub const LAUNCHED: u8 = 2;
const ARRIVED: u8 = 4;
const FUSION: u8 = 8;
/// It was the first, and its colonists stand in the citizens' place in the score.
pub const FIRST: u8 = 16;

/// Percent without which no computer's ship flies.
const FIT: i32 = 40;

/// What there is to tell about ships.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum News {
    Launched { civ: u8, arrival: i16 },
    Returns { civ: u8 },
    Destroyed { civ: u8 },
    Arrived { civ: u8 },
}

/// What the original's window shows of a ship, and what it plans by.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Figures {
    pub mass: i32,
    /// Percent, not limited: solar panels, life support, fuel.
    pub solar: i32,
    pub life: i32,
    pub fuel: i32,
    pub chance: i32,
    /// Tenths of a year.
    pub flight: i32,
    /// The date it could arrive if structurals carried all its engines.
    pub soonest: i32,
    /// The date it arrives; before the launch, if it were launched now.
    pub arrival: i32,
}

/// What the capital's fall does to a ship.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lost {
    Returns,
    Destroyed,
}

/// `0x566a30`: the upper bound wins.
fn within(value: i32, low: i32, high: i32) -> i32 {
    value.max(low).min(high)
}

fn paradigm(rules: &Rules) -> i32 {
    let row = rules
        .section("COSMIC")
        .and_then(|s| s.rows.get(PARADIGM_ROW));
    let number = row.and_then(|r| r.first()?.trim().parse().ok());
    number.map_or(75, |v: i32| i32::from(v as u8))
}

fn kinds_of(group: usize) -> std::ops::Range<usize> {
    [0..1, 1..3, 3..6][group.min(2)].clone()
}

/// `0x551959`: the thrust of so many engines, ten times.
fn thrust(engines: i32) -> i32 {
    let one = |k| 1 + i32::from(k > 3) + i32::from(k > 5);
    10 * (0..engines).map(one).sum::<i32>()
}

/// `0x5515d0`: how many parts of the kind the structurals carry.
pub fn carried(ship: &SavedShip, kind: usize, person: bool) -> i32 {
    let limit = i32::from(LIMITS[kind]);
    let frame = i32::from(ship.parts[0]) + 1;
    let k = kind as i32;
    match kind {
        0 => limit,
        1 | 2 => within(limit, 0, (frame - 2 * (k - 1)) / 4),
        _ => {
            let carried = within(limit, 0, (frame - 4 * (k - 3)) / 8);
            let carried = if person {
                carried
            } else {
                within(carried, 0, 1)
            };
            carried.max(0)
        }
    }
}

/// `0x5516d6`: the parts that count.
pub fn usable(ship: &SavedShip, kind: usize, person: bool) -> i32 {
    within(ship.parts[kind].into(), 0, carried(ship, kind, person))
}

/// Which part of a group a computer's ship gets next: the one of which it has fewest.
fn next_part(ship: &SavedShip, group: usize) -> Option<usize> {
    let parts = ship.parts;
    let room = |kind: usize| parts[kind] < LIMITS[kind];
    match group {
        0 => room(0).then_some(0),
        1 => (room(1) || room(2)).then_some(if parts[1] < parts[2] { 1 } else { 2 }),
        _ => (room(3) || room(4) || room(5)).then(|| {
            let fewest = parts[3..].iter().min();
            3 + parts[3..]
                .iter()
                .position(|n| Some(n) == fewest)
                .unwrap_or(0)
        }),
    }
}

/// The figures of a ship; the date is that of an arrival after `soonest` tenths, which [`WorldState::ship_figures`] adds.
fn figures(ship: &SavedShip, person: bool, paradigm: i32, with_life: bool) -> (Figures, i32) {
    let use_of = |kind| usable(ship, kind, person);
    let parts = ship.parts.map(i32::from);
    let mass: i32 = parts.iter().zip(MASSES).map(|(n, m)| n * m).sum();
    let missing = parts.iter().zip(MASSES).filter(|(n, _)| **n == 0);
    let told = mass + missing.map(|(_, m)| m).sum::<i32>();
    let life = 100 * use_of(4) / within(use_of(3), 1, 99);
    let solar = 200 * use_of(5) / within(use_of(3) + use_of(4), 1, 99);
    let mut chance = 100;
    if with_life {
        chance = within(life, 0, 100) * chance / 100;
    }
    chance = within(solar, 0, 100) * chance / 100;
    let mut paradigm = match ship.flags & FUSION {
        0 => paradigm,
        _ => 3 * paradigm / 4,
    };
    // The original keeps the product within its 32 bits so.
    let mut times = 1;
    while paradigm > 100 {
        (times, paradigm) = (times * 2, paradigm / 2);
    }
    let through = |mass: i32, engines, fuel| {
        times * (mass * paradigm / (within(thrust(engines), 0, thrust(fuel)) + 1))
    };
    let flight = through(mass, use_of(1), use_of(2));
    if flight > 150 {
        chance -= (flight - 150) / 10;
    }
    let figures = Figures {
        mass,
        solar,
        life,
        fuel: 100 * use_of(2) / within(use_of(1), 1, 99),
        chance: within(chance, 0, 100),
        flight,
        soonest: through(told, parts[1], parts[2]) / 10,
        arrival: 0,
    };
    (figures, through(told, use_of(1), use_of(2)) / 10)
}

impl WorldState {
    pub fn ship(&self, civ: u8) -> &SavedShip {
        &self.ai_state.ships[usize::from(civ)]
    }

    pub(crate) fn ship_begun(&self, civ: u8) -> bool {
        self.ship(civ).flags & BEGUN != 0
    }

    pub(crate) fn ship_launched(&self, civ: u8) -> bool {
        self.ship(civ).flags & LAUNCHED != 0
    }

    /// `0x5519b3`: the figures of a ship; before its launch they also settle its colonists and dates. `with_life` as the
    /// score and the window ask for them: life support counts in the chance.
    pub(crate) fn ship_figures(&mut self, rules: &Rules, civ: u8, with_life: bool) -> Figures {
        let launched = self.ship_launched(civ);
        let fusion = !launched && self.knows_advance_native(civ, FUSION_POWER);
        let paradigm = paradigm(rules);
        let today = self.year_of(self.turn);
        let person = self.is_human(civ);
        let ship = &mut self.ai_state.ships[usize::from(civ)];
        if fusion {
            ship.flags |= FUSION;
        }
        let (mut out, years) = figures(ship, person, paradigm, with_life);
        if !launched {
            ship.colonists = usable(ship, 3, person) as i16;
            ship.launched = today as i16;
            ship.arrival = (today + years) as i16;
            out.soonest += today;
            out.arrival = today + years;
        } else {
            out.soonest = 0;
        }
        out
    }

    fn year_of(&self, turn: i16) -> i32 {
        let settings = self.calendar.unwrap_or_default();
        crate::calendar::year(
            turn,
            self.difficulty,
            self.research_settings.flags,
            settings,
        )
    }

    /// The shields of all the parts a civ has, by their kinds' prices in the rules.
    pub(crate) fn ship_worth(&self, rules: &Rules, civ: u8) -> i32 {
        let parts = self.ship(civ).parts.iter().enumerate();
        let price = |kind: usize| {
            let row = ROWS[kind.div_ceil(2).min(2)];
            (rules.improvement_cost(row).unwrap_or(0) & 255) as i32
        };
        parts.map(|(k, &n)| i32::from(n) * price(k)).sum()
    }

    /// `0x5537c9(civ)`: a person may be first in space. One has launched, or one who knows Space Flight has as much of a
    /// ship as the civ.
    pub fn fears_a_ship(&self, rules: &Rules, civ: u8) -> bool {
        if !self.space_race()
            || self.ship_launched(civ)
            || self.research_settings.flags & 2 != 0
            || self.difficulty == 0
            || self.is_human(civ)
        {
            return false;
        }
        let people = || (1..8).filter(|&k| self.is_human(k));
        let own = self.ship_worth(rules, civ);
        people().any(|k| self.ship_launched(k))
            || people().any(|k| {
                self.knows_advance_native(k, crate::steal::SPACE_FLIGHT)
                    && self.ship_worth(rules, k) >= own
            })
    }

    /// `0x487d82`: the capital has fallen, and with it the ship.
    pub fn lose_ship(&mut self, civ: u8) -> Option<Lost> {
        let ship = std::mem::take(&mut self.ai_state.ships[usize::from(civ)]);
        match ship.flags {
            f if f & LAUNCHED != 0 => Some(Lost::Returns),
            f if f & BEGUN != 0 => Some(Lost::Destroyed),
            _ => None,
        }
    }

    /// Whether this game has ships.
    pub fn has_ships(&self) -> bool {
        self.corrections & SPACESHIP != 0
    }

    /// The original's "Bloodlust (No spaceships allowed)", of a new game or a scenario's file.
    pub fn leaves_the_race_out(&self) -> bool {
        self.game_flags & NO_RACE != 0
    }

    /// `0x49f84d..0x49f8dc`, besides the advance: Apollo has been built, it is the first year or later (or a scenario), and
    /// the civ has not launched.
    pub(crate) fn may_build_ship(&self, civ: u8) -> bool {
        !self.leaves_the_race_out()
            && self.wonders[APOLLO] != -1
            && (self.year > 0 || self.research_settings.flags & SCENARIO != 0)
            && !self.ship_launched(civ)
    }

    /// `0x55348f`: whether another part of the group (0 structural, 1 component, 2 module) can be used. Those count that
    /// the person has yet to choose.
    fn ship_has_room(&self, civ: u8, group: usize) -> bool {
        let kinds = kinds_of(group);
        let room: i16 = kinds.clone().map(|k| LIMITS[k]).sum();
        let has: i16 = kinds.map(|k| self.ship(civ).parts[k].max(0)).sum();
        let owed = self
            .ship_parts_owed
            .iter()
            .filter(|&&g| usize::from(g) == group);
        has + (owed.count() as i16) < room
    }

    /// A person's city has a part of a ship ready. The original asks at once which component or module it is; here it is
    /// asked when the turn is the person's. False if no more of them can be used: the city keeps its shields.
    pub(crate) fn finish_ship_part(&mut self, rules: &Rules, civ: u8, group: usize) -> bool {
        if self.leaves_the_race_out() || self.ship_launched(civ) || !self.ship_has_room(civ, group)
        {
            return false;
        }
        self.ai_state.ships[usize::from(civ)].flags |= BEGUN;
        if group == 0 {
            self.add_ship_part(rules, civ, 0);
        } else {
            self.ship_parts_owed.push(group as u8);
        }
        true
    }

    /// A computer's city has one ready, as a scenario's file may have it at work: a part too many is a part lost.
    pub(crate) fn finish_computers_part(&mut self, rules: &Rules, civ: u8, group: usize) {
        if self.leaves_the_race_out() {
            return;
        }
        if let Some((_, true)) = self.computers_part(rules, civ, group) {
            self.launch_ship(civ);
            let arrival = self.ship(civ).arrival;
            self.ship_news.push(News::Launched { civ, arrival });
        }
    }

    fn add_ship_part(&mut self, rules: &Rules, civ: u8, kind: usize) {
        self.ai_state.ships[usize::from(civ)].parts[kind] += 1;
        self.ship_figures(rules, civ, false);
    }

    /// The kinds that the oldest part without a kind can become; `None` if there is no such part.
    pub(crate) fn ship_part_to_choose(&self, civ: u8) -> Option<Vec<u8>> {
        let group = usize::from(*self.ship_parts_owed.first()?);
        let parts = self.ship(civ).parts;
        let open = kinds_of(group).filter(|&k| parts[k] < LIMITS[k]);
        Some(open.map(|k| k as u8).collect())
    }

    pub(crate) fn choose_ship_part(
        &mut self,
        rules: &Rules,
        civ: u8,
        kind: usize,
    ) -> Result<(), &'static str> {
        let open = self
            .ship_part_to_choose(civ)
            .ok_or("no part waits for a choice")?;
        if !open.contains(&(kind as u8)) {
            return Err("no further part of this kind is required");
        }
        self.ship_parts_owed.remove(0);
        self.add_ship_part(rules, civ, kind);
        Ok(())
    }

    /// The figures of a ship as it is now, as the original's window has them; nothing is settled by looking.
    pub fn ship_seen(&self, rules: &Rules, civ: u8) -> Figures {
        let mut ship = *self.ship(civ);
        if ship.flags & LAUNCHED == 0 && self.knows_advance_native(civ, FUSION_POWER) {
            ship.flags |= FUSION;
        }
        let (mut out, years) = figures(&ship, self.is_human(civ), paradigm(rules), true);
        out.arrival = match ship.flags & LAUNCHED {
            0 => self.year_of(self.turn) + years,
            _ => ship.arrival.into(),
        };
        out
    }

    /// The launch that a person confirms (`0x552740..0x5527e2`): a ship with any chance at all.
    pub(crate) fn order_launch(&mut self, rules: &Rules, civ: u8) -> Result<(), &'static str> {
        if !self.has_ships() || !self.ship_begun(civ) {
            return Err("there is no spaceship");
        }
        if self.ship_launched(civ) {
            return Err("the spaceship is under way already");
        }
        if !self.ship_parts_owed.is_empty() {
            return Err("a part of the spaceship waits for a choice");
        }
        if self.ship_figures(rules, civ, true).chance == 0 {
            return Err("this spaceship has no chance of success");
        }
        self.launch_ship(civ);
        let arrival = self.ship(civ).arrival;
        self.ship_news.push(News::Launched { civ, arrival });
        Ok(())
    }

    /// The capital of `civ` has fallen and no other took its place.
    pub(crate) fn ship_falls_with_the_capital(&mut self, civ: u8) {
        if !self.has_ships() {
            return;
        }
        if self.is_human(civ) {
            self.ship_parts_owed.clear();
        }
        let news = self.lose_ship(civ).map(|lost| match lost {
            Lost::Returns => News::Returns { civ },
            Lost::Destroyed => News::Destroyed { civ },
        });
        self.ship_news.extend(news);
    }

    /// `0x470672..0x4709c7`, as a new turn begins: the first ship that comes in, by the civs' order; the others that have
    /// come are told of in later turns. Says the civ if it is the first of the game.
    pub(crate) fn ship_comes_in(&mut self) -> Option<u8> {
        if !self.has_ships() {
            return None;
        }
        let civ = (1..8).find(|&c| self.ship_arrived(c) && self.ship(c).flags & ARRIVED == 0)?;
        let first = self.research_settings.flags & RACE_IS_OVER == 0;
        self.ai_state.ships[usize::from(civ)].flags |=
            if first { ARRIVED | FIRST } else { ARRIVED };
        self.research_settings.flags |= RACE_IS_OVER;
        self.ship_news.push(News::Arrived { civ });
        first.then_some(civ)
    }

    /// The colonists' part of the score (`0x486be8..0x486c87`), without the scenario's number: colonists times the chance,
    /// and whether it stands in the citizens' place.
    pub(crate) fn ship_score(&self, rules: &Rules, civ: u8) -> (i32, bool) {
        if !self.has_ships() {
            return (0, false);
        }
        let ship = self.ship(civ);
        let colonists = match ship.flags & LAUNCHED {
            0 => usable(ship, 3, self.is_human(civ)),
            _ => ship.colonists.into(),
        };
        let score = colonists * self.ship_seen(rules, civ).chance;
        (score, score != 0 && ship.flags & FIRST != 0)
    }

    /// `0x487d2b`: whether the civ's ship has arrived.
    pub fn ship_arrived(&self, civ: u8) -> bool {
        self.ship_launched(civ) && self.ship(civ).arrival <= self.year
    }

    /// `0x551eb9`: the ship is under way; from the first launch on a turn is a year. Of a person's launch the computers
    /// whose own ships would come later think by the game's level. Says which cities are to choose anew what they build:
    /// a computer's own.
    pub fn launch_ship(&mut self, civ: u8) -> Vec<usize> {
        self.ai_state.ships[usize::from(civ)].flags |= LAUNCHED;
        let turn = self.turn;
        let calendar = self.calendar.get_or_insert_with(Default::default);
        if calendar.launch_turn < 0 {
            calendar.launch_turn = turn;
        }
        if !self.is_human(civ) {
            let own = |c: &crate::City| c.city_id != 0 && c.owner & 15 == u16::from(civ);
            return (0..self.cities.len())
                .filter(|&i| own(&self.cities[i]))
                .collect();
        }
        let l = usize::from(civ);
        for other in (1..8).filter(|&c| c != civ) {
            if self.is_human(other)
                || !self.ship_launched(other)
                || self.ship(other).arrival <= self.ship(civ).arrival
            {
                continue;
            }
            let o = usize::from(other);
            if self.difficulty >= 4 {
                if self.diplomacy[l][o] & ALLIANCE != 0 {
                    self.diplomacy[o][l] |= ENDING;
                } else {
                    self.diplomacy[o][l] = self.diplomacy[o][l] & !0x26 | 0x80840;
                }
            } else if self.difficulty >= 2 && self.ai_state.reputation[l] != 0 {
                self.diplomacy[o][l] |= ENDING;
            } else {
                self.treaty_set(civ, other, 0x10000);
            }
        }
        Vec::new()
    }

    /// `0x552c3e` for a computer that has built a part of `group` (0 structural, 1 component, 2 module): which kind it
    /// becomes, and whether the civ launches now. `None` if there is no room for another.
    pub fn computers_part(
        &mut self,
        rules: &Rules,
        civ: u8,
        group: usize,
    ) -> Option<(usize, bool)> {
        self.ship_figures(rules, civ, false);
        if self.ship_launched(civ) {
            return None;
        }
        let kind = next_part(self.ship(civ), group)?;
        let ship = &mut self.ai_state.ships[usize::from(civ)];
        ship.flags |= BEGUN;
        ship.parts[kind] += 1;
        let chance = self.ship_figures(rules, civ, false).chance;
        Some((kind, chance >= FIT && self.computer_launches(civ, chance)))
    }

    /// Which of the parts in `open` the original's AI would take for a person's ship.
    pub(crate) fn part_for(&self, civ: u8, open: &[u8]) -> Option<u8> {
        let group = match open.first()? {
            0 => 0,
            1 | 2 => 1,
            _ => 2,
        };
        let kind = next_part(self.ship(civ), group)? as u8;
        open.contains(&kind).then_some(kind)
    }

    /// Whether the original's AI would send a person's ship on its way, by the same rule as its own.
    pub(crate) fn would_launch(&self, rules: &Rules, civ: u8) -> bool {
        let chance = self.ship_seen(rules, civ).chance;
        self.ship_begun(civ)
            && !self.ship_launched(civ)
            && chance >= FIT
            && self.computer_launches(civ, chance)
    }

    fn computer_launches(&self, civ: u8, chance: i32) -> bool {
        let ship = self.ship(civ);
        if (0..3).all(|k| ship.parts[k] >= LIMITS[k]) {
            return true;
        }
        let person = |c: &u8| self.is_human(*c);
        let flying = (1..8).filter(|&c| self.ship_launched(c));
        if let Some(first) = flying
            .clone()
            .filter(person)
            .min_by_key(|&c| self.ship(c).arrival)
        {
            return self.ship(first).arrival > ship.arrival;
        }
        // The original compares with civ 0 here, which has no ship: a date of 0.
        if self.difficulty >= 4 {
            let nobody = self.ship(0).arrival;
            let mut others = flying.filter(|c| *c != civ && !person(c));
            if others.any(|c| nobody > self.ship(c).arrival) {
                return false;
            }
        }
        let power = |c: u8| self.ai_state.power_ranks[usize::from(c)];
        chance > 75
            || (1..8).filter(person).any(|c| {
                power(civ) < power(c) || self.ship_begun(c) && self.treasury[usize::from(c)] >= 1000
            })
    }
}

const ALLIANCE: u32 = 8;
/// The bit of [`WorldState::game_flags`] that leaves the race out.
pub(crate) const NO_RACE: u16 = 0x80;
pub(crate) const APOLLO: usize = 25;
/// Bits of the word `0x607640`.
const RACE_IS_OVER: u16 = 2;
const SCENARIO: u16 = 0x80;
/// A treaty that is about to end.
const ENDING: u32 = 0x20;

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers<T: std::str::FromStr>(text: &str) -> Vec<T> {
        let one = |t: &str| t.parse().ok().unwrap_or_else(|| panic!("{text}"));
        match text {
            "-" => Vec::new(),
            _ => text.split([',', '+']).map(one).collect(),
        }
    }

    fn ship(text: &str) -> SavedShip {
        let v: Vec<i16> = numbers(text);
        SavedShip {
            flags: v[0] as u8,
            arrival: v[1],
            launched: v[2],
            colonists: v[3],
            parts: v[4..].try_into().unwrap(),
        }
    }

    fn fleet(world: &mut WorldState, text: &str) {
        for one in text.split('+').filter(|t| *t != "-") {
            let (civ, text) = one.split_once(':').unwrap();
            world.ai_state.ships[civ.parse::<usize>().unwrap()] = ship(text);
        }
    }

    /// The world of a line: turn, difficulty, people, flags, the first launch and the paradigm.
    fn world(f: &[&str]) -> (WorldState, Rules) {
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        w.turn = f[0].parse().unwrap();
        w.difficulty = f[1].parse().unwrap();
        w.human_mask = f[2].parse().unwrap();
        w.research_settings.flags = f[3].parse().unwrap();
        w.game_flags = 0;
        w.techs = [[0; 32]; 8];
        w.wonders = [-1; 28];
        w.ai_state.ships = [SavedShip::default(); 8];
        w.calendar = Some(tot_kit::CalendarSettings {
            launch_turn: f[4].parse().unwrap(),
            ..Default::default()
        });
        let rows = "0\n".repeat(PARADIGM_ROW);
        let rules = tot_kit::parse_rules(&format!("@COSMIC\n{rows}{}\n\n", f[5]));
        (w, rules)
    }

    fn learn(w: &mut WorldState, civ: usize, advance: usize) {
        w.techs[civ][advance / 8] |= 1 << (advance % 8);
    }

    /// A computer whose ship would arrive in the same year as a person's does not launch for that (`0x553366`: `jle`).
    #[test]
    fn a_computer_that_would_come_in_the_same_year_waits() {
        let (mut w, rules) = world(&["200", "3", "2", "0", "200", "75"]);
        let parts = [38, 2, 2, 1, 1, 1];
        w.ai_state.ships[2].parts = parts;
        w.ship_figures(&rules, 2, false);
        w.ai_state.ships[2].parts[0] = 37;
        let comes = w.ship(2).arrival;
        for (person, launches) in [(comes - 1, false), (comes, false), (comes + 1, true)] {
            let mut w = w.clone();
            w.ai_state.ships[1] = SavedShip {
                flags: BEGUN | LAUNCHED,
                arrival: person,
                ..Default::default()
            };
            assert_eq!(
                w.computers_part(&rules, 2, 0),
                Some((0, launches)),
                "{person}"
            );
            assert_eq!(w.ship(2).arrival, comes);
        }
    }

    /// Every vector of `tools/spaceship_check.py`.
    #[test]
    fn native_spaceships() {
        let mut seen = std::collections::BTreeMap::new();
        for line in include_str!("../../../docs/evidence/spaceship-vectors.txt").lines() {
            if line.starts_with('#') {
                continue;
            }
            let (given, wanted) = line.split_once(" -> ").unwrap();
            let (g, want): (Vec<&str>, Vec<&str>) =
                (given.split(' ').collect(), wanted.split(' ').collect());
            *seen.entry(g[0]).or_insert(0) += 1;
            match g[0] {
                "figures" => {
                    let (mut w, rules) = world(&g[1..]);
                    let civ: u8 = g[7].parse().unwrap();
                    fleet(&mut w, &format!("{civ}:{}", g[10]));
                    if g[9] == "1" {
                        learn(&mut w, civ.into(), FUSION_POWER);
                    }
                    let f = w.ship_figures(&rules, civ, g[8] == "1");
                    let ours = [
                        f.mass, f.solar, f.chance, f.life, f.fuel, f.flight, f.soonest,
                    ];
                    assert_eq!(ours.to_vec(), numbers::<i32>(want[0]), "{line}");
                    let person = w.is_human(civ);
                    let carried =
                        std::array::from_fn::<_, 6, _>(|k| carried(w.ship(civ), k, person));
                    assert_eq!(carried.to_vec(), numbers::<i32>(want[1]), "{line}");
                    assert_eq!(*w.ship(civ), ship(want[2]), "{line}");
                }
                "race" => {
                    let (mut w, _) = world(&g[1..]);
                    w.game_flags = g[7].parse().unwrap();
                    w.research_settings.flags = g[8].parse().unwrap();
                    w.wonders[25] = g[9].parse().unwrap();
                    let civ = g[10].parse().unwrap();
                    let costs: Vec<i32> = numbers(g[11]);
                    let rows = "x,0,0,nil\n".repeat(36);
                    let parts: String = costs.iter().map(|c| format!("part,{c},0,nil\n")).collect();
                    let rules = tot_kit::parse_rules(&format!("@IMPROVE\n{rows}{parts}\n"));
                    numbers::<usize>(g[12])
                        .into_iter()
                        .for_each(|c| learn(&mut w, c, crate::steal::SPACE_FLIGHT));
                    fleet(&mut w, g[13]);
                    let ours = [w.space_race(), w.fears_a_ship(&rules, civ)].map(u8::from);
                    assert_eq!(ours.map(|b| b.to_string()).to_vec(), want, "{line}");
                }
                "part" => {
                    let (mut w, rules) = world(&g[1..]);
                    let civ: u8 = g[7].parse().unwrap();
                    w.ai_state.power_ranks = numbers(g[9]).try_into().unwrap();
                    w.treasury = numbers(g[10]).try_into().unwrap();
                    fleet(&mut w, g[11]);
                    let ours = w.computers_part(&rules, civ, g[8].parse().unwrap());
                    let kind = ours.map_or(-1, |o| o.0 as i32);
                    // Of the structurals the original answers with the count of its last loop.
                    let answer: i32 = want[0].parse().unwrap();
                    assert!(kind == answer || kind >= 0 && answer == 3, "{line}");
                    let launches = ours.is_some_and(|o| o.1);
                    let told = if launches {
                        civ.to_string()
                    } else {
                        "-".into()
                    };
                    assert_eq!(told, want[1], "{line}");
                    assert_eq!(*w.ship(civ), ship(want[3]), "{line}");
                }
                "launch" => {
                    let (mut w, _) = world(&g[1..]);
                    let civ: u8 = g[7].parse().unwrap();
                    w.ai_state.reputation[usize::from(civ)] = g[8].parse().unwrap();
                    let owners: Vec<u16> = numbers(g[9]);
                    let template = w.cities[0].clone();
                    w.cities = owners
                        .iter()
                        .map(|&owner| {
                            let mut city = template.clone();
                            (city.owner, city.city_id) = (owner, 1);
                            city
                        })
                        .collect();
                    let words: Vec<Vec<u32>> = g[10].split('/').map(numbers).collect();
                    for (row, given) in w.diplomacy.iter_mut().zip(&words) {
                        row.copy_from_slice(given);
                    }
                    fleet(&mut w, g[11]);
                    let chosen = w.launch_ship(civ);
                    assert_eq!(
                        w.calendar.unwrap().launch_turn.to_string(),
                        want[0],
                        "{line}"
                    );
                    // What the original's treaty routine makes of its calls is checked elsewhere.
                    let mut expected: Vec<Vec<u32>> = words.clone();
                    for change in want[1].split('+').filter(|t| *t != "-") {
                        let v: Vec<u32> = numbers(change);
                        expected[v[0] as usize][v[1] as usize] = v[2];
                    }
                    for told in want[2].split('+').filter(|t| *t != "-") {
                        let v: Vec<u32> = numbers(told);
                        expected[v[0] as usize][v[1] as usize] |= v[2];
                        expected[v[1] as usize][v[0] as usize] |= v[2];
                    }
                    let ours: Vec<Vec<u32>> = w.diplomacy.iter().map(|r| r.to_vec()).collect();
                    assert_eq!(ours, expected, "{line}");
                    assert_eq!(chosen, numbers::<usize>(want[3]), "{line}");
                    assert_eq!(*w.ship(civ), ship(want[4]), "{line}");
                }
                "capital" => {
                    let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
                    fleet(&mut w, &format!("{}:{}", g[1], g[2]));
                    let told = match w.lose_ship(g[1].parse().unwrap()) {
                        Some(Lost::Returns) => "SPACERETURNS",
                        Some(Lost::Destroyed) => "SPACEDESTROYED",
                        None => "-",
                    };
                    assert_eq!(told, want[0], "{line}");
                    assert_eq!(*w.ship(g[1].parse().unwrap()), ship(want[1]), "{line}");
                }
                _ => {
                    let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
                    let flags = g[1].parse().unwrap();
                    w.ai_state.ships[1] = SavedShip {
                        flags,
                        arrival: g[2].parse().unwrap(),
                        ..Default::default()
                    };
                    w.year = g[3].parse().unwrap();
                    assert_eq!(u8::from(w.ship_arrived(1)).to_string(), want[0], "{line}");
                }
            }
        }
        let seen: Vec<i32> = seen.into_values().collect();
        assert_eq!(seen, [60, 60, 1000, 400, 1000, 500]);
    }
}
