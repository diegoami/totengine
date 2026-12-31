# Advisor mode: the computer proposes, the person decides

Status: **design, being built** (owner's request of 2026-12-31). Working name "Advisor". The owner's order of work: first an
easy choice among the AIs and programs that have won a scenario, or at least know something about it.

## What it is

A person's game in which the computer proposes orders. The person takes a proposal, picks another one, gives an
order by hand, or lets the computer do a batch. Control changes hands at any moment, in the middle of a turn too.

| Level | What happens |
| --- | --- |
| Off | the game as it is |
| Ask me | for the unit in hand, up to three proposals with reasons; nothing happens without a yes |
| Whole turn | one list of everything proposed for this turn, with ticks; what is ticked is done |

"Do the safe ones" in the first level does all that is safe and comes back with the rest. Safe: fortifying, moves that
end out of reach of every enemy in sight, and production where the city builds nothing. Never safe, always asked one by
one: attacks, purchases, sales, disbanding, treaties and war, research, taxes, government, founding a city, caravans and
Diplomats that are used up, a move that leaves a city without a guard.

## Who knows this scenario

The scenario's page has a list **Who knows this scenario**, made from one checked-in table (`docs/play/players.json`), best first.

| Kind | Examples | Watch | Plays for me | Advises me | Read or see |
| --- | --- | --- | --- | --- | --- |
| Player program (`tools/player`) | Fall of Rome, Falklands, Hannibal's road: 21 to 24 of 24 won | yes | yes | yes | its plan |
| Custom AI (`character-1`) | the same three | yes | no | where it does not use the original's AI: Hannibal | its note |
| A won game (`*.orders`) | Babylon by hand, Hannibal by hand | the game itself | no | no | its diary |
| Knowledge without a win | Alexander, Caesar, Independence, Napoléon | no | the programs yes | the programs yes | plan and diary |
| ToTEngine's own AI | every scenario | yes | yes | yes | |

Each row says for which side it is, its record in one line ("won 24 of 24"), at which levels, against whom and on which
build it was measured, and what it can be used for. A record of an older build is called that. What never won says so.
The sides that somebody knows are marked where the side is chosen.

**A player program is the best adviser there is.** It speaks the seat's protocol (`docs/play/protocol.md`), in which nothing
goes out that the seat does not see, and gives ordinary orders one after another. In a game with an adviser the client runs
the program beside itself and holds each order as a proposal until the person says yes. "No" is answered as a refusal. When
the person has played by hand and gives control back, the program looks at the board again and begins its day anew.
A program gives one order at a time: further choices come from other programs of the same side and from `builtin-2`.
Only programs of the table are ever started, never anything a scenario brings. They need Python 3; without it the row says so.

## On the screen

- The side panel shows the proposals; the messages stay below. On the map the first is a solid arrow, the others are
  dashed, with the same numbers. A click on an arrow or on a card selects it.
- `J` advisor on and off, `Enter` do it, `Tab` other choice, `W` next unit, `Esc` "I play". Digits stay the unit's steps.
- Any ordinary order counts as an answer: no mode has to be left first. The proposals are then made anew.
- `Enter` never ends the turn. When nothing is left to propose, the panel says so and shows End of Turn.
- A batch stops when an enemy comes into sight, a unit is lost, a proposal is refused, the game asks something, or on any
  key or click.

## Where the proposals come from

- **A player program where one knows the side** (above), else `builtin-2`'s judgement. `builtin-2` decides from `Observation`, thus from what the person's civ sees.
- **Not the original's AI** (`native_ai`): it reads the whole world (decision 0003). Its proposals would betray what
  stands in the fog. The same holds for characters played by it.
- `Player::act` gives one order. New is a read-only call that gives **several candidates with their reasons** for one unit:
  attacks beside it (`worth`), its post as a guard (`guards`, `need`), the call of a city that lacks one, the way to the front
  (`follow`), the unknown (`explore`). `act` must go on choosing exactly as before: the arena's games stay equal.
- A reason is data (kind, city, number), never made-up text. The chance comes from `forecast`, the same as in the odds
  panel. A garrison that is not seen reads "unknown", not a number.
- **No looking ahead by trying.** A copy of the game holds the hidden units and the dice. A plan is made from the
  observation alone, and after each order that was carried out it is made anew.
- Unit moves of several turns are given as a Go To where the finder's way is the same, else step by step.

## Rules and recordings

Every accepted proposal is sent as an ordinary `Command`, as if the person had given it. No rule changes, no correction bit;
recordings replay without the adviser. Saves hold no plan: after loading, it is made anew. The level is a client option.

## Slices

1. **Who knows this scenario**: the table, the list on the scenario's page, watching, plans and won games to read and see.
2. **Programs at the person's side**: play for me, advise me (yes, no, by hand, back again), with the stops.
3. **Several choices** for land units from `builtin-2`, with reasons, arrows and "Do the safe ones"; this is what scenarios without a program get.
4. **Whole turn** as a list; cities; ships, aircraft and Settlers.

## Tests that decide

- The same observation gives the same proposals; two worlds that differ only in the fog give the same proposals.
- Asking changes neither the board's fingerprint nor the dice; an accepted proposal gives the same journal line as the
  same order by hand.
- Every proposal passes the engine's own check of orders when it is shown.
- `builtin-2`'s games are equal, order for order, before and after.
- Time: proposals for one unit in The Fall of Rome within 100 ms, a whole turn within 2 s, never blocking the map.

## Known weakness

`builtin-2` is a passable tactician and a poor strategist: as West Rome it won none of 20 measured games. Proposals will be useful for guards,
threats and good battles first. Objectives are slice 4.
