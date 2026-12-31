//! Whole visits of `original-units-1` games, held against the original: the world at the start of a visit is
//! kept, with the unit's record after each dispatcher run, and exported for `tools/ai_visit_live_check.py`,
//! which has the original's loop `0x51b414` make the same visit.
//!
//! Kept are all visits cut off at the 21st run, and of the others one for each game, role and span of
//! [`SPAN`] turns, drawn evenly from that span's visits.

use super::land_whole::{csv, dest, export_rules, export_world, flags, note_bytes, overlay};
use super::settler_live::live_rules;
use super::settler_whole::settler_overlays;
use crate::campaign::{AiPolicy, Campaign};
use crate::native_ai::Tally;
use crate::newgame::NewGameConfig;
use crate::rng::GameRng;
use crate::worldgen::WorldConfig;
use crate::WorldState;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::env;
use std::fmt::Write as _;
use std::fs::File;
use std::io::{BufWriter, Write};
use tot_kit::Rules;

const SEEDS: u32 = 8;
const ROUNDS: u32 = 520;
/// Turns of one sample span.
const SPAN: u16 = 10;
const CIV: u32 = 0x5f68a0;
const CIV_STRIDE: u32 = 3348;

static PATHS: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

pub(super) struct Visit {
    before: Box<WorldState>,
    unit: usize,
    /// The unit's record after each run, and what the run did.
    pub(super) runs: Vec<String>,
    /// What the kernels of each run wrote and the blocks they came through, when asked for.
    pub(super) paths: Vec<String>,
    /// The rest of the world after the last run: [`rest`].
    rest: String,
    cut_off: bool,
    pub(super) tally: Tally,
    /// The meetings on the way, each with the AI generator and the treaty words it left; the talks have a
    /// probe of their own (`tools/civ_talks_check.py`), and the visits' probe is told what came of them.
    meetings: Vec<String>,
    /// How many of them the runs so far had.
    met: usize,
}

#[derive(Default)]
struct Watch {
    now: Option<Visit>,
    cut_off: Vec<Visit>,
    /// By role (8 for aircraft) and span: how many were seen, and the one drawn.
    sample: BTreeMap<(u8, u16), (u32, Visit)>,
    draw: u32,
    /// Turns of one sample span.
    span: u16,
}

thread_local! {
    /// The way of the decision being made; empty strings unless `TOTENGINE_VISIT_PATHS` is set.
    static PATH: RefCell<String> = const { RefCell::new(String::new()) };
    static WATCH: RefCell<Option<Watch>> = const { RefCell::new(None) };
}

fn role(world: &WorldState, rules: &Rules, unit: usize) -> u8 {
    let t = usize::from(world.units[unit].type_id);
    match rules.unit_domain(t) {
        Some(1) => 8,
        _ => rules.unit_role(t).unwrap_or(9),
    }
}

/// Note where a decision went, for a look at a difference.
pub(crate) fn path(step: impl FnOnce() -> String) {
    use std::sync::LazyLock;
    static WANTED: LazyLock<bool> =
        LazyLock::new(|| env::var_os("TOTENGINE_VISIT_PATHS").is_some());
    if *WANTED {
        PATH.with_borrow_mut(|path| *path += &step());
    }
}

/// The visit of `unit` begins.
pub(in crate::native_ai) fn begin(world: &WorldState, rules: &Rules, unit: usize) {
    WATCH.with_borrow_mut(|watch| {
        let Some(watch) = watch else { return };
        watch.finish(rules);
        watch.now = Some(Visit {
            before: Box::new(world.clone()),
            unit,
            runs: Vec::new(),
            paths: Vec::new(),
            rest: String::new(),
            cut_off: false,
            tally: world.native_ai.as_ref().unwrap().tally,
            meetings: Vec::new(),
            met: 0,
        });
    });
}

/// Two civs met: a unit came to stand beside another's.
pub(in crate::native_ai) fn met(world: &WorldState, civ: u8, other: u8) {
    WATCH.with_borrow_mut(|watch| {
        if let Some(visit) = watch.as_mut().and_then(|w| w.now.as_mut()) {
            let state = world.native_ai.as_ref().unwrap().rng.state();
            let words = treaties(world);
            visit
                .meetings
                .push(format!("{civ},{other},{state:08x},{words}"));
        }
    });
}

/// The treaty words of all civs.
fn treaties(world: &WorldState) -> String {
    let words = world.diplomacy.iter().flatten();
    words
        .map(|w| format!("{w:x}"))
        .collect::<Vec<_>>()
        .join(".")
}

/// A dispatcher run of the visit is over.
pub(in crate::native_ai) fn ran(world: &WorldState, rules: &Rules, unit: usize, id: u32) {
    WATCH.with_borrow_mut(|watch| {
        let Some(visit) = watch.as_mut().and_then(|w| w.now.as_mut()) else {
            return;
        };
        let tally = world.native_ai.as_ref().unwrap().tally;
        let did = done(&visit.tally, &tally, &visit.before, world, rules, unit, id);
        visit.tally = tally;
        let left = world.units[unit].moves_left;
        visit
            .runs
            .push(format!("{} {left} {did}", record(world, rules, unit, id)));
        visit.paths.push(PATH.with_borrow_mut(std::mem::take));
        assert!(visit.runs.len() < 2000, "a visit without end");
        visit.met = visit.meetings.len();
        visit.rest = rest(world, usize::from(visit.before.units[unit].owner));
    });
}

/// The loop ended the visit by its count of runs.
pub(in crate::native_ai) fn cut_off() {
    WATCH.with_borrow_mut(|watch| {
        if let Some(visit) = watch.as_mut().and_then(|w| w.now.as_mut()) {
            visit.cut_off = true;
        }
    });
}

/// The visit that `make` makes.
pub(super) fn one_visit(make: impl FnOnce()) -> Visit {
    WATCH.with_borrow_mut(|watch| *watch = Some(Watch::default()));
    make();
    WATCH
        .with_borrow_mut(|watch| watch.take().unwrap().now)
        .expect("a visit")
}

/// What ends a comparison: the original's results of these are not compared, only that they happen.
const ENDS: [&str; 8] = [
    "found-city",
    "join",
    "route",
    "mission",
    "disband",
    "drop",
    "capture",
    "hut",
];

impl Visit {
    /// The unit went to another map.
    pub(super) fn crosses(&self) -> bool {
        let row = |run: &String| run.split(',').nth(1).and_then(|y| y.parse().ok());
        let last: Option<u16> = self.runs.last().and_then(row);
        let from = self.before.units[self.unit].y;
        last.is_some_and(|y| !crate::several_maps::same_map(y, from))
    }

    /// The world before it, and the unit.
    pub(super) fn stands(&self) -> (&WorldState, usize) {
        (&self.before, self.unit)
    }

    /// The person's "No" to "Continue moving unit?" as the original has it, inside the last run: there the
    /// unit has lost its orders and its mark already.
    pub(super) fn answered_no(&mut self, w: &WorldState) {
        let last = self.runs.last_mut().unwrap();
        let mut f: Vec<String> = last.split(',').map(String::from).collect();
        f[2] = (f[2].parse::<u16>().unwrap() & !crate::automate::AUTOMATED).to_string();
        f[9] = crate::unit_orders::NONE.to_string();
        *last = f.join(",");
        self.rest = rest(w, usize::from(self.before.units[self.unit].owner));
    }

    /// The visit in the words of `tools/ai_visit_live_check.py`.
    pub(super) fn line(&self, w: &WorldState, rules: &Rules) -> String {
        let u = &w.units[self.unit];
        format!(
            "{} {} {}|{}|{}|{}|{}\n",
            if self.cut_off { "cut" } else { "sample" },
            role(w, rules, self.unit),
            u.type_id,
            record(w, rules, self.unit, u.id),
            self.runs.join("/"),
            self.rest,
            self.meetings[..self.met].join(";")
        )
    }

    /// Whether the original's visit is this one: `RUN / RUN / ... | END | REST`, the last a hash of what the
    /// visit left elsewhere, or `-` when it ended in something whose results are not compared.
    pub(super) fn agrees(&self, native: &str) -> Result<(), String> {
        let fields: Vec<&str> = native.split(" | ").collect();
        let &[runs, end, rest] = &fields[..] else {
            return Err("not a native visit".into());
        };
        let runs: Vec<&str> = runs.split(" / ").filter(|r| *r != "-").collect();
        for (k, ours) in self.runs.iter().enumerate() {
            let mut tail = ours.rsplitn(3, ' ');
            let (did, left, record) = (
                tail.next().unwrap(),
                tail.next().unwrap(),
                tail.next().unwrap(),
            );
            let done = did.split('+').find(|d| ENDS.contains(d));
            let Some(&theirs) = runs.get(k) else {
                let same = done.is_some_and(|d| {
                    d == end || end == "remove" && matches!(d, "join" | "disband")
                });
                return if same {
                    Ok(())
                } else {
                    Err(format!("run {k} ends in {end}, ours did {did}"))
                };
            };
            if let Some(done) = done {
                return Err(format!("run {k}: only the engine did {done}"));
            }
            if theirs != record && !(left == "0" && overspent(theirs, record)) {
                return Err(format!("run {k}"));
            }
        }
        if runs.len() != self.runs.len() || !matches!(end, "-" | "cut") {
            return Err(format!("{} runs, then {end}", runs.len()));
        }
        if (end == "cut") != self.cut_off {
            return Err("the end".into());
        }
        let ours = format!("{:016x}", crate::player::fnv64(self.rest.as_bytes()));
        if rest != ours {
            return Err(format!("elsewhere: {rest}, ours {ours}"));
        }
        Ok(())
    }
}

/// The original's spent movement goes past the allowance; the engine counts what is left, here none.
fn overspent(theirs: &str, ours: &str) -> bool {
    let (Some((a, more)), Some((b, rest))) = (theirs.split_once(' '), ours.split_once(' ')) else {
        return false;
    };
    let (a, b): (Vec<&str>, Vec<&str>) = (a.split(',').collect(), b.split(',').collect());
    more == rest
        && a.len() == b.len()
        && a.len() > 3
        && (0..a.len()).all(|i| i == 3 || a[i] == b[i])
        && a[3].parse::<u32>().unwrap() > b[3].parse::<u32>().unwrap()
}

impl Watch {
    fn finish(&mut self, rules: &Rules) {
        let Some(visit) = self.now.take() else { return };
        if visit.cut_off || visit.crosses() {
            self.cut_off.push(visit);
            return;
        }
        // On each map by itself; the roles end at 9.
        let map = crate::several_maps::map_of(visit.before.units[visit.unit].y) as u8;
        let key = (
            role(&visit.before, rules, visit.unit) + 16 * map,
            visit.before.turn as u16 / self.span.max(1),
        );
        self.draw = self
            .draw
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        match self.sample.get_mut(&key) {
            None => {
                self.sample.insert(key, (1, visit));
            }
            Some((seen, kept)) => {
                *seen += 1;
                if (u64::from(self.draw) * u64::from(*seen)) >> 32 == 0 {
                    *kept = visit;
                }
            }
        }
    }
}

/// Byte `+0x0b`, or 255 in a world in which this policy plays no civ: there the engine does not keep it.
fn told_noticed(w: &WorldState, slot: usize) -> u8 {
    if w.keeps_noticed() {
        w.noticed_by(&tot_kit::parse_rules(""), slot)
    } else {
        255
    }
}

/// `x,y,flags,spent,damage,step,mission,work,wait,orders,goto-x,goto-y,noticed`, and the two generators; `gone`
/// for a
/// unit that is no more.
fn record(w: &WorldState, rules: &Rules, slot: usize, id: u32) -> String {
    let rng = w.native_ai.as_ref().unwrap().rng.state();
    let u = &w.units[slot];
    if u.id != id {
        return format!("gone {rng:08x} {:08x}", w.combat_rng.state());
    }
    let mem = w.memory_of(slot);
    let (x, y) = dest(w, slot);
    let fields = csv([
        i32::from(u.x),
        i32::from(u.y),
        i32::from(flags(w, w.native_ai.as_ref().unwrap(), slot)),
        i32::from(w.movement_spent(rules, slot).1),
        i32::from(u.damage),
        i32::from(mem.step),
        i32::from(mem.mission),
        i32::from(u.work),
        i32::from(mem.wait),
        i32::from(u.orders),
        i32::from(x),
        i32::from(y),
        i32::from(told_noticed(w, slot)),
    ]);
    format!("{fields} {rng:08x} {:08x}", w.combat_rng.state())
}

/// What a run did besides thinking and stepping, in the probe's words.
fn done(
    old: &Tally,
    new: &Tally,
    before: &WorldState,
    after: &WorldState,
    rules: &Rules,
    unit: usize,
    id: u32,
) -> String {
    let mut out = Vec::new();
    for (name, a, b) in [
        ("attack", old.attacks, new.attacks),
        ("capture", old.captures, new.captures),
        ("found-city", old.settler_foundings, new.settler_foundings),
        ("join", old.settler_joins, new.settler_joins),
        ("route", old.caravan_routes, new.caravan_routes),
        ("mission", old.diplomat_missions, new.diplomat_missions),
        ("disband", old.envoy_disbands, new.envoy_disbands),
        ("drop", old.drops, new.drops),
        ("pillage", old.pillages, new.pillages),
        ("lone-stack", old.lone_stacks, new.lone_stacks),
    ] {
        if a != b {
            out.push(name);
        }
    }
    // The village a ground unit stands on, or died on, was there when the visit began.
    let u = &after.units[unit];
    let flies = before.is_air(rules, unit);
    if u.id == id && !flies && before.village_at(rules, u.x, u.y)
        || after.units.len() != before.units.len()
    {
        out.push("hut");
    }
    if out.is_empty() {
        "-".into()
    } else {
        out.join("+")
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut out, b| {
        write!(out, "{b:02x}").unwrap();
        out
    })
}

/// What the visit left elsewhere: every unit's place and orders, the civ's plans, notes and marks,
/// the tiles it has seen and everybody's treaties.
fn rest(w: &WorldState, civ: usize) -> String {
    let units: Vec<String> = w.units[..w.unit_count()]
        .iter()
        .enumerate()
        .map(|(slot, u)| match u.id {
            0 => "-".into(),
            _ => {
                let noticed = told_noticed(w, slot);
                format!("{},{},{},{},{noticed}", u.x, u.y, u.orders, u.damage)
            }
        })
        .collect();
    let ai = w.native_ai.as_ref().unwrap();
    let seen: String = w
        .map
        .visible
        .iter()
        .map(|bits| char::from(b'0' + (bits >> civ & 1)))
        .collect();
    format!(
        "{} {} {} {} {seen} {}",
        units.join(";"),
        hex(&note_bytes(&ai.plans[civ].notes)),
        hex(&note_bytes(&ai.tables[civ].notes)),
        hex(&w.ai_state.landmass_flags[civ]),
        treaties(w),
    )
}

/// What a whole visit reads beyond a land unit's or a Settler's decision: the strategy pass's other
/// tables, what ends each unit type, the treasuries, the cities' cached trade, and the search's cost map.
pub(super) fn visit_overlays(out: &mut impl Write, w: &WorldState, rules: &Rules) {
    let tree = crate::research::TechTree::from_rules(rules);
    for t in 0..rules.unit_names().len() {
        let ends = crate::ai_rest::until_advance(rules, t) as u8;
        overlay(out, 0x5f4708 + 40 * t as u32, &[ends]);
        // The advance a type needs and its minimum bribe.
        let needs = match rules.unit_prereq_raw(t) {
            None | Some("nil") => -1,
            Some(id) => tree.by_abbrev(id).map_or(-2, |k| k as i8),
        };
        overlay(out, 0x5f4713 + 40 * t as u32, &needs.to_le_bytes());
        overlay(
            out,
            0x5f4718 + 40 * t as u32,
            &rules.unit_min_bribe(t).to_le_bytes(),
        );
    }
    overlay(out, 0x607666, &(w.unit_count() as u16).to_le_bytes());
    let ai = w.native_ai.as_ref().unwrap();
    for civ in 0..8 {
        let base = CIV + CIV_STRIDE * civ as u32;
        let t = &ai.tables[civ];
        overlay(out, base + 0x0a, &w.treasury[civ].to_le_bytes());
        overlay(out, base + 0x18, &[w.research[civ].acquired]);
        overlay(out, base + 0x24, &w.ai_state.civ_word_1c[civ].to_le_bytes());
        overlay(out, base + 0x1f, &t.wonders);
        for (off, word) in [
            (0x6e, t.military_units),
            (0x72, t.ships),
            (0x76, t.attack_defence),
            (0x78, t.attack),
        ] {
            overlay(out, base + off, &word.to_le_bytes());
        }
        overlay(out, base + 0xe0, &t.types);
        overlay(out, base + 0x180, &t.building);
        overlay(
            out,
            base + 0x1d0,
            &t.military.map(u16::to_le_bytes).concat(),
        );
        overlay(
            out,
            base + 0x3d0,
            &t.strength.map(u16::to_le_bytes).concat(),
        );
        overlay(
            out,
            base + 0xae0,
            &ai.plans[civ].stamps.map(i16::to_le_bytes).concat(),
        );
    }
    if let Some((x, y)) = ai.paths.target() {
        overlay(out, 0x62d3ec, &x.to_le_bytes());
        overlay(out, 0x628bd8, &y.to_le_bytes());
        let costs: Vec<u8> = ai
            .paths
            .costs()
            .iter()
            .flat_map(|c| c.to_le_bytes())
            .collect();
        overlay(out, 0x66d4b0, &costs);
    }
    for (slot, city) in w.cities.iter().enumerate().filter(|(_, c)| c.city_id != 0) {
        overlay(
            out,
            0x5fd150 + 92 * slot as u32 + 0x20,
            &city.route_trade.to_le_bytes(),
        );
    }
}

/// The rule tables the land and Settler probes do not need: what ends each wonder and the @COSMIC numbers.
pub(super) fn visit_rules(out: &mut impl Write, rules: &Rules) {
    let ends: Vec<u8> = (0..28)
        .map(|w| rules.wonder_expiry(w).map_or(0xff, |tech| tech as u8))
        .collect();
    overlay(out, 0x5f5c18, &ends);
    for row in 0..20 {
        if let Some(value) = rules.cosmic_row(row) {
            overlay(out, 0x5f5eb8 + row as u32, &[value as u8]);
        }
    }
}

/// The visits kept of the game that `make` plays.
pub(super) fn watched(rules: &Rules, draw: u32, span: u16, make: impl FnOnce()) -> Vec<Visit> {
    WATCH.with_borrow_mut(|watch| {
        *watch = Some(Watch {
            draw,
            span,
            ..Default::default()
        })
    });
    make();
    let mut watch = WATCH.with_borrow_mut(|watch| watch.take().unwrap());
    watch.finish(rules);
    let mut kept = watch.cut_off;
    kept.extend(watch.sample.into_values().map(|(_, visit)| visit));
    kept
}

fn play(seed: u32, rules: &Rules) -> Vec<Visit> {
    let config = NewGameConfig {
        gameplay_seed: seed,
        world: WorldConfig {
            seed,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut campaign =
        Campaign::with_policy(config, rules.clone(), AiPolicy::OriginalUnits1).unwrap();
    let rounds = env::var("TOTENGINE_LIVE_ROUNDS").map_or(ROUNDS, |r| r.parse().unwrap());
    watched(rules, seed, SPAN, || {
        campaign.advance(rounds).unwrap();
    })
}

/// Write one game's kept visits as `tools/ai_visit_live_check.py` reads them.
pub(super) fn export_game(path: &str, seed: u32, rules: &Rules, kept: Vec<Visit>) {
    let mut out = BufWriter::new(File::create(format!("{path}.{seed}")).unwrap());
    let mut ours = String::new();
    visit_rules(&mut out, rules);
    export_rules(&mut out, rules);
    for visit in kept {
        export_visit(&mut out, &mut ours, seed, rules, visit);
    }
    out.flush().unwrap();
    std::fs::write(format!("{path}.{seed}.engine"), ours).unwrap();
}

#[test]
#[ignore = "native oracle input export, invoked by tools/ai_visit_live_check.py"]
fn export_visits_live() {
    let rules = live_rules();
    let path = env::var("TOTENGINE_VISIT_EXPORT").expect("path to the scratch overlay file");
    // One file a game, so that eight worlds of visits are never in memory at once.
    let seeds: Vec<u32> = env::var("TOTENGINE_VISIT_SEEDS").map_or((1..=SEEDS).collect(), |list| {
        list.split_whitespace()
            .map(|s| s.parse().unwrap())
            .collect()
    });
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(1, usize::from) {
            scope.spawn(|| loop {
                let next = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(&seed) = seeds.get(next) else {
                    return;
                };
                export_game(&path, seed, &rules, play(seed, &rules));
                if let Some(paths) = env::var_os("TOTENGINE_VISIT_PATHS") {
                    std::fs::write(paths, &*PATHS.lock().unwrap()).unwrap();
                }
            });
        }
    });
}

/// Whose visit it is, in which pass, with the state of the C runtime's rand().
pub(super) fn unit_line(out: &mut impl Write, seed: u32, w: &WorldState, unit: usize) {
    let key = visit_key(seed, w, unit);
    writeln!(out, "unit {key} {} {unit}", w.units[unit].owner).unwrap();
}

pub(super) fn visit_key(seed: u32, w: &WorldState, unit: usize) -> String {
    let pass = w.native_ai.as_ref().unwrap().cursor.pass;
    let rand = w.combat_rng.state();
    format!("{seed}/{}:{unit}:{pass}:{rand:08x}", w.turn)
}

fn export_visit(out: &mut impl Write, ours: &mut String, seed: u32, rules: &Rules, visit: Visit) {
    let (w, unit) = (&*visit.before, visit.unit);
    writeln!(out, "world {}", w.units.len()).unwrap();
    export_world(out, w, rules);
    settler_overlays(out, w, rules);
    visit_overlays(out, w, rules);
    unit_line(out, seed, w, unit);
    *ours += &visit.line(w, rules);
    if visit.paths.iter().any(|path| !path.is_empty()) {
        PATHS.lock().unwrap().push_str(&format!(
            "{seed}/{}:{unit} {}\n",
            w.turn,
            visit.paths.join(" / ")
        ));
    }
}
