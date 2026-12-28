//! Counts what the bots of a watched scenario do and leave undone: orders against the cap, cities lost and how they
//! were held, attacks and their odds, units that stand still, units never used, ships and cargo, gold, and objectives
//! within reach that nobody went for. One line of JSON a civ a game; `tools/bot_audit.py` adds them up.
//!
//! cargo run --release -p totui --example bot_audit -- SCENARIO LINEUP SEEDS [JOBS]
//!
//! The scenario lies in the installation of `CIVTOT_HOME`; civs are numbers, nothing of the installation is printed.
use engine::human::HumanSession;
use engine::lineup::LineUp;
use engine::player::ACTION_CAP;
use engine::victory::{objective_score, ObjectiveCountRule};
use engine::WorldState;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use totui::watched::{from_words, Watched};

const RULE: ObjectiveCountRule = ObjectiveCountRule::TotppMajorObjectives;
const OBJECTIVE: u32 = 0x0400_0000 | 0x1000_0000;
/// Turns without a step or a battle after which a unit counts as standing still.
const STILL: u32 = 10;
/// A step onto one of so many places it stood on last is a step back.
const TRAIL: usize = 12;
/// Tiles from a civ's own city within which a foreign objective counts as in reach.
const REACH: i32 = 6;

/// What a unit has done, by its identity.
#[derive(Clone)]
struct Life {
    owner: u8,
    type_id: u8,
    at: (u16, u16),
    since: u32,
    /// The last places it stood on, newest last.
    trail: Vec<(u16, u16)>,
    moved: bool,
    fought: bool,
    built: bool,
    /// Turns it has stood still past [`STILL`], outside the first two places of a city.
    idle: u32,
    alive: bool,
}

/// The counts of one civ in one game, by name.
type Counts = BTreeMap<&'static str, i64>;

fn distance(w: &WorldState, a: (u16, u16), b: (u16, u16)) -> i32 {
    let w2 = 2 * w.map.stored_w as i32;
    let dx = (i32::from(a.0) - i32::from(b.0)).abs();
    (dx.min(w2 - dx) + (i32::from(a.1) - i32::from(b.1)).abs()) / 2
}

fn city_at(w: &WorldState, at: (u16, u16)) -> Option<usize> {
    w.cities
        .iter()
        .position(|c| c.city_id != 0 && (c.x, c.y) == at)
}

/// Defenders of land on a tile, for `owner`.
fn guards(w: &WorldState, rules: &tot_kit::Rules, owner: u8, at: (u16, u16)) -> i64 {
    let here = w
        .units
        .iter()
        .filter(|u| u.id != 0 && u.owner == owner && (u.x, u.y) == at);
    here.filter(|u| {
        rules.unit_defense(u.type_id.into()).unwrap_or(0) > 0
            && rules.unit_domain(u.type_id.into()) == Some(0)
            && rules.unit_role(u.type_id.into()) != Some(5)
    })
    .count() as i64
}

struct Audit {
    counts: Vec<Counts>,
    lives: HashMap<u32, Life>,
    attacked: Vec<HashSet<usize>>,
    round: u32,
    refusals: Vec<BTreeMap<String, i64>>,
}

impl Audit {
    fn add(&mut self, civ: u8, what: &'static str, n: i64) {
        *self.counts[usize::from(civ & 7)].entry(what).or_default() += n;
    }

    /// Takes over every unit of the board: new ones, moved ones, gone ones.
    fn units(&mut self, w: &WorldState, rules: &tot_kit::Rules, opening: bool) {
        let mut seen = HashSet::new();
        let mut steps = Vec::new();
        for u in w.units.iter().filter(|u| u.id != 0) {
            seen.insert(u.id);
            let round = self.round;
            let life = self.lives.entry(u.id).or_insert(Life {
                owner: u.owner,
                type_id: u.type_id,
                at: (u.x, u.y),
                since: round,
                trail: Vec::new(),
                moved: false,
                fought: false,
                built: !opening,
                idle: 0,
                alive: true,
            });
            if life.at != (u.x, u.y) {
                let back = life.trail.contains(&(u.x, u.y));
                let home = city_at(w, (u.x, u.y)).is_some();
                let ship = rules.unit_domain(u.type_id.into()) == Some(2);
                steps.push((u.owner, back, home, ship));
                life.trail.push(life.at);
                if life.trail.len() > TRAIL {
                    life.trail.remove(0);
                }
                (life.at, life.since, life.moved) = ((u.x, u.y), round, true);
            }
        }
        for (id, life) in &mut self.lives {
            life.alive &= seen.contains(id);
        }
        for (civ, back, home, ship) in steps {
            self.add(civ, "steps", 1);
            self.add(civ, "steps_back", i64::from(back));
            self.add(civ, "steps_ship", i64::from(ship));
            self.add(civ, "steps_back_ship", i64::from(back && ship));
            self.add(civ, "steps_into_city", i64::from(home));
            self.add(civ, "steps_back_into_city", i64::from(back && home));
        }
    }

    /// Once a round: who stands still, what is unused, where gold lies.
    fn round(&mut self, w: &WorldState, rules: &tot_kit::Rules) {
        self.units(w, rules, false);
        let mut rank: HashMap<(u16, u16), i64> = HashMap::new();
        let round = self.round;
        let mut found = Vec::new();
        for u in w.units.iter().filter(|u| u.id != 0 && u.owner != 0) {
            let t = usize::from(u.type_id);
            let (attack, domain) = (rules.unit_attack(t).unwrap_or(0), rules.unit_domain(t));
            if domain == Some(2) {
                found.push((u.owner, "ship_turns"));
                if w.units.iter().any(|c| {
                    c.id != 0
                        && c.owner == u.owner
                        && (c.x, c.y) == (u.x, u.y)
                        && rules.unit_domain(c.type_id.into()) == Some(0)
                }) && city_at(w, (u.x, u.y)).is_none()
                {
                    found.push((u.owner, "ship_turns_with_cargo"));
                }
            }
            if attack == 0 || domain != Some(0) {
                continue;
            }
            found.push((u.owner, "army_turns"));
            if city_at(w, (u.x, u.y)).is_some() {
                let n = rank.entry((u.x, u.y)).or_default();
                *n += 1;
                found.push((u.owner, "army_turns_in_city"));
                if *n <= 2 {
                    continue;
                }
            }
            if let Some(life) = self.lives.get_mut(&u.id) {
                if round - life.since >= STILL {
                    life.idle += 1;
                    found.push((u.owner, "army_turns_idle"));
                }
            }
        }
        for c in w.cities.iter().filter(|c| c.city_id != 0 && c.owner < 8) {
            let owner = c.owner as u8;
            found.push((owner, "city_turns"));
            match guards(w, rules, owner, (c.x, c.y)) {
                0 => found.push((owner, "city_turns_empty")),
                1 => found.push((owner, "city_turns_one_guard")),
                _ => {}
            }
        }
        for (civ, what) in found {
            self.add(civ, what, 1);
        }
    }
}

fn play(scenario: &Watched, lineup: LineUp, seed: u64) -> Result<String, String> {
    let mut s: HumanSession = scenario.session(lineup, None, seed)?;
    let rules = &scenario.resources().rules;
    let mut a = Audit {
        counts: vec![Counts::new(); 8],
        lives: HashMap::new(),
        attacked: vec![HashSet::new(); 8],
        round: 0,
        refusals: vec![BTreeMap::new(); 8],
    };
    let board = |s: &HumanSession| s.watched_board().cloned().ok_or("not watched");
    let mut before = board(&s)?;
    a.units(&before, rules, true);
    let start: Vec<i64> = (0..8)
        .map(|c| objective_score(&before, c, RULE).map_or(0, |o| o.own.into()))
        .collect();
    let (mut log_at, mut given, mut mover) = (s.order_log().len(), 0usize, s.watched_mover());
    let mut held: Vec<i64> = Vec::new();
    loop {
        let now = s.watched_mover();
        if now != mover {
            if let Some(civ) = mover.filter(|&c| c != 0 && given > 0) {
                a.add(civ, "turns", 1);
                a.add(civ, "orders", given as i64);
                if given >= ACTION_CAP {
                    a.add(civ, "turns_at_cap", 1);
                    let left = before
                        .units
                        .iter()
                        .filter(|u| {
                            u.id != 0
                                && u.owner == civ
                                && u.moves_left > 0
                                && !u.moved
                                && rules.unit_attack(u.type_id.into()).unwrap_or(0) > 0
                        })
                        .count();
                    a.add(civ, "army_unasked_at_cap", left as i64);
                }
            }
            (given, mover) = (0, now);
            let cities = before.cities.iter();
            held = cities
                .map(|c| guards(&before, rules, c.owner as u8, (c.x, c.y)))
                .collect();
        }
        if s.advance(1) == 0 {
            break;
        }
        let log = &s.order_log()[log_at..];
        let last = log.lines().rfind(|l| l.contains(" C ")).map(str::to_string);
        log_at = s.order_log().len();
        let Some(world) = s.watched_board() else {
            break;
        };
        if now.is_none() {
            a.round += 1;
            a.round(world, rules);
            before = world.clone();
            if s.deadline().is_some() {
                break;
            }
            continue;
        }
        let civ = now.unwrap_or(0);
        given += 1;
        let Some(line) = last else {
            // The turn's start: movement given back, cities grown.
            before.units.clone_from(&world.units);
            before.cities.clone_from(&world.cities);
            continue;
        };
        let (order, result) = line.split_once(" = ").unwrap_or((&line, ""));
        let words: Vec<&str> = order.split(' ').skip(4).collect();
        if let Some(why) = result.strip_prefix("rejected ") {
            *a.refusals[usize::from(civ)]
                .entry(why.to_string())
                .or_default() += 1;
        }
        // An order that changed no unit and no city needs no look at the board.
        let quiet =
            result.starts_with("rejected") || matches!(words.first(), Some(&"prod" | &"research"));
        if quiet {
            continue;
        }
        if words.first() == Some(&"move") && result.starts_with("attack") {
            let number = |i: usize| {
                words
                    .get(i)
                    .and_then(|w| w.parse::<usize>().ok())
                    .unwrap_or(0)
            };
            let (unit, at) = (number(1), (number(2) as u16, number(3) as u16));
            a.add(civ, "attacks", 1);
            a.add(civ, "attacks_won", i64::from(result.contains("won")));
            // 8 is an even fight of strengths.
            if let Some(odds) = before.attack_odds(rules, unit, at) {
                a.add(civ, "attacks_at_bad_odds", i64::from(odds.value < 8));
            }
            if let Some(u) = before.units.get(unit) {
                if let Some(life) = a.lives.get_mut(&u.id) {
                    life.fought = true;
                }
            }
            if let Some(city) = city_at(&before, at) {
                a.attacked[usize::from(civ)].insert(city);
            }
        }
        if words.first() == Some(&"unit-ai") && result.contains("fought") {
            a.add(civ, "attacks_native", 1);
        }
        for (slot, (was, is)) in before.cities.iter().zip(&world.cities).enumerate() {
            if was.city_id == 0 || was.owner == is.owner && is.city_id != 0 {
                continue;
            }
            a.add(was.owner as u8, "cities_lost", 1);
            a.add(civ, "cities_taken", 1);
            a.attacked[usize::from(civ)].insert(slot);
            // As it was held when the mover's turn began.
            let held = match held.get(slot).copied().unwrap_or(0) {
                0 => "cities_lost_empty",
                1 => "cities_lost_one_guard",
                _ => "cities_lost_more_guards",
            };
            a.add(was.owner as u8, held, 1);
        }
        before.units.clone_from(&world.units);
        before.cities.clone_from(&world.cities);
        a.units(&before, rules, false);
    }
    let end = s.deadline().map_or(before.clone(), |d| (*d.board).clone());
    let mut out = String::new();
    for civ in 1..8u8 {
        let c = usize::from(civ);
        let mut unused = [0i64; 4];
        for l in a
            .lives
            .values()
            .filter(|l| l.owner == civ && rules.unit_attack(l.type_id.into()).unwrap_or(0) > 0)
        {
            unused[0] += i64::from(l.built);
            unused[1] += i64::from(l.built && !l.moved && !l.fought);
            unused[2] += i64::from(l.fought);
            unused[3] += i64::from(l.idle > 0);
        }
        for (what, n) in [
            "army_built",
            "army_built_never_moved",
            "army_fought",
            "army_ever_idle",
        ]
        .into_iter()
        .zip(unused)
        {
            a.add(civ, what, n);
        }
        let own: Vec<_> = before
            .cities
            .iter()
            .filter(|c| c.city_id != 0 && c.owner == u16::from(civ))
            .map(|c| (c.x, c.y))
            .collect();
        for (slot, city) in before.cities.iter().enumerate() {
            if city.city_id == 0 || city.flags & OBJECTIVE == 0 || city.owner == u16::from(civ) {
                continue;
            }
            if own
                .iter()
                .any(|&o| distance(&before, o, (city.x, city.y)) <= REACH)
            {
                a.add(civ, "objectives_in_reach", 1);
                a.add(
                    civ,
                    "objectives_in_reach_never_attacked",
                    i64::from(!a.attacked[c].contains(&slot)),
                );
            }
        }
        a.add(civ, "gold_at_end", end.treasury[c].into());
        a.add(civ, "objectives_start", start[c]);
        a.add(
            civ,
            "objectives_end",
            objective_score(&end, civ, RULE).map_or(0, |o| o.own.into()),
        );
        a.add(
            civ,
            "army_at_end",
            before
                .units
                .iter()
                .filter(|u| {
                    u.id != 0
                        && u.owner == civ
                        && rules.unit_attack(u.type_id.into()).unwrap_or(0) > 0
                })
                .count() as i64,
        );
        a.add(civ, "cities_at_end", own.len() as i64);
        write!(
            out,
            "{{\"lineup\":\"{lineup}\",\"seed\":{seed},\"civ\":{civ}"
        )
        .map_err(|e| e.to_string())?;
        for (what, n) in &a.counts[c] {
            write!(out, ",\"{what}\":{n}").map_err(|e| e.to_string())?;
        }
        let refused: Vec<String> = a.refusals[c]
            .iter()
            .map(|(why, n)| format!("\"{why}\":{n}"))
            .collect();
        writeln!(out, ",\"refused\":{{{}}}}}", refused.join(",")).map_err(|e| e.to_string())?;
    }
    Ok(out)
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [path, lineup, wanted, ..] = args.as_slice() else {
        return Err("bot_audit SCENARIO LINEUP SEEDS [JOBS]".into());
    };
    let lineup = LineUp::parse(lineup)?;
    let mut seeds = Vec::new();
    for part in wanted.split(',') {
        let (a, b) = part.split_once('-').unwrap_or((part, part));
        let number = |t: &str| t.parse::<u64>().map_err(|_| "seeds as 1-12,20");
        seeds.extend(number(a)?..=number(b)?);
    }
    let jobs = args
        .get(3)
        .map_or(Ok(4), |j| j.parse::<usize>())
        .map_err(|_| "JOBS is a number")?;
    let (scenario, _) = from_words(path, None)?;
    let next = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..jobs.clamp(1, 64) {
            scope.spawn(|| {
                while let Some(&seed) = seeds.get(next.fetch_add(1, Ordering::Relaxed)) {
                    match play(&scenario, lineup, seed) {
                        Ok(text) => print!("{text}"),
                        Err(e) => eprintln!("seed {seed} failed: {e}"),
                    }
                }
            });
        }
    });
    Ok(())
}
