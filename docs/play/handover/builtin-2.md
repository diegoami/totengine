# Handover: `builtin-2`, our own AI for scenarios, watched or played against

State of 28 December 2026. For somebody who takes the work up and knows nothing of it. The full account, with every criterion and result, is [https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/builtin-2.md](https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/builtin-2.md); section numbers below are its sections.

## What it is, and what it may be used for

ToTEngine has several computer players. `original-units-1` rebuilds the original's AI. `builtin-1` is our own simple bot and stays exactly as it is, since saved games and listed wins depend on it. `builtin-2` is the better one.

- **The owner's decision**: `builtin-2` is for watched games and for characters. It is no opponent in a person's game, and no save names it. The default AI, the save format and the version are the owner's too.
- It is chosen by name: `--bots=builtin-2`, or for one seat `--bots=original-units-1,6=builtin-2`; in *Who plays whom*; in the example `arena`.
- It plays by what its civ may know: units in sight, cities known, and what a person reads off the screen (`player::Closer`: damage bars, walls, objectives, prices, which own unit ends the game by its death). Nothing hidden may be given to it.
- It is engine policy. Nothing in it is evidence of how the original plays.

How well it plays, as objectives at the deadline, one seat among `original-units-1`: about three times `builtin-1` (section 4), then 20.0 to 23.3 with the siege (section 6). The seats by the sea, a harder set: 10.4 to 12.1 with ships (section 9). Numbers of different sections come from different seats and builds and are not to be compared.

## Its parts

| Where | What |
| --- | --- |
| `crates/engine/src/ai/second.rs` | the policy: guards by the distance of the enemy, armies that follow a map of steps to the nearest foreign city, attacks by the chance of the battle, what is built and bought |
| `crates/engine/src/ai/second/road.rs` | an order in which cities are to fall, for characters. `builtin-2` itself has none (`road: None`). With a road, `builtin-2`'s own ships keep still, for the road has its own |
| `crates/engine/src/skills/odds.rs` | the exact chance of a battle, and who defends |
| `crates/engine/src/skills/landing.rs` | soldiers over the sea in waves. `builtin-2` calls it with its own fronts (`plan`, `berth`, `ashore`, `fleet`, `ship_type`); a character may use it as a `Skill` that orders by itself |
| `crates/engine/src/skills/keep.rs` | a unit whose death loses the game stays far from the enemy |
| `crates/engine/src/skills/{purse,strike,envoys}.rs` | for characters; `builtin-2` does not use them |

Settlers, research, paradrops and improvements are `builtin-1`'s. Tests: `ai/second/tests.rs`, `skills/tests/`.

Never compute a tile's index by hand; use the map's own helpers (`skills/tiles.rs`). Scenarios with several maps carry the map in `y`.

## How a change is judged

1. **Write the question and the criterion into `totengine-lab` and push them before the judged games.** Tune only on seeds 1 to 12; those games judge nothing.
2. Build two programs from the same commit, without and with the change: `cargo build --release -p totui --example arena --example order_log`, and copy them aside.
3. Play the same seeds with both, all other seats `original-units-1`. The game files are found through `CIVTOT_HOME`; they are private and never committed.

   ```bash
   # OUT BIN SEEDS, for example: without ./arena-0 1301-1348
   play() { mkdir -p $1; while IFS='|' read key file seats; do for s in $seats; do
     [ -s $1/$key.s$s.jsonl ] || $2 "$CIVTOT_HOME/$file" original-units-1,$s=builtin-2 $3 > $1/$key.s$s.jsonl
   done; done < seats.txt; }
   ```

   The fifteen main seats, `seats.txt`:

   ```text
   fall|FallRome/ROMFALL.scn|1 6 7
   bronze|Scenario/ToT_AE-1200BC/ae-1200b.scn|4 5
   hannibal|Scenario/Hannibal/Hannibal.scn|1 6
   wwii|Scenario/WWII/WWII.SCN|1 3
   civilwar|Scenario/CIVILWAR/civilwar.SCN|5 6
   napoleon|Scenario/NAPOLEON/napoleon.SCN|3 6
   alexander|Scenario/ALEXANDR/Alexandr.scn|1
   constantine|Scenario/ToT_Constantine/Const.scn|5
   ```

   The thirteen seats by the sea: Fall of Rome 2 4, Bronze Age 1 6 7, Hannibal 1 6, WWII 6, Napoleon 6, Alexander 2, Constantine 1, Crusades (`Scenario/CRUSADES/crusades.scn`) 1 6. On the machine used, 48 seeds of these on both sides took about four hours.
4. Read nothing before all games are played. A run that was cut off leaves a file with too few lines: delete it and start again; whole files are kept.
5. `python3 tools/bot_judge.py WITHOUT WITH` makes the table. It holds if the mean over all seats is higher with *chance alone* under 0.01 and no scenario is worse by the same measure. The unit is the seed.
6. Raw lines go into `https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/data/builtin-2/`, with a row in `https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/data/README.md`.
7. Show that the other bots play as before: `order_log HOME PART 32767 LINEUP 16` prints a hash of all orders, without and with the change (leave out the seconds when comparing).

**Take enough seeds.** The mean difference spreads by about 2 objectives from seed to seed. Twelve seeds find a gain of 3 and miss a gain of 1: ships failed with twelve seeds (section 7) and held with 48 (section 9).

**Do not mix builds.** Rules of the engine change often and move nearly every scenario game, so both sides are always played on one commit.

## Seeds that are used up

| Seeds | For |
| --- | --- |
| 1 to 12 | tuning, always open |
| 1001 to 1096 | the three parts, the whole, the ToTPP rules |
| 1101 to 1136 | siege |
| 1137 to 1148 | ships, first test |
| 1149 to 1164 | reserved for that test and never played |
| 1165 to 1188 | the unit kept back |
| 1189 to 1236 | ships, second test |
| 9201 to 9208 | looked at in passing |

From 1237 on they are fresh for `builtin-2`. The characters and the lab have ranges of their own; look into their reports before you take others.

## What was tried and failed, or brought nothing

- **City walls on the border, and a third guard** for a small threat: no difference (section 3).
- **Larger waves** over the sea, twice the garrison or at least five: no better.
- **Ships only with the gold the land leaves over**: no better (section 9).
- **`stack`**, counting a stack in the open by the scenario's rule: +0.1, kept because it is the rule, not because it helps.
- **Temper, hold and target** as traits of a character: nothing; not to be repeated (`https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/characters-plan.md`).
- Guesses about Carthage's gain from ships, no land targets and much gold, were both refuted by counting. The reason is still not known.

Weak spots that remain: with `builtin-2` in every seat the fronts of Napoleon, the American Civil War and Alexander hardly move; storms bring more attacks at bad odds; outside Hannibal ships gain less than one objective in the mean; many seats swing widely from seed to seed (the Huns between 3 and 40).

## Best next steps

1. **For characters first**, as the owner wants scenarios that play as meant and are won: give a character the skills its author's plan needs. Skills are cheap to reuse and `builtin-2`'s army comes with them.
2. **Fronts that stand still.** Find out with `examples/bot_audit` and `tools/bot_audit.py` why armies of equal strength do not attack, and whether gathering against one city instead of the nearest helps.
3. **Why ships help Hannibal so much more than the others.** Trace one seat where they bring nothing, such as Constantine 1 or Fall of Rome 2, before changing anything.
4. **Not yet played**: ships among `builtin-1`, and `builtin-2` with ships in every seat.

Three games to watch, with commands, stand at the end of section 9.

## Before a change goes to `main`

`make fmt clippy`, `make test`, `cargo test -p totui --features desktop`, `make check-browser`, and `python3 tools/test_scenario_inventory.py`. No test is weakened. Texts for the changelog and the evidence registry wait in `docs/tracks/fragments/builtin-2.md`.
