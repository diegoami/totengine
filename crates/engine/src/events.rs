//! Event interpreter (T1-7): fires parsed scenario events against game
//! state and returns the effects the loop must apply.
//!
//! Scope (from the FallRome corpus — 64 events): triggers
//! SCENARIOLOADED / UNITKILLED / CITYTAKEN / NEGOTIATION / RANDOMTURN,
//! actions TEXT / CREATEUNIT / CHANGEMONEY / PLAYCDTRACK / JUSTONCE /
//! DONTPLAYWONDERS. Matching follows civ2.bak (evidence §Words of an event
//! file): `ANYBODY`, `ANYUNIT` and `ANYCITY` are wildcards, each in its own
//! kind of parameter; every other name must match exactly (case-insensitive).
//! `JUSTONCE` marks the event as fired (a one-shot latch).
//!
//! Flags (#328, decoded from civ2.bak — evidence §Event flags): FLAG sets
//! per-civ flag words, CHECKFLAG tests them once at each turn start, and
//! flags not set `Continuous` are cleared right after that pass. `@AND`
//! events need both halves active since the last turn start.
//!
//! Further actions (#328, evidence §Event actions): DELAY queues an
//! event's actions for later turn starts, TAKETECHNOLOGY, CHANGETERRAIN
//! and MAKEAGGRESSION are emitted for [`crate::WorldState::apply_effects`],
//! RECEIVEDTECHNOLOGY is polled at turn start and SCENARIOLOADED fires when
//! a scenario session starts.

use std::collections::HashSet;

use tot_kit::{EventFile, Value};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    /// BESTOWIMPROVEMENT: the best city of `race` gets a building or a wonder for nothing;
    /// `capital` and `wonders` say what counts beside its size, `randomize` takes one of ten.
    BestowImprovement {
        race: String,
        improvement: i32,
        capital: bool,
        wonders: bool,
        randomize: bool,
    },
    /// ENABLETECHNOLOGY: the state of the advance's group for a civ's leader, or everybody's: 0 free, 1
    /// not to be researched, 2 not to be had.
    EnableTechnology {
        whom: String,
        technology: i32,
        state: u8,
    },
    /// TRANSPORT: a unit type may use, build or cross by itself (fields 4, 3 and 5 of `@UNITS_ADVANCED`) one more of the
    /// links between maps, or no longer.
    ChangeWays {
        unit_name: String,
        field: u8,
        link: u8,
        on: bool,
    },
    /// DESTROYACIVILIZATION: the civ of this name is wiped out.
    DestroyCivilization(String),
    /// MODIFYREPUTATION: add `amount` to `who`'s betrayals, or with `whom` to what `who` thinks of
    /// that civ. A negative one is for games with [`crate::totpp::UNASKED`], and with `whom` alone.
    ModifyReputation {
        who: String,
        whom: Option<String>,
        amount: i32,
    },
    /// Macro.txt: create `count` units (default 1) at the FIRST valid
    /// location of `locations`; later entries are fallbacks tried in order
    /// (`Randomize` picks one at random — not modelled).
    CreateUnit {
        unit_name: String,
        owner: String,
        veteran: bool,
        count: u32,
        locations: Vec<(i32, i32)>,
        /// `Randomize`: each unit scans from a random start (civ2.bak
        /// CREATEUNIT handler 0x4d2102).
        randomize: bool,
        /// `InCapital`: the owner's Palace city replaces the location.
        in_capital: bool,
        /// `homecity=` city name (`None` / `NONE` = no home).
        home: Option<String>,
    },
    /// TAKETECHNOLOGY (handler 0x567ab4): `whom` loses `technology`;
    /// `collapse` also takes every known advance that depends on it.
    TakeTechnology {
        whom: String,
        technology: i32,
        collapse: bool,
    },
    /// CHANGETERRAIN (handler 0x4d2a3a): corners of `maprect`, the new
    /// terrain, the map, and terrain types left alone (`exceptionmask`).
    ChangeTerrain {
        terrain: i32,
        rect: Vec<(i32, i32)>,
        map: i32,
        exceptions: u16,
    },
    /// MOVEUNIT (handler 0x4d26e2): a computer civ's units between the corners `rect` go to `to`:
    /// those of the type `unit` (`None` for ANYUNIT), at most `number` (`None` for All).
    MoveUnit {
        unit: Option<String>,
        owner: String,
        rect: [(i32, i32); 4],
        map: i32,
        to: (i32, i32),
        number: Option<i32>,
    },
    /// MAKEAGGRESSION (handler 0x53ac50): `who` and `whom` go to war.
    MakeAggression {
        who: String,
        whom: String,
    },
    /// Macro.txt: add `amount` to `receiver`'s treasury; a result below
    /// zero becomes zero.
    ChangeMoney {
        receiver: String,
        amount: i32,
    },
    /// `technology=` is a Rules @CIVILIZE index (FallRome: 91, 99).
    GiveTechnology {
        receiver: String,
        technology: i32,
    },
    /// Macro.txt TEXT: a pop-up box for the player. `audience` keeps the
    /// optional `No Broadcast` restriction (first line of the block).
    Text {
        text: String,
        audience: Audience,
    },
    PlayTrack(i32),
    /// Presentation request only; playback is explicitly omitted.
    PlayVideo(String),
    /// Native ENDGAME (0x575570); ending screens are a presentation request.
    EndGame {
        endscreens: bool,
    },
    DontPlayWonders,
}

/// Terminal scenario outcome. This is engine state, rebuilt by replay, not
/// a decoded native-save outcome or a general scoring/victory model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventGameOver {
    pub turn: i16,
    pub endscreens: bool,
}

/// Who sees a TEXT box (Macro.txt: "The optional No Broadcast parameter …
/// specifies that this message should be shown only to the triggering
/// civilization (\"who\")").
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Audience {
    Everyone,
    /// `No Broadcast`: only the triggering civilization — the trigger's
    /// aggressor (Macro.txt TriggerAttacker, "who") or its talker. `None`
    /// when the trigger names no such civilization (TURN, RANDOMTURN …):
    /// then nobody is shown the box (unverified against the original).
    Triggering(Option<String>),
}

/// One TEXT box an event fired, in firing order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventText {
    pub text: String,
    pub audience: Audience,
}

impl EventText {
    /// Whether the civilization named `civ` (Rules/save plural name) sees it.
    pub fn shown_to(&self, civ: &str) -> bool {
        match &self.audience {
            Audience::Everyone => true,
            Audience::Triggering(Some(who)) => who.trim().eq_ignore_ascii_case(civ.trim()),
            Audience::Triggering(None) => false,
        }
    }
}

/// Splits a TEXT block's optional leading `No Broadcast` line (the space is
/// required, Macro.txt) from its body.
pub fn text_block(raw: &str) -> (&str, bool) {
    let mut lines = raw.splitn(2, '\n');
    let first = lines.next().unwrap_or("");
    if first.trim().eq_ignore_ascii_case("no broadcast") {
        (lines.next().unwrap_or(""), true)
    } else {
        (raw, false)
    }
}

/// Something CITYPRODUCTION or CITYDESTROYED may ask about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CityNews {
    /// A city completed a unit (its type) or an improvement or wonder (minus its number).
    Built { item: i32, builder: u8 },
    /// A city is gone, by whatever means; its slot and its owner at the end.
    Destroyed { slot: usize, owner: u8 },
}

/// Context for one trigger evaluation.
#[derive(Debug, Clone, Default)]
pub struct Ctx {
    pub unit: Option<String>,
    pub attacker: Option<String>,
    pub defender: Option<String>,
    /// UNITKILLED: the civ whose turn it is, which `Defender Only` asks for.
    pub mover: Option<String>,
    pub talker: Option<String>,
    pub listener: Option<String>,
    /// CITYTAKEN's `city=` (exact name match like every other name).
    pub city: Option<String>,
    /// Current turn, for TURN (`turn=N` or `Every`) and TURNINTERVAL.
    pub turn: Option<i32>,
    pub denominator: Option<i32>,
    /// BRIBEUNIT: the number of the unit's type; the briber is the attacker, the owner the defender.
    pub unit_type: Option<i32>,
    /// UNITKILLED: the map of the battle.
    pub map: i32,
    /// ALPHACENTAURIARRIVAL: the lesser of the ship's habitation and life support; the civ is the attacker.
    pub size: Option<i32>,
}

/// [`crate::WorldState::corrected`]: two events that an author ran together by a misspelt `@ENDIF` are two, as in the original
/// ([`EventEngine::with_apart`]).
pub(crate) const EVENTS_APART: u64 = 32;

/// The file is read as the original reads it, whatever slips its author has made ([`tot_kit::parse_events_as_original`]).
/// Older games lost events by them, and places with a remark behind them. It takes the place of [`EVENTS_APART`].
pub(crate) const EVENTS_AS_ORIGINAL: u64 = 134217728;

/// The same: CHECKFLAG asks whether its civ knows the advance of `technology=`, and a DELAY with Randomize is drawn. Before,
/// the first never came true and the second waited its whole time. The bit itself is asked, not
/// [`crate::WorldState::corrected`], for games of the original's AI go on as they began too.
pub(crate) const EVENT_RULES: u64 = 1024;

pub(crate) const ARRIVAL: &str = "ALPHACENTAURIARRIVAL";

/// How the engine's own words for the action ENDGAME begin, in [`EventEngine::log`].
pub const ENDGAME_SAID: &str = "Game over: scenario ENDGAME.";

/// A piece of music that an event or a script asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Music {
    /// A track of the original's disc, 2 to 14.
    Track(i32),
    /// A file of the folder `Music`.
    File(String),
}

/// Whoever listens does so after each step of the game; more than this in one go nobody could hear.
const SOUNDS_KEPT: usize = 32;

#[derive(Clone)]
pub struct EventEngine {
    pub file: EventFile,
    /// The file read as the original reads it, where that differs ([`EventEngine::with_original`]).
    original: Option<Box<EventFile>>,
    /// An earlier try at that ([`EventEngine::with_apart`]).
    apart: Option<Box<EventFile>>,
    /// [`EVENT_RULES`] hold, with the seed of the random delays ([`EventEngine::keep_all_rules`]).
    rules_from: Option<u32>,
    fired: HashSet<usize>,
    /// Every TEXT box fired so far, in order — also returned as effects.
    /// Sessions read new entries by index; a cloned engine (transactional
    /// rollback) carries its log with it.
    pub log: Vec<EventText>,
    /// The pictures that scripts want beside their last texts, by the place in `log`; for the screen alone.
    pub(crate) pictures: Vec<(usize, Vec<crate::scripts::ScriptPicture>)>,
    /// The last sounds that events and scripts asked for, and how many there were; for the ear alone, and in no save.
    pub(crate) sounds: Vec<String>,
    pub(crate) sounds_made: u64,
    /// The last piece of music asked for, and how many there were.
    pub(crate) music: Option<(u64, Music)>,
    /// Per-civ flag words, civs 0..=7 (civ2.bak: the @INITFLAG record's
    /// `+0x88 + civ*4`).
    pub flags: [u32; 8],
    /// Flags set with `Continuous`: ONE word for all civs (`+0xb4`). Every
    /// other flag is cleared after the turn-start CHECKFLAG pass.
    pub continuous: u32,
    /// @AND activation of each event's two halves since the last turn
    /// start (civ2.bak record bits 0x20000000 / 0x80000000).
    active: Vec<[bool; 2]>,
    /// Plural civ names by id 0..=7, so FLAG/CHECKFLAG `who=` can name a
    /// flag word. Refreshed by the world before each firing
    /// ([`crate::WorldState::fire_event`], the turn loop).
    pub civ_names: [String; 8],
    /// Leader numbers by civ, which NEGOTIATION's masks count by; refreshed with the names.
    pub(crate) leaders: [i16; 8],
    /// CITYDESTROYED: the city slot each half of an event watches, looked up once, when the game
    /// begins or is loaded (`0x575bfe`).
    towns: Option<Vec<[usize; 2]>>,
    /// The highest map number of the game, which `Map=` is cut to.
    pub(crate) last_map: i32,
    /// The game is played on all maps of its file ([`crate::several_maps`]): the maps that CREATEUNIT's places name
    /// count. In other games they never did, and such a place is taken on the first map.
    pub(crate) all_maps: bool,
    /// NEGOTIATION's clauses as the action Negotiator has changed them.
    pub(crate) rulings: crate::negotiation::Rulings,
    /// The file has `@INITFLAG` (kept apart: `file` is moved out while
    /// events run).
    init_flags: bool,
    /// DELAY countdowns (civ2.bak queue 0x575fbb, countdown 0x575e21):
    /// event index, turn starts left, and the trigger context captured
    /// when it fired.
    pub pending: Vec<(usize, i32, Ctx)>,
    /// How long the actions behind a DELAYPERFLAG wait: found when the event first happens, and kept.
    per_flag: std::collections::BTreeMap<usize, i32>,
    /// The scenario's Lua scripts, for a game that asks for them ([`crate::scripts`]).
    scripts: Option<crate::scripts::ScriptSource>,
    /// The files that a scenario's author exchanges during the game ([`crate::file_sets`]).
    pub(crate) parts: Option<crate::file_sets::Parts>,
}

fn word_of(v: Option<&Value>) -> Option<&str> {
    v.and_then(|v| v.word())
}

/// Names must match
/// **exactly**, case-insensitively — Macro.txt (shipped with the game):
/// "unit types, civilization names, and so on must match the
/// corresponding names in the rules.txt file exactly". (Prefix matching
/// would fire FallRome's "Theodoric II dies" event when Theodoric I dies.)
/// Action civ parameters may name the trigger's parties (Macro.txt:
/// TriggerAttacker / TriggerDefender); resolve them against the context.
/// Unresolvable names pass through unchanged.
fn resolve_civ(name: &str, ctx: &Ctx) -> String {
    let n = name.trim();
    let r = if n.eq_ignore_ascii_case("TRIGGERATTACKER") {
        ctx.attacker.as_deref()
    } else if n.eq_ignore_ascii_case("TRIGGERDEFENDER") || n.eq_ignore_ascii_case("TRIGGERRECEIVER")
    {
        ctx.defender.as_deref()
    } else {
        None
    };
    r.unwrap_or(n).to_string()
}

/// The word that any civ, unit type or city meets, by kind of parameter
/// (`0x4d1240`, `0x4d139e`, `0x4d3a12`). Each is an ordinary name in the
/// parameters of the others, and there is no further one: `ANYONE` names
/// nobody.
const ANY_CIV: &str = "ANYBODY";
const ANY_UNIT: &str = "ANYUNIT";
const ANY_CITY: &str = "ANYCITY";

fn matches(param: Option<&str>, wildcard: &str, actual: Option<&str>) -> bool {
    let Some(p) = param.map(str::trim) else {
        return true;
    };
    p.eq_ignore_ascii_case(wildcard) || actual.is_some_and(|a| p.eq_ignore_ascii_case(a.trim()))
}

/// The name an event can call unit type `type_id` by. A name means the first
/// type that bears it (`0x4d13ca`), so a later type of the same name (the
/// installed Hannibal's second "Hannibal") is met by `ANYUNIT` only.
pub(crate) fn unit_word(names: &[&str], type_id: usize) -> Option<String> {
    let name = names.get(type_id)?.trim();
    names[..type_id]
        .iter()
        .all(|n| !n.trim().eq_ignore_ascii_case(name))
        .then(|| name.to_string())
}

impl EventEngine {
    /// The unit types of the civ called `civ` whose death ends the game, as a person knows them from what the scenario
    /// says: UNITKILLED of a type by its name, with that civ as the defender by its name, and ENDGAME for it. Not those
    /// that need a second trigger, or that have happened.
    pub(crate) fn vital(&self, names: &[&str], civ: &str) -> Vec<u8> {
        let ends = |e: &tot_kit::Event| {
            let mut actions = e.actions.iter();
            e.and.is_none()
                && e.trigger.keyword.eq_ignore_ascii_case("UNITKILLED")
                && actions.any(|a| a.keyword.eq_ignore_ascii_case("ENDGAME"))
                && word_of(e.trigger.param("defender"))
                    .is_some_and(|d| d.trim().eq_ignore_ascii_case(civ.trim()))
        };
        let events = self.file.events.iter().enumerate();
        let words: Vec<&str> = events
            .filter(|(i, e)| !self.fired.contains(i) && ends(e))
            .filter_map(|(_, e)| word_of(e.trigger.param("unit")))
            .filter(|w| !w.trim().eq_ignore_ascii_case(ANY_UNIT))
            .collect();
        if words.is_empty() {
            return Vec::new();
        }
        let named = |t: &u8| {
            let name = unit_word(names, usize::from(*t));
            name.is_some_and(|n| words.iter().any(|w| w.trim().eq_ignore_ascii_case(&n)))
        };
        (0..=u8::MAX).take(names.len()).filter(named).collect()
    }

    /// Canonical consistency assertion for versioned scenario initialization.
    /// HashSet iteration is sorted; every other collection has stable order.
    pub(crate) fn initializer_fingerprint(&self) -> u64 {
        let mut fired: Vec<_> = self.fired.iter().copied().collect();
        fired.sort_unstable();
        // The maps of CREATEUNIT's places were not read when the first games were saved; they must load.
        let mut file = self.file.clone();
        for action in file.events.iter_mut().flat_map(|e| &mut e.actions) {
            action.params.remove(tot_kit::LOCATION_MAPS);
        }
        crate::player::fnv64(
            format!(
                "event-initializer-state 1|{:?}|{:?}|{:?}|{:?}|{}|{:?}|{:?}|{}|{:?}",
                file,
                fired,
                self.log,
                self.flags,
                self.continuous,
                self.active,
                self.civ_names,
                self.init_flags,
                self.pending,
            )
            .as_bytes(),
        )
    }

    pub(crate) fn ask_for_music(&mut self, music: Music) {
        let asked = self.music.as_ref().map_or(0, |m| m.0);
        self.music = Some((asked + 1, music));
    }

    /// Keeps a sound for the clients to play.
    pub(crate) fn sound(&mut self, name: &str) {
        if self.sounds.len() == SOUNDS_KEPT {
            self.sounds.remove(0);
        }
        self.sounds.push(name.trim().chars().take(200).collect());
        self.sounds_made += 1;
    }

    pub(crate) fn pristine_initializer_input(&self) -> bool {
        self.fired.is_empty()
            && self.log.is_empty()
            && self.flags == [0; 8]
            && self.continuous == 0
            && self.active.len() == self.file.events.len()
            && self.active.iter().all(|a| *a == [false; 2])
            && self.civ_names.iter().all(String::is_empty)
            && self.rulings == Default::default()
            && self.pending.is_empty()
            && self.init_flags == self.file.init_flags
    }

    /// The one-time events that have happened in the save the game goes on from
    /// ([`crate::scenario::saved_events_blocker`] has checked that the records are this file's).
    pub(crate) fn take_over(&mut self, records: &[tot_kit::saved_events::SavedEvent]) {
        self.fired
            .extend((0..records.len()).filter(|&i| records[i].spent()));
        self.rulings.take_over(records);
    }

    /// Whether an event has the action MOVEUNIT.
    pub(crate) fn sends_units(&self) -> bool {
        self.has_action("MOVEUNIT")
    }

    /// Whether an event needs what [`EVENT_RULES`] brings.
    pub(crate) fn has_rules_left_out(&self) -> bool {
        self.readings().flat_map(|f| &f.events).any(|e| {
            let mut halves = std::iter::once(&e.trigger).chain(&e.and);
            halves.any(|t| t.keyword == "CHECKFLAG" && t.param("technology").is_some())
                || random_delay(e).is_some()
        })
    }

    /// From here on [`EVENT_RULES`] hold. The original draws each delay once, when it reads the file (`rand() % delay` at
    /// `0x4d9bfa`); here `seed` and the event's number make it, so that a saved game needs no word for it.
    pub(crate) fn keep_all_rules(&mut self, seed: u32) {
        self.rules_from = Some(seed);
    }

    /// The turns the actions of event `i` wait.
    fn delay_of(&self, i: usize, e: &tot_kit::Event) -> i32 {
        if let (Some(seed), Some(most)) = (self.rules_from, random_delay(e)) {
            let mut rand = crate::combat::CrtRand::new(seed.wrapping_add(i as u32));
            // The first number of neighbouring seeds is nearly the same.
            rand.rand();
            return drawn_delay(most, &mut rand);
        }
        let delay = e.actions.iter().find(|a| a.keyword == "DELAY");
        let turns = delay.and_then(|a| a.param("delay"));
        turns.and_then(|v| v.number()).unwrap_or(0)
    }

    /// DELAYPERFLAG (`0x5760d6`), in a game on all maps: in others it did nothing, and they go on so. The original draws
    /// at that moment; here the game's seed and the event's number make the number, as for a random DELAY.
    fn delay_per_flag(&mut self, i: usize, e: &tot_kit::Event) -> Option<i32> {
        let action = e.actions.iter().position(|a| a.keyword == "DELAYPERFLAG");
        let at = action.filter(|_| self.all_maps && self.init_flags)?;
        if let Some(&kept) = self.per_flag.get(&i) {
            return Some(kept);
        }
        let mut rand =
            crate::combat::CrtRand::new(self.rules_from.unwrap_or(0).wrapping_add(i as u32));
        rand.rand();
        let delay = per_flag(&e.actions[at..], &self.flags, &mut || rand.rand() as i32)?;
        self.per_flag.insert(i, delay);
        Some(delay)
    }

    /// Whether an event wipes a civilization out.
    pub(crate) fn destroys_civs(&self) -> bool {
        self.has_action("DESTROYACIVILIZATION")
    }

    fn has_action(&self, keyword: &str) -> bool {
        let mut actions = self
            .readings()
            .flat_map(|f| &f.events)
            .flat_map(|e| &e.actions);
        actions.any(|a| a.keyword == keyword)
    }

    fn readings(&self) -> impl Iterator<Item = &EventFile> {
        let others = [self.apart.as_deref(), self.original.as_deref()];
        std::iter::once(&self.file).chain(others.into_iter().flatten())
    }

    pub fn new(file: EventFile) -> Self {
        let n = file.events.len();
        let init_flags = file.init_flags;
        EventEngine {
            file,
            original: None,
            apart: None,
            rules_from: None,
            fired: HashSet::new(),
            log: Vec::new(),
            sounds: Vec::new(),
            sounds_made: 0,
            music: None,
            pictures: Vec::new(),
            flags: [0; 8],
            continuous: 0,
            active: vec![[false; 2]; n],
            civ_names: Default::default(),
            leaders: [0; 8],
            towns: None,
            last_map: 0,
            all_maps: false,
            per_flag: Default::default(),
            rulings: Default::default(),
            init_flags,
            pending: Vec::new(),
            scripts: None,
            parts: None,
        }
    }

    /// These events have happened, for a test.
    #[cfg(test)]
    pub(crate) fn spend(&mut self, events: &[usize]) {
        self.fired.extend(events);
    }

    pub(crate) fn event(&self, number: usize) -> Option<&tot_kit::Event> {
        self.file.events.get(number)
    }

    /// Another file takes the place of this one, and nothing of it has happened.
    pub(crate) fn begin_file(&mut self, file: EventFile) {
        self.active = vec![[false; 2]; file.events.len()];
        self.init_flags = file.init_flags;
        self.file = file;
        self.fired.clear();
        self.pending.clear();
        (self.flags, self.continuous) = ([0; 8], 0);
        (self.towns, self.rulings) = (None, Default::default());
    }

    /// With the Lua scripts beside the scenario ([`crate::scripts`]); a scenario with scripts alone has an empty `file`.
    pub fn with_scripts(mut self, scripts: Option<crate::scripts::ScriptSource>) -> Self {
        self.scripts = scripts.filter(|s| s.files.has_entry());
        self
    }

    pub(crate) fn scripts(&self) -> Option<&crate::scripts::ScriptSource> {
        self.scripts.as_ref()
    }

    /// `original` is the same file as the original reads it ([`EVENTS_AS_ORIGINAL`]), if that is otherwise than a new game
    /// reads it without.
    pub fn with_original(mut self, original: Option<EventFile>) -> Self {
        let without = self.apart.as_deref().unwrap_or(&self.file);
        self.original = original.filter(|o| o != without).map(Box::new);
        self
    }

    pub(crate) fn has_original(&self) -> bool {
        self.original.is_some()
    }

    /// Goes over to the original's reading when the game begins. Only the events of SCENARIOLOADED can have happened by
    /// then; both readings have the same ones in the same order.
    pub(crate) fn read_as_original(&mut self) -> Result<(), &'static str> {
        const OTHERS: &str = "the original's reading of the events does not fit";
        let original = self
            .original
            .take()
            .ok_or("these events have one reading")?;
        let loaded = |file: &EventFile| -> Vec<usize> {
            let at_the_start = |e: &tot_kit::Event| e.trigger.keyword == "SCENARIOLOADED";
            let all = file.events.iter().enumerate();
            all.filter(|(_, e)| at_the_start(e))
                .map(|(i, _)| i)
                .collect()
        };
        let (old, new) = (loaded(&self.file), loaded(&original));
        if old.len() != new.len() {
            return Err(OTHERS);
        }
        // A game that goes on from the original's own save may have more behind it: then the events must stand in the same
        // places.
        let word = |f: &EventFile| -> Vec<String> {
            let words = f.events.iter().map(|e| e.trigger.keyword.clone());
            words.collect()
        };
        let alike = word(&self.file) == word(&original);
        let place = |i: usize| match alike {
            true => Some(i),
            false => old.iter().position(|&o| o == i).map(|k| new[k]),
        };
        let fired = self.fired.iter().map(|&i| place(i));
        self.fired = fired.collect::<Option<_>>().ok_or(OTHERS)?;
        for waiting in &mut self.pending {
            waiting.0 = place(waiting.0).ok_or(OTHERS)?;
        }
        let mut active = vec![[false; 2]; original.events.len()];
        for (i, halves) in self.active.iter().enumerate() {
            if *halves != [false; 2] {
                active[place(i).ok_or(OTHERS)?] = *halves;
            }
        }
        self.init_flags = original.init_flags;
        (self.active, self.towns, self.file) = (active, None, *original);
        self.apart = None;
        Ok(())
    }

    /// `apart` is the same file with a block that lacks its `@ENDIF` ended at the next `@IF`, as in the original
    /// ([`tot_kit::parse_events_apart`]). A new game asks for that reading ([`EVENTS_APART`]); older ones ran two such
    /// events as one.
    pub fn with_apart(mut self, apart: Option<EventFile>) -> Self {
        self.apart = apart.filter(|a| *a != self.file).map(Box::new);
        self
    }

    /// How many events the file has as a new game reads it.
    pub(crate) fn events_in_a_new_game(&self) -> usize {
        let read = self.original.as_deref().or(self.apart.as_deref());
        read.unwrap_or(&self.file).events.len()
    }

    pub(crate) fn has_apart(&self) -> bool {
        self.apart.is_some()
    }

    /// Goes over to the other reading. What has happened stays with its event: every event of the first reading is there in the
    /// second, in order, with its trigger, and the ones that were hidden stand between them.
    pub(crate) fn read_apart(&mut self) -> Result<(), &'static str> {
        let apart = self.apart.take().ok_or("these events have one reading")?;
        let mut next = 0;
        let mut places = Vec::new();
        for event in &self.file.events {
            let same = |e: &tot_kit::Event| e.trigger == event.trigger && e.and == event.and;
            let found = apart.events[next..].iter().position(same);
            let place = next + found.ok_or("the two readings of the events do not fit")?;
            places.push(place);
            next = place + 1;
        }
        let mut active = vec![[false; 2]; apart.events.len()];
        for (old, &new) in places.iter().enumerate() {
            active[new] = self.active[old];
        }
        self.fired = self.fired.iter().map(|&i| places[i]).collect();
        for waiting in &mut self.pending {
            waiting.0 = places[waiting.0];
        }
        (self.active, self.towns, self.file) = (active, None, *apart);
        Ok(())
    }

    /// The places of a CREATEUNIT, each on its map in a game on all maps.
    fn places(&self, a: &tot_kit::Command, points: &[(i32, i32)]) -> Vec<(i32, i32)> {
        let maps = match a.param(tot_kit::LOCATION_MAPS) {
            Some(Value::Points(maps)) if self.all_maps => maps.as_slice(),
            _ => &[],
        };
        let map = |k: usize| maps.get(k).map_or(0, |&(map, _)| map);
        let tall = |(k, &(x, y)): (usize, &(i32, i32))| (x, crate::several_maps::tall(map(k), y));
        points.iter().enumerate().map(tall).collect()
    }

    /// Evaluate every event with this trigger keyword; returns effects.
    /// JUSTONCE events fire at most once; non-JUSTONCE events re-arm.
    pub fn fire(&mut self, trigger: &str, ctx: &Ctx) -> Vec<Effect> {
        let d = ctx.denominator;
        self.fire_with(trigger, ctx, &mut |denom| d == Some(denom))
    }

    /// [`EventEngine::fire`] with the RANDOMTURN roll supplied by the
    /// caller: `roll(n)` is asked once per RANDOMTURN event half, in file
    /// order, and returns whether its 1-in-`n` chance came up (Macro.txt:
    /// "a one in 40 chance every turn").
    pub fn fire_with(
        &mut self,
        trigger: &str,
        ctx: &Ctx,
        roll: &mut dyn FnMut(i32) -> bool,
    ) -> Vec<Effect> {
        let file = std::mem::take(&mut self.file);
        let mut effects = Vec::new();
        for (i, e) in file.events.iter().enumerate() {
            let justonce = e
                .actions
                .iter()
                .any(|a| a.keyword.eq_ignore_ascii_case("JUSTONCE"));
            for half in 0..2 {
                let t = match half {
                    0 => &e.trigger,
                    _ => match &e.and {
                        Some(t) => t,
                        None => break,
                    },
                };
                if !t.keyword.eq_ignore_ascii_case(trigger) {
                    continue;
                }
                // The original's evaluators walk every record, spent ones
                // included: a spent RANDOMTURN half still draws its roll
                // (0x4d2fa6) and the dispatcher then refuses it (0x4d3b04).
                let matched =
                    options_met(t, ctx, self.last_map) && trigger_matches(t, ctx, roll, justonce);
                if matched && !self.fired.contains(&i) {
                    self.activate(i, e, half, ctx, &mut effects);
                }
            }
        }
        self.file = file;
        effects
    }

    /// The civil war's gate `0x4d38ef(victim)`: whether a NOSCHISM event prevents `victim`'s
    /// schism, and what its events do ([`crate::no_schism`]). The original does not ask `@AND` here, so
    /// neither the gate nor the activations take part; JUSTONCE and DELAY work as everywhere.
    pub fn no_schism(&mut self, victim: u8, turn: i32) -> (bool, Vec<Effect>) {
        let file = std::mem::take(&mut self.file);
        let out = crate::no_schism::schism_gate(&file, &self.fired, &self.civ_names, victim);
        let mut effects = Vec::new();
        for firing in &out.firings {
            let ctx = Ctx {
                defender: firing
                    .defender
                    .map(|c| self.civ_names[usize::from(c)].clone()),
                turn: Some(turn),
                ..Default::default()
            };
            let event = &file.events[firing.event];
            self.run_actions(firing.event, event, &ctx, &mut effects, false);
        }
        self.file = file;
        (out.prevented, effects)
    }

    /// The cities CITYDESTROYED events name: the first of that name. An event whose city does not exist
    /// watches slot 0, as the original's empty record does.
    pub(crate) fn find_towns(&mut self, cities: &[crate::City]) {
        if self.towns.is_some() {
            return;
        }
        let slot = |t: Option<&tot_kit::Command>| {
            let name = t.and_then(|t| word_of(t.param("city"))).map(str::trim);
            let bears =
                |c: &crate::City| name.is_some_and(|n| c.name.trim().eq_ignore_ascii_case(n));
            cities.iter().position(bears).unwrap_or(0)
        };
        let events = self.file.events.iter();
        self.towns = Some(
            events
                .map(|e| [slot(Some(&e.trigger)), slot(e.and.as_ref())])
                .collect(),
        );
    }

    /// CITYPRODUCTION (`0x5747e0`) and CITYDESTROYED (`0x5749f5`), native by
    /// `tools/event_cities_check.py`. The latter is a one-time event without saying so.
    pub(crate) fn city_news(&mut self, news: CityNews, units: &[&str], turn: i32) -> Vec<Effect> {
        let (keyword, owner, party) = match news {
            CityNews::Built { builder, .. } => ("CITYPRODUCTION", builder, "builder"),
            CityNews::Destroyed { owner, .. } => ("CITYDESTROYED", owner, "owner"),
        };
        let owner = self.civ_names.get(usize::from(owner)).cloned();
        let file = std::mem::take(&mut self.file);
        let mut effects = Vec::new();
        for (i, e) in file.events.iter().enumerate() {
            for (half, t) in std::iter::once(&e.trigger).chain(&e.and).enumerate() {
                let meant = match news {
                    _ if !t.keyword.eq_ignore_ascii_case(keyword) => false,
                    CityNews::Destroyed { slot, .. } => self
                        .towns
                        .as_ref()
                        .is_some_and(|towns| towns[i][half] == slot),
                    CityNews::Built { item, .. } => {
                        let number = t.param("improvement").and_then(|v| v.number());
                        let unit = word_of(t.param("unit")).map(str::trim);
                        let kind = unit.and_then(|n| {
                            units.iter().position(|u| u.trim().eq_ignore_ascii_case(n))
                        });
                        number.map(|n| -n).or(kind.map(|k| k as i32)) == Some(item)
                    }
                };
                if !meant || !matches(word_of(t.param(party)), ANY_CIV, owner.as_deref()) {
                    continue;
                }
                if self.fired.contains(&i) {
                    continue;
                }
                let ctx = Ctx {
                    defender: owner.clone(),
                    turn: Some(turn),
                    ..Default::default()
                };
                if self.gate(i, e, half) {
                    self.run_actions(i, e, &ctx, &mut effects, false);
                    if matches!(news, CityNews::Destroyed { .. }) {
                        self.fired.insert(i);
                    }
                }
            }
        }
        self.file = file;
        effects
    }

    /// The start of a game turn, in the original's order (civ2.bak call
    /// sites 0x47451b…0x47456f): @AND activations lapse, then TURN,
    /// TURNINTERVAL and RANDOMTURN fire, then CHECKFLAG is evaluated and
    /// every non-continuous flag cleared.
    ///
    /// `knows(civ, advance)` answers RECEIVEDTECHNOLOGY's poll for a living
    /// civ (false for the barbarians and the dead; `advance == usize::MAX`
    /// asks only whether the civ lives); `future(civ)` is its Future
    /// Technology count. Queued DELAYs count down first (civ2.bak
    /// 0x575e21) and RECEIVEDTECHNOLOGY is polled after RANDOMTURN
    /// (0x4d306f).
    pub fn turn_start(
        &mut self,
        ctx: &Ctx,
        roll: &mut dyn FnMut(i32) -> bool,
        knows: &dyn Fn(usize, usize) -> bool,
        future: &dyn Fn(usize) -> i32,
    ) -> Vec<Effect> {
        let mut effects = self.put_off_until_now();
        effects.extend(self.turn_events(ctx, roll, knows, future));
        effects
    }

    /// The first two steps of [`Self::turn_start`]: `@AND` lapses, then what was put off until this turn.
    pub(crate) fn put_off_until_now(&mut self) -> Vec<Effect> {
        self.lapse_activations();
        self.count_down()
    }

    /// The others: TURN to CHECKFLAG.
    pub(crate) fn turn_events(
        &mut self,
        ctx: &Ctx,
        roll: &mut dyn FnMut(i32) -> bool,
        knows: &dyn Fn(usize, usize) -> bool,
        future: &dyn Fn(usize) -> i32,
    ) -> Vec<Effect> {
        let mut effects = self.fire_with("TURN", ctx, roll);
        effects.extend(self.fire_with("TURNINTERVAL", ctx, roll));
        effects.extend(self.fire_with("RANDOMTURN", ctx, roll));
        effects.extend(self.received_technology(ctx, knows, future));
        effects.extend(self.check_flags(ctx, knows));
        effects
    }

    /// civ2.bak 0x575e21: every queued DELAY counts one turn start down;
    /// at zero its actions run with the context captured when it fired.
    fn count_down(&mut self) -> Vec<Effect> {
        let mut effects = Vec::new();
        let file = std::mem::take(&mut self.file);
        let mut k = 0;
        while k < self.pending.len() {
            self.pending[k].1 -= 1;
            if self.pending[k].1 > 0 {
                k += 1;
                continue;
            }
            let (i, _, ctx) = self.pending.remove(k);
            if let Some(e) = file.events.get(i) {
                self.run_actions(i, e, &ctx, &mut effects, true);
            }
        }
        self.file = file;
        effects
    }

    /// RECEIVEDTECHNOLOGY is polled at every turn start (civ2.bak
    /// 0x4d306f), not fired by the grant: it is true while the receiver
    /// knows the advance (`futuretech=`: while its Future Technology count
    /// equals `futuretech=`). `Anybody` tests every civ in turn.
    fn received_technology(
        &mut self,
        ctx: &Ctx,
        knows: &dyn Fn(usize, usize) -> bool,
        future: &dyn Fn(usize) -> i32,
    ) -> Vec<Effect> {
        let mut effects = Vec::new();
        let file = std::mem::take(&mut self.file);
        for (i, e) in file.events.iter().enumerate() {
            for half in 0..2 {
                let t = match half {
                    0 => &e.trigger,
                    _ => match &e.and {
                        Some(t) => t,
                        None => break,
                    },
                };
                if !t.keyword.eq_ignore_ascii_case("RECEIVEDTECHNOLOGY") {
                    continue;
                }
                let futuretech = t.param("futuretech").and_then(|v| v.number());
                let Some(tech) =
                    futuretech.or_else(|| t.param("technology").and_then(|v| v.number()))
                else {
                    continue;
                };
                let receiver = word_of(t.param("receiver")).unwrap_or("").trim();
                let civs: Vec<usize> = if receiver.eq_ignore_ascii_case("ANYBODY") {
                    (0..8).collect()
                } else {
                    self.civ_id(receiver).into_iter().collect()
                };
                for c in civs {
                    if self.fired.contains(&i) {
                        break;
                    }
                    let has = if futuretech.is_some() {
                        c > 0 && knows(c, usize::MAX) && future(c) == tech
                    } else {
                        usize::try_from(tech).is_ok_and(|a| knows(c, a))
                    };
                    if has {
                        let mut cx = ctx.clone();
                        cx.defender = Some(self.civ_names[c].clone());
                        self.activate(i, e, half, &cx, &mut effects);
                    }
                }
            }
        }
        self.file = file;
        effects
    }

    /// civ2.bak 0x575d9a: an @AND half keeps its activation across turns
    /// only when its trigger is `Continuous`. The first half also carries
    /// the second half's Continuous bit (copied at @ENDIF, 0x4db290…).
    fn lapse_activations(&mut self) {
        for (i, e) in self.file.events.iter().enumerate() {
            let Some(second) = &e.and else { continue };
            let keep2 = second.has_word("CONTINUOUS");
            let keep1 = keep2 || e.trigger.has_word("CONTINUOUS");
            let a = &mut self.active[i];
            a[0] &= keep1;
            a[1] &= keep2;
        }
    }

    /// The @AND gate (civ2.bak 0x575cbe): a half that fires marks itself
    /// and passes only if the other half is marked. Two halves true in the
    /// same pass run the actions once (the second one passes).
    fn gate(&mut self, i: usize, e: &tot_kit::Event, half: usize) -> bool {
        if e.and.is_none() {
            return true;
        }
        self.active[i][half] = true;
        self.active[i][1 - half]
    }

    fn activate(
        &mut self,
        i: usize,
        e: &tot_kit::Event,
        half: usize,
        ctx: &Ctx,
        effects: &mut Vec<Effect>,
    ) {
        if self.gate(i, e, half) {
            self.run_actions(i, e, ctx, effects, false);
        }
    }

    /// Resolve a flag `who=` to civ ids: a plural name, TRIGGERATTACKER /
    /// TRIGGERDEFENDER via the context, `Everybody` (or no `who=` on FLAG)
    /// civs 7 down to 1, never the barbarians (`0x575904`). Anything else —
    /// Anybody, Somebody, unknown names — resolves to nothing (0x575899).
    fn flag_civs(&self, who: Option<&str>, ctx: &Ctx) -> Vec<usize> {
        let Some(w) = who.map(str::trim) else {
            return (1..8).rev().collect();
        };
        if w.eq_ignore_ascii_case("EVERYBODY") {
            return (1..8).rev().collect();
        }
        let name = resolve_civ(w, ctx);
        self.civ_id(&name).into_iter().collect()
    }

    fn civ_id(&self, name: &str) -> Option<usize> {
        let n = name.trim();
        if n.is_empty() {
            return None;
        }
        self.civ_names
            .iter()
            .position(|c| !c.is_empty() && c.eq_ignore_ascii_case(n))
    }

    /// FLAG (civ2.bak 0x5757b7): set or clear one flag (`flag=N`) or a
    /// `mask=` of them. Setting with `Continuous` adds the bits to the
    /// global continuous word, setting without it removes them, and
    /// clearing removes them too.
    fn apply_flag(&mut self, a: &tot_kit::Command, continuous: bool, ctx: &Ctx) {
        if !self.init_flags {
            return;
        }
        let bits = match (a.param("mask"), a.param("flag").and_then(|v| v.number())) {
            (Some(m), _) => mask_value(m),
            (None, Some(n)) => Some(1u32 << (n as u32 & 31)),
            _ => None,
        };
        let (Some(bits), Some(on)) = (bits, state_on(a.param("state"))) else {
            return;
        };
        for c in self.flag_civs(word_of(a.param("who")), ctx) {
            if on {
                self.flags[c] |= bits;
            } else {
                self.flags[c] &= !bits;
            }
        }
        if on && continuous {
            self.continuous |= bits;
        } else {
            self.continuous &= !bits;
        }
    }

    /// The turn-start CHECKFLAG pass (civ2.bak 0x574c3e), then the decay of
    /// every flag not in the continuous word (0x5750e5).
    /// `knows` is [`Self::turn_start`]'s.
    pub fn check_flags(&mut self, ctx: &Ctx, knows: &dyn Fn(usize, usize) -> bool) -> Vec<Effect> {
        let mut effects = Vec::new();
        if !self.init_flags {
            return effects;
        }
        let file = std::mem::take(&mut self.file);
        for (i, e) in file.events.iter().enumerate() {
            for half in 0..2 {
                if self.fired.contains(&i) {
                    break;
                }
                let t = match half {
                    0 => &e.trigger,
                    _ => match &e.and {
                        Some(t) => t,
                        None => break,
                    },
                };
                if !t.keyword.eq_ignore_ascii_case("CHECKFLAG") {
                    continue;
                }
                let Some(test) = FlagTest::of(t) else {
                    continue;
                };
                let advance = t.param("technology");
                if advance.is_some() && self.rules_from.is_none() {
                    continue;
                }
                let who = word_of(t.param("who")).unwrap_or("").trim();
                if who.eq_ignore_ascii_case("SOMEBODY") {
                    // Each matching civ 1..=7 runs the event as the
                    // trigger's civilization (0x574e79…0x574f9f).
                    for c in 1..8 {
                        if self.fired.contains(&i) || !test.passes(self.flags[c]) {
                            continue;
                        }
                        let mut cx = ctx.clone();
                        cx.attacker = Some(self.civ_names[c].clone());
                        self.activate(i, e, half, &cx, &mut effects);
                    }
                } else if who.eq_ignore_ascii_case("EVERYBODY") {
                    let all = self.flags[1..].iter().fold(0, |m, f| m | f);
                    if test.passes(all) {
                        self.activate(i, e, half, ctx, &mut effects);
                    }
                } else if let Some(c) = self.civ_id(who).filter(|&c| c > 0) {
                    // A named civ (never the barbarians: 0x574d52).
                    // `0x574d5b`: an advance is asked of a named civ alone.
                    let known = advance.is_none_or(|a| {
                        let number = a.number().and_then(|n| usize::try_from(n).ok());
                        number.is_some_and(|n| knows(c, n))
                    });
                    if known && test.passes(self.flags[c]) {
                        let mut cx = ctx.clone();
                        cx.attacker = Some(self.civ_names[c].clone());
                        self.activate(i, e, half, &cx, &mut effects);
                    }
                }
            }
        }
        self.file = file;
        for f in &mut self.flags {
            *f &= self.continuous;
        }
        effects
    }

    /// The dispatcher (civ2.bak 0x4d3ae8): JUSTONCE latches first, then a
    /// DELAY defers the actions (`delayed` is set when the countdown runs
    /// them), then the actions run in file order.
    fn run_actions(
        &mut self,
        i: usize,
        e: &tot_kit::Event,
        ctx: &Ctx,
        effects: &mut Vec<Effect>,
        delayed: bool,
    ) {
        let has = |k: &str| e.actions.iter().any(|a| a.keyword == k);
        if has("JUSTONCE") {
            self.fired.insert(i);
        }
        let per_flag = self.delay_per_flag(i, e);
        let delay = per_flag.unwrap_or_else(|| self.delay_of(i, e));
        if !delayed && delay > 0 {
            self.pending.push((i, delay, ctx.clone()));
            return;
        }
        if let Some(parts) = &mut self.parts {
            parts.happened(i, &self.fired);
        }
        let continuous = has("CONTINUOUS");
        let collapse = has("COLLAPSE");
        // The native dispatcher runs AVI before TEXT and ENDGAME after
        // both, regardless of file order (0x4d3c53/0x4d3d7f/0x4d3dfc).
        // Other actions retain their existing interpreter ordering.
        let mut actions: Vec<_> = e.actions.iter().enumerate().collect();
        actions.sort_by_key(|(_, a)| match a.keyword.as_str() {
            "PLAYAVIFILE" => 0,
            "ENDGAME" => 2,
            _ => 1,
        });
        for (k, a) in actions {
            // Modifier lines right after this action (`InCapital`, …).
            let modified = |m: &str| {
                e.actions[k + 1..]
                    .iter()
                    .take_while(|c| tot_kit::MODIFIERS.contains(&c.keyword.as_str()))
                    .any(|c| c.keyword == m)
            };
            match a.keyword.as_str() {
                "TEXT" => {
                    if let Some(Value::Text(s)) = a.args.first() {
                        let (body, restricted) = text_block(s);
                        let audience = if restricted {
                            Audience::Triggering(
                                ctx.attacker.clone().or_else(|| ctx.talker.clone()),
                            )
                        } else {
                            Audience::Everyone
                        };
                        effects.push(Effect::Text {
                            text: body.to_string(),
                            audience: audience.clone(),
                        });
                        self.log.push(EventText {
                            text: body.to_string(),
                            audience,
                        });
                    }
                }
                "CREATEUNIT" => {
                    let unit = word_of(a.param("unit")).unwrap_or("").to_string();
                    let owner = resolve_civ(word_of(a.param("owner")).unwrap_or("ANYBODY"), ctx);
                    let veteran = word_of(a.param("veteran"))
                        .map(|v| v.eq_ignore_ascii_case("yes"))
                        .unwrap_or(false);
                    // A signed byte in the original: 128..=255 create none.
                    let count = a
                        .param("count")
                        .and_then(|v| v.number())
                        .map(|n| if n >= 128 { 0 } else { n.max(1) as u32 })
                        .unwrap_or(1);
                    let home = word_of(a.param("homecity"))
                        .map(str::trim)
                        .filter(|h| !h.is_empty() && !h.eq_ignore_ascii_case("NONE"))
                        .map(String::from);
                    if let Some(Value::Points(pts)) =
                        a.args.iter().find(|v| matches!(v, Value::Points(_)))
                    {
                        effects.push(Effect::CreateUnit {
                            unit_name: unit,
                            owner,
                            veteran,
                            count,
                            locations: self.places(a, pts),
                            randomize: modified("RANDOMIZE"),
                            in_capital: modified("INCAPITAL"),
                            home,
                        });
                    }
                }
                "CHANGEMONEY" => {
                    if let (Some(n), Some(r)) = (
                        a.param("amount").and_then(|v| v.number()),
                        word_of(a.param("receiver")),
                    ) {
                        effects.push(Effect::ChangeMoney {
                            receiver: resolve_civ(r, ctx),
                            amount: n,
                        });
                    }
                }
                "PLAYCDTRACK" => {
                    if let Some(n) = a.args.first().and_then(|v| v.number()) {
                        effects.push(Effect::PlayTrack(n));
                        self.ask_for_music(Music::Track(n));
                    }
                }
                "PLAYWAVEFILE" => {
                    // The file's name is the next line, which the parser keeps as a word of its own in capitals;
                    // the marks in saved games hold it there.
                    let name = e.actions.get(k + 1).map(|next| next.keyword.as_str());
                    if let Some(name) = name.filter(|n| n.contains('.')) {
                        self.sound(name);
                    }
                }
                "DONTPLAYWONDERS" => effects.push(Effect::DontPlayWonders),
                "PLAYAVIFILE" => {
                    if let Some(filename) = a.args.first().and_then(Value::word) {
                        effects.push(Effect::PlayVideo(filename.into()));
                        self.log.push(EventText {
                            text: format!(
                                "Video not played: {filename}. Video playback is not available."
                            ),
                            audience: Audience::Everyone,
                        });
                    }
                }
                "ENDGAME" => {
                    let endscreens = word_of(a.param("endscreens")).is_some_and(|v| {
                        ["yes", "on", "true"]
                            .iter()
                            .any(|w| v.eq_ignore_ascii_case(w))
                    });
                    effects.push(Effect::EndGame { endscreens });
                    self.log.push(EventText {
                        text: if endscreens {
                            "Game over: scenario ENDGAME. The original ending and scoring screens are not available."
                        } else {
                            "Game over: scenario ENDGAME."
                        }.into(),
                        audience: Audience::Everyone,
                    });
                }
                "GIVETECHNOLOGY" => {
                    // Macro.txt: `technology=` (an index) and
                    // `receiver=`; the old `tech=` key never occurs.
                    if let (Some(t), Some(r)) = (
                        a.param("technology").and_then(|v| v.number()),
                        word_of(a.param("receiver")),
                    ) {
                        effects.push(Effect::GiveTechnology {
                            receiver: resolve_civ(r, ctx),
                            technology: t,
                        });
                    }
                }
                "FLAG" => self.apply_flag(a, continuous, ctx),
                "TAKETECHNOLOGY" => {
                    if let (Some(t), Some(w)) = (
                        a.param("technology").and_then(|v| v.number()),
                        word_of(a.param("whom")),
                    ) {
                        effects.push(Effect::TakeTechnology {
                            whom: resolve_civ(w, ctx),
                            technology: t,
                            collapse,
                        });
                    }
                }
                "CHANGETERRAIN" => {
                    let rect = match a.args.iter().find(|v| matches!(v, Value::Points(_))) {
                        Some(Value::Points(p)) => p.clone(),
                        _ => Vec::new(),
                    };
                    if let (Some(t), 4) =
                        (a.param("terraintype").and_then(|v| v.number()), rect.len())
                    {
                        effects.push(Effect::ChangeTerrain {
                            terrain: t,
                            rect,
                            map: a.param("map").and_then(|v| v.number()).unwrap_or(0),
                            exceptions: a.param("exceptionmask").and_then(mask_value).unwrap_or(0)
                                as u16,
                        });
                    }
                }
                "MOVEUNIT" => {
                    let points = |key: &str| match a.param(key) {
                        Some(Value::Points(p)) => p.as_slice(),
                        _ => &[],
                    };
                    let mut rect = [(0, 0); 4];
                    for (corner, &point) in rect.iter_mut().zip(points("maprect")) {
                        *corner = point;
                    }
                    // Without a number the original refuses the whole file.
                    let number = a.param("numbertomove").and_then(|v| match v.number() {
                        Some(n) => Some(Some(n)),
                        None => word_of(Some(v))
                            .filter(|w| w.trim().eq_ignore_ascii_case("ALL"))
                            .map(|_| None),
                    });
                    if let (Some(unit), Some(owner), Some(&to), Some(number)) = (
                        word_of(a.param("unit")),
                        word_of(a.param("owner")),
                        points("moveto").first(),
                        number,
                    ) {
                        effects.push(Effect::MoveUnit {
                            unit: (!unit.trim().eq_ignore_ascii_case("ANYUNIT"))
                                .then(|| unit.to_string()),
                            owner: resolve_civ(owner, ctx),
                            rect,
                            map: a.param("map").and_then(|v| v.number()).unwrap_or(0),
                            to,
                            number,
                        });
                    }
                }
                "DESTROYACIVILIZATION" => {
                    if let Some(whom) = word_of(a.param("whom")) {
                        effects.push(Effect::DestroyCivilization(resolve_civ(whom, ctx)));
                    }
                }
                "BESTOWIMPROVEMENT" => {
                    let yes = |key: &str| {
                        word_of(a.param(key)).is_some_and(|w| {
                            ["yes", "true", "on"]
                                .iter()
                                .any(|y| w.trim().eq_ignore_ascii_case(y))
                        })
                    };
                    if let (Some(race), Some(improvement)) = (
                        word_of(a.param("race")),
                        a.param("improvement").and_then(|v| v.number()),
                    ) {
                        effects.push(Effect::BestowImprovement {
                            race: resolve_civ(race, ctx),
                            improvement,
                            capital: yes("capital"),
                            wonders: yes("wonders"),
                            randomize: modified("RANDOMIZE"),
                        });
                    }
                }
                "ENABLETECHNOLOGY" => {
                    let number = |key: &str| a.param(key).and_then(|v| v.number());
                    if let (Some(whom), Some(technology), Some(state)) = (
                        word_of(a.param("whom")),
                        number("technology"),
                        number("value"),
                    ) {
                        effects.push(Effect::EnableTechnology {
                            whom: resolve_civ(whom, ctx),
                            technology,
                            state: state as u8,
                        });
                    }
                }
                "MODIFYREPUTATION" => {
                    let betray = a.param("betray").and_then(|v| v.number());
                    let modifier = a.param("modifier").and_then(|v| v.number());
                    let whom = word_of(a.param("whom")).map(|w| resolve_civ(w, ctx));
                    let whom = whom.filter(|_| modifier.is_some());
                    // The original's parser takes no number with a sign, ToTPP's one before `modifier=`.
                    let amount = if whom.is_some() {
                        modifier
                    } else {
                        betray.filter(|&n| n >= 0)
                    };
                    if let (Some(w), Some(n)) = (word_of(a.param("who")), amount) {
                        effects.push(Effect::ModifyReputation {
                            who: resolve_civ(w, ctx),
                            whom,
                            amount: n,
                        });
                    }
                }
                // `0x4d958d`: all four or the file is not taken.
                "TRANSPORT" => {
                    let word =
                        |key: &str| word_of(a.param(key)).map(|w| w.trim().to_ascii_uppercase());
                    let field = match word("mode").as_deref() {
                        Some("USE") => Some(4),
                        Some("BUILD") => Some(3),
                        Some("NATIVE") => Some(5),
                        _ => None,
                    };
                    let on = state_on(a.param("state"));
                    let link = a.param("type").and_then(|v| v.number());
                    let link = link.filter(|l| (0..16).contains(l));
                    if let (Some(unit), Some(field), Some(on), Some(link)) =
                        (word_of(a.param("unit")), field, on, link)
                    {
                        effects.push(Effect::ChangeWays {
                            unit_name: unit.to_string(),
                            field,
                            link: link as u8,
                            on,
                        });
                    }
                }
                "MAKEAGGRESSION" => {
                    if let (Some(w), Some(m)) = (word_of(a.param("who")), word_of(a.param("whom")))
                    {
                        effects.push(Effect::MakeAggression {
                            who: resolve_civ(w, ctx),
                            whom: resolve_civ(m, ctx),
                        });
                    }
                }
                _ => {} // JUSTONCE, DELAY and unknown actions carry no effect
            }
        }
        // An event's record has room for one Negotiator (`0x4db016`): the last counts.
        let last = e.actions.iter().rev().find(|a| a.keyword == "NEGOTIATOR");
        if let Some(a) = last {
            self.apply_negotiator(a, ctx);
        }
    }

    /// Negotiator (`0x5759da`): forbid or allow a civ's talks, as talker or as listener.
    fn apply_negotiator(&mut self, a: &tot_kit::Command, ctx: &Ctx) {
        let Some(who) = word_of(a.param("who")).map(|w| resolve_civ(w, ctx)) else {
            return;
        };
        let named = |own: &String| !own.is_empty() && own.trim().eq_ignore_ascii_case(who.trim());
        let listener = match word_of(a.param("type")).map(str::trim) {
            Some(w) if w.eq_ignore_ascii_case("talker") => false,
            Some(w) if w.eq_ignore_ascii_case("listener") => true,
            _ => return,
        };
        if let (Some(civ), Some(on)) = (
            self.civ_names.iter().position(named),
            state_on(a.param("state")),
        ) {
            self.rulings.negotiator(self.leaders[civ], listener, on);
        }
    }

    pub fn fired_count(&self) -> usize {
        self.fired.len()
    }
}

/// `state=` of FLAG / CHECKFLAG: On/Set or Off/Clear.
fn state_on(v: Option<&Value>) -> Option<bool> {
    let w = word_of(v)?.trim();
    if w.eq_ignore_ascii_case("ON") || w.eq_ignore_ascii_case("SET") {
        Some(true)
    } else if w.eq_ignore_ascii_case("OFF") || w.eq_ignore_ascii_case("CLEAR") {
        Some(false)
    } else {
        None
    }
}

/// A `mask=`: `0b…` binary, `0x…` hex or decimal (Macro.txt "reverse
/// programmer notation": the last digit is flag 0).
fn mask_value(v: &Value) -> Option<u32> {
    match v {
        Value::Number(n) => Some(*n as u32),
        Value::Word(w) => {
            let w = w.trim();
            let (digits, radix) = if let Some(b) = w.strip_prefix("0b").or(w.strip_prefix("0B")) {
                (b, 2)
            } else if let Some(h) = w.strip_prefix("0x").or(w.strip_prefix("0X")) {
                (h, 16)
            } else {
                (w, 10)
            };
            u32::from_str_radix(digits, radix).ok()
        }
        _ => None,
    }
}

/// The `delay=` of a DELAY that Randomize follows. (The original wants the word before that line, where every scenario has it.)
fn random_delay(e: &tot_kit::Event) -> Option<i32> {
    let at = e.actions.iter().position(|a| a.keyword == "DELAY")?;
    let next = e.actions.get(at + 1)?;
    let turns = e.actions[at].param("delay")?.number()?;
    (next.keyword == "RANDOMIZE").then_some(turns)
}

/// The delay of a DELAYPERFLAG, the first of these actions: the base and so many turns for each flag of the mask that any of
/// the civs 1 to 7 has. With Randomize, those for the flags are drawn, never all of them. `None` for one that the
/// original does not take.
fn per_flag(
    actions: &[tot_kit::Command],
    flags: &[u32; 8],
    rand: &mut dyn FnMut() -> i32,
) -> Option<i32> {
    let a = &actions[0];
    let base = a.param("basedelay")?.number()?;
    let each = a.param("perflagdelay")?.number()?;
    let mask = mask_value(a.param("mask")?).filter(|&m| m != 0)?;
    let set = flags[1..].iter().fold(0, |all, f| all | f & mask);
    let most = i32::from(each as i16) * set.count_ones() as i32;
    let random = actions.get(1).is_some_and(|a| a.keyword == "RANDOMIZE");
    let more = match random {
        true if most > 1 => rand() % most,
        true => 0,
        false => most,
    };
    Some(i32::from((i32::from(base as i16) + more) as i16))
}

/// `0x4d9be5..0x4d9c35`: never the whole of the delay; without a draw where there is no choice.
fn drawn_delay(most: i32, rand: &mut crate::combat::CrtRand) -> i32 {
    if most < 2 {
        0
    } else {
        rand.rand() as i32 % most
    }
}

/// A parsed CHECKFLAG condition (civ2.bak parse 0x4d6200…0x4d68e7, test
/// 0x574cf6…0x574e47).
struct FlagTest {
    mask: u32,
    on: bool,
    /// Matches needed: `Threshold`/`Count` (default 1), at least 1 and at
    /// most the number of flags in the mask. `Count` behaves exactly like
    /// `Threshold` (a minimum): the original's equality test falls through
    /// to the `>=` test on a miss.
    need: u32,
}

impl FlagTest {
    fn of(t: &tot_kit::Command) -> Option<FlagTest> {
        let mask = match (t.param("mask"), t.param("flag").and_then(|v| v.number())) {
            (Some(m), _) => mask_value(m)?,
            (None, Some(n)) if (0..32).contains(&n) => 1u32 << n,
            _ => return None,
        };
        let on = state_on(t.param("state")).unwrap_or(false);
        let n = t
            .param("threshold")
            .or(t.param("count"))
            .and_then(|v| v.number())
            .unwrap_or(1)
            .max(1) as u32;
        Some(FlagTest {
            mask,
            on,
            need: n.min(mask.count_ones()),
        })
    }

    fn passes(&self, word: u32) -> bool {
        let hits = (word & self.mask).count_ones();
        let matched = if self.on {
            hits
        } else {
            self.mask.count_ones() - hits
        };
        matched >= self.need
    }
}

/// UNITKILLED's options (`0x4d3333`, `tools/event_options_check.py`). `Defender Only`: not when the
/// unit died in its own turn. `Map=`: on that map only, a number beyond the last map meaning the
/// last. CITYTAKEN's `UnitType=Spy` needs nothing: the original tests
/// it on the first event of the file alone, and no installed file has it there.
fn options_met(t: &tot_kit::Command, ctx: &Ctx, last_map: i32) -> bool {
    if !t.keyword.eq_ignore_ascii_case("UNITKILLED") {
        return true;
    }
    let own_turn = ctx.mover.is_some() && ctx.mover == ctx.defender;
    // `0x4d3353`: without `Map=` every battle counts.
    let map = t.param("map").and_then(|v| v.number());
    let here = map.is_none_or(|map| map.clamp(0, last_map.max(0)) == ctx.map);
    !(own_turn && t.has_word("Defender Only")) && here
}

/// Party and turn conditions of one trigger (half). `justonce`: the event
/// carries JUSTONCE (TURN's turn-22/42 catch-up needs it).
fn trigger_matches(
    t: &tot_kit::Command,
    ctx: &Ctx,
    roll: &mut dyn FnMut(i32) -> bool,
    justonce: bool,
) -> bool {
    if !matches(word_of(t.param("unit")), ANY_UNIT, ctx.unit.as_deref())
        || !matches(
            word_of(t.param("attacker")),
            ANY_CIV,
            ctx.attacker.as_deref(),
        )
        || !matches(
            word_of(t.param("defender")),
            ANY_CIV,
            ctx.defender.as_deref(),
        )
        || !matches(word_of(t.param("talker")), ANY_CIV, ctx.talker.as_deref())
        || !matches(
            word_of(t.param("listener")),
            ANY_CIV,
            ctx.listener.as_deref(),
        )
        // A TURN trigger has no city: the original's parser passes over the line
        // (`tools/negotiator_check.py`; the Roman Civil Wars has two).
        || (!t.keyword.eq_ignore_ascii_case("TURN")
            && !matches(word_of(t.param("city")), ANY_CITY, ctx.city.as_deref()))
    {
        return false;
    }
    // `0x5748d0`: the size a file does not number is any.
    if t.keyword.eq_ignore_ascii_case(ARRIVAL) {
        let size = t.param("size").and_then(|v| v.number());
        return matches(word_of(t.param("race")), ANY_CIV, ctx.attacker.as_deref())
            && size.is_none_or(|n| ctx.size == Some(n));
    }
    // `0x574aeb` (`tools/bribe_check.py`).
    if t.keyword.eq_ignore_ascii_case("BRIBEUNIT") {
        return t.param("unittype").and_then(|v| v.number()) == ctx.unit_type
            && matches(word_of(t.param("who")), ANY_CIV, ctx.attacker.as_deref())
            && matches(word_of(t.param("whom")), ANY_CIV, ctx.defender.as_deref());
    }
    if t.keyword.eq_ignore_ascii_case("RANDOMTURN") {
        let denom = t.param("denominator").and_then(|v| v.number()).unwrap_or(2);
        if !roll(denom) {
            return false;
        }
    }
    if t.keyword.eq_ignore_ascii_case("TURN") {
        // civ2.bak 0x4d2df7: `turn=Every` is stored as -1.
        let every = word_of(t.param("turn")).is_some_and(|w| w.eq_ignore_ascii_case("every"));
        let n = if every {
            Some(-1)
        } else {
            t.param("turn").and_then(|v| v.number())
        };
        let (Some(n), Some(turn)) = (n, ctx.turn) else {
            return false;
        };
        return turn_fires(n, turn, t.has_word("CONTINUOUS"), justonce);
    }
    // TURNINTERVAL (civ2.bak 0x4d2efa): `turn % interval == 0`, and every
    // turn when the interval is 0. Macro.txt counts from the last
    // activation; the original does not.
    if t.keyword.eq_ignore_ascii_case("TURNINTERVAL") {
        let Some(i) = t.param("interval").and_then(|v| v.number()) else {
            return false;
        };
        if i != 0 && ctx.turn.is_none_or(|turn| turn % i != 0) {
            return false;
        }
    }
    true
}

/// TURN's test (civ2.bak 0x4d2df7), for an unspent event at turn start:
/// - `n == -1` (Every) or `n == turn` fires;
/// - on turns 22 and 42 an earlier-turn JUSTONCE event fires too (a
///   catch-up for one-shot events that never ran);
/// - `Continuous` fires on every turn after `n`.
pub fn turn_fires(n: i32, turn: i32, continuous: bool, justonce: bool) -> bool {
    n == -1 || n == turn || (n < turn && ((justonce && (turn == 22 || turn == 42)) || continuous))
}

/// RANDOMTURN's roll (civ2.bak 0x4d2fa6): `rand() % n + 1 == n` with the
/// CRT `rand()` (0x5b11d0), drawn only when `n > 1`; `n == 1` always fires
/// and `n < 1` never does.
pub fn random_turn_roll(n: i32, rand: &mut dyn FnMut() -> u32) -> bool {
    if n > 1 {
        (rand() as i32) % n + 1 == n
    } else {
        n == 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_run_together_come_apart_and_keep_what_has_happened() {
        let event = |turn: u32, end: &str| {
            format!("@IF\nTURN\nturn={turn}\n@THEN\nJUSTONCE\nTEXT\nTurn {turn}\nENDTEXT\n{end}\n")
        };
        let end = "@ENDIF";
        // Two with the same trigger, then the two run together, then one more.
        let text =
            event(1, end) + &event(1, end) + &event(2, "@ENDI") + &event(3, end) + &event(4, end);
        let read = |t: &str| {
            (
                tot_kit::parse_events(t).unwrap(),
                tot_kit::parse_events_apart(t).unwrap(),
            )
        };
        let (first, apart) = read(&text);
        assert_eq!((first.events.len(), apart.events.len()), (4, 5));
        let mut e = EventEngine::new(first).with_apart(Some(apart.clone()));
        assert!(e.has_apart());
        e.fired = [1, 3].into();
        e.active[3] = [true, false];
        e.pending = vec![(3, 5, Ctx::default())];
        e.read_apart().unwrap();
        assert_eq!((&e.file, &e.fired), (&apart, &HashSet::from([1, 4])));
        let mut active = [[false; 2]; 5];
        active[4] = [true, false];
        assert_eq!(e.active, active);
        assert_eq!((e.pending[0].0, e.has_apart()), (4, false));
        assert!(e.read_apart().is_err());
        // One reading: nothing to ask for.
        let (first, apart) = read(&(event(1, end) + &event(2, end)));
        assert!(!EventEngine::new(first).with_apart(Some(apart)).has_apart());
    }

    /// The original's reading takes over when the game begins: what the events of SCENARIOLOADED have done stays theirs,
    /// though others stand before them now.
    #[test]
    fn the_originals_reading_takes_over_at_the_start() {
        // The list without its end swallows the event behind it in the older readings.
        let text = "@INITFLAG\n@IF\nTURN\nturn=9\n@THEN\nCREATEUNIT\nunit=A\nowner=B\nveteran=no\nhomecity=none\n\
            locations\n10,10 ;a town\n@ENDIF\n\n;\n;\n;\n;\n;\n;\n;\n\
            @IF\nTURN\nturn=5\n@THEN\nCHANGEMONEY\nreceiver=B\namount=7\n@ENDIF\n\n\
            @IF\nTURN\nturn=6\n@THEN\nCREATEUNIT\nunit=A\nowner=B\nveteran=no\nhomecity=none\n\
            locations\n12,12\nendlocations\n@ENDIF\n\n\
            @IF\nSCENARIOLOADED\n@THEN\nTEXT\nhello\nENDTEXT\nJUSTONCE\n@ENDIF\n\n\
            @IF\nSCENARIOLOADED\n@THEN\nDELAY\ndelay=3\nTEXT\nlater\nENDTEXT\n@ENDIF\n";
        let first = tot_kit::parse_events(text).unwrap();
        let original = tot_kit::parse_events_as_original(text).unwrap();
        assert_eq!((first.events.len(), original.events.len()), (3, 5));
        let engine = || EventEngine::new(first.clone()).with_original(Some(original.clone()));
        let mut e = engine();
        assert!(e.has_original() && e.events_in_a_new_game() == 5);
        e.fire("SCENARIOLOADED", &Ctx::default());
        e.read_as_original().unwrap();
        assert_eq!(e.file, original);
        assert_eq!((e.fired.clone(), e.pending[0].0), (HashSet::from([3]), 4));
        assert!(e.init_flags && e.fire("SCENARIOLOADED", &Ctx::default()).is_empty());
        assert!(e.read_as_original().is_err());
        // Anything else can not have happened by then.
        let mut e = engine();
        e.fired.insert(0);
        assert!(e.read_as_original().is_err());
        // Where every event stands in its place it stays there.
        let mut alike = original.clone();
        alike.events[2].actions.clear();
        let mut e = EventEngine::new(original.clone()).with_original(Some(alike));
        e.fired.insert(2);
        e.read_as_original().unwrap();
        assert!(e.fired.contains(&2));
        // One reading is no choice.
        assert!(!EventEngine::new(original.clone())
            .with_original(Some(original))
            .has_original());
    }

    #[test]
    fn original_futuretech_value_and_random_half_must_both_match() {
        // Same 160 contexts as original-victory.json: native 0x4d306f
        // and 0x575cbe, with futuretech=5 and no technology= parameter.
        for receiver in std::iter::once(None).chain((1..8).map(Some)) {
            for count in [0, 4, 5, 6, 255] {
                for alive in [false, true] {
                    for random in [false, true] {
                        let name = receiver.map_or("Anybody".into(), |c| format!("Civ{c}"));
                        let mut ev = EventEngine::new(
                            tot_kit::parse_events(&format!(
                                "@IF\nRECEIVEDTECHNOLOGY\nreceiver={name}\nfuturetech=5\n\
                             @AND\nRANDOMTURN\ndenominator=3\n@THEN\nTEXT\nWon.\nENDTEXT\n\
                             ENDGAME\nendscreens=yes\nPLAYAVIFILE\nScene6.avi\n@ENDIF\n"
                            ))
                            .unwrap(),
                        );
                        ev.civ_names = std::array::from_fn(|c| format!("Civ{c}"));
                        let civ = receiver.unwrap_or(3);
                        let mut rolls = Vec::new();
                        let effects = ev.turn_start(
                            &Ctx::default(),
                            &mut |n| {
                                rolls.push(n);
                                random
                            },
                            &|c, a| alive && c == civ && a == usize::MAX,
                            &|c| if c == civ { count } else { 0 },
                        );
                        assert_eq!(rolls, [3]);
                        if alive && count == 5 && random {
                            assert!(
                                matches!(&effects[..], [Effect::PlayVideo(f), Effect::Text { text, .. }, Effect::EndGame { endscreens: true }] if f == "Scene6.avi" && text == "Won.")
                            );
                            assert_eq!(ev.log.len(), 3);
                        } else {
                            assert!(effects.is_empty(), "{receiver:?}/{count}/{alive}/{random}");
                            assert!(ev.log.is_empty());
                        }
                    }
                }
            }
        }
        let mut ev = EventEngine::new(
            tot_kit::parse_events(
                "@IF\nRECEIVEDTECHNOLOGY\nreceiver=Anybody\nfuturetech=5\n@AND\n\
             RANDOMTURN\ndenominator=3\n@THEN\nENDGAME\nendscreens=no\n@ENDIF\n",
            )
            .unwrap(),
        );
        ev.civ_names[1] = "Civ1".into();
        let knows = |c, a| c == 1 && a == usize::MAX;
        assert!(ev
            .turn_start(&Ctx::default(), &mut |_| true, &knows, &|_| 4)
            .is_empty());
        assert!(
            ev.turn_start(&Ctx::default(), &mut |_| false, &knows, &|_| 5)
                .is_empty(),
            "previous turn's random activation must lapse"
        );
        assert_eq!(
            ev.turn_start(&Ctx::default(), &mut |_| true, &knows, &|_| 5),
            [Effect::EndGame { endscreens: false }]
        );
    }
    use tot_kit::parse_events;

    /// Every name and wildcard as the original's own parser and evaluators
    /// take them (`tools/event_words_check.py`, evidence §Words of an event file).
    #[test]
    fn native_event_words_vectors() {
        let civs = [
            "Raiders",
            "Reds",
            "Blues",
            "Greens",
            "Old Golds",
            "Whites",
            "Blacks",
            "Greys",
        ];
        let cities = ["Reds Town", "Anybody", "Anyunit", "Old Harbour"];
        let units: Vec<String> = (0..80)
            .map(|i| match i {
                12 => "Anybody".into(),
                41 => "Unit 7".into(),
                _ => format!("Unit {i}"),
            })
            .collect();
        let unit_names: Vec<&str> = units.iter().map(String::as_str).collect();
        let civ = |name: &str| {
            civs.iter()
                .position(|c| c.eq_ignore_ascii_case(name.trim()))
        };
        let playing = |name: &str| civ(name).filter(|&c| c > 0);
        let engine = |text: &str| {
            let mut e = EventEngine::new(parse_events(&text.replace('|', "\n")).unwrap());
            e.civ_names = civs.map(String::from);
            e
        };
        let (mut triggers, mut actions, mut acting) = (0, 0, 0);
        let vectors = include_str!("../../../docs/evidence/event-words-vectors.txt");
        for line in vectors.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = line.split('\t').collect();
            let n = |i: usize| f[i].parse::<usize>().unwrap();
            let want: Vec<Vec<i32>> = f[f.len() - 1]
                .split(' ')
                .filter(|w| *w != "-")
                .map(|w| w.split(':').map(|x| x.parse().unwrap()).collect())
                .collect();
            acting += usize::from(!want.is_empty());
            match f[0] {
                "T" => {
                    triggers += 1;
                    let (attacker, defender) = (Some(civs[n(2)].into()), Some(civs[n(3)].into()));
                    let mut ctx = Ctx::default();
                    match f[1] {
                        "UNITKILLED" => {
                            ctx.unit = unit_word(&unit_names, n(4));
                            (ctx.attacker, ctx.defender) = (attacker, defender);
                        }
                        "CITYTAKEN" => {
                            ctx.city = Some(cities[n(5)].into());
                            (ctx.attacker, ctx.defender) = (attacker, defender);
                        }
                        "NEGOTIATION" => (ctx.talker, ctx.listener) = (attacker, defender),
                        _ => {}
                    }
                    let mut e = engine(f[8]);
                    // Each event pays its own number to the defender.
                    let effects = match f[1] {
                        "RECEIVEDTECHNOLOGY" => {
                            e.received_technology(&ctx, &|c, _| (n(6) & n(7)) >> c & 1 != 0, &|_| 0)
                        }
                        "CHECKFLAG" => {
                            e.flags = std::array::from_fn(|c| (n(6) as u32 >> c & 1) << 3);
                            e.check_flags(&ctx, &|_, _| false)
                        }
                        trigger => e.fire(trigger, &ctx),
                    };
                    // The original's NEGOTIATION ends at the first event that acts
                    // (0x4d38be); no play of ours asks this trigger yet.
                    let first = if f[1] == "NEGOTIATION" {
                        1
                    } else {
                        effects.len()
                    };
                    let got: Vec<(i32, Option<usize>)> = effects
                        .iter()
                        .take(first)
                        .map(|e| match e {
                            Effect::ChangeMoney { receiver, amount } => (amount - 1, civ(receiver)),
                            e => panic!("{e:?}"),
                        })
                        .collect();
                    // NEGOTIATION keeps the parties of the file, CHECKFLAG has no defender.
                    let party = !matches!(f[1], "NEGOTIATION" | "CHECKFLAG");
                    let want: Vec<(i32, Option<usize>)> = want
                        .iter()
                        .map(|w| (w[0], usize::try_from(w[2]).ok().filter(|_| party)))
                        .collect();
                    assert_eq!(got, want, "{line}");
                }
                "A" => {
                    actions += 1;
                    let ctx = Ctx {
                        unit: Some("Unit 3".into()),
                        attacker: Some(civs[n(2)].into()),
                        defender: Some(civs[n(3)].into()),
                        ..Default::default()
                    };
                    let mut e = engine(f[4]);
                    let effects = e.fire("UNITKILLED", &ctx);
                    let mut got: Vec<Vec<i32>> = (0..8)
                        .filter(|&c| e.flags[c] != 0)
                        .map(|c| vec![c as i32])
                        .collect();
                    // A name nobody bears, and the barbarians in all but CREATEUNIT, are
                    // dropped by `apply_effect` as by the handlers' own range test.
                    got.extend(effects.iter().filter_map(|e| {
                        Some(match e {
                            Effect::ChangeMoney { receiver, .. }
                            | Effect::GiveTechnology { receiver, .. } => {
                                vec![playing(receiver)? as i32]
                            }
                            Effect::TakeTechnology { whom, .. } => vec![playing(whom)? as i32],
                            Effect::MakeAggression { who, whom } => {
                                vec![playing(who)? as i32, playing(whom)? as i32]
                            }
                            Effect::CreateUnit {
                                owner, unit_name, ..
                            } => {
                                let unit = unit_names
                                    .iter()
                                    .position(|u| u.eq_ignore_ascii_case(unit_name.trim()));
                                // ANYUNIT: the original goes on with type -2.
                                vec![civ(owner)? as i32, unit.map_or(-2, |u| u as i32)]
                            }
                            e => panic!("{e:?}"),
                        })
                    }));
                    assert_eq!(got, want, "{line}");
                }
                other => panic!("{other}"),
            }
        }
        assert!(
            triggers >= 1300 && actions >= 1700 && acting >= 1400,
            "{triggers} {actions} {acting}"
        );
    }

    fn start(eng: &mut EventEngine, ctx: &Ctx, roll: &mut dyn FnMut(i32) -> bool) -> Vec<Effect> {
        eng.turn_start(ctx, roll, &|_, _| false, &|_| 0)
    }

    fn fallrome_events() -> Option<EventFile> {
        let p = std::env::var_os("CIVTOT_HOME")?;
        let src =
            std::fs::read_to_string(std::path::Path::new(&p).join("Scenario/FallRome/Events.txt"))
                .ok()?;
        parse_events(&src).ok()
    }

    #[test]
    fn scenario_loaded_fires_track_only() {
        let f =
            parse_events("@IF\nSCENARIOLOADED\n@THEN\nPLAYCDTRACK\n11\nDONTPLAYWONDERS\n@ENDIF")
                .unwrap();
        let mut eng = EventEngine::new(f);
        let eff = eng.fire("SCENARIOLOADED", &Ctx::default());
        assert_eq!(eff, vec![Effect::PlayTrack(11), Effect::DontPlayWonders]);
    }

    #[test]
    fn theodoric_killed_creates_successor_once() {
        let Some(f) = fallrome_events() else {
            eprintln!("skipping: no FallRome Events.txt");
            return;
        };
        let mut eng = EventEngine::new(f);
        let ctx = Ctx {
            unit: Some("Theodoric I".into()),
            attacker: Some("Huns".into()),
            defender: Some("Visigoths".into()),
            ..Default::default()
        };
        let eff = eng.fire("UNITKILLED", &ctx);
        let creates: Vec<_> = eff
            .iter()
            .filter(|e| matches!(e, Effect::CreateUnit { .. }))
            .collect();
        // ONE create (Macro.txt: first valid location, the rest are
        // fallbacks) of one veteran Theodoric II, six candidate tiles.
        assert_eq!(creates.len(), 1, "{creates:?}");
        match creates[0] {
            Effect::CreateUnit {
                unit_name,
                owner,
                veteran,
                count,
                locations,
                randomize,
                in_capital,
                ..
            } => {
                assert!(!randomize && !in_capital);
                assert_eq!(
                    (unit_name.as_str(), owner.as_str()),
                    ("Theodoric II", "Visigoths")
                );
                assert!(*veteran);
                assert_eq!(*count, 1);
                assert_eq!(locations.len(), 6);
                assert_eq!(locations[0], (24, 60));
            }
            _ => unreachable!(),
        }
        assert!(eff
            .iter()
            .any(|e| matches!(e, Effect::Text { text, audience: Audience::Everyone } if text.contains("Theodoric II"))));
        // JUSTONCE: a second kill of the same king does not re-fire
        let again = eng.fire("UNITKILLED", &ctx);
        assert!(again.is_empty(), "JUSTONCE latch held");
    }

    /// Macro.txt: `No Broadcast` (first line of the block, space required)
    /// limits the box to the triggering civilization ("who").
    #[test]
    fn no_broadcast_text_goes_to_the_triggering_civ_only() {
        let f = parse_events(
            "@IF\nCITYTAKEN\ncity=Roma\nattacker=ANYBODY\ndefender=ANYBODY\n@THEN\nTEXT\nNo Broadcast\nRoma falls!\nENDTEXT\n@ENDIF\n\
             @IF\nTURN\nturn=3\n@THEN\nTEXT\nno broadcast\nquiet\nENDTEXT\nTEXT\nloud\nENDTEXT\n@ENDIF",
        )
        .unwrap();
        let mut eng = EventEngine::new(f);
        let ctx = Ctx {
            city: Some("Roma".into()),
            attacker: Some("Huns".into()),
            defender: Some("Romans".into()),
            ..Default::default()
        };
        let eff = eng.fire("CITYTAKEN", &ctx);
        assert_eq!(
            eff,
            vec![Effect::Text {
                text: "Roma falls!".into(),
                audience: Audience::Triggering(Some("Huns".into())),
            }]
        );
        let turn = Ctx {
            turn: Some(3),
            ..Default::default()
        };
        eng.fire("TURN", &turn);
        assert_eq!(eng.log.len(), 3);
        assert!(eng.log[0].shown_to("huns") && !eng.log[0].shown_to("Romans"));
        // No triggering civilization: a restricted box reaches nobody.
        assert_eq!(eng.log[1].text, "quiet");
        assert!(!eng.log[1].shown_to("Huns"));
        assert!(eng.log[2].shown_to("Romans"));
    }

    #[test]
    fn exact_and_anybody_matching() {
        let f = parse_events(
            "@IF\nUNITKILLED\nunit=Theodoric I\ndefender=west romans\nattacker=ANYBODY\n@THEN\nTEXT\nhit\nENDTEXT\n@ENDIF",
        )
        .unwrap();
        let mut eng = EventEngine::new(f);
        let ctx = Ctx {
            unit: Some("Theodoric I".into()),
            attacker: Some("Francs".into()),
            defender: Some("West Romans".into()),
            ..Default::default()
        };
        assert!(
            !eng.fire("UNITKILLED", &ctx).is_empty(),
            "exact (any case) + ANYBODY"
        );
        for unit in ["Theodoric II", "Theodoric"] {
            let wrong = Ctx {
                unit: Some(unit.into()),
                ..ctx.clone()
            };
            assert!(
                eng.fire("UNITKILLED", &wrong).is_empty(),
                "{unit} is not Theodoric I"
            );
        }
        let wrong = Ctx {
            defender: Some("West".into()),
            ..ctx
        };
        assert!(eng.fire("UNITKILLED", &wrong).is_empty(), "no prefix match");
    }

    #[test]
    fn receivers_and_trigger_parties_resolve() {
        let Some(f) = fallrome_events() else {
            eprintln!("skipping: no FallRome Events.txt");
            return;
        };
        let mut eng = EventEngine::new(f);
        // Theodoric II's death: CREATEUNIT owner=TRIGGERDEFENDER
        let ctx = Ctx {
            unit: Some("Theodoric II".into()),
            attacker: Some("Huns".into()),
            defender: Some("Visigoths".into()),
            ..Default::default()
        };
        let eff = eng.fire("UNITKILLED", &ctx);
        assert!(
            eff.iter()
                .any(|e| matches!(e, Effect::CreateUnit { unit_name, owner, .. }
                if unit_name == "Barbarian King" && owner == "Visigoths")),
            "{eff:?}"
        );
        // Tyras taken from the Huns: GIVETECHNOLOGY receiver=TRIGGERATTACKER
        // technology=99 (it never fired under the old `tech=` key)
        let ctx = Ctx {
            attacker: Some("Byzantines".into()),
            defender: Some("Huns".into()),
            city: Some("Tyras".into()),
            ..Default::default()
        };
        let other = Ctx {
            city: Some("Olbia".into()),
            ..ctx.clone()
        };
        assert!(
            !eng.fire("CITYTAKEN", &other)
                .iter()
                .any(|e| matches!(e, Effect::GiveTechnology { .. })),
            "city= must match: Olbia is not Tyras"
        );
        let eff = eng.fire("CITYTAKEN", &ctx);
        assert!(
            eff.contains(&Effect::GiveTechnology {
                receiver: "Byzantines".into(),
                technology: 99
            }),
            "{eff:?}"
        );
        // Merchant ransacked by the Anglo-Saxons: CHANGEMONEY receiver
        let ctx = Ctx {
            unit: Some("Merchant".into()),
            attacker: Some("Anglo-Saxons".into()),
            defender: Some("West Romans".into()),
            ..Default::default()
        };
        let eff = eng.fire("UNITKILLED", &ctx);
        assert!(eff.contains(&Effect::ChangeMoney {
            receiver: "Anglo-Saxons".into(),
            amount: 50
        }));
    }

    fn flag_engine(body: &str) -> EventEngine {
        let mut eng = EventEngine::new(parse_events(body).unwrap());
        eng.civ_names = std::array::from_fn(|c| {
            ["Barbarians", "Gauls", "Romans", "Egyptians", "", "", "", ""][c].to_string()
        });
        eng
    }

    fn money(effects: &[Effect]) -> Vec<(String, i32)> {
        effects
            .iter()
            .filter_map(|e| match e {
                Effect::ChangeMoney { receiver, amount } => Some((receiver.clone(), *amount)),
                _ => None,
            })
            .collect()
    }

    fn taken(attacker: &str, city: &str) -> Ctx {
        Ctx {
            attacker: Some(attacker.into()),
            defender: Some("Romans".into()),
            city: Some(city.into()),
            ..Default::default()
        }
    }

    const FLAGS: &str = "@BEGINEVENTS\n@INITFLAG\n\
        @IF\nCITYTAKEN\ncity=A\nattacker=Gauls\n@THEN\nFLAG\ncontinuous\nflag=1\nWho=Gauls\nstate=on\n@ENDIF\n\
        @IF\nCITYTAKEN\ncity=B\nattacker=Gauls\n@THEN\nFLAG\nflag=2\nWho=TriggerAttacker\nstate=on\n@ENDIF\n\
        @IF\nCITYTAKEN\ncity=C\nattacker=Gauls\n@THEN\nFLAG\ncontinuous\nflag=1\nWho=Gauls\nstate=off\n@ENDIF\n\
        @IF\nCheckflag\nWho=Gauls\nMask=0b0110\nThreshold=2\nState=On\n@THEN\nCHANGEMONEY\nreceiver=TriggerAttacker\namount=5\n@ENDIF\n\
        @IF\nCheckflag\nWho=Gauls\nflag=1\nState=On\n@THEN\nCHANGEMONEY\nreceiver=Gauls\namount=1\n@ENDIF\n\
        @ENDEVENTS\n";

    #[test]
    fn checkflag_runs_at_turn_start_and_non_continuous_flags_decay() {
        let mut eng = flag_engine(FLAGS);
        let turn = Ctx {
            turn: Some(1),
            ..Default::default()
        };
        let mut no = |_| false;
        eng.fire("CITYTAKEN", &taken("Gauls", "A"));
        eng.fire("CITYTAKEN", &taken("Gauls", "B"));
        assert_eq!(eng.flags[1], 0b110);
        assert_eq!(eng.continuous, 0b010);
        // Checked only at turn start, as the trigger civ (who=Gauls).
        assert_eq!(
            money(&start(&mut eng, &turn, &mut no)),
            [("Gauls".to_string(), 5), ("Gauls".to_string(), 1)]
        );
        // flag 2 was not continuous: it lapsed after that pass.
        assert_eq!(eng.flags[1], 0b010);
        assert_eq!(
            money(&start(&mut eng, &turn, &mut no)),
            [("Gauls".to_string(), 1)]
        );
        // Clearing a continuous flag drops it from the continuous word.
        eng.fire("CITYTAKEN", &taken("Gauls", "C"));
        assert_eq!((eng.flags[1], eng.continuous), (0, 0));
        assert!(money(&start(&mut eng, &turn, &mut no)).is_empty());
    }

    #[test]
    fn flags_need_initflag() {
        let mut eng = flag_engine(&FLAGS.replace("@INITFLAG\n", ""));
        eng.fire("CITYTAKEN", &taken("Gauls", "A"));
        assert_eq!(eng.flags, [0; 8]);
        let mut no = |_| false;
        assert!(start(&mut eng, &Ctx::default(), &mut no).is_empty());
    }

    #[test]
    fn somebody_everybody_and_count() {
        let mut eng = flag_engine(
            "@INITFLAG\n\
             @IF\nCHECKFLAG\nwho=Somebody\nmask=0b11\ncount=2\nstate=on\n@THEN\nCHANGEMONEY\nreceiver=TriggerAttacker\namount=1\n@ENDIF\n\
             @IF\nCHECKFLAG\nwho=Everybody\nmask=0b11\nthreshold=2\nstate=on\n@THEN\nCHANGEMONEY\nreceiver=Romans\namount=2\n@ENDIF\n\
             @IF\nCHECKFLAG\nwho=Barbarians\nflag=0\nstate=on\n@THEN\nCHANGEMONEY\nreceiver=Romans\namount=3\n@ENDIF\n\
             @IF\nCHECKFLAG\nwho=Romans\nmask=0b11\nthreshold=9\nstate=off\n@THEN\nCHANGEMONEY\nreceiver=Romans\namount=4\n@ENDIF\n",
        );
        eng.flags = [0b11, 0b11, 0b01, 0b10, 0, 0, 0, 0];
        let mut no = |_| false;
        let got = money(&start(&mut eng, &Ctx::default(), &mut no));
        // SOMEBODY: once per matching civ (Gauls only — Count acts as a
        // minimum and the barbarians never count); EVERYBODY: Romans'
        // and Egyptians' words OR to 0b11. who=Barbarians never fires.
        // Romans: threshold 9 clamps to 2 flags, not both off.
        assert_eq!(got, [("Gauls".to_string(), 1), ("Romans".to_string(), 2)]);
        assert_eq!(eng.flags, [0; 8], "nothing continuous");
    }

    #[test]
    fn and_events_need_both_halves_since_the_last_turn_start() {
        let mut eng = flag_engine(
            "@INITFLAG\n\
             @IF\nCHECKFLAG\nwho=Gauls\nflag=0\nstate=on\n@AND\nRANDOMTURN\ndenominator=3\n@THEN\nCHANGEMONEY\nreceiver=Gauls\namount=1\n@ENDIF\n\
             @IF\nCITYTAKEN\ncity=A\nattacker=Gauls\n@AND\nUNITKILLED\nunit=Hero\n@THEN\nJUSTONCE\nCHANGEMONEY\nreceiver=Gauls\namount=2\n@ENDIF\n",
        );
        let ctx = Ctx::default();
        // Roll succeeds, flag off: nothing.
        assert!(start(&mut eng, &ctx, &mut |_| true).is_empty());
        // Flag on, roll fails: nothing.
        eng.flags[1] = 1;
        assert!(start(&mut eng, &ctx, &mut |_| false).is_empty());
        // Both in the same turn start: RANDOMTURN runs first, CHECKFLAG passes.
        eng.flags[1] = 1;
        assert_eq!(money(&start(&mut eng, &ctx, &mut |_| true)).len(), 1);
        // Capture then kill in one turn: once (JUSTONCE).
        assert!(money(&eng.fire("CITYTAKEN", &taken("Gauls", "A"))).is_empty());
        let kill = Ctx {
            unit: Some("Hero".into()),
            ..Default::default()
        };
        assert_eq!(
            money(&eng.fire("UNITKILLED", &kill)),
            [("Gauls".to_string(), 2)]
        );
        assert!(eng.fire("UNITKILLED", &kill).is_empty());
        // Halves activated in different turns do not combine, unless the
        // earlier half is Continuous.
        for (continuous, expect) in [("", 0), ("Continuous\n", 1)] {
            let mut eng = flag_engine(&format!(
                "@IF\nCITYTAKEN\ncity=A\n{continuous}@AND\nUNITKILLED\nunit=Hero\n@THEN\n\
                 CHANGEMONEY\nreceiver=Gauls\namount=2\n@ENDIF\n"
            ));
            eng.fire("CITYTAKEN", &taken("Gauls", "A"));
            start(&mut eng, &ctx, &mut |_| false);
            assert_eq!(money(&eng.fire("UNITKILLED", &kill)).len(), expect);
        }
    }

    #[test]
    fn delay_counts_turn_starts_with_the_captured_context() {
        let mut eng = flag_engine(
            "@IF\nCITYTAKEN\ncity=A\n@THEN\nJUSTONCE\nDELAY\ndelay=2\n\
             CHANGEMONEY\nreceiver=TriggerAttacker\namount=9\n@ENDIF\n\
             @IF\nUNITKILLED\nunit=Hero\n@THEN\nDELAY\ndelay=1\nCHANGEMONEY\nreceiver=Romans\namount=1\n@ENDIF\n",
        );
        let mut no = |_| false;
        assert!(eng.fire("CITYTAKEN", &taken("Gauls", "A")).is_empty());
        assert!(eng.fire("CITYTAKEN", &taken("Egyptians", "A")).is_empty());
        assert_eq!(eng.pending.len(), 1, "JUSTONCE latches before the delay");
        let kill = Ctx {
            unit: Some("Hero".into()),
            ..Default::default()
        };
        eng.fire("UNITKILLED", &kill);
        eng.fire("UNITKILLED", &kill);
        let ctx = Ctx::default();
        // One turn start: the two delay=1 timers run.
        assert_eq!(money(&start(&mut eng, &ctx, &mut no)).len(), 2);
        // The second: the delay=2 one, as the capturing Gauls.
        assert_eq!(
            money(&start(&mut eng, &ctx, &mut no)),
            [("Gauls".to_string(), 9)]
        );
        assert!(eng.pending.is_empty());
        assert!(start(&mut eng, &ctx, &mut no).is_empty());
    }

    /// `tools/event_rules_check.py`: who gets the gold of a CHECKFLAG with an advance, and how long a random DELAY waits.
    #[test]
    fn native_event_rules_vectors() {
        let civs = [
            "Raiders",
            "Reds",
            "Blues",
            "Greens",
            "Old Golds",
            "Whites",
            "Blacks",
            "Greys",
        ];
        let (mut flags, mut acted, mut delays) = (0, 0, 0);
        let vectors = include_str!("../../../docs/evidence/event-rules-vectors.txt");
        for line in vectors.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = line.split('\t').collect();
            if f[0] == "D" {
                let n = |i: usize| f[i].parse::<u32>().unwrap();
                // The word behind the line has no effect in the original; no scenario writes it so.
                if n(2) == 1 {
                    let mut rand = crate::combat::CrtRand::new(n(3));
                    assert_eq!(drawn_delay(n(1) as i32, &mut rand), n(4) as i32, "{line}");
                    // No choice, no draw.
                    assert_eq!(rand.draws(), u64::from(n(1) > 1), "{line}");
                    delays += 1;
                }
                continue;
            }
            let known: std::collections::BTreeMap<usize, u8> = f[2]
                .split(',')
                .map(|w| w.split_once(':').unwrap())
                .map(|(a, m)| (a.parse().unwrap(), m.parse().unwrap()))
                .collect();
            let text = f[3].replace('|', "\n");
            let mut e = EventEngine::new(parse_events(&text).unwrap());
            e.civ_names = civs.map(String::from);
            for (flag, word) in e.flags.iter_mut().zip(f[1].split(',')) {
                *flag = word.parse().unwrap();
            }
            let knows = |c: usize, a: usize| known[&a] >> c & 1 != 0;
            // In an older game an event that names an advance never happens.
            let named = |e: &tot_kit::Event| e.trigger.param("technology").is_some();
            assert_eq!(e.has_rules_left_out(), e.file.events.iter().any(named));
            let before: Vec<i32> = e
                .clone()
                .check_flags(&Ctx::default(), &knows)
                .iter()
                .map(|effect| match effect {
                    Effect::ChangeMoney { amount, .. } => amount - 1,
                    other => panic!("{other:?}"),
                })
                .collect();
            assert!(before.iter().all(|&k| !named(&e.file.events[k as usize])));
            e.keep_all_rules(0);
            let paid: Vec<(i32, Option<usize>)> = e
                .check_flags(&Ctx::default(), &knows)
                .into_iter()
                .map(|effect| match effect {
                    Effect::ChangeMoney { receiver, amount } => {
                        let to = |c: &&str| c.eq_ignore_ascii_case(&receiver);
                        (amount - 1, civs.iter().position(to))
                    }
                    other => panic!("{other:?}"),
                })
                .collect();
            let native = f[4].split(' ').filter(|w| *w != "-").map(|w| {
                let (event, civ) = w.split_once(':').unwrap();
                let civ = civ.parse::<i32>().unwrap();
                (event.parse().unwrap(), usize::try_from(civ).ok())
            });
            let native: Vec<(i32, Option<usize>)> = native.collect();
            assert_eq!(paid, native, "{line}");
            assert!(before.len() <= paid.len());
            flags += 1;
            acted += paid.len();
        }
        assert_eq!((flags, acted), (1500, 3864));
        assert!(delays > 250, "{delays}");
    }

    /// `tools/event_ways_check.py`: what TRANSPORT makes of a type's links, and how long the actions behind a DELAYPERFLAG
    /// wait, the second time too.
    #[test]
    fn native_event_ways_vectors() {
        let text = include_str!("../../../docs/evidence/event-ways-vectors.txt");
        let numbers = |t: &str| -> Vec<u32> { t.split(':').map(|n| n.parse().unwrap()).collect() };
        let (mut changed, mut refused, mut delays, mut drawn) = (0, 0, 0, 0);
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = line.split('\t').collect();
            let lines = f[1].replace('|', "\n");
            let event = |action: &str, flags: &str| {
                parse_events(&format!(
                    "{flags}@IF\nUNITKILLED\nunit=ANYUNIT\nattacker=ANYBODY\ndefender=ANYBODY\n@THEN\n{action}\n{lines}\n@ENDIF\n"
                ))
                .unwrap()
            };
            if f[0] == "T" {
                let mut e = EventEngine::new(event("TRANSPORT", ""));
                let file = e.file.clone();
                let mut effects = Vec::new();
                e.run_actions(0, &file.events[0], &Ctx::default(), &mut effects, false);
                let units = |i: usize| match i {
                    12 => "Anybody".into(),
                    41 => "Unit 7".into(),
                    _ => format!("Unit {i}"),
                };
                let got = effects.iter().find_map(|effect| match effect {
                    Effect::ChangeWays {
                        unit_name,
                        field,
                        link,
                        on,
                    } => {
                        let unit = (0..80).find(|&i| units(i) == unit_name.trim())?;
                        let mut words = numbers(f[2]);
                        let word = &mut words[usize::from(*field) - 3];
                        *word = match on {
                            true => *word | 1 << link,
                            false => *word & !(1 << link),
                        };
                        Some(format!("{unit} {}:{}:{}", words[0], words[1], words[2]))
                    }
                    _ => None,
                });
                assert_eq!(got.as_deref().unwrap_or("refused"), f[3], "{line}");
                changed += usize::from(got.is_some());
                refused += usize::from(got.is_none());
                continue;
            }
            let mut e = EventEngine::new(event("DELAYPERFLAG", "@INITFLAG\n"));
            let file = e.file.clone();
            e.flags = numbers(f[2]).try_into().unwrap();
            let mut asked = 0;
            let mut rand = || {
                asked += 1;
                f[3].parse().unwrap()
            };
            let first = per_flag(&file.events[0].actions, &e.flags, &mut rand).unwrap();
            let (delay, draws) = f[4].split_once(' ').unwrap();
            assert_eq!(
                (format!("{first}:{first}"), asked.to_string()),
                (delay.into(), draws.into()),
                "{line}"
            );
            delays += 1;
            drawn += asked;
            // In a game on one map it does nothing, on several it is kept from the first time on.
            assert_eq!(e.delay_per_flag(0, &file.events[0]), None);
            e.all_maps = true;
            let mine = e.delay_per_flag(0, &file.events[0]).unwrap();
            if asked == 0 {
                assert_eq!(mine, first, "{line}");
            }
            e.flags = [u32::MAX; 8];
            assert_eq!(e.delay_per_flag(0, &file.events[0]), Some(mine));
        }
        assert_eq!((changed, refused, delays, drawn), (562, 238, 800, 386));
    }

    /// The delay of an event is the same whenever it is asked, less than the file says, and not the same for all.
    #[test]
    fn a_random_delay_is_drawn_once_for_a_game() {
        let one = "@IF\nTURN\nturn=Every\n@THEN\nDELAY\nrandomize\ndelay=9\nCHANGEMONEY\nreceiver=A\namount=1\n@ENDIF\n";
        let file = parse_events(&one.repeat(30)).unwrap();
        let mut e = EventEngine::new(file.clone());
        assert!(e.has_rules_left_out());
        let waits = |e: &EventEngine| -> Vec<i32> {
            file.events
                .iter()
                .enumerate()
                .map(|(i, ev)| e.delay_of(i, ev))
                .collect()
        };
        assert_eq!(waits(&e), [9; 30], "an older game");
        e.keep_all_rules(7);
        let drawn = waits(&e);
        assert_eq!(drawn, waits(&e));
        assert!(drawn.iter().all(|d| (0..9).contains(d)), "{drawn:?}");
        assert!(drawn.iter().collect::<HashSet<_>>().len() > 4, "{drawn:?}");
        e.keep_all_rules(8);
        assert_ne!(drawn, waits(&e));
        // A plain delay stays what it is, and a file without either needs no rule.
        let plain = EventEngine::new(parse_events(&one.replace("randomize\n", "")).unwrap());
        assert!(!plain.has_rules_left_out());
        // The word behind another action is that action's.
        let other = one
            .replace("randomize\n", "")
            .replace("@ENDIF", "BESTOWIMPROVEMENT\nrandomize\n@ENDIF");
        assert!(!EventEngine::new(parse_events(&other).unwrap()).has_rules_left_out());
        assert_eq!(plain.delay_of(0, &plain.file.events[0]), 9);
    }

    #[test]
    fn received_technology_is_polled_at_turn_start() {
        let mut eng = flag_engine(
            "@IF\nRECEIVEDTECHNOLOGY\nreceiver=Gauls\ntechnology=33\n@THEN\nJUSTONCE\n\
             TAKETECHNOLOGY\nwhom=TriggerReceiver\ntechnology=33\n@ENDIF\n\
             @IF\nRECEIVEDTECHNOLOGY\nreceiver=Anybody\ntechnology=5\n@THEN\n\
             CHANGEMONEY\nreceiver=TriggerReceiver\namount=1\n@ENDIF\n",
        );
        let ctx = Ctx::default();
        let mut no = |_| false;
        let knows = |c: usize, a: usize| (c == 1 && a == 33) || (a == 5 && (c == 2 || c == 3));
        let fx = eng.turn_start(&ctx, &mut no, &knows, &|_| 0);
        assert!(fx.contains(&Effect::TakeTechnology {
            whom: "Gauls".into(),
            technology: 33,
            collapse: false
        }));
        assert_eq!(
            money(&fx),
            [("Romans".to_string(), 1), ("Egyptians".to_string(), 1)]
        );
        // Still known next turn: the non-JUSTONCE event fires again.
        let fx = eng.turn_start(&ctx, &mut no, &knows, &|_| 0);
        assert_eq!(money(&fx).len(), 2);
        assert!(!fx
            .iter()
            .any(|e| matches!(e, Effect::TakeTechnology { .. })));
    }

    #[test]
    fn new_actions_are_emitted() {
        let mut eng = flag_engine(
            "@IF\nTURN\nturn=1\n@THEN\nMAKEAGGRESSION\nwho=Gauls\nwhom=Romans\n\
             CHANGETERRAIN\nterraintype=2\nexceptionmask=0b10\nmaprect\n1,2,3,2,1,4,1,4\n\
             TAKETECHNOLOGY\nwhom=Gauls\ntechnology=4\nCollapse\n@ENDIF\n",
        );
        let ctx = Ctx {
            turn: Some(1),
            ..Default::default()
        };
        assert_eq!(
            start(&mut eng, &ctx, &mut |_| false),
            [
                Effect::MakeAggression {
                    who: "Gauls".into(),
                    whom: "Romans".into()
                },
                Effect::ChangeTerrain {
                    terrain: 2,
                    rect: vec![(1, 2), (3, 2), (1, 4), (1, 4)],
                    map: 0,
                    exceptions: 2
                },
                Effect::TakeTechnology {
                    whom: "Gauls".into(),
                    technology: 4,
                    collapse: true
                },
            ]
        );
    }

    #[test]
    fn turn_fires_on_its_turn_every_turn_continuous_and_the_22_42_catch_up() {
        // (n, turn, continuous, justonce) -> fires (civ2.bak 0x4d2df7)
        for (n, turn, c, j, want) in [
            (5, 5, false, false, true),
            (5, 6, false, false, false),
            (-1, 9, false, false, true),
            (5, 6, true, false, true),
            (5, 4, true, false, false),
            (5, 22, false, true, true),
            (5, 42, false, true, true),
            (5, 22, false, false, false),
            (30, 22, false, true, false),
            (5, 23, false, true, false),
        ] {
            assert_eq!(turn_fires(n, turn, c, j), want, "{n} {turn} {c} {j}");
        }
        let f = parse_events(
            "@IF\nTURN\nturn=3\ncontinuous\n@THEN\nCHANGEMONEY\nreceiver=Gauls\namount=1\n@ENDIF\n\
             @IF\nTURN\nturn=1\n@THEN\nJUSTONCE\nCHANGEMONEY\nreceiver=Gauls\namount=10\n@ENDIF\n",
        )
        .unwrap();
        let mut eng = EventEngine::new(f);
        let fired = |eng: &mut EventEngine, t: i32| {
            let ctx = Ctx {
                turn: Some(t),
                ..Default::default()
            };
            start(eng, &ctx, &mut |_| false).len()
        };
        assert_eq!(fired(&mut eng, 2), 0);
        assert_eq!(fired(&mut eng, 3), 1);
        assert_eq!(fired(&mut eng, 4), 1, "continuous after its turn");
        // The JUSTONCE turn-1 event never ran: turn 22 catches it up, once.
        assert_eq!(fired(&mut eng, 22), 2);
        assert_eq!(fired(&mut eng, 42), 1);
    }

    #[test]
    fn turninterval_zero_fires_every_turn() {
        let f = parse_events(
            "@IF\nTURNINTERVAL\ninterval=0\n@THEN\nCHANGEMONEY\nreceiver=Gauls\namount=1\n@ENDIF\n",
        )
        .unwrap();
        let mut eng = EventEngine::new(f);
        for t in [1, 7] {
            let ctx = Ctx {
                turn: Some(t),
                ..Default::default()
            };
            assert_eq!(start(&mut eng, &ctx, &mut |_| false).len(), 1);
        }
    }

    #[test]
    fn random_turn_rolls_the_crt_and_spent_events_still_draw() {
        // rand() % n + 1 == n, drawn only when n > 1 (civ2.bak 0x4d2fa6).
        let mut draws = 0;
        let mut seq = [3u32, 4].into_iter();
        let mut rand = || {
            draws += 1;
            seq.next().unwrap()
        };
        assert!(random_turn_roll(1, &mut rand));
        assert!(!random_turn_roll(0, &mut rand));
        assert!(!random_turn_roll(-3, &mut rand));
        assert!(!random_turn_roll(5, &mut rand), "3 % 5 + 1 = 4");
        assert!(random_turn_roll(5, &mut rand), "4 % 5 + 1 = 5");
        assert_eq!(draws, 2);
        let f = parse_events(
            "@IF\nRANDOMTURN\ndenominator=3\n@THEN\nJUSTONCE\nCHANGEMONEY\nreceiver=Gauls\namount=1\n@ENDIF\n",
        )
        .unwrap();
        let mut eng = EventEngine::new(f);
        let ctx = Ctx {
            turn: Some(1),
            ..Default::default()
        };
        let mut asked = 0;
        for _ in 0..3 {
            start(&mut eng, &ctx, &mut |_| {
                asked += 1;
                true
            });
        }
        assert_eq!(eng.fired_count(), 1);
        assert_eq!(asked, 3, "the spent event keeps drawing");
    }

    /// Every question of `tools/event_options_check.py` on map 0: which events run. Captures of a file
    /// whose first event has `UnitType=Spy` are left out, the one place where the original heeds it.
    #[test]
    fn native_event_options_vectors() {
        let civs = [
            "Raiders",
            "Reds",
            "Blues",
            "Greens",
            "Old Golds",
            "Whites",
            "Blacks",
            "Greys",
        ];
        let cities = ["Reds Town", "Anybody", "Anyunit", "Old Harbour"];
        let (mut kills, mut takes, mut own_turn, mut elsewhere) = (0, 0, 0, 0);
        for line in include_str!("../../../docs/evidence/event-options-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let f: Vec<&str> = line.split('\t').collect();
            let text = f[0].trim_matches('"').replace("\\n", "\n");
            // Only the probe writes an option behind the third name, where it does not count.
            if text.contains("defender=Blues\nDefender Only") {
                continue;
            }
            let file = tot_kit::parse_events(&text).unwrap();
            let spy_first = file.events[0].trigger.param("unittype").is_some();
            for question in f[2].split(' ') {
                let q: Vec<&str> = question.split(':').collect();
                let n: Vec<usize> = q[1].split(',').map(|v| v.parse().unwrap()).collect();
                let kill = q[0] == "kill";
                if n[4] != 0 || (!kill && spy_first) {
                    elsewhere += 1;
                    continue;
                }
                let name = |civ: usize| Some(civs[civ].to_string());
                let mut ctx = Ctx {
                    attacker: name(n[1]),
                    defender: name(n[2]),
                    ..Default::default()
                };
                let mut e = EventEngine::new(file.clone());
                e.last_map = f[1].parse().unwrap();
                let effects = if kill {
                    (ctx.unit, ctx.mover) = (Some(format!("Unit {}", n[0])), name(n[3]));
                    kills += 1;
                    own_turn += usize::from(n[2] == n[3]);
                    e.fire("UNITKILLED", &ctx)
                } else {
                    ctx.city = Some(cities[n[0]].into());
                    takes += 1;
                    e.fire("CITYTAKEN", &ctx)
                };
                let ran: Vec<String> = effects
                    .iter()
                    .map(|e| match e {
                        Effect::ChangeMoney { amount, .. } => (amount - 1).to_string(),
                        e => panic!("{e:?}"),
                    })
                    .collect();
                let native = if q[2] == "-" { "" } else { q[2] };
                assert_eq!(ran.join(","), native, "{question} in {line}");
            }
        }
        assert!(kills > 1500 && takes > 1500, "{kills} {takes}");
        assert!(own_turn > 500 && elsewhere > 100, "{own_turn} {elsewhere}");
    }
}
