//! Plays an installed scenario many times to its deadline, nobody in any seat, and prints one line of
//! JSON a game: who held how many objectives and cities at the start, on the way and at the end.
//! `tools/arena.py` keeps the lines, counts them up and compares two line-ups.
//!
//! cargo run --release -p totui --example arena -- SCENARIO LINEUP SEEDS [JOBS [CHARACTERS]]
//!
//! ARENA_OWNERS=27,37 adds who has the cities of these slots at the end, and whether an event of the scenario ended
//! the game: `"owners":[6,1],"event":true`.
//! ARENA_TURNS=N stops a game after N rounds, for a scenario without a limit of turns; the line has no deadline then.
//!
//! ARENA_TOTPP=off leaves out the rules a scenario asks ToTPP for, which a new game follows otherwise.
//!
//! SCENARIO lies in the installation of `CIVTOT_HOME` and is opened as the clients open it ([`totui::watched`]).
//! LINEUP is a policy for all with exceptions by civ number (`original-units-1,3=builtin-1`), SEEDS a list
//! as `1-12,20`. Civs are numbers and the scenario is not named, so nothing of the installation is in the
//! output. CHARACTERS is a sheet for the seats of `character-1`, in place of our own.
//! Objectives are counted as ToTPP does, a major one for three.
use engine::character::Sheet;
use engine::human::HumanSession;
use engine::lineup::LineUp;
use engine::victory::{objective_score, ObjectiveCountRule};
use engine::WorldState;
use std::fmt::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;
use totui::watched::{from_words, Watched};

const RULE: ObjectiveCountRule = ObjectiveCountRule::TotppMajorObjectives;
/// How often the objectives are noted on the way.
const EVERY: u32 = 10;
/// A scenario without a limit of its own ends here, unless ARENA_TURNS says otherwise.
const LONGEST: u32 = 400;

/// Civs 0, the barbarians, to 7.
type Counts = [i32; 8];

/// The objectives and cities of every civ on the board.
fn standing(world: &WorldState) -> (Counts, Counts) {
    let own = |civ| objective_score(world, civ, RULE).map_or(0, |o| o.own);
    let mut cities = [0; 8];
    for c in world.cities.iter().filter(|c| c.city_id != 0) {
        cities[usize::from(c.owner & 7)] += 1;
    }
    (std::array::from_fn(|civ| own(civ as u8)), cities)
}

/// The same from a game that goes on.
fn table(s: &HumanSession) -> (Counts, Counts) {
    let (mut points, mut cities) = ([0; 8], [0; 8]);
    for (civ, n, own) in s.watched_table(RULE) {
        points[usize::from(civ)] = own.unwrap_or(0);
        cities[usize::from(civ)] = n as i32;
    }
    (points, cities)
}

fn play(
    scenario: &Watched,
    lineup: LineUp,
    sheet: Option<Sheet>,
    seed: u64,
) -> Result<String, String> {
    let began = Instant::now();
    let mut s = scenario.session(lineup, sheet, seed)?;
    let start = table(&s);
    let mut way = Vec::new();
    let (mut rounds, mut last_living) = (0, [0; 8]);
    let longest = std::env::var("ARENA_TURNS").map_or(Ok(LONGEST), |n| n.parse());
    let longest = longest.map_err(|_| "ARENA_TURNS is a number")?;
    while rounds < longest {
        let ends_round = s.watched_mover().is_none();
        if s.advance(1) == 0 {
            break;
        }
        if !ends_round {
            continue;
        }
        rounds += 1;
        for (civ, _) in s.watched_civs() {
            last_living[usize::from(civ)] = rounds;
        }
        if s.deadline().is_some() {
            break;
        }
        if rounds % EVERY == 0 {
            way.push(table(&s).0);
        }
    }
    let (end, turn, verdicts) = match s.deadline() {
        Some(d) => {
            let verdict = |civ| objective_score(&d.board, civ, RULE).map(|o| o.verdict.rank());
            let all: [Option<usize>; 8] = std::array::from_fn(|civ| verdict(civ as u8));
            (standing(&d.board), Some(d.turn), all)
        }
        None => (table(&s), None, [None; 8]),
    };
    let mut line = String::new();
    let turn = turn.map_or("null".into(), |t| t.to_string());
    // Best first: 0 a decisive victory, 2 a stalemate, 4 a decisive defeat, as the scenario counts for that civ.
    let ranks = verdicts.map(|v| v.map_or("null".into(), |v| v.to_string()));
    let gaps = s.unported_reads();
    // Whose objectives decide; 0 when each civ is measured by its own.
    let protagonist = (scenario.saved.objectives.as_ref()).and_then(|o| o.protagonist());
    let protagonist = protagonist.unwrap_or(0);
    let mut more = String::new();
    if let (Ok(slots), Some(board)) = (std::env::var("ARENA_OWNERS"), s.watched_board()) {
        let owner = |slot: &str| {
            let city = slot.parse::<usize>().ok().and_then(|n| board.cities.get(n));
            city.map(|c| c.owner)
                .ok_or("ARENA_OWNERS has cities by slot")
        };
        let owners = slots
            .split(',')
            .map(owner)
            .collect::<Result<Vec<u16>, _>>()?;
        more = format!(
            ",\"owners\":{owners:?},\"event\":{}",
            board.game_over.is_some()
        );
    }
    write!(
        line,
        "{{\"lineup\":\"{lineup}\",\"seed\":{seed},\"difficulty\":{},\"barbarian_level\":{},\"protagonist\":{protagonist},\"rounds\":{rounds},\"deadline\":{turn},\"start\":{:?},\"start_cities\":{:?},\"end\":{:?},\"end_cities\":{:?},\"verdict\":[{}],\"last_living\":{last_living:?},\"way\":{way:?},\"gaps\":{gaps},\"seconds\":{:.1}{more}}}",
        s.difficulty(),
        s.barbarian_level(),
        start.0,
        start.1,
        end.0,
        end.1,
        ranks.join(","),
        began.elapsed().as_secs_f64()
    )
    .map_err(|e| e.to_string())?;
    Ok(line)
}

fn seeds(text: &str) -> Result<Vec<u64>, String> {
    let number = |t: &str| {
        t.parse::<u64>()
            .map_err(|_| format!("{text}: seeds as 1-12,20"))
    };
    let mut out = Vec::new();
    for part in text.split(',') {
        match part.split_once('-') {
            Some((a, b)) => out.extend(number(a)?..=number(b)?),
            None => out.push(number(part)?),
        }
    }
    Ok(out)
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [path, lineup, wanted, ..] = args.as_slice() else {
        return Err("arena SCENARIO LINEUP SEEDS [JOBS [CHARACTERS]]".into());
    };
    let (lineup, seeds) = (LineUp::parse(lineup)?, seeds(wanted)?);
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    let jobs = args.get(3).map_or(Ok(cores), |j| j.parse());
    let jobs = jobs.map_err(|_| "JOBS is a number")?.clamp(1, 64);
    let (mut scenario, sheet) = from_words(path, args.get(4))?;
    scenario.follow_totpp(match std::env::var("ARENA_TOTPP").as_deref() {
        Ok("off") => false,
        Ok("scenario") | Err(_) => true,
        Ok(_) => return Err("ARENA_TOTPP is off or scenario".into()),
    });
    if scenario.lent_by().is_some() {
        eprintln!("with the Rules and events of the folder above");
    }
    let (next, failed) = (AtomicUsize::new(0), AtomicUsize::new(0));
    std::thread::scope(|scope| {
        for _ in 0..jobs {
            scope.spawn(|| {
                while let Some(&seed) = seeds.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let game = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        play(&scenario, lineup, sheet, seed)
                    }));
                    match game {
                        Ok(Ok(line)) => println!("{line}"),
                        other => {
                            failed.fetch_add(1, Ordering::Relaxed);
                            eprintln!("seed {seed} failed: {other:?}");
                        }
                    }
                }
            });
        }
    });
    match failed.into_inner() {
        0 => Ok(()),
        n => Err(format!("{n} games failed")),
    }
}
