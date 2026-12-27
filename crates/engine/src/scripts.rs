//! The scripts of a scenario made with ToTPP, as the engine knows them: where it asks them, and what they may do to the
//! world. The Lua machine itself is the crate `lua-host`; the engine only holds a [`ScriptHost`].
//!
//! A game asks for its scripts with the correction [`SCRIPTS`], so older games go on without. Nothing a script does is saved:
//! a checkpoint replays the inputs, and the same inputs give the same script the same world, draws and clock.
//!
//! A copy of a world (a preview, a computer player's trial) is told of nothing that happens in it: its handle is *quiet*.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use crate::WorldState;
use tot_kit::Rules;

/// [`WorldState::corrected`]: the scenario's own Lua scripts run. The bit itself is asked.
pub(crate) const SCRIPTS: u32 = 4096;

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
fn plain(path: &str) -> String {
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
}

#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    /// Nobody listens, or the hook has no answer to give.
    None,
    Yes(bool),
    Text(String),
}

/// What a script has for the person's screen, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScriptNews {
    /// `civ.ui.text`, and dialogs that only tell something.
    Text(String),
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
}

/// The machine a world is told of. A copy of the world gets a quiet one.
#[derive(Default)]
pub(crate) struct Scripts {
    host: Option<Arc<dyn ScriptHost>>,
    quiet: bool,
}

impl Clone for Scripts {
    fn clone(&self) -> Self {
        Self {
            host: self.host.clone(),
            quiet: true,
        }
    }
}

impl fmt::Debug for Scripts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(if self.host.is_some() { "Scripts" } else { "-" })
    }
}

impl Scripts {
    /// The world that holds this is the game's own, also where a copy of it took its place.
    pub(crate) fn wake(&mut self) {
        self.quiet = false;
    }
}

impl WorldState {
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
}

impl crate::player::Game {
    /// Runs the scenario's scripts for the first time: the files, then onScenarioLoaded.
    pub(crate) fn start_scripts(&mut self) -> Result<(), &'static str> {
        let source = self.events.as_ref().and_then(|e| e.scripts());
        let source = source.ok_or("this game has no scripts")?.clone();
        let host = (source.start)(source.files, self.world.rng_seed);
        host.set_rules(&self.rules);
        self.world.scripts = Scripts {
            host: Some(host),
            quiet: false,
        };
        self.tell_scripts(Hook::Start);
        self.tell_scripts(Hook::ScenarioLoaded);
        Ok(())
    }

    /// What a saved game keeps of its scripts: the length and a mark of the text of onSave, and a mark of the rules as they
    /// stand after the scripts' changes. The replay brings both about again, and has to come to the same.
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

    /// The rules as the scripts have left them hold from here on, and their texts join those of the events.
    pub(crate) fn after_scripts(&mut self) {
        let Some(host) = &self.world.scripts.host else {
            return;
        };
        if let Some(rules) = host.new_rules() {
            self.rules = rules;
        }
        let news = host.news();
        if let Some(events) = &mut self.events {
            events.log.extend(news.into_iter().map(|news| {
                let (ScriptNews::Text(text) | ScriptNews::Trouble(text)) = news;
                crate::events::EventText {
                    text,
                    audience: crate::events::Audience::Everyone,
                }
            }));
        }
    }
}

/// What a script reads that the engine keeps to itself.
impl WorldState {
    /// The resource of a tile: 0 none, 1 or 2.
    pub fn script_resource(&self, tile: usize) -> usize {
        let (x, y) = self.map.place(tile);
        let byte = self.map.terrain[tile] | u8::from(self.map.special[tile]) << 6;
        self.map.special_at(byte, x.into(), y.into())
    }

    /// Whether grassland at a place would have its shield (`0x4095b0`).
    pub fn script_grassland_shield(&self, x: u16, y: u16) -> bool {
        crate::yields::grassland_shield(x.into(), crate::several_maps::without_map(y).into())
    }

    pub fn script_city_at(&self, x: u16, y: u16) -> Option<usize> {
        self.city_at(x, y)
    }

    /// The person whose game it is, or nobody's in a game that is watched.
    pub fn script_person(&self) -> Option<u8> {
        (self.human_mask != 0).then(|| self.human_mask.trailing_zeros() as u8)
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
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

    /// Counts what it is told, and spends a civ's money each time.
    struct Counter(AtomicUsize);

    impl ScriptHost for Counter {
        fn call(&self, board: Board<'_>, _: Hook<'_>) -> Answer {
            self.0.fetch_add(1, Relaxed);
            if let Board::Play(world) = board {
                world.treasury[1] -= 1;
            }
            Answer::Yes(true)
        }
        fn set_rules(&self, _: &Rules) {}
        fn new_rules(&self) -> Option<Rules> {
            None
        }
        fn news(&self) -> Vec<ScriptNews> {
            Vec::new()
        }
    }

    /// A trial in a copy of the world is told to nobody; the copy that takes the world's place is the world.
    #[test]
    fn scripts_hear_of_the_game_and_not_of_its_copies() {
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        assert_eq!(w.tell_scripts(Hook::Turn(1)), Answer::None);
        let counter = Arc::new(Counter(AtomicUsize::new(0)));
        w.scripts.host = Some(counter.clone());
        let money = w.treasury[1];
        assert_eq!(w.tell_scripts(Hook::Turn(1)), Answer::Yes(true));
        let mut trial = w.clone();
        assert_eq!(trial.tell_scripts(Hook::Turn(2)), Answer::None);
        assert_eq!((counter.0.load(Relaxed), trial.treasury[1]), (1, money - 1));
        trial.scripts.wake();
        assert_eq!(trial.tell_scripts(Hook::Turn(2)), Answer::Yes(true));
        assert_eq!(counter.0.load(Relaxed), 2);
    }
}
