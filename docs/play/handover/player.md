# Handover: playing scenarios to win

Written on 2026-12-28 by the session that played the scenarios, for somebody who knows nothing of it. The catalogue of all specialized players and programs (scenario/seat, judged fresh seeds, controls, baseline and status) is [SPECIALISTS.md](https://github.com/diegoami/totengine-lab/blob/main/SPECIALISTS.md). The task was: take one seat of a scenario, win it by hand as an honest person would, then write a program that repeats the
win, then prove it on games nobody has looked at. This is separate from the computer players of the engine: a program here sits in a person's seat and sees only what the seat sees.

## 1. Where things stand

| Scenario, seat | By hand | The program | Commit it was judged at | Best next step |
| --- | --- | --- | --- | --- |
| Falklands, British | won, seed 1 | **24 of 24**, seeds 10001 to 10024 (original's AI 12, idle 0) | `81a3d6e` | none; done |
| Hannibal, by points, `hannibal.py` | won, seed 31 (first of five parts) | **23 of 24**, seeds 3401 to 3424 (AI 0, idle 0) | `f572cf8` | none; the road program is the better answer |
| Hannibal, the author's five parts, `hannibal_road.py` | won on turn 74, second try on seed 51 | **24 of 24**, seeds 3701 to 3724 (AI 0, idle 0) | `81a3d6e` | see the trap below |
| The Fall of Rome, West Romans | **not** won by hand | **23 of 24**, seeds 5001 to 5024 (AI 2, idle 0) | `81a3d6e` | none needed; seed 5008 a stalemate |
| American Revolution, British | won, 28 of 34 points, seed 41 | **not judged**; best practice 17 of 48 | none | measure anew, then the middle game |
| Alexander, Macedonians | **not** won | **not** won, 7 to 10 of 21 points | none | hard; take it last |
| Napoléon I, French | **not** won; stopped at turn 51 of 120 | none | none | a fresh game on a new seed |
| The American Civil War | not begun | none | none | by hand first |

The three judgements at `81a3d6e` were on the engine of `2019d893`. When computer play changes, a win rate belongs to the old engine: judge again on fresh seeds before saying it still holds. After main
(`8266bba7`) was merged for this handover, only four Falklands games (seeds 1 to 4, all won) were played as a check that everything runs.

`hannibal_road.py` in the tree is **not** letter for letter the judged one: it can fetch ten men back to Sicily when Lilybaeum is still Roman eight turns after its time. It played four seeds (48, 63, 65, 3721) to the same turn as the
judged version, and has no judgement of its own. For the proven program take the file from `81a3d6e`.

## 2. How to play

Build once, and point to an installation of the game with the scenario in it (which files each needs: [scenarios](../../scenarios.md)):

```sh
cargo build --release -p totui --example seat --example arena
export CIVTOT_HOME=/path/to/CIVTOT          # in every shell
```

| File in `tools/player` | What it is |
| --- | --- |
| `seat.py` | the seat: `Seat(scenario, civ, seed)`, `act(order, ...)`, `state`; `replay`, `resume`. What the orders are: [protocol](../protocol.md). `SEAT=` picks another engine build |
| `advisor.py`, `tactics.py`, `army.py`, `campaign_trace.py` | [Read-only advice, checkpoint tracking and replay](../campaign-tools/README.md). Label assisted hand games separately. |
| `skills.py`, `landwar.py`, `fleet.py`, `purse.py` | what every program shares: odds, paths, garrisons; the war on land; ships; money |
| `falklands.py`, `rome.py`, `hannibal.py`, `hannibal_road.py`, `independence.py`, `alexander.py` | one program a scenario, each with `SCENARIO`, `CIV`, `PLAYER` |
| `hand.py` | a prompt for playing by hand; the engine stays up between two calls. `?` lists the orders, `py EXPR` runs anything on the seat `p`, `H` is your own file of shorthands (`PLAYER_HELPER`), read afresh each time |
| `napoleon_hand.py` | my shorthands for Napoléon |
| `beside.py`, `together.py`, `disturbed.py` | [a program beside a person](../together.md), what the person's record says, and a program that is interrupted all the time |
| `judge.py` | a program on many seeds; `--idle` only ends the turns; `--orders DIR` keeps the records |
| `trial.py` | the same seeds with other settings, for practice |

**By hand:**

```sh
PLAYER_HELPER=tools/player/napoleon_hand.py python3 tools/player/hand.py serve /tmp/a.sock Scenario/Napoleon/Napoleon.scn 6 3 &
printf 's\nc\nu\n' | python3 tools/player/hand.py ask /tmp/a.sock
```

**Keep, go on, show again:**

- `save FILE` in `hand.py` writes the position and `FILE.orders`, all orders so far. The position derives from the game's files: **never put it into git.** `.orders` files hold only orders and may be committed.
- An unfinished record goes on: `python3 tools/player/seat.py resume GAME.orders /tmp/a.save`, then serve the same scenario, seat and seed and give `load /tmp/a.save`.
- A finished one is proved by `python3 tools/player/seat.py replay GAME.orders`: it must end on the recorded board. If it is refused, use the commit named in the file.
- To watch: `cargo run --release -p totui --bin totplay -- --replay=GAME.orders --film`; `--speed=4 --turn=N` jump ahead.

**The original's AI in the same seat:** `target/release/examples/arena SCENARIO.scn original-units-1 SEEDS 4`, with the absolute path of the scenario.

**How long it takes**, on 4 cores with four games at a time (seconds are of one game while four run; a judgement of 24 games is six times that):

| Program | One game | 24 games |
| --- | ---: | ---: |
| Falklands | 4 to 8 s | under a minute |
| American Revolution | 45 to 60 s | 5 to 6 min |
| Alexander | 1 to 2 min | 6 to 12 min |
| Rome | 3 to 8 min | 20 to 50 min |
| Hannibal's road | 6 to 8.5 min | 35 to 50 min |
| Hannibal by points | 13 to 16 min | 75 to 100 min |

The other two arms cost a quarter of that at most. Replaying Napoléon's 51 turns takes 5 to 6 minutes. Start long runs with `setsid nohup ... &` if your shell can be closed.

## 3. How a judgement is made

1. Practise on a few seeds, watch why games are lost, mend that. **Never pick settings by trying seeds until they win.**
2. Freeze: commit the program, and work from a separate checkout of that commit (`git worktree add`), with its own build.
3. **Write the criterion before any game**: which seeds, how many wins, what counts as a win, that a crash or a hang is a loss, which engine. Push it.
4. **At least 24 seeds nobody has played or looked at.** After you have looked at them they are practice seeds for ever.
5. **Three arms on the same seeds**: the program, the seat that only ends its turns, the original's AI in the seat. Without the third, a win may only show an easy seat; the AI wins 12 of 24 in the Falklands.
6. Read the verdicts and reasons, not only the count of wins. Report the games lost and why.
7. **If something breaks, give both numbers.** The road's first run was 0 of 24 by the letter, because the judge's connection closed badly after the end, and 24 of 24 by replay. Both are written down, and a second run on fresh seeds was made.
8. Compare two versions seed by seed on the same seeds. One game's luck is large: the British points have a standard deviation of 6 from seed to seed.

**Seeds used up.** For a new judgement take none of these, for any program of that scenario:

| Scenario | Used |
| --- | --- |
| Falklands | 1 to 21, 1001 to 1024, 7001 to 7024, 8001 to 8024, 10001 to 10024 |
| Hannibal, both programs | 31 to 65, 3101 to 3124, 3201 to 3212, 3401 to 3424, 3501 to 3524, 3601 to 3624, 3701 to 3724, 9401 to 9404 |
| Rome | 1 to 16, 77, 2001 to 2024, 4001 to 4024, 5001 to 5024, 9001 to 9012, 9101 to 9112, 20001 to 20024 (retired after partial run), 26101 to 26112, 26201 to 26206, 26301 to 26303 |
| The Rise of Rome | 1 to 12 in practice and 52101 to 52124 in the [Prince judgement](../rise-of-rome/prince-judged.md). Keep 51101 to 51124 reserved for Deity. |
| American Revolution | 41 to 88 |
| Alexander | 1 to 3, 11 to 14, 21, 20001, 20002, 20003 |
| Napoléon | 1, 2 |

Small numbers were used loosely in development and not always written down. Begin at 20001 and you are safe.

## 4. Each scenario: how it is won, and its traps

**Falklands** ([plan](../falklands/strategy.md)). Trap: the scenario counts what Argentina holds, so the AI is given victories a person would not call so.

**Hannibal** ([plan](../hannibal/strategy.md), [road](../hannibal/road.md)). Archers in masses, sell what costs upkeep, ships carry them. From part 2 on the war is lost when the unit Hannibal dies: keep him at Castrum Album with four
guards and never let him travel near an enemy. Trap in `hannibal.py`, left as judged: it can repeat a refused order for ever with men aboard a ship. Tried and harmful: keeping eight men in Sicily from the start (11 of 12 where the
judged version won 12).

**Rome** ([plan](../rome/strategy.md)). Stay home, make money, buy and storm late. It needs the ToTPP rules the scenario asks for, which are on by default.

**American Revolution** ([hand game](../independence/diary.md), [every trial](../independence/practice.md)). First measure the program as it is on the present engine. Do not go on turning settings: of about twenty tried in rounds of 24 or 48
games two together were kept. The program has 14 points on turn 20 and hardly gains after turn 40. By hand Philadelphia fell on turn 21 and York on turn 35, with 24 points on turn 35. So watch some games
between turns 20 and 45 beside the hand game's diary and find what the army does instead. Traps: three on one square are three dead; a town without walls loses a citizen for each beaten defender and burns.
The hand game was played with part of the events file known (reinforcement dates); the program uses nothing of it.

**Alexander** ([plan](../alexander/strategy.md), [diary](../alexander/diary.md)). Macedonia makes 16 to 55 shields a turn. The best idea left: hold 11 points, and take the other ten in the last three turns with gold, Diplomats and a fleet.

**The American Civil War.** Not begun. The version meant is the Scenario League's (its page is "American Civil War" in the Scenario League wiki, a `.rar` file), not the one of the Test of Time disc. I had downloaded it and found no program to
unpack `.rar`. Treat a downloaded archive as untrusted: a folder of its own outside the repository, run nothing from it. First see whether the engine plays it as meant, then play by hand.

## 5. Napoléon I: begin anew

The game on seed 2 is recorded to turn 51 (`docs/play/napoleon/seed2-to-turn-51.orders`: commit `a0c9e6b1`, corrections 1941895574). A record gets its board only at the end of a game, so this one has none; replayed it gives turn 51,
52 towns, 127 units, 280 francs. It did so on this branch with main of 2026-12-28 merged too (`8266bba7`). Nothing in it was taken back. Austria made peace on turn 8, Prussia and Russia on turn 35. Then France shrank, and five of ten cities is all it holds. **I recommend a fresh game on a new seed**, not this one.

**The lessons, in the order of what they cost:**

1. **Hold the coast from the first month.** Two or three regiments and a gun in Calais, Le Havre, Anvers, Amsterdam, Brest, Nantes, Bordeaux, Toulon, before the army goes east. The British land where one regiment stands.
2. **Homes inland.** When a town falls, every unit it supports is gone, wherever it stands. The ports recruit and the ports fall. `home` (`home_city`) while a regiment stands in Paris, Metz, Orléans, Leipzig or another safe town with shields left.
3. **The allies over every month.** Their recruits wait on the second map until ordered over (`cross`). Rows there count from 1024: a unit on (81, 1081) stands on Frankfurt, (81, 57). `H.allies(p)` does it. I found 44 units there after almost four years.
4. **Fewer guns, more regiments.** Guns open every town, but whoever stands before them dies; I had batteries alone on the road too often. Guns in a town with two regiments are the safest thing there is.
5. **No empty town, and no town with guns alone.** `H.empties(p)` lists them.

**What works:** `k` makes shells, half a move is enough for one; take the gun in hand first (`pick`), then Napoléon beside it adds half to a shell, but not inside a town (`H.ledfire`). Shoot a town empty, walk in, the same day. Regiments seldom
take a town. Sell what the peace does not need in the first month. The peace of Tilsit needs Berlin, Dresden, Königsberg, Lublin, Magdeburg, Münster, Thorn and Warszawa at once and gives back only Berlin, Breslau, Königsberg and Stettin.
Consider Danzig, an objective city, before that peace. A month by hand took me one to three rounds of orders; 120 months are a long game.

**Traps:** in winter a move has 6 parts, not 12: use `p.parts`. `foes_at` also names powers at peace; my `sweep` once shot at Prussia for that reason, and now fights only the powers in `ENEMY` (Spain and England). `H.reserves` sends men away from towns that need them.
"civ 7's unit attacked" without a name is usually no attack but a unit lost with its home town; that fault of the news is reported.

More: [diary with every mistake](../napoleon/diary.md), [notes on the rules](../napoleon/notes.md). I had read parts of the scenario's script while looking for that fault, and one passage a player would not know: when the Confederation of the Rhine can fall apart. I did not use it.

## 6. House rules that proved themselves

- A loss is a loss. Going back is for learning; a game with something taken back is never shown as a win without saying so.
- The program may know what a person sees and what the ReadMe tells, not the events file. Where I knew more, the diary says so.
- Count before writing a number down, and look at the games before believing the count.
- Do not mend the engine to win. Write a fault down with its reproduction.
