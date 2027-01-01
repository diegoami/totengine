//! Lets a scenario play itself to its end, nobody in any seat, and writes down the whole board turn by turn, as JSON lines: for
//! `tools/player/why_lost.py`, which makes a page of facts of it. Here are names of the installation in, and what no side sees.
//!
//! cargo run --release -p totui --example whole_game -- SCENARIO LINEUP SEED [difficulty=0..5] [barbarians=0..3]
//!
//! The first line has the names, the rules of the units, the objectives and the thresholds; then one line a round, with what
//! happened in it and how the board stands after it; and last the verdicts.
use engine::human::{Sight, Standing};
use engine::lineup::LineUp;
use engine::victory::{objective_score, ObjectiveCountRule};
use engine::WorldState;
use serde_json::{json, Value};
use totui::watched::from_words;

const RULE: ObjectiveCountRule = ObjectiveCountRule::TotppMajorObjectives;
/// For a scenario without a limit of its own.
const LONGEST: u32 = 400;

fn bond(pact: Standing) -> &'static str {
    match pact {
        Standing::War => "War",
        Standing::CeaseFire => "CeaseFire",
        Standing::Peace => "Peace",
        Standing::Alliance => "Alliance",
    }
}

fn board(w: &WorldState, rules: &tot_kit::Rules) -> Value {
    let points: Vec<i32> = (0..8)
        .map(|c| objective_score(w, c, RULE).map_or(0, |o| o.own))
        .collect();
    let cities = w.cities.iter().enumerate().filter(|(_, c)| c.city_id != 0);
    let cities: Vec<Value> = cities
        .map(|(slot, c)| {
            let riots = u8::from(c.flags & 1 != 0);
            let food = c.food_box as i16;
            let spare = i32::from(c.gross_shields) - w.unit_support(rules, slot);
            json!([
                slot,
                c.owner & 15,
                c.x,
                c.y,
                c.size,
                c.building,
                riots,
                food,
                spare
            ])
        })
        .collect();
    let units = w.units.iter().enumerate().filter(|(_, u)| u.id != 0);
    let units: Vec<Value> = units
        .map(|(slot, u)| json!([u.id, u.owner, u.type_id, u.x, u.y, slot, u.home]))
        .collect();
    json!({"turn": w.turn, "points": points, "gold": w.treasury, "cities": cities, "units": units})
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [path, lineup, seed, levels @ ..] = args.as_slice() else {
        return Err("whole_game SCENARIO LINEUP SEED [difficulty=0..5] [barbarians=0..3]".into());
    };
    let seed = seed.parse().map_err(|_| "SEED is a number")?;
    let (mut scenario, _) = from_words(path, None)?;
    let (mut difficulty, mut barbarians) = (None, None);
    for word in levels {
        let level = |name: &str, most: u8| {
            let level = word.strip_prefix(name)?.parse().ok();
            level.filter(|&l| l <= most)
        };
        match (level("difficulty=", 5), level("barbarians=", 3)) {
            (None, None) => return Err(format!("{word}: difficulty=0..5 or barbarians=0..3")),
            (d, b) => (difficulty, barbarians) = (d.or(difficulty), b.or(barbarians)),
        }
    }
    scenario.at_levels(difficulty, barbarians);
    let mut s = scenario.session(LineUp::parse(lineup)?, None, seed)?;
    let rules = &scenario.resources().rules;
    let names = rules.unit_names();
    let kinds: Vec<Value> = (0..rules.unit_types())
        .map(|k| {
            json!({"name": names.get(k), "attack": rules.unit_attack(k), "defense": rules.unit_defense(k),
                "domain": rules.unit_domain(k), "role": rules.unit_role(k),
                "hp": rules.unit_hits(k), "firepower": rules.unit_firepower(k)})
        })
        .collect();
    let w = s.watched_board().ok_or("nobody watches")?;
    let cities = w.cities.iter().enumerate().filter(|(_, c)| c.city_id != 0);
    let cities: Vec<Value> = cities.map(|(slot, c)| json!([slot, c.name])).collect();
    // In some scenarios each wonder is a point for whoever has its city, wherever that lies.
    let wonders: Vec<Value> = engine::victory::city_objectives(w)
        .into_iter()
        .filter(|o| o.wonders != 0)
        .map(|o| json!([o.city, o.wonders]))
        .collect();
    let counts = w.ai_state.scenario_flags.is_some_and(|f| f & 4 != 0);
    let objectives: Vec<Value> = engine::victory::city_objectives(w)
        .into_iter()
        .map(|o| json!([o.city, o.points(RULE)]))
        .collect();
    let civs: Vec<Value> = (1..8u8)
        .filter(|&c| w.civ_alive(c))
        .map(|c| json!([c, w.civ_name(c)]))
        .collect();
    let bonds: Vec<Vec<Value>> = (0..8)
        .map(|a| {
            let of =
                |b: usize| Standing::of(w.diplomacy[a][b]).map_or(Value::Null, |p| bond(p).into());
            (0..8).map(of).collect()
        })
        .collect();
    let set = scenario.saved.objectives.map(|o| {
        json!({"decisive_victory": o.decisive_victory, "marginal_victory": o.marginal_victory,
            "marginal_defeat": o.marginal_defeat, "decisive_defeat": o.decisive_defeat, "protagonist": o.protagonist()})
    });
    println!(
        "{}",
        json!({"lineup": lineup, "seed": seed, "width": 2 * w.map.stored_w, "flat": w.game_flags & 0x8000 != 0, "civs": civs, "kinds": kinds,
            "cities": cities, "objectives": objectives, "wonders_count": counts, "wonders": wonders, "thresholds": set, "bonds": bonds,
            "difficulty": s.difficulty(), "barbarian_level": s.barbarian_level(), "begins": board(w, rules)})
    );
    let (mut rounds, mut taken, mut fights, mut pacts) = (0, Vec::new(), Vec::new(), Vec::new());
    let mut gone = Vec::new();
    while rounds < LONGEST {
        let Some(step) = s.watch_step() else { break };
        for sight in step.sights {
            match sight {
                Sight::Battle {
                    attacker,
                    defender,
                    at,
                    won,
                    fell,
                    ..
                } => fights.push(json!([
                    attacker.0, attacker.1, defender.0, defender.1, at.0, at.1, won, fell
                ])),
                Sight::City { name, at, from, to } => {
                    taken.push(json!([name, at.0, at.1, from, to, step.civ]))
                }
                Sight::Gone {
                    kind,
                    owner,
                    at,
                    by,
                    ..
                } => gone.push(json!([owner, kind, at.0, at.1, by])),
                Sight::Pact { by, with, now } => pacts.push(json!([by, with, bond(now)])),
                _ => {}
            }
        }
        if step.civ.is_some() && s.deadline().is_none() {
            continue;
        }
        rounds += 1;
        let over = s.deadline().map(|d| d.board.clone());
        let Some(w) = over.as_deref().or(s.watched_board()) else {
            break;
        };
        let mut line = board(w, rules);
        line["taken"] = std::mem::take(&mut taken).into();
        line["fights"] = std::mem::take(&mut fights).into();
        line["gone"] = std::mem::take(&mut gone).into();
        line["pacts"] = std::mem::take(&mut pacts).into();
        println!("{line}");
        if over.is_some() {
            break;
        }
    }
    let end = s.deadline().map(|d| {
        let of =
            |c: u8| objective_score(&d.board, c, RULE).map(|o| json!([o.own, o.verdict.name()]));
        json!({"deadline": d.turn, "verdicts": (0..8).map(of).collect::<Vec<_>>()})
    });
    println!("{}", end.unwrap_or(json!({"deadline": null})));
    Ok(())
}
