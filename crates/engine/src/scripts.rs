//! The scripts of a scenario made with ToTPP, as the engine knows them: where it asks them, and what they may do to the
//! world. The Lua machine itself is the crate `lua-host`; the engine only holds a [`ScriptHost`].
//!
//! A game asks for its scripts with the correction [`SCRIPTS`], so older games go on without. Nothing a script does is saved:
//! a checkpoint replays the inputs, and the same inputs give the same script the same world, draws and clock.
//!
//! A copy of a world (a preview, a computer player's trial) is told of nothing that happens in it: its handle is *quiet*.

mod fight;
mod round;

use crate::yields::GRASSLAND;
use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use crate::WorldState;
use tot_kit::Rules;

/// [`WorldState::corrected`]: the scenario's own Lua scripts run. The bit itself is asked.
pub(crate) const SCRIPTS: u32 = 4096;

pub use fight::{Dice, Rolled, Round};

/// Whether the game of a checkpoint runs its scenario's scripts: it has asked for the correction [`SCRIPTS`].
pub fn asked_for(checkpoint: &str) -> bool {
    checkpoint.lines().any(|line| {
        let which = line.split_once(" corrections ").map(|(_, which)| which);
        let which = which.and_then(|w| w.split(' ').next()?.parse::<u32>().ok());
        which.is_some_and(|w| w & SCRIPTS != 0)
    })
}

/// The Lua files of a scenario, by their path inside its folder (or ToTPP's), read once when the game is opened.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct ScriptFiles {
    files: BTreeMap<String, (String, Vec<u8>)>,
}

/// Paths are looked up as Windows does: any case, either slash.
pub fn plain(path: &str) -> String {
    let path = path.replace('\\', "/").to_lowercase();
    let parts = path.split('/').filter(|p| !p.is_empty() && *p != ".");
    parts.collect::<Vec<_>>().join("/")
}

impl ScriptFiles {
    /// The file a scenario's scripts begin with.
    pub const ENTRY: &'static str = "events.lua";

    pub fn insert(&mut self, path: &str, bytes: Vec<u8>) {
        self.files
            .insert(plain(path), (path.replace('\\', "/"), bytes));
    }

    /// The file's path as it is written on the disk, and its bytes.
    pub fn get(&self, path: &str) -> Option<(&str, &[u8])> {
        let (name, bytes) = self.files.get(&plain(path))?;
        Some((name, bytes))
    }

    pub fn has_entry(&self) -> bool {
        self.files.contains_key(Self::ENTRY)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &[u8])> {
        self.files.values().map(|(name, b)| (name.as_str(), &b[..]))
    }

    /// A mark of all files, names and contents.
    pub fn mark(&self) -> u64 {
        let mut all = Vec::new();
        for (name, (_, bytes)) in &self.files {
            all.extend_from_slice(name.as_bytes());
            all.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
            all.extend_from_slice(bytes);
        }
        crate::player::fnv64(&all)
    }
}

impl fmt::Debug for ScriptFiles {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.files.keys()).finish()
    }
}

/// Makes the machine for a game: its files and its seed.
pub type StartScripts = fn(Arc<ScriptFiles>, u64) -> Arc<dyn ScriptHost>;

/// A scenario's scripts before a game asks for them; they come with its events
/// ([`crate::events::EventEngine::with_scripts`]).
#[derive(Clone)]
pub struct ScriptSource {
    pub files: Arc<ScriptFiles>,
    pub start: StartScripts,
}

impl fmt::Debug for ScriptSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.files.fmt(f)
    }
}

/// The world as a hook gets it.
pub enum Board<'a> {
    /// The game's own: a script may change it.
    Play(&'a mut WorldState),
    /// A copy or a question: whatever a script does to it is refused, and its draws are taken back.
    Look(&'a WorldState),
}

/// What a script is told or asked, with the names of the interface's description.
#[derive(Debug, Clone, Copy)]
pub enum Hook<'a> {
    /// The files themselves are run, before any hook.
    Start,
    ScenarioLoaded,
    /// The text of [`Hook::Save`] in another game.
    Load(&'a str),
    Save,
    Turn(i32),
    /// A civ's turn begins, before its cities are worked; its cities are done, before its units move; its turn is over.
    TribeTurnBegin {
        turn: i32,
        civ: u8,
    },
    CitiesDone {
        turn: i32,
        civ: u8,
    },
    TribeTurnEnd {
        turn: i32,
        civ: u8,
    },
    /// A death in battle, before the unit is taken off the map: its slot, and the slot of the one that killed it.
    UnitKilled {
        loser: usize,
        winner: usize,
    },
    /// The city has its new owner; `from` was the old one.
    CityTaken {
        city: usize,
        from: u8,
    },
    /// What a city has completed, by the number of its record, and the unit if it is one.
    CityProduction {
        city: usize,
        item: i32,
        unit: Option<usize>,
    },
    CityFounded {
        city: usize,
    },
    /// The city is about to go.
    CityDestroyed {
        city: usize,
    },
    /// The unit has its new owner; `from` was the old one.
    BribeUnit {
        unit: usize,
        from: u8,
    },
    /// May they talk?
    Negotiation {
        talker: u8,
        listener: u8,
    },
    /// May the civ fall apart?
    Schism(u8),
    /// May the missile or the Spy's device go off there?
    UseNuclearWeapon {
        unit: usize,
        at: (u16, u16),
    },
    /// The unit is the next to act. `chosen`: a person took it, by the mouse or a list, and not the game. `repeats`: it goes
    /// on with a Go To.
    ActivateUnit {
        unit: usize,
        chosen: bool,
        repeats: bool,
    },
    /// Does the game end? The number is the original's reason: 3 conquest, 4 the person's defeat, 5 the date, 6 an event
    /// or a script (1 and 2, the spaceship, do not happen here).
    GameEnds(u32),
    /// What five numbers change of a city's yield? `base` is the food, shields and trade of its worked tiles.
    CityYield {
        city: usize,
        base: [i32; 3],
    },
    /// Who defends the tile? `battle`: the battle follows.
    ChooseDefender {
        at: (u16, u16),
        attacker: usize,
        battle: bool,
    },
    /// May the unit found a city where it stands? `tribe`: it would be a village that joins it.
    CanFoundCity {
        unit: usize,
        tribe: bool,
    },
    /// What does it cost to buy what the city builds, for the game's own `price`?
    RushPrice {
        city: usize,
        price: i32,
    },
    /// What does the date of this turn read, for the game's own `text`?
    FormattedDate {
        turn: i32,
        text: &'a str,
    },
    /// The person has pressed a key, by ToTPP's number for it.
    KeyPress(u16),
    /// May the city build the item, by the number of its record?
    CanBuild {
        city: usize,
        item: i32,
    },
    /// A battle begins. Yes if the script takes it round by round, with [`Hook::Round`] from then on.
    InitiateCombat {
        attacker: usize,
        defender: usize,
        dice: Dice,
        surprise: bool,
    },
    /// What of the next round? `last` is how the last one went, if the game fought it.
    Round(Option<Rolled>),
    /// The older way: does the battle go on? Asked before each round where [`Hook::InitiateCombat`] is not taken.
    ResolveCombat {
        attacker: usize,
        defender: usize,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    /// Nobody listens, or the hook has no answer to give.
    None,
    Yes(bool),
    Text(String),
    Round(Round),
    Unit(usize),
    Number(i32),
    Yield([i32; 5]),
}

/// The unit type a city's item is, if it is one, also beyond the 128 that a byte has room for above 0. What a city builds
/// is asked by [`WorldState::unit_item`], which reads those so in games with scripts only; this is for names.
pub fn unit_in_item(item: i8) -> Option<usize> {
    (!(-67..0).contains(&item)).then_some(usize::from(item as u8))
}

/// A picture a script wants beside its words, by the path it names. Only the client looks at it: the game knows neither
/// whether there is one nor what it shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptPicture {
    pub file: String,
    /// Left, top, width and height, if it is only a part of the file.
    pub part: Option<[u32; 4]>,
}

/// A box of a script that wants an answer. The options are named by their place in the list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScriptQuestion {
    pub title: String,
    /// Its lines, as many as the script gave.
    pub text: Vec<String>,
    /// None if only the boxes are to be ticked.
    pub options: Vec<String>,
    /// Boxes to tick, and whether they are ticked as the question opens.
    pub boxes: Vec<(String, bool)>,
    pub pictures: Vec<ScriptPicture>,
}

impl ScriptQuestion {
    /// The first option with the boxes as they are, which is what Enter gives at once.
    pub fn first_answer(&self) -> (u16, u64) {
        let ticked = |(i, (_, on)): (usize, &(String, bool))| u64::from(*on) << i;
        (0, self.boxes.iter().take(64).enumerate().map(ticked).sum())
    }
}

/// The wonder an item is, if it is one.
pub(crate) fn wonder_in_item(item: i8) -> Option<usize> {
    (-67..=-40)
        .contains(&item)
        .then(|| usize::from(item.unsigned_abs()) - 40)
}

/// As many unit types as a city's item has numbers for ([`unit_in_item`]), which is ToTPP's limit too.
pub const UNIT_TYPES: usize = 189;

/// Why a scenario with scripts cannot be played, if its rules have more.
pub(crate) const TOO_MANY_TYPES: &str =
    "This scenario has more than 189 types of units, which is the most ToTPP knows: it cannot be played with its scripts";

/// For how many of the last texts the pictures are kept.
pub(crate) const PICTURED: usize = 100;

/// What a script has for the person's screen, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScriptNews {
    /// `civ.ui.text`, and dialogs that only tell something.
    Text(String),
    /// The same with pictures.
    Pictured(String, Vec<ScriptPicture>),
    /// The game's own sentence: a script was stopped.
    Trouble(String),
}

pub trait ScriptHost: Send + Sync {
    fn call(&self, board: Board<'_>, hook: Hook<'_>) -> Answer;
    /// The rules scripts read and write; the game takes them over with [`ScriptHost::new_rules`].
    fn set_rules(&self, rules: &Rules);
    /// The rules, if a script has changed them since the last time.
    fn new_rules(&self) -> Option<Rules>;
    fn news(&self) -> Vec<ScriptNews>;
    /// Whose turn it is, for scripts that ask.
    fn turn_of(&self, _civ: u8) {}
    /// What onCanBuild says of an item of a city; `None` where nobody asks. A script can take its time over each of some
    /// two hundred items, and a computer player and a person's view ask for all of them again and again, so a host may keep
    /// its answers until the next [`Board::Play`], [`ScriptHost::turn_of`] or [`ScriptHost::forget`].
    fn may_build(&self, world: &WorldState, city: usize, item: i32) -> Option<bool> {
        match self.call(Board::Look(world), Hook::CanBuild { city, item }) {
            Answer::Yes(may) => Some(may),
            _ => None,
        }
    }
    /// Something has changed that scripts were not told of: what was kept for `whom` is to be asked again.
    fn forget(&self, _whom: Whom) {}
    /// The question a script waits with, the oldest first. A hook that asks the person something stops there, and the game
    /// goes on up to the end of the order or the step it is at, where the person is asked.
    fn question(&self) -> Option<ScriptQuestion> {
        None
    }
    /// The answer to it: the place of the option, and a bit for each box that is ticked. The script goes on, and may ask
    /// again.
    fn answer(&self, _world: &mut WorldState, _option: u16, _boxes: u64) {}
    /// The person has this unit in hand, or none; `None` if the scripts have it in hand no more.
    fn hold(&self, _unit: Option<usize>) {}
    /// The unit that is the active one for the scripts, which may have chosen it themselves.
    fn held(&self) -> Option<usize> {
        None
    }
    /// Why the game is at an end: a script went on and on in a way that only the clock could stop. What came after would not
    /// be the same on another computer.
    fn gave_up(&self) -> Option<&'static str> {
        None
    }
    /// Whether the scripts have a function for the keys.
    fn hears_keys(&self) -> bool {
        false
    }
    /// Whether they have one for the unit that is the next to act.
    fn hears_units(&self) -> bool {
        false
    }
    /// The two sheets a script has chosen for the ground of a map (`civ.ui.loadTerrain`), by the paths it names. The game
    /// does not look at them.
    fn ground_pictures(&self, _map: usize) -> Option<[String; 2]> {
        None
    }
    /// For whom the scripts are asked from here on.
    fn asks_for(&self, _whom: Whom) {}
}

/// For whom a script is asked something. A host may keep answers, and keeps those apart: what the game does must not hang on
/// what a person looked at in between, for a saved game is played again without the looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Whom {
    /// A person's eyes, or a program that looks on.
    Looks,
    /// The game that plays by itself.
    Game,
    /// An order of the person's.
    Order,
}

/// The machine a world is told of. A copy of the world gets a quiet one.
#[derive(Default)]
pub(crate) struct Scripts {
    host: Option<Arc<dyn ScriptHost>>,
    quiet: bool,
    round: round::Round,
    /// The unit that was activated last in this turn, by its slot and number.
    active: Option<(usize, u32)>,
    /// What a script added to each city's yield when it was counted last, with the city's number.
    yields: std::collections::BTreeMap<usize, (u32, [i32; 5])>,
    /// ToTPP's custom resources, for each map that has them a byte for each tile.
    resources: Resources,
    /// How often units have attacked since their civ's turn began, with their numbers.
    attacks: std::collections::BTreeMap<usize, (u32, u8)>,
}

/// For each map its own resources, a byte for each tile, if it has them.
pub(crate) type Resources = Vec<Option<Arc<Vec<u8>>>>;

impl Clone for Scripts {
    fn clone(&self) -> Self {
        Self {
            host: self.host.clone(),
            quiet: true,
            round: self.round.clone(),
            active: self.active,
            yields: self.yields.clone(),
            resources: self.resources.clone(),
            attacks: self.attacks.clone(),
        }
    }
}

impl fmt::Debug for Scripts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(if self.host.is_some() { "Scripts" } else { "-" })
    }
}

impl Scripts {
    pub(crate) fn resources(&self) -> &Resources {
        &self.resources
    }

    pub(crate) fn host(&self) -> Option<&dyn ScriptHost> {
        self.host.as_deref()
    }

    /// What a city may build is to be asked again.
    pub(crate) fn forget(&self, whom: Whom) {
        if let Some(host) = &self.host {
            host.forget(whom);
        }
    }

    /// [`ScriptHost::asks_for`].
    pub(crate) fn asks_for(&self, whom: Whom) {
        if let Some(host) = &self.host {
            host.asks_for(whom);
        }
    }

    /// The world that holds this is the game's own, also where a copy of it took its place.
    pub(crate) fn wake(&mut self) {
        self.quiet = false;
    }
}

impl WorldState {
    /// A unit gets an order: it is the active one now, and the scripts hear of it once until another is.
    ///
    /// ToTPP says it before the order, when the game picks the unit (*static*: `0x51b5e2` in the loop of a computer civ,
    /// `0x4741eb` for the person). The computer players here pick a unit by giving it an order, so it is told just before
    /// that. A person's unit is told as soon as it waits for its order ([`crate::player::Game::pick_unit`]), and here if it
    /// gets one without that.
    pub(crate) fn activate_for_scripts(&mut self, unit: usize) {
        self.activate_unit_for_scripts(unit, false);
    }

    fn activate_unit_for_scripts(&mut self, unit: usize, chosen: bool) {
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0) else {
            return;
        };
        let (now, repeats) = (Some((unit, u.id)), u.orders == crate::goto::GOTO);
        if self.has_scripts() && !self.scripts.quiet && self.scripts.active != now {
            self.scripts.active = now;
            self.tell_scripts(Hook::ActivateUnit {
                unit,
                chosen,
                repeats,
            });
        }
    }

    /// A script has made another unit the active one than `before`. It is not told of that: the hook is for what the person
    /// and the game choose, as a script for ToTPP says that relies on it (Napoleon).
    fn adopt_unit_of_scripts(&mut self, before: Option<usize>) {
        let held = self.scripts.host.as_ref().and_then(|h| h.held());
        let other = held.filter(|&unit| Some(unit) != before);
        if let Some((slot, unit)) = other.and_then(|slot| Some((slot, self.units.get(slot)?))) {
            if unit.id != 0 {
                self.scripts.active = Some((slot, unit.id));
            }
        }
    }

    /// ToTPP's attacks per turn (*static*, `0x100023fc`): the section `@ATTACKS` of the rules has a number for each unit type,
    /// ten to a line. A type past its end has none, and without the section there is no limit. In games with scripts.
    pub fn attack_limit(&self, rules: &Rules, kind: usize) -> Option<u8> {
        let table = rules.section("ATTACKS")?;
        if self.corrections & SCRIPTS == 0 {
            return None;
        }
        let cell = table.rows.get(kind / 10).and_then(|r| r.get(kind % 10));
        let number = cell.and_then(|c| c.trim().parse::<i64>().ok());
        Some(number.unwrap_or(0) as u8)
    }

    /// How often a unit has attacked in this turn.
    pub fn attacks_made(&self, unit: usize) -> u8 {
        let made = self.scripts.attacks.get(&unit);
        let id = self.units.get(unit).map(|u| u.id);
        made.filter(|m| Some(m.0) == id).map_or(0, |m| m.1)
    }

    pub fn script_set_attacks_made(&mut self, unit: usize, made: u8) {
        if let Some(u) = self.units.get(unit).filter(|u| u.id != 0) {
            self.scripts.attacks.insert(unit, (u.id, made));
        }
    }

    pub(crate) fn may_attack_again(&self, rules: &Rules, unit: usize) -> bool {
        let limit = self.attack_limit(rules, self.units[unit].type_id.into());
        limit.is_none_or(|limit| self.attacks_made(unit) < limit)
    }

    /// Counted as ToTPP does (`0x10002738`): before the original looks whether the unit has enough of its move left.
    pub(crate) fn count_attack(&mut self, unit: usize) {
        if self.corrections & SCRIPTS != 0 {
            self.script_set_attacks_made(unit, self.attacks_made(unit).saturating_add(1));
        }
    }

    /// `civ`'s turn begins (`0x100027de`).
    pub(crate) fn attacks_anew(&mut self, civ: u8) {
        let units = &self.units;
        let others = |unit: &usize| units.get(*unit).is_some_and(|u| u.owner != civ);
        self.scripts.attacks.retain(|unit, _| others(unit));
    }

    /// Tells the scenario's scripts of something that happens in the game.
    pub(crate) fn tell_scripts(&mut self, hook: Hook<'_>) -> Answer {
        if self.scripts.quiet {
            return Answer::None;
        }
        match self.scripts.host.clone() {
            Some(host) => host.call(Board::Play(self), hook),
            None => Answer::None,
        }
    }

    /// Asks the scenario's scripts something that may be: false only where they say so. In a copy of the world they can
    /// answer and change nothing.
    pub(crate) fn scripts_allow(&mut self, hook: Hook<'_>) -> bool {
        if self.scripts.quiet {
            return self.scripts_would_allow(hook);
        }
        self.tell_scripts(hook) != Answer::Yes(false)
    }

    /// The same for a mere look.
    pub(crate) fn scripts_would_allow(&self, hook: Hook<'_>) -> bool {
        let host = self.scripts.host.as_ref();
        host.is_none_or(|h| h.call(Board::Look(self), hook) != Answer::Yes(false))
    }

    /// From now on this world tells `host`.
    pub fn give_scripts(&mut self, host: Arc<dyn ScriptHost>) {
        self.scripts = Scripts {
            host: Some(host),
            quiet: false,
            round: Default::default(),
            active: None,
            yields: Default::default(),
            resources: std::mem::take(&mut self.scripts.resources),
            attacks: Default::default(),
        };
        self.scripts.round.opening = self.turn;
    }

    /// Whether a city may build an item, by the number of its record: `by_rules`, or what the scenario's scripts say
    /// instead (`0x100132ee`). To ask changes nothing. The answers of a city are kept until something happens
    /// ([`ScriptHost::may_build`]).
    pub(crate) fn scripts_let_build(&self, city: usize, item: i32, by_rules: bool) -> bool {
        let host = self.scripts.host.as_ref();
        let said = host.and_then(|h| h.may_build(self, city, item));
        said.unwrap_or(by_rules)
    }

    /// Asks the scripts something without letting them change the world.
    pub(crate) fn ask_scripts(&self, hook: Hook<'_>) -> Answer {
        let host = self.scripts.host.as_ref();
        host.map_or(Answer::None, |host| host.call(Board::Look(self), hook))
    }

    /// The food, shields and trade of a city's worked tiles with what a scenario's script adds (ToTPP's
    /// onCalculateCityYield, *static*: `0x4c3355`), and the shields and trade it adds after waste and corruption
    /// (`0x4c4903`): what it said when the city was counted last ([`Self::count_with_scripts`]).
    pub(crate) fn scripted_yield(&self, rules: &Rules, city: usize) -> ([i32; 3], [i32; 2]) {
        let base = self.worked_yield(rules, city);
        let id = self.cities.get(city).map(|c| c.city_id);
        let said = self.scripts.yields.get(&city);
        let Some((_, changes)) = said.filter(|(of, _)| Some(*of) == id) else {
            return (base, [0; 2]);
        };
        let [food, shields, shields_after, trade, trade_after] = *changes;
        let changed = [base[0] + food, base[1] + shields, base[2] + trade];
        (changed.map(|n| n.max(0)), [shields_after, trade_after])
    }

    /// A city is counted anew, and the scripts are asked for its yield. That is the one time they are, as in ToTPP: a
    /// script may do anything there, and Warring States moves units and asks questions. A mere look, and a copy of the
    /// world, go by what was said last.
    pub(crate) fn count_with_scripts(&mut self, rules: &Rules, city: usize) {
        if !self.has_scripts() {
            return;
        }
        let base = self.worked_yield(rules, city);
        if let Answer::Yield(changes) = self.tell_scripts(Hook::CityYield { city, base }) {
            self.script_yield(city, changes);
        }
    }

    /// What a script adds to a city from now on.
    pub fn script_yield(&mut self, city: usize, changes: [i32; 5]) {
        if let Some(c) = self.cities.get(city) {
            self.scripts.yields.insert(city, (c.city_id, changes));
        }
    }

    /// The defender the scripts name instead of `pick`, where it is one that stands there.
    pub(crate) fn scripts_defender(&self, pick: usize, attacker: usize, at: (u16, u16)) -> usize {
        let battle = false;
        let said = self.ask_scripts(Hook::ChooseDefender {
            at,
            attacker,
            battle,
        });
        self.defender_said(pick, attacker, at, said)
    }

    /// The same where the battle follows (`0x54162e`).
    pub(crate) fn scripts_defender_in_battle(
        &mut self,
        pick: usize,
        attacker: usize,
        at: (u16, u16),
    ) -> usize {
        let battle = true;
        let said = self.tell_scripts(Hook::ChooseDefender {
            at,
            attacker,
            battle,
        });
        self.defender_said(pick, attacker, at, said)
    }

    fn defender_said(&self, pick: usize, attacker: usize, at: (u16, u16), said: Answer) -> usize {
        let Answer::Unit(unit) = said else {
            return pick;
        };
        let foe = self.units.get(attacker).map(|a| a.owner);
        let stands = |u: &crate::Unit| u.id != 0 && (u.x, u.y) == at && Some(u.owner) != foe;
        // *Policy:* one that is not there cannot defend.
        if self.units.get(unit).is_some_and(stands) {
            unit
        } else {
            pick
        }
    }

    /// The game's own choice of a defender, for a script that asks for it.
    pub fn script_default_defender(
        &self,
        rules: &Rules,
        at: (u16, u16),
        attacker: Option<usize>,
    ) -> Option<usize> {
        let attacker = self.units.get(attacker?)?;
        self.select_defender(rules, attacker, at.0, at.1)
    }

    /// Why a unit may not found a city although the rules let it, if a scenario's script says so (`0x547991`).
    pub(crate) fn scripts_forbid_city(&self, unit: usize, tribe: bool) -> Option<&'static str> {
        let may = self.scripts_would_allow(Hook::CanFoundCity { unit, tribe });
        (!may).then_some("this scenario allows no city here")
    }

    /// What it costs to buy a city's item.
    pub(crate) fn scripts_price(&self, city: usize, price: i32) -> i32 {
        match self.ask_scripts(Hook::RushPrice { city, price }) {
            Answer::Number(own) => own.max(0),
            _ => price,
        }
    }

    /// The same, asked anew: for an order that is about to be carried out.
    pub(crate) fn scripts_let_build_now(&self, city: usize, item: i32, by_rules: bool) -> bool {
        let Some(host) = &self.scripts.host else {
            return by_rules;
        };
        match host.call(Board::Look(self), Hook::CanBuild { city, item }) {
            Answer::Yes(may) => may,
            _ => by_rules,
        }
    }

    pub(crate) fn has_scripts(&self) -> bool {
        self.scripts.host.is_some()
    }

    /// Whose turn it is, for scripts that ask.
    pub(crate) fn turn_of_scripts(&self, civ: u8) {
        if let Some(host) = self.scripts.host.as_ref().filter(|_| !self.scripts.quiet) {
            host.turn_of(civ);
        }
    }
}

impl crate::player::Game {
    /// Runs the scenario's scripts for the first time: the files, then onScenarioLoaded.
    pub(crate) fn start_scripts(&mut self) -> Result<(), &'static str> {
        let source = self.events.as_ref().and_then(|e| e.scripts());
        let source = source.ok_or("this game has no scripts")?.clone();
        let host = (source.start)(source.files, self.world.rng_seed);
        host.set_rules(&self.rules);
        self.world.give_scripts(host);
        let maps = self.world.map.maps();
        self.world.scripts.resources = self.filed_resources.iter().take(maps).cloned().collect();
        self.tell_scripts(Hook::Start);
        self.tell_scripts(Hook::ScenarioLoaded);
        Ok(())
    }

    /// What a saved game keeps of its scripts: the length and a mark of the text of onSave, and a mark of the rules as they
    /// stand after the scripts' changes. The replay brings both about again. The rules have to be the same, and where the text is not, the person
    /// is told.
    pub(crate) fn script_marks(&self) -> Option<String> {
        let host = self.world.scripts.host.as_ref()?;
        let text = match host.call(Board::Look(&self.world), Hook::Save) {
            Answer::Text(text) => text,
            _ => String::new(),
        };
        let mut rules = String::new();
        for (name, table) in self.rules.sections.iter() {
            rules += name;
            for row in &table.rows {
                rules += &row.join(",");
                rules.push('\n');
            }
        }
        let mark = |text: &str| crate::player::fnv64(text.as_bytes());
        let (length, state) = (text.len(), mark(&text));
        Some(format!("{length} {state:016x} rules {:016x}", mark(&rules)))
    }

    /// Tells the scripts of something between two orders, where what they make of the rules can hold at once.
    pub(crate) fn tell_scripts(&mut self, hook: Hook<'_>) -> Answer {
        self.world.scripts.wake();
        if self.world.scripts.host.is_none() || self.world.game_over.is_some() {
            return Answer::None;
        }
        let answer = self.world.tell_scripts(hook);
        self.after_scripts();
        answer
    }

    /// What a script asks the person now.
    pub(crate) fn script_question(&self) -> Option<ScriptQuestion> {
        self.world.scripts.host.as_ref()?.question()
    }

    /// The person's answer to [`Self::script_question`].
    pub(crate) fn answer_script(
        &mut self,
        civ: u8,
        option: u16,
        boxes: u64,
    ) -> Result<(), &'static str> {
        let question = self.script_question().ok_or("no script asks anything")?;
        if usize::from(option) >= question.options.len().max(1) {
            return Err("the question has no such option");
        }
        let turn = self.world.turn;
        self.world.scripts.wake();
        if let Some(host) = self.world.scripts.host.clone() {
            host.answer(&mut self.world, option, boxes);
        }
        self.settle_city_news();
        self.after_scripts();
        self.log_line(&format!("Q {turn} {civ} script-answer {option} {boxes}"));
        self.check_endings();
        Ok(())
    }

    /// The person has a unit in hand, which waits for its order: by their own choice, or as the next in the row.
    pub(crate) fn pick_unit(
        &mut self,
        civ: u8,
        unit: usize,
        chosen: bool,
    ) -> Result<(), &'static str> {
        if !self.begin_turn(civ) {
            return Err("no turn to play");
        }
        let turn = self.world.turn;
        self.world.activate_unit_for_scripts(unit, chosen);
        self.world.adopt_unit_of_scripts(Some(unit));
        self.settle_city_news();
        self.after_scripts();
        let chosen = u8::from(chosen);
        self.log_line(&format!("Q {turn} {civ} pick {unit} {chosen}"));
        self.check_endings();
        Ok(())
    }

    /// The person presses a key that the scripts may listen to, with a unit in hand or none.
    pub(crate) fn press_key(
        &mut self,
        civ: u8,
        code: u16,
        unit: Option<usize>,
    ) -> Result<(), &'static str> {
        let host = self.world.scripts.host.clone();
        let host = host.filter(|h| h.hears_keys());
        let host = host.ok_or("no script of this game listens to keys")?;
        if !self.begin_turn(civ) {
            return Err("no turn to play");
        }
        let turn = self.world.turn;
        host.hold(unit);
        self.tell_scripts(Hook::KeyPress(code));
        self.world.adopt_unit_of_scripts(unit);
        self.settle_city_news();
        self.after_scripts();
        let unit = unit.map_or("-".into(), |u| u.to_string());
        self.log_line(&format!("Q {turn} {civ} key {code} {unit}"));
        self.check_endings();
        Ok(())
    }

    /// Nobody is there: each question gets its first answer.
    pub(crate) fn answer_scripts_for_nobody(&mut self) {
        for _ in 0..1000 {
            let Some(question) = self.script_question() else {
                return;
            };
            let (option, boxes) = question.first_answer();
            if self.answer_script(0, option, boxes).is_err() {
                return;
            }
        }
    }

    /// Lets a player read the rules again, if scripts have changed them since it last did.
    pub(crate) fn tell_rules(&mut self, civ: u8, player: &mut dyn crate::player::Player) {
        if self.rules_news >> civ & 1 != 0 {
            self.rules_news &= !(1 << civ);
            player.learn_rules(&self.rules);
            // Which types the original's AI orders hangs on both.
            player.corrected(&self.rules, self.world.corrections);
        }
    }

    /// The rules as the scripts have left them hold from here on, and their texts join those of the events.
    pub(crate) fn after_scripts(&mut self) {
        let Some(host) = &self.world.scripts.host else {
            return;
        };
        if let Some(rules) = host.new_rules() {
            self.rules = rules;
            self.rules_news = 0xff;
        }
        let news = host.news();
        if let Some(events) = &mut self.events {
            for news in news {
                let text = match news {
                    ScriptNews::Text(text) | ScriptNews::Trouble(text) => text,
                    ScriptNews::Pictured(text, pictures) => {
                        if events.pictures.len() == PICTURED {
                            events.pictures.remove(0);
                        }
                        events.pictures.push((events.log.len(), pictures));
                        text
                    }
                };
                events.log.push(crate::events::EventText {
                    text,
                    audience: crate::events::Audience::Everyone,
                });
            }
        }
    }
}

/// What a script reads that the engine keeps to itself.
impl WorldState {
    /// The resource of a tile: 0 none, 1 or 2.
    pub fn script_resource(&self, tile: usize) -> usize {
        let (x, y) = self.map.place(tile);
        let byte = self.map.terrain[tile] | u8::from(self.map.special[tile]) << 6;
        self.resource_at(byte, x.into(), y.into())
    }

    /// The resource at a place whose terrain byte is `byte`: the map's own where it has them (*static*, `0x100173d7`), but
    /// never on grassland, else by the pattern of its seed ([`crate::yields::special`]). A map has its own only in games
    /// with scripts, as the scenario's file or a script gives them.
    pub(crate) fn resource_at(&self, byte: u8, x: i32, y: i32) -> usize {
        let own = || {
            let (x, y) = (u16::try_from(x).ok()?, u16::try_from(y).ok()?);
            let index = self.map.stored_index(x, y)?;
            let (map, tile) = (index / self.map.surface(), index % self.map.surface());
            self.scripts.resources.get(map)?.as_ref()?.get(tile)
        };
        match own() {
            Some(_) if byte & 15 == GRASSLAND => 0,
            Some(&resource) => usize::from(resource).min(2),
            None => self.map.special_at(byte, x, y),
        }
    }

    /// [`crate::several_maps::resource_row`] in games with scripts. Other games go on as they began, by the original's eleven
    /// grounds, also where the rules have sixteen.
    pub(crate) fn resource_row(&self, rules: &Rules, resource: usize, ground: usize) -> usize {
        if self.corrections & SCRIPTS == 0 {
            return resource * 11 + ground;
        }
        crate::several_maps::resource_row(rules, resource, ground)
    }

    pub fn script_has_resources(&self, map: usize) -> bool {
        self.scripts.resources.get(map).is_some_and(Option::is_some)
    }

    /// Gives a tile its resource, if its map has its own.
    pub fn script_set_resource(&mut self, tile: usize, resource: u8) -> bool {
        let (map, tile) = (tile / self.map.surface(), tile % self.map.surface());
        let own = self.scripts.resources.get_mut(map).and_then(Option::as_mut);
        let spot = own.and_then(|own| Arc::make_mut(own).get_mut(tile));
        spot.map(|spot| *spot = resource.min(2)).is_some()
    }

    /// From here on a map has resources of its own, those of its pattern to begin with.
    pub fn script_own_resources(&mut self, map: usize) {
        if map >= self.map.maps() || self.script_has_resources(map) {
            return;
        }
        let first = map * self.map.surface();
        let tiles = first..first + self.map.surface();
        let own = tiles.map(|tile| self.script_resource(tile) as u8).collect();
        if self.scripts.resources.len() <= map {
            self.scripts.resources.resize(map + 1, None);
        }
        self.scripts.resources[map] = Some(Arc::new(own));
    }

    /// Whether grassland at a place would have its shield (`0x4095b0`).
    pub fn script_grassland_shield(&self, x: u16, y: u16) -> bool {
        crate::yields::grassland_shield(x.into(), crate::several_maps::without_map(y).into())
    }

    pub fn script_city_at(&self, x: u16, y: u16) -> Option<usize> {
        self.city_at(x, y)
    }

    /// Whether a person plays one of the civs.
    pub fn is_played(&self) -> bool {
        self.human_mask != 0
    }

    /// The person whose game it is. ToTPP always has one; in a game that is watched it is the civ the scenario is about,
    /// or else the first that lives (*policy*), though nobody `isHuman` there.
    pub fn script_person(&self) -> Option<u8> {
        let lives = |c: &u8| self.ai_state.alive_mask >> c & 1 != 0;
        let about = self.scenario_objectives.and_then(|o| o.protagonist());
        let about = about.and_then(|c| u8::try_from(c).ok());
        match self.human_mask {
            0 => about
                .filter(|c| (1..8).contains(c))
                .filter(lives)
                .or_else(|| (1..8).find(lives)),
            mask => Some(mask.trailing_zeros() as u8),
        }
    }

    /// How a computer civ bears a person's demands; only the original's AI counts it.
    pub fn script_patience(&self, civ: u8) -> i8 {
        (self.native_ai.as_ref()).map_or(0, |ai| ai.patience[usize::from(civ & 7)])
    }

    /// The civs that have noticed a unit (record `+0x0b`).
    pub fn script_noticed(&self, unit: usize) -> u8 {
        if self.units.get(unit).is_some_and(|u| u.id != 0) {
            self.noticed_by(unit)
        } else {
            0
        }
    }

    pub fn script_set_noticed(&mut self, unit: usize, civs: u8) {
        self.set_noticed(unit, civs);
    }

    pub fn script_set_patience(&mut self, civ: u8, value: i8) {
        if let Some(ai) = &mut self.native_ai {
            ai.patience[usize::from(civ & 7)] = value;
        }
    }
}

/// What a script may do to the world: the engine's own functions, under the checks ToTPP makes and no others.
impl WorldState {
    /// `civ.createUnit`: placed where the script says, whatever the ground.
    pub fn script_create_unit(
        &mut self,
        rules: &Rules,
        kind: u8,
        civ: u8,
        (x, y): (u16, u16),
    ) -> Option<usize> {
        if civ > 7 || !self.on_map(x.into(), y.into()) {
            return None;
        }
        // The original's own routine (`0x56a1c0`) names the nearest own city as its home.
        let home = self.original_home(civ, x, y);
        let slot = self.spawn_unit(rules, usize::from(kind), civ, x, y)?;
        self.units[slot].home = home;
        if let Some(i) = self.map.stored_index(x, y) {
            self.map.improvements[i] |= 1;
        }
        Some(slot)
    }

    pub fn script_delete_unit(&mut self, slot: usize) {
        if let Some(u) = self.units.get(slot).filter(|u| u.id != 0) {
            let at = (u.x, u.y);
            self.remove_land_unit(slot);
            self.release_cargo(slot, at);
        }
    }

    /// `civ.teleportUnit`: at no cost and whatever the place; no hook and no fight.
    pub fn script_teleport(&mut self, rules: &Rules, slot: usize, (x, y): (u16, u16)) {
        let Some(u) = self.units.get(slot).filter(|u| u.id != 0) else {
            return;
        };
        if !self.on_map(x.into(), y.into()) {
            return;
        }
        let (from, owner) = ((u.x, u.y), u.owner);
        // A ship takes its cargo along (`0x56c174`).
        let at_sea = self.map.terrain_at(from.0, from.1) == Some(crate::movement::OCEAN_TERRAIN);
        let mut group = vec![slot];
        if rules.unit_domain(usize::from(self.units[slot].type_id)) == Some(2) {
            group.extend(self.select_cargo(rules, slot, !at_sea));
        }
        self.place_at_head(&group, (x, y));
        for (x, y) in [from, (x, y)] {
            let stood_on = !self.tile_stack(x, y).is_empty();
            if let Some(i) = self.map.stored_index(x, y) {
                self.map.improvements[i] = self.map.improvements[i] & !1 | u8::from(stood_on);
            }
        }
        if let Some(i) = self.map.stored_index(x, y) {
            self.map.owner[i] = owner;
        }
    }

    pub fn script_give_advance(&mut self, rules: &Rules, civ: u8, advance: usize) {
        if civ < 8 && advance < 100 && self.ai_state.alive_mask >> civ & 1 != 0 {
            self.grant_advance_with_rules(rules, civ, advance);
        }
    }

    pub fn script_take_advance(&mut self, rules: &Rules, civ: u8, advance: usize, collapse: bool) {
        if civ < 8 && advance < 100 && self.ai_state.alive_mask >> civ & 1 != 0 {
            self.lose_advance(rules, civ, advance, collapse);
        }
    }

    /// `civ.enableTechGroup`, as the event action EnableTechnology does it.
    pub fn script_tech_group(&mut self, civ: u8, group: usize, state: u8) {
        if civ < 8 && self.ai_state.alive_mask >> civ & 1 != 0 {
            if let Ok(leader) = usize::try_from(self.ai_state.leader_ids[usize::from(civ)]) {
                self.tech_groups.insert((leader, group), state);
            }
        }
    }

    pub fn script_aggression(&mut self, rules: &Rules, who: u8, whom: u8) {
        let lives = |c: u8| c < 8 && self.ai_state.alive_mask >> c & 1 != 0;
        if who != whom && lives(who) && lives(whom) {
            self.make_aggression_with(Some(rules), who, whom);
        }
    }

    pub fn script_kill_civ(&mut self, civ: u8) {
        if civ < 8 && self.ai_state.alive_mask >> civ & 1 != 0 {
            self.wipe_out(civ);
        }
    }

    pub fn script_create_city(
        &mut self,
        rules: &Rules,
        civ: u8,
        (x, y): (u16, u16),
    ) -> Option<usize> {
        if civ > 7 || !self.on_map(x.into(), y.into()) || self.city_at(x, y).is_some() {
            return None;
        }
        self.create_city(rules, civ, x, y)
    }

    /// `civ.captureCity`: the capture itself (`0x53c765` with mode 0), without a unit that enters.
    pub fn script_capture_city(&mut self, rules: &Rules, slot: usize, civ: u8) {
        let city = self.cities.get(slot);
        let other = |c: &crate::City| c.city_id != 0 && c.owner & 15 != u16::from(civ);
        if civ < 8 && city.is_some_and(other) {
            self.capture_for_incite(rules, slot, civ, 0);
        }
    }

    pub fn script_delete_city(&mut self, rules: &Rules, slot: usize) {
        self.destroy_surface_city(rules, slot);
    }

    /// `city:relocate` (*static*, `0x10010a5b`): the record gets another place and the two tiles their marks, and nothing
    /// else changes. False if there is no such tile, or it has a city.
    pub fn script_relocate_city(&mut self, slot: usize, (x, y): (u16, u16)) -> bool {
        const CITY: u8 = 0x02;
        let Some(to) = self.map.stored_index(x, y) else {
            return false;
        };
        let city = self.cities.get(slot).filter(|c| c.city_id != 0);
        let Some(from) = city.map(|c| (c.x, c.y)) else {
            return false;
        };
        if self.city_at(x, y).is_some() {
            return false;
        }
        // An airbase and what pollutes the ground give way.
        let byte = self.map.improvements[to] & !0xc0 | CITY;
        self.script_improvements(to, byte);
        if let Some(from) = self.map.stored_index(from.0, from.1) {
            let byte = self.map.improvements[from] & !CITY;
            self.script_improvements(from, byte);
        }
        (self.cities[slot].x, self.cities[slot].y) = (x, y);
        true
    }

    /// `city:addTradeRoute` (*static*, `0x1000adbf`): the next of the three places is written (`0x433518`), without the
    /// caravan's payment and without a look for a weaker route. False if all are taken.
    pub fn script_add_route(&mut self, city: usize, partner: usize, commodity: i8) -> bool {
        let count = self.cities[city].route_count.max(0);
        if count >= 3 {
            return false;
        }
        self.cities[city].route_count = count + 1;
        self.set_route_slot(city, count as usize, partner, commodity.into());
        true
    }

    /// `city:removeTradeRoute` and its like (`0x10010b83`): the routes behind it move up (`0x433444`). False if there is none.
    pub fn script_remove_route(&mut self, city: usize, at: i64) -> bool {
        let city = &mut self.cities[city];
        if !(0..i64::from(city.route_count)).contains(&at) {
            return false;
        }
        crate::removal::remove_route(city, at as usize);
        true
    }

    /// A building set or taken by itself: no payment, no notice, no old Palace taken down.
    pub fn script_building(&mut self, slot: usize, building: usize, stands: bool) {
        if let Some(city) = self.cities.get_mut(slot).filter(|c| c.city_id != 0) {
            if let Some(byte) = city.buildings.get_mut(building >> 3) {
                *byte = *byte & !(1 << (building & 7)) | u8::from(stands) << (building & 7);
            }
        }
    }

    /// The tile's improvements as the byte of the map has them, with the marks the engine keeps beside it.
    pub fn script_improvements(&mut self, tile: usize, byte: u8) {
        let map = &mut self.map;
        if let Some(b) = map.improvements.get_mut(tile) {
            *b = byte;
            map.road[tile] = byte & 0x10 != 0;
            map.rail[tile] = byte & 0x20 != 0;
        }
    }

    pub fn script_government(&mut self, rules: &Rules, civ: u8, government: u8) {
        if civ < 8 && government < 7 {
            self.set_government(rules, civ, government);
        }
    }

    /// `civ.endGame`.
    pub fn script_end_game(&mut self, endscreens: bool) {
        let turn = self.turn;
        (self.game_over).get_or_insert(crate::events::EventGameOver { turn, endscreens });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capture::no_schism_tests::{holders, occupy, rules, world};
    use crate::player::Order;
    use crate::player::OrderResult;
    use std::sync::Mutex;

    type Act = Box<dyn Fn(&mut WorldState, Hook<'_>) + Send + Sync>;

    /// Notes what it is told, with the state of what it is told of, does `act`, and says yes to everything but `no`.
    struct Notes {
        heard: Mutex<Vec<String>>,
        act: Act,
        no: &'static str,
    }

    fn noted(w: &WorldState, hook: Hook<'_>) -> String {
        let unit = |i: usize| {
            let u = &w.units[i];
            let state = if u.id == 0 { "gone" } else { "there" };
            format!("unit {i} of {} {state} at {},{}", u.owner, u.x, u.y)
        };
        let city = |i: usize| {
            let c = &w.cities[i];
            let state = if c.city_id == 0 { "gone" } else { "there" };
            format!("city {i} of {} {state}", c.owner)
        };
        match hook {
            Hook::UnitKilled { loser, winner } => format!("{} by {}", unit(loser), unit(winner)),
            Hook::CityTaken { city: c, from } => format!("{} from {from}", city(c)),
            Hook::CityProduction {
                city: c,
                item,
                unit: u,
            } => {
                format!("{} makes {item}: {}", city(c), u.map_or("-".into(), unit))
            }
            Hook::CityFounded { city: c } => format!("{} founded", city(c)),
            Hook::CityDestroyed { city: c } => format!("{} falls", city(c)),
            Hook::BribeUnit { unit: u, from } => format!("{} from {from}", unit(u)),
            other => format!("{other:?}"),
        }
    }

    impl ScriptHost for Notes {
        fn call(&self, board: Board<'_>, hook: Hook<'_>) -> Answer {
            let world = match &board {
                Board::Play(w) => &**w,
                Board::Look(w) => w,
            };
            // The battles and yields are the game's own here.
            if let Hook::InitiateCombat { .. }
            | Hook::ResolveCombat { .. }
            | Hook::ChooseDefender { .. }
            | Hook::CityYield { .. } = hook
            {
                return Answer::None;
            }
            let mut line = noted(world, hook);
            if matches!(board, Board::Look(_)) {
                line += " (a look)";
            }
            let answer = Answer::Yes(self.no.is_empty() || !line.contains(self.no));
            self.heard.lock().unwrap().push(line);
            if let Board::Play(world) = board {
                (self.act)(world, hook);
            }
            answer
        }
        fn set_rules(&self, _: &Rules) {}
        fn new_rules(&self) -> Option<Rules> {
            None
        }
        fn news(&self) -> Vec<ScriptNews> {
            Vec::new()
        }
    }

    impl Notes {
        fn give(w: &mut WorldState, no: &'static str, act: Act) -> Arc<Notes> {
            let heard = Mutex::default();
            let notes = Arc::new(Notes { heard, act, no });
            w.give_scripts(notes.clone());
            notes
        }

        fn on(w: &mut WorldState) -> Arc<Notes> {
            Self::give(w, "", Box::new(|_, _| ()))
        }

        fn take(&self) -> Vec<String> {
            std::mem::take(&mut self.heard.lock().unwrap())
        }
    }

    /// A trial in a copy of the world is told to nobody; the copy that takes the world's place is the world.
    #[test]
    fn scripts_hear_of_the_game_and_not_of_its_copies() {
        let mut w = world(0, false);
        assert_eq!(w.tell_scripts(Hook::Turn(1)), Answer::None);
        let notes = Notes::give(&mut w, "Schism", Box::new(|w, _| w.treasury[1] -= 1));
        let money = w.treasury[1];
        assert_eq!(w.tell_scripts(Hook::Turn(1)), Answer::Yes(true));
        let mut trial = w.clone();
        assert_eq!(trial.tell_scripts(Hook::Turn(2)), Answer::None);
        assert_eq!(
            (notes.take(), trial.treasury[1]),
            (vec!["Turn(1)".into()], money - 1)
        );
        // A copy may ask, and is only looked at.
        assert!(!trial.scripts_allow(Hook::Schism(2)) && !w.scripts_would_allow(Hook::Schism(3)));
        assert!(trial.scripts_allow(Hook::Turn(3)));
        assert_eq!(
            notes.take(),
            [
                "Schism(2) (a look)",
                "Schism(3) (a look)",
                "Turn(3) (a look)"
            ]
        );
        assert_eq!(trial.treasury[1], money - 1);
        trial.scripts.wake();
        assert!(!trial.scripts_allow(Hook::Schism(2)));
        assert_eq!(
            (notes.take(), trial.treasury[1]),
            (vec!["Schism(2)".into()], money - 2)
        );
    }

    /// Enemies of civ 2 at (4, 4), beside the army of civ 1 at (6, 4), in slots 1 and 2.
    fn field(w: &mut WorldState, enemies: usize) {
        for i in 0..enemies {
            let mut enemy = w.units[0].clone();
            (enemy.id, enemy.owner, enemy.x, enemy.stack_pos) = (2 + i as u32, 2, 4, i as u16);
            (enemy.type_id, enemy.damage) = (0, 9);
            w.units.push(enemy);
        }
        // Damage stays from battle to battle, so the weak ones fall.
        w.game_flags |= 0x10;
    }

    const ATTACK: Order = Order::Move {
        unit: 0,
        to: (4, 4),
    };

    fn alive(w: &WorldState) -> Vec<(usize, u8)> {
        let units = w.units.iter().enumerate();
        units
            .filter(|(_, u)| u.id != 0)
            .map(|(i, u)| (i, u.owner))
            .collect()
    }

    /// ToTPP's attacks per turn: as many as the table says, none past its end, no limit without it or without scripts, and
    /// all anew when the civ's turn begins.
    #[test]
    fn a_unit_has_its_attacks_of_a_turn() {
        let with = |table: Option<&str>| {
            let mut rules = rules();
            if let Some(table) = table {
                let table = tot_kit::parse_rules(&format!("@ATTACKS\n{table}\n"));
                let table = table.section("ATTACKS").unwrap().clone();
                rules.sections.insert("ATTACKS".into(), table);
            }
            rules
        };
        let spent = OrderResult::Rejected("this unit has made all its attacks of this turn");
        // Civ 1 attacks to the left and to the right: how often it may.
        let attacks = |rules: &Rules, bits: u32, kind: u8| {
            let mut w = world(0, false);
            field(&mut w, 1);
            let mut right = w.units[1].clone();
            (right.id, right.x) = (9, 8);
            w.units.push(right);
            w.corrections |= bits;
            (w.units[0].type_id, w.units[0].moves_left) = (kind, 9);
            let mut made = Vec::new();
            for to in [(4, 4), (8, 4)] {
                let order = Order::Move { unit: 0, to };
                let result = w.apply_order(rules, None, 1, order);
                if result != spent {
                    assert!(
                        matches!(result, OrderResult::Attacked { won: true }),
                        "{result:?}"
                    );
                    made.push(to.0);
                }
                w.units[0].moves_left = 9;
            }
            (made.len(), w)
        };
        let kind = world(0, false).units[0].type_id;
        let line = |n: u8| vec![n.to_string(); 10].join(",");
        let lines = |n: u8| [line(n), line(n), line(n), line(n)].join("\n");
        for (table, bits, want) in [
            (Some(lines(0)), SCRIPTS, 0),
            (Some(lines(1)), SCRIPTS, 1),
            (Some(lines(2)), SCRIPTS, 2),
            (Some(lines(1)), 0, 2),
            (None, SCRIPTS, 2),
        ] {
            assert_eq!(
                attacks(&with(table.as_deref()), bits, kind).0,
                want,
                "{table:?}"
            );
        }
        let short = with(Some("3,4 ; and no more"));
        let (_, mut w) = attacks(&with(Some(&lines(1))), SCRIPTS, kind);
        let limits = [0, 1, 2, 40].map(|kind| w.attack_limit(&short, kind));
        assert_eq!(limits, [Some(3), Some(4), Some(0), Some(0)]);
        assert_eq!(w.attacks_made(0), 1);
        w.attacks_anew(2);
        assert_eq!(w.attacks_made(0), 1, "another civ's turn");
        w.attacks_anew(1);
        assert_eq!(w.attacks_made(0), 0);
        // Another unit in the same place has made none.
        w.script_set_attacks_made(0, 5);
        assert_eq!(w.clone().attacks_made(0), 5);
        w.units[0].id = 77;
        assert_eq!(w.attacks_made(0), 0);
    }

    /// Each death is told before the unit goes, the whole stack head first, and nothing else changes by the telling.
    #[test]
    fn scripts_hear_of_each_death_before_it() {
        let mut w = world(0, false);
        field(&mut w, 2);
        let mut plain = w.clone();
        let notes = Notes::on(&mut w);
        w.apply_order(&rules(), None, 1, ATTACK);
        plain.apply_order(&rules(), None, 1, ATTACK);
        assert_eq!(w.checksum(), plain.checksum());
        let heard = notes.take();
        let by = "by unit 0 of 1 there at 6,4";
        let stack = [
            format!("unit 1 of 2 there at 4,4 {by}"),
            format!("unit 2 of 2 there at 4,4 {by}"),
        ];
        assert_eq!((heard.as_slice(), alive(&w)), (&stack[..], vec![(0, 1)]));
        // The attacker falls alone.
        let mut w = world(0, false);
        field(&mut w, 2);
        w.units[0].damage = 9;
        w.units[1].damage = 0;
        w.units[1].veteran = true;
        let notes = Notes::on(&mut w);
        w.apply_order(&rules(), None, 1, ATTACK);
        assert_eq!(
            notes.take(),
            ["unit 0 of 1 there at 6,4 by unit 1 of 2 there at 4,4"]
        );
        assert_eq!(alive(&w), [(1, 2), (2, 2)]);
    }

    /// What a script does at a death stands: a unit taken away is gone, and one put into its slot lives.
    #[test]
    fn a_script_may_act_at_a_death() {
        let mut w = world(0, false);
        field(&mut w, 2);
        let act = |w: &mut WorldState, hook: Hook<'_>| {
            if let Hook::UnitKilled { loser: 1, .. } = hook {
                w.script_delete_unit(1);
                assert_eq!(w.script_create_unit(&rules(), 0, 3, (20, 4)), Some(1));
                w.script_delete_unit(2);
            }
        };
        let notes = Notes::give(&mut w, "", Box::new(act));
        w.apply_order(&rules(), None, 1, ATTACK);
        assert_eq!(notes.take().len(), 1, "the second was gone before its turn");
        assert_eq!(alive(&w), [(0, 1), (1, 3)]);
    }

    /// A city taken, the war within its civ allowed or not, and a city that falls.
    #[test]
    fn scripts_hear_of_cities_that_change_hands_or_fall() {
        let mut w = world(0, false);
        let notes = Notes::on(&mut w);
        occupy(&mut w, None, 0);
        let heard = notes.take();
        assert_eq!(heard, ["Schism(2)", "city 0 of 1 there from 2"]);
        assert_eq!(holders(&w).count_ones(), 3, "a civil war");
        let mut w = world(0, false);
        let notes = Notes::give(&mut w, "Schism", Box::new(|_, _| ()));
        occupy(&mut w, None, 0);
        assert_eq!(
            (notes.take().len(), holders(&w)),
            (2, 0b110),
            "no civil war"
        );
        w.script_delete_city(&rules(), 3);
        assert_eq!(notes.take(), ["city 3 of 2 there falls"]);
        assert_eq!(w.cities[3].city_id, 0);
        // One that is already gone is not told of again.
        w.script_delete_city(&rules(), 3);
        assert!(notes.take().is_empty());
        w.script_capture_city(&rules(), 2, 1);
        assert_eq!(notes.take(), ["city 2 of 1 there from 2"]);
        w.script_delete_city(&rules(), 2);
        notes.take();
        assert_eq!(w.script_create_city(&rules(), 2, (30, 10)), Some(2));
        assert_eq!(notes.take(), ["city 2 of 2 there founded"]);
    }

    /// Each end is asked about once. One that is called off lets the game go on; the person's defeat is one all the same.
    #[test]
    fn scripts_are_asked_whether_the_game_ends() {
        use crate::restart::tests::{game, rules, wipe};
        let none = Vec::<String>::new();
        for ends in [true, false] {
            let no = if ends { "" } else { "GameEnds" };
            let mut g = game(2, rules());
            g.world.game_flags |= 0x100;
            let notes = Notes::give(&mut g.world, no, Box::new(|_, _| ()));
            wipe(&mut g, 2);
            g.check_endings();
            assert_eq!(notes.take(), ["GameEnds(3)"]);
            assert_eq!(
                (g.world.game_over.is_some(), g.ending().is_some()),
                (ends, ends)
            );
            g.check_endings();
            assert_eq!(notes.take(), none);
            // Play went on, so a conquest is none any more, as after the original's own question.
            assert_eq!(g.world.research_settings.flags & 0x20 != 0, !ends);
            if !ends {
                g.world.script_end_game(false);
                g.check_endings();
                g.world.script_end_game(false);
                g.check_endings();
                assert_eq!(notes.take(), ["GameEnds(6)", "GameEnds(6)"]);
                assert!(g.world.game_over.is_none());
            }
            wipe(&mut g, 1);
            g.world.human_mask = 2;
            g.check_endings();
            if !ends {
                assert_eq!(notes.take(), ["GameEnds(4)"]);
                assert!(g.world.game_over.is_some());
            }

            let mut g = game(2, rules());
            let notes = Notes::give(&mut g.world, no, Box::new(|_, _| ()));
            g.world.year = 2020;
            g.after_round(g.world.turn - 1);
            assert_eq!(notes.take(), ["GameEnds(5)"]);
            assert_eq!(g.world.game_over.is_some(), ends);
            g.world.game_over = None;
            g.retire(1).unwrap();
            assert!(!notes.take().iter().any(|h| h.starts_with("GameEnds")));
        }
    }

    /// The one signed byte of a city's item: units, improvements, wonders and the units beyond 127 share it without a gap.
    #[test]
    fn scripts_and_the_byte_of_an_item() {
        for item in i8::MIN..=i8::MAX {
            let n = i32::from(item);
            let unit = match n {
                0.. => Some(n),
                ..=-68 => Some(n + 256),
                _ => None,
            };
            assert_eq!(unit_in_item(item).map(|u| u as i32), unit);
            let wonder = (-67..=-40).contains(&n).then_some(-n - 40);
            assert_eq!(wonder_in_item(item).map(|w| w as i32), wonder);
        }
        let last = (UNIT_TYPES - 1) as u8 as i8;
        assert_eq!((last, unit_in_item(last)), (-68, Some(188)));
    }

    /// Games with scripts can have twice as many units, with the original's reserves at the end; all others as ever. The
    /// last slots carry and are carried like any other.
    #[test]
    fn scripts_have_room_for_more_units() {
        for (corrections, most) in [(0, 2048), (SCRIPTS, 4096)] {
            let mut w = world(0, false);
            (w.corrections, w.human_mask) = (corrections, 2);
            let soldier = w.units[0].clone();
            let fill = |w: &mut WorldState, count: usize| {
                w.units.resize(count, soldier.clone());
                for (i, u) in w.units.iter_mut().enumerate() {
                    // No civ has more than its share of soldiers.
                    (u.id, u.owner, u.x) = (i as u32 + 1, (i % 8) as u8, 30);
                }
            };
            let room = |w: &WorldState, civ| w.available_unit_slot(&rules(), civ, 0);
            for (count, person, computer) in [
                (most - 9, true, true),
                (most - 8, true, false),
                (most - 1, true, false),
                (most, false, false),
            ] {
                fill(&mut w, count);
                let slot = Some(count);
                assert_eq!(room(&w, 1), slot.filter(|_| person), "{most} {count}");
                assert_eq!(room(&w, 2), slot.filter(|_| computer), "{most} {count}");
            }
            for (soldiers, may) in [(most - 100, true), (most - 99, false)] {
                fill(&mut w, soldiers);
                w.units.iter_mut().for_each(|u| u.owner = 1);
                assert_eq!(room(&w, 1).is_some(), may, "{most}");
            }
            fill(&mut w, most - 1);
            let last = w.script_create_unit(&rules(), 0, 1, (4, 4)).unwrap();
            assert_eq!(last, most - 1);
            let copy = w.clone();
            assert_eq!(copy.tile_stack(4, 4), [last]);
            w.units[last].carrier = Some(last as u16 - 1);
            assert_eq!(w.units[last].carrier.map(usize::from), Some(last - 1));
        }
    }

    /// The unit that gets an order is told of once, until another one is.
    #[test]
    fn scripts_hear_of_the_unit_that_acts() {
        let mut w = world(0, false);
        field(&mut w, 1);
        let notes = Notes::on(&mut w);
        w.units[1].orders = crate::goto::GOTO;
        for unit in [0, 0, 1, 1, 0, 9] {
            w.activate_for_scripts(unit);
        }
        let told = |unit: usize, repeats| {
            format!(
                "{:?}",
                Hook::ActivateUnit {
                    unit,
                    chosen: false,
                    repeats
                }
            )
        };
        assert_eq!(
            notes.take(),
            [told(0, false), told(1, true), told(0, false)]
        );
        w.clone().activate_for_scripts(1);
        assert!(notes.take().is_empty());
    }

    /// What a city has completed is there when it is told.
    #[test]
    fn scripts_hear_of_what_a_city_makes() {
        let mut w = world(0, false);
        for (city, item) in [(0, 1), (1, -2), (2, -41)] {
            (w.cities[city].building, w.cities[city].shield_box) = (item, 5000);
        }
        let notes = Notes::on(&mut w);
        w.run_turn(&rules(), None);
        let heard = notes.take();
        let made: Vec<&str> = heard
            .iter()
            .map(String::as_str)
            .filter(|h| h.contains("makes"))
            .collect();
        assert_eq!(
            made[..2],
            [
                "city 2 of 2 there makes -41: -",
                "city 1 of 2 there makes -2: -"
            ]
        );
        let (x, y) = (w.cities[0].x, w.cities[0].y);
        let unit = w
            .units
            .iter()
            .rposition(|u| u.owner == 2 && (u.x, u.y) == (x, y))
            .unwrap();
        assert_eq!(
            made[2],
            format!("city 0 of 2 there makes 1: unit {unit} of 2 there at {x},{y}")
        );
        assert!(w.cities[1].has_building(2) && w.wonders[1] == 2);
    }
}
