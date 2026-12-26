# Row 8 — `original-units-1` against the bar of decision 0010

Row 8 of [the goal list](../../codex-goal.md): does the policy meet the proposed bar of [decision 0010](../../decisions/0010-unit-ai-wiring.md)? Branch `claude/row8-wide-comparison`. A measurement: **no rule or policy changed**, no save,
checkpoint or recording format changed. All numbers are **engine runs**; the original game was not run.

## Answer

**Not yet.** Every game ran to its end and the speed is well inside the bar, but 14 of the 96 `original-units-1` games count **missing locals**, and the bar says none. The cause is a small fault of ours that leaves a
transport stuck (below). The default stays `builtin-1`; switching it is the owner's decision.

## The bar, point by point

| Point of decision 0010 | Met? | Measured |
| --- | --- | --- |
| 1. The land path replays natively in sequence, E3 to E6 are in | yes (not re-run here) | rows 1 to 7 of the goal list are done |
| 2. Matched decisions: share and every class of difference reported | yes | row 7, not measured again: **9,852 of 9,961** whole visits equal (98.9%); 78 more differ only in the kept noticed byte; 31 differ after reads of stack garbage ([`ai-visit-live.json`](../../evidence/ai-visit-live.json), [row 7](row7.md)) |
| 3a. 32 seeds at three difficulties reach the end without a panic | **yes** | 192 of 192 games (both policies), none failed |
| 3b. … without a missing local | **no** | 228 reads in 14 games, all of `-0xa8` |
| 3c. … cut off at 21 runs above an agreed share | **not judged**: no share was agreed | Chieftain 0.82%, King 1.26%, Deity 1.26% of all visits; per game 0.02% to 3.44%. Row 7 showed for its eight Prince games that such cut-offs are the original's own; that was not repeated here |
| 3d. At most twice `builtin-1`'s time | **yes** | 0.46 of its time overall; the worst of 18 pairs 1.52 |
| 4. Comparison with `builtin-1` over the same seeds | yes | the tables below |
| 5. Observation of the original on the owner's machine, and the owner's play in both clients | **not measured** | the owner's |

No game had a unit sent off the map (`off_the_map` 0).

## How it was measured

`original_ai_games` (release) under the installed Original rules, seeds 1 to 32 (world and gameplay seed), difficulties 0 (Chieftain), 3 (King) and 5 (Deity), 520 rounds, without `tribes`, five civs. The engine is main at
`81267ed`; only the example was changed: an optional difficulty argument (without it, standard output is byte for byte as before, compared on seed 1 for both policies) and the time and a few more counts on standard error.
`tools/original_ai_wide.py` runs the games (four side by side), keeps every output, and collects [`original-units-wide-v1.json`](../../evidence/original-units-wide-v1.json), one row per game.
Main gained rows 9 (first part) and 10 while the games ran; they are merged into this branch but **the numbers are those of `81267ed`**. On the merged head the case below still shows, lint and goldens pass, and the long games were not repeated.
The time was measured apart, one game at a time on the otherwise idle 4-core cloud container, seeds 1 to 6, both policies in turn; those 36 games gave the same standard output as in the batch.

A game at King ends at round 471 and one at Deity at round 421 by the date limit. So the difficulties are not comparable round for round, and games won by conquest are shorter still.

## Speed

| Seeds 1 to 6, seconds summed | `original-units-1` | `builtin-1` | Ratio | Per pair |
| --- | ---: | ---: | ---: | ---: |
| Chieftain | 98 | 432 | 0.23 | 0.12 to 0.60 |
| King | 233 | 431 | 0.54 | 0.23 to 1.46 |
| Deity | 283 | 474 | 0.60 | 0.26 to 1.52 |
| All 18 pairs | 614 | 1,336 | 0.46 | 0.12 to 1.52 |

## The comparison

Median over the 32 seeds (lowest–highest), at the end of each game. A campaign has one policy for all civs, so this compares two kinds of game, not two opponents. `original` is `original-units-1`, `builtin` is `builtin-1`.
"Wars begun" counts each time a pair of civs started to be at war. "Never moved" is a unit at least 20 rounds old that never left the tile it was first seen on.

| | Chieftain `original` | Chieftain `builtin` | King `original` | King `builtin` | Deity `original` | Deity `builtin` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| civs alive | 4 (1–5) | 3.5 (2–6) | 4 (1–5) | 3 (2–6) | 4 (1–6) | 3 (2–6) |
| games won by conquest (of 32) | 3 | 0 | 2 | 0 | 4 | 0 |
| round reached | 520 (292–520) | 520 (520–520) | 471 (318–471) | 471 (471–471) | 421 (260–421) | 421 (421–421) |
| cities | 31 (15–42) | 42 (23–71) | 34.5 (16–42) | 43 (3–68) | 34 (14–46) | 42.5 (19–67) |
| population | 258 (69–465) | 173 (71–298) | 349 (125–573) | 188 (9–326) | 362 (96–833) | 174.5 (59–323) |
| fighters and defenders | 126.5 (56–227) | 261 (100–572) | 246.5 (66–447) | 356.5 (19–622) | 304 (87–511) | 312.5 (121–655) |
| ships | 16 (1–51) | 0 (0–0) | 47.5 (11–145) | 0 (0–0) | 52.5 (3–240) | 0 (0–0) |
| aircraft | 0 (0–8) | 0 (0–0) | 2 (0–75) | 0 (0–0) | 1.5 (0–214) | 0 (0–0) |
| Settlers | 33 (6–58) | 15 (2–30) | 63.5 (21–107) | 14.5 (0–30) | 69 (22–151) | 15 (2–30) |
| Diplomats and caravans | 3 (0–10) | 0 (0–0) | 6.5 (1–27) | 0 (0–0) | 8 (2–20) | 0 (0–0) |
| buildings | 239 (27–417) | 95 (26–242) | 384.5 (104–645) | 148 (7–251) | 434.5 (78–804) | 127 (49–265) |
| wonders | 0 (0–0) | 0 (0–0) | 25 (8–28) | 0 (0–0) | 25 (9–28) | 0 (0–0) |
| advances of the living civs | 158 (21–310) | 80.5 (48–130) | 214 (29–351) | 83.5 (35–141) | 222.5 (47–396) | 82.5 (47–162) |
| cities that changed hands | 7 (0–21) | 19 (1–46) | 11 (1–31) | 16.5 (4–78) | 9.5 (2–43) | 16.5 (1–98) |
| wars begun | 15.5 (6–26) | 1 (0–2) | 15 (7–23) | 1 (0–3) | 14 (4–25) | 0.5 (0–3) |
| peaces begun | 9 (0–25) | 0 (0–0) | 11.5 (2–21) | 0 (0–0) | 12.5 (4–23) | 0 (0–0) |
| alliances begun | 0 (0–0) | 0 (0–0) | 1 (0–3) | 0 (0–0) | 1 (0–4) | 0 (0–0) |
| units bribed | 0 (0–5) | 0 (0–0) | 8.5 (0–28) | 0 (0–0) | 8 (0–112) | 0 (0–0) |
| old units that never moved, % | 30 (7–50) | 8.6 (5.7–17) | 21 (4–28) | 9.6 (3.7–25) | 16 (4–35) | 9.5 (5.5–25) |
| never moved and outside a city | 0 (0–4) | 0 (0–7) | 0 (0–1) | 0 (0–5) | 0 (0–1) | 0 (0–6) |

No cease-fire was begun in any game. `original-units-1` has fewer cities with more people and buildings, builds wonders, ships and aircraft, and makes war and peace; `builtin-1` does none of the last four.
The larger share of its units that never moved are units in cities (nearly none outside); that they are garrisons is an inference from that.

## Suspected defect: a transport is stuck, and its visit counts a missing local

**Smallest way to see it** (a few seconds):

```bash
target/release/examples/original_ai_games "$CIVTOT_HOME/Original/Rules.txt" 32 original-units-1 242 romans 5
# the last line has `missing: 1, last_missing: 168` (0xa8)
```

Civ 4's transport (unit id 386, type 33) at (33, 23), go-to (33, 25). The visit ends without acting, its movement spent, and the same happens in each following round. Over the 96 games: 228 such reads in 14 games; the most in one
game are 67 (seed 32, Deity), 59 (seed 4, Chieftain), 29 (seed 26, King), 24 (seed 3, Chieftain) and 23 (seed 8, Deity). Every case looked at (seeds 3, 26, 32 and 8) is a transport repeating round after round.

**Cause** (found with a temporary print, reverted): `-0xa8` and `-0x60` start with a stand-in value (`first_locals`, `STALE` in `native_ai/run.rs`). Where the composed code hands on to the sea section, `run.rs` (line 665 at `81267ed`, 672 on the merged head) rebuilds the
frame from the writes alone (`UnitAiFrame::new(run.writes)`), so the stand-ins are gone; a second entry in the same run that reads `-0xa8` before writing it finds nothing. With the stand-ins kept at that line, the four cases
above (seeds 32 and 8 at Deity, 3 at Chieftain, 26 at King) showed no miss any more. **Not repaired here.** Not checked: whether the transports carry passengers, how each got free, and what the games look like with the repair.

Row 7's eight games (Prince, seeds 1 to 8) have no missing local, which is why it did not show before.

**Repaired when merging** (orchestrator, 2026-12-26): `locals_on_to_the_sea` in `native_ai/run.rs` keeps the stand-ins the walk did not write. The 14 games were played again: 0 missing locals, 0 units off the map, no panic. The other 82 games never read the value and so stay as they are. Point 3b now reads **yes**.
The rows of these 14 in `original-units-wide-v1.json` and the medians above are those from before the repair.

## The strangest games

| Game | What is odd | Finding |
| --- | --- | --- |
| seed 32, Deity (and 13 others) | missing locals | **broken**, above |
| seed 19, Chieftain | the fewest people (69), buildings (27) and advances (21) | civ 5 conquered all by round 292; it founded and fought throughout (27 foundings, 15 captures). The advances are those of the one civ left. No stall seen |
| seed 24, all difficulties | cities stop near 14 to 16 from early on; the fewest cities at Deity (14) | `builtin-1` is also small on this seed (23, 3 and 19 cities), so the map looks poor. Not looked into further |
| seed 12, Deity | 112 units bribed, the next highest 42 | the game runs normally otherwise (39 cities, three civs, 25 wonders). Single bribes were not traced |
| seed 24, King, `builtin-1` | 3 cities, 9 people | the baseline, not the policy under test: no Settler from round 100 on, and the cities dwindle |

No civ of an `original-units-1` game with five or more cities had at most one building per city, and the largest stack outside a city that stood still for 100 rounds was 3 units.

## Recommendation to the owner

1. **Keep `builtin-1` the default for now.**
2. Repair the stand-in locals (one line, a test), then play the 14 games again with all goldens; point 3b should then read "yes", which is to be shown and not assumed.
3. Agree a share for point 3c, or drop it in favour of row 7's native comparison.
4. Point 5 is left to you: play it in both clients. The switch is a choice about play, not only about these numbers: games become a different kind of game (wars, ships, wonders, fewer and larger cities, longer garrisons).

## For the registries

**`docs/codex-goal.md`**, row 8: "measured ([row 8](tracks/fragments/row8.md)): no panic, speed within the bar, missing locals in 14 of 96 games (a stuck transport); repair and repeat those games".

**`docs/tracks/STATUS.md`**: "Row 8: the bar of decision 0010 is not met yet: a transport reads a missing local; speed 0.46 of `builtin-1`. `builtin-1` stays the default."

**`docs/evidence/README.md`**:

> [`original-units-wide-v1.json`](original-units-wide-v1.json): 192 long games, seeds 1 to 32 at Chieftain, King and Deity, `original-units-1` and `builtin-1`, one row each, and 18 timed pairs, by `tools/original_ai_wide.py` (engine runs). [Row 8 fragment](../tracks/fragments/row8.md).

**`Makefile`** (`test`): `python3 -m py_compile tools/original_ai_wide.py`

**`CHANGELOG.md`, `AGENTS.md`, `docs/scenario-engine-baseline.json`**: nothing.
