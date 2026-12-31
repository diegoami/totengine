# Battles on the screen

Owner, 2026-12-31: "When I do a ground attack there is no animation, I am not even sure what happened."
`crates/engine/src/fights.rs`, `client/battles.rs`, `client/play.js`, `client/desktop.rs`.

## The original

*Static*, `civ2.bak`; nothing here was executed or seen in a window.

- The battle is `0x541425`, its rounds the loop about `0x5439a2..0x54401c`. For each of the eight players that looks on, a hit
  calls `0x5400a0` with the square of the one that is hit (`0x543d28` where the attacker hits, `0x543f05` where it is hit),
  directly for the player at this machine and by a message for the others. A comparison before it (`0x543cbe`, `0x543e98`)
  leaves some rounds out; what it compares was not read to the end.
- `0x5400a0` finds the square in up to eight map windows and draws there.
- `Icons` has eight pictures of 32 x 32 from (1, 356), 33 apart: dark specks that spread. `Tiles.dll` has as resource 85
  eleven pictures of a nuclear cloud. That these are the pictures of a battle and of a strike is taken from what they show.
- No Game Option of the original leaves battles out.

## Here

- **The rounds are those fought.** The engine notes who was hit in each round and by how much, only for a session that asks
  (`HumanSession::tell_fights`). It draws no lot, and neither checksum nor checkpoint changes
  (`the_blows_are_those_of_the_battle_and_change_nothing`). Programs that play a seat, and watched games, never ask.
- **What is told**: the person's own battles, those against it, and those on a square it sees. An attacker that stood out of
  sight is not shown before it strikes. Of a nuclear strike by others only the person's own losses are named.
- **The play** belongs to the frame (`Frame::play`): the screen meanwhile, the pictures with their times, and what follows.
  The adapters play it by themselves, so in the person's turn no tick is needed and no input is late. In the others' turn the
  next tick waits for its end.
- **The list beside the map** has what it had before while the battle is on the screen, or a promotion would tell its end.
- **What happened** stays under the pointer for up to eight seconds more.
- **Lengths** (ours): 220 ms toward the enemy, up to 980 ms for all rounds, 360 ms for the end, and the words for 2.8 s (1.8 s
  for a battle between others). "Fast piece slide" halves all but the words. More than 20 rounds are drawn two and more at once.
- **Keys**: a click, Esc, Enter and the space bar skip to the words and are spent on it, for 300 ms more too. Any other key
  ends the battle and is the order it always is, unless a box waits behind the battle: then it only skips.
- The winner stays on its square, as the rules have it. A flash lies behind the original's dark specks, which hardly show.
- Without the installation's pictures simple shapes stand for the explosion and the cloud.
- An own unit slides to the next square in 160 ms (48 fast). A Go To over several squares does not slide.

## Before an attack

- **No question of ours** (owner, 2026-12-31). What stays is the original's `@FATIGUE` (`0x54e2b7`) and the boxes before a treaty is
  broken (`@ANNOYPEACE`, `@ANNOYCEASE`, `@ANNOYVASSAL`, `@ANNOY`), with their words and answers where the installation has them.
- **The odds** are ours, `crates/engine/src/forecast.rs` and `client/odds.rs`. The strengths are not computed a second time: the
  battle's own code notes each modifier while it computes them. The chance is that of its rounds, computed from the numbers of
  `rand() % n`, the hit points and the firepowers, and compared with 20,000 fights for each of seven pairs of strengths and
  with 4,000 real battles for each of four states of a world. The computers and the programs' seats do not get it.
- It takes each draw as independent of the one before, which the original's generator is only nearly.
- **Not told**: anything about a foreign city's garrison, the same words for an empty one; and that a unit is fortified: the
  second figure stands there whether it is or not. In a game with scripts it says that they may decide otherwise.
- Only for the eight squares beside the unit. None for a nuclear missile.

## Checks

`engine::fights`, `engine::forecast`, `client/tests/battles.rs`, `client/tests/odds.rs`, `client/desktop.rs`, `tools/check_browser_paint.cjs` (what a key and a click do in
the page, and that the others wait).

Mutations: `docs/evidence/mutations/forecast.json` (20) and `battle-shown.json` (11).

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **You see your battles.** When you attack, are attacked, or a battle happens in your sight, the attacker moves toward the enemy, and round by round the bar of whoever is hit grows shorter under an explosion, until one falls. Then for some seconds it stands at the square who won, how much is left of the winner, what fell with the loser and whether the winner is a veteran now; the same stands in the messages. Aircraft, missiles, ships and bombardment too, and a nuclear strike has its cloud. A click, Esc, Enter or the space bar skips a battle and gives no order. "Show battles blow by blow" in Game Options leaves only the words.
- **An attack goes ahead at once.** Our own question before every attack, and before an undefended city is taken, is gone. Only what the original asks is asked, in its words and in a small box beside the unit: whether a tired unit shall fight, and whether a treaty shall be broken. "Ask before every attack" in Game Options brings the old way back.
- **The odds before an attack**, an addition of ours: rest the pointer on an enemy beside your selected unit, or go there with the keys, and a small panel tells the chance to win, both strengths, every modifier by name with its per cent, and what the winner is likely to keep. It stands in the boxes that ask too. What you cannot see it does not tell: who defends a city, and whether a unit is fortified. "Show the odds before an attack" in Game Options turns it off.
- **Your own units slide to the next square**; "Fast piece slide" makes that and the battles quicker.
