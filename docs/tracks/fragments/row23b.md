# Row 23, second part: InCapital, and what the installed event files still lack

Goes on from [row23.md](row23.md), whose registry texts are applied separately. Labels as there; *file* = counted in the installed files by `tools/event_inventory.py`.

## InCapital needs no valid location (#873)

The original puts an InCapital unit into the owner's first Palace city whether or not a location is valid (*native probe*, `tools/create_unit_check.py`; a ship only if that city is coastal). The engine now does the same, and `native_create_unit_vectors` replays all 3,010 cases without an exception. This replaces "Left open" under #873 in row23.md.

**A checkpoint of a scenario that met this case in an older build may no longer replay.** InCapital stands in the events of Fantasy (8), Midgard (7) and the Roman Civil Wars (17). Ordinary and generated games have no events.

## Inventory

Eleven event files, ten of them different (`FallRome` stands twice). Warring States has none; it uses Lua.

**Triggers and actions the engine lacks, by use:**

| Uses | Word | Where | What it needs |
| --- | --- | --- | --- |
| 20 | action TRANSPORT | Scifi 20 | several maps: **left** |
| 19 | trigger ALPHACENTAURIARRIVAL | ExtendedOriginal 11, Fantasy 4, Midgard 4 | a spaceship: **left** |
| 19 | trigger BRIBEUNIT | Midgard 15, Fantasy 2, Roman Civil Wars 2 | bribing units; the engine had every priced mission of the Diplomat but this one |
| 16 | action NEGOTIATOR | Roman Civil Wars 12, ExtendedOriginal 2, Scifi 2 | nothing new: it sets and clears the masks of NEGOTIATION |
| 9 | trigger CITYPRODUCTION | Scifi 6, Midgard 2, Fantasy 1 | nothing new |
| 9 | action MODIFYREPUTATION | Fantasy 7, Midgard 2 | nothing new |
| 7 | action BESTOWIMPROVEMENT | Fantasy 7 | the original's rating of cities |
| 4 | action ENABLETECHNOLOGY | Scifi 2, ExtendedOriginal 1, Midgard 1 | the technology groups by civ |
| 2 | FLAG where a trigger should stand | Midgard 2 | what the original's parser makes of it is open |
| 1 | trigger CITYDESTROYED | Midgard 1 | nothing new |

**MOVEUNIT, DESTROYACIVILIZATION and ENDGAMEOVERRIDE are used by no installed file**, although the queue names MOVEUNIT.

**Options of UNITKILLED and CITYTAKEN** that the engine read past (now see "The options" below):

| Uses | Option | Where |
| --- | --- | --- |
| 35 | UNITKILLED with `Defender Only` | Roman Civil Wars 28, Scifi 6, Fantasy 1 |
| 8 | CITYTAKEN with `UnitType=Spy` | Midgard 8 |
| 2 | UNITKILLED with a map other than 0 | Midgard 2 |

Several maps also stand behind 536 locations of CREATEUNIT (Fantasy 230, Scifi 120, ExtendedOriginal 100, Midgard 86) and 11 CHANGETERRAIN.

**Which files are ever asked.** The engine plays events in scenario sessions only. Scifi and ExtendedOriginal have an event file but no scenario or save in the installation, so a port for them alone changes nothing that can be played here. That leaves the Roman Civil Wars and Midgard, and Fantasy through its saves.

The table is the state before this part; NEGOTIATOR is done below.

**Order** (orchestrator, 2026-12-26):

1. NEGOTIATOR, because without it #870 leaves the ban on the Gauls in the Roman Civil Wars for good.
2. `Defender Only` and `UnitType=Spy`, because the engine read past them.
3. CITYPRODUCTION, MODIFYREPUTATION, CITYDESTROYED, and FLAG as a trigger.
4. BESTOWIMPROVEMENT, ENABLETECHNOLOGY.
5. BRIBEUNIT last, with #883, after asking: it needs the mission itself, a slice of its own.

Left and named: TRANSPORT, ALPHACENTAURIARRIVAL, locations, terrain changes and kills on other maps, and events in games that are no scenario.

## Negotiator

**What the original does** (*native probe*, `tools/negotiator_check.py`: 803 event files, 1,973 acts, 4,012 questions to the evaluator):

- One act sets (`Set`, `On`: forbids) or clears (`Clear`, `Off`: allows) the bit of the civ's leader number in the talkers' or the listeners' word of **every** NEGOTIATION clause of the file. There is no way to mean one clause.
- `who` may be a party of the trigger. An event has room for one Negotiator; of two the last counts. A spent JUSTONCE does nothing.
- A clause with names holds civ numbers in the same words and is changed too, which makes no sense but happens: clearing leader 9 leaves a clause for civ 1 as it was, setting it makes the clause match nobody. No installed file mixes the two.
- The parser refuses a file with a mask of 0.

**In the engine** the action changes `EventEngine::rulings`, which the person's peace talks ask. No world state changes and no box appears. A save of a running scenario brings its clauses as they stand in its records (`SavedEvent::parties`; no installed save has a changed one).

**Older checkpoints replay as before:** talks are never refused during a replay, and nothing else depends on the clauses.

**The ban on the Gauls.** Two events of turn 1 lift it, written `Turn`, `turn=1`, `city=Rome`:

- The original passes over the `city` line (*native probe*); our matcher took it for a condition that never holds. Now a TURN trigger ignores it. Only these two installed events have such a line.
- They lift it on turn 1 in a game that asks for its opening events (next section), else on turn 22, by the original's own catch-up for one-time events.

## The events of the turn a scenario begins on

**What the original does** (*native probe*, `tools/scenario_opening_check.py`: 1,200 contexts in one piece from the round's guard `0x4744ed` to the choice of the first civ `0x4745de`, with event files read by its own parser):

| The game comes from | Events asked before the first turn | The player's turn |
| --- | --- | --- |
| a scenario that begins (restart word `0x5d4fa0` = 1) | all of a round, in this order: lapse of `@AND`, DELAY, TURN, TURNINTERVAL, RANDOMTURN, RECEIVEDTECHNOLOGY, CHECKFLAG | with its turn-start step |
| a save that is resumed | **none**, and no random number is drawn | straight to its orders |
| a later round | the same seven, in the same order | with its turn-start step |

They come before anybody's turn. SCENARIOLOADED has been asked by the loader by then (*static*).

**In the engine.** `Command::OpeningEvents` (journal word `opening-events`) runs them, by the code that serves every other round (`WorldState::round_events`). `HumanSession::may_run_opening_events` says whether it is of use: the game began from a **scenario file**, has events, and nothing at all has been put in yet. It may come while an earlier civ is still to move, because the events precede that civ too. A research question on the table is put anew, since an event may have given an advance.

- **The client** (desktop and browser are one code) sends it when a scenario is started.
- **Headless callers, the lab included:** send it as the first request, or do not. Without it a game goes as before.
- A staged round recipe refuses it. `totctl run` and other drivers without a session do not have it.

**Older checkpoints replay byte for byte**: they hold no such word, and nothing runs without it. No format changes; the word is read by this build and later ones only. A **new** Fall of Rome game of the client therefore differs from older ones from its first turn: seven RANDOMTURN events draw numbers and may act.

**Left as it was:** in the original the first round begins with the player's civ and passes over the civs before it (`0x4745a5`). The engine lets those move first.

## The options: Defender Only, Map=, UnitType=Spy

**What the original does** (*native probe*, `tools/event_options_check.py`: 1,509 event files, 2,249 kills, 2,297 captures):

- **`Defender Only`**: the event is passed over when the unit that dies belongs to the civ **whose turn it is** (`0x607655`). A unit lost while attacking does not count; one lost in somebody else's turn does.
- **`Map=n`** on UNITKILLED: only battles on that map. A number beyond the last map means the last, so in a game of one map every `Map=` is map 0.
- **`UnitType=Spy`** does next to nothing. It is tested on **the first event of the file alone**; there it ends the search of every capture that is no revolt, for all events. Anywhere else it is passed over.
- The parser takes a trigger's lines only until it has its three names. An option behind the third name does not count.

**Midgard's eight `UnitType=Spy` therefore never restrict anything**: they stand behind the third name, and Midgard's first event is SCENARIOLOADED. The original runs them on every capture, and so did and does the engine. Nothing was wrong there, against what the first report on this inventory said.

**In the engine** `Defender Only` and `Map=` are kept (`events::options_met`; battles are on map 0). `UnitType=Spy` needs nothing. *Not modelled*, because no installed file has it: an option behind the third name, and `UnitType=Spy` in a file's first event.

**A checkpoint of a scenario may no longer replay** if in an older build a unit named by such an event died in its own turn (Roman Civil Wars 28 events, Fantasy 1), or in Midgard died at all where the event is for map 1 or 2: the event ran then and does not run now. Fall of Rome, Hannibal, AE 1200 BC and Constantine have none of these options.

## CITYPRODUCTION, CITYDESTROYED, ModifyReputation, and FLAG as a trigger

*Native probe*, `tools/event_cities_check.py`, 1,800 contexts, 600 each:

- **CITYPRODUCTION** asks when a city completes a unit, an improvement or a wonder, for the living builder named (or `ANYBODY`) and exactly that item. `Macro.txt` says the event comes at the beginning of the next turn; the original asks **at once**, inside the city's production (*static*: `0x4c663b`, `0x4c815e`).
- **CITYDESTROYED** asks in the removal of a city, whatever removes it (*static*: `0x4348f8`). The event watches a **city slot**, looked up by name when the game begins or is loaded, the first city of that name. **A name nobody bears means slot 0** (136 of 136 cases). It is a one-time event without saying so, as `Macro.txt` has it. `TriggerDefender` is the owner; nobody is `TriggerAttacker`.
- **ModifyReputation** *adds* `betray` to the civ's betrayals, where `Macro.txt` says it sets them. So `betray=0`, eight of the nine installed uses, does nothing. `modifier` is added to what **`who` thinks of `whom`**; `Macro.txt` says the reverse. Both are bytes and wrap. Dead civs are passed over. The parser takes no number with a sign.
- **FLAG where a trigger should stand** (Midgard, twice): the parser keeps the event without any trigger, so it never runs; its neighbours are not disturbed. The engine never ran it either. Nothing to change; the preflight goes on naming it.

**In the engine.** Cities leave a note when they complete something or are gone (`WorldState::city_news`). The events are asked when the order is done, or for a round's city passes at the head of the round's end.

*Engine policy:* so an action may run a little later than in the original, in the middle of a round's city passes above all. The turn number is the same. The living are those with a unit or a city, as for every other event.

**A scenario checkpoint may no longer replay** where such an event runs now: Midgard (2 CITYPRODUCTION, 1 CITYDESTROYED, 1 `betray=7`) and Fantasy (1 CITYPRODUCTION). The other playable scenarios have none of these words.

## BestowImprovement and EnableTechnology

*Native probe*, `tools/event_gifts_check.py`, 2,000 contexts, 1,000 each:

- **BestowImprovement** rates each living city of the race: its size, with `wonders` one for each wonder in it, with `capital` three for the Palace. The best gets the improvement, the lower slot among equals.
  - `Randomize` draws one of **ten places** in that order. A race with fewer cities may so get nothing.
  - A wonder that stands or was destroyed is not given; nothing is drawn then either.
  - If the city has the building already, the original goes on through **city slots 0 to 9 by number**, whoever owns them, ten steps at most. It means the next best city and takes the wrong list. Ported as it is; no installed file gives a building.
- **EnableTechnology** writes the state of the advance's **whole group** (`@CIVILIZE2`) for the leader of the civ (0 free, 1 not to be researched, 2 not to be had); `Everybody` means all living civs. Dead civs are passed over.

**In the engine.** A gift of a wonder has what a completed wonder has (`wonder_completed`), a Palace takes the old one's place; CITYPRODUCTION is not asked, as in the original. Changed groups stand in `WorldState::tech_groups`, over the rules' own `@LEADERS2`. They are in the world's checksum only where there are any.

*Not modelled:* the spaceship parts 36 to 38. What the original does after a gift (`0x4c8bae`) was recorded, not run. The policy `builtin-1` reads the rules' groups when it is seated and does not notice a change; it so passes over an advance that a scenario opens.

**Used by** Fantasy (7 gifts of improvement 65) and Midgard (1, state 0), besides Scifi and ExtendedOriginal, which cannot be played here. **A scenario checkpoint may no longer replay** where one of them is due.

## #890 (row 27): the deadline before the events of its turn

**What the original does** (*native probe*, `tools/scenario_deadline_order_check.py`: 1,004 rounds of its main loop in one piece, `0x4743b8` to the first civ `0x4745de`, with event files read by its own parser):

1. the round close counts the turn up;
2. the date test `0x473e70` finds the new number to be Maximum Turns, shows `SCENARIOEND` and sets reason 5;
3. the score follows at once (`0x4740f9`), on a board that no event of the new turn has touched and before any random number of theirs;
4. **then** the events of that turn run, and play goes on into them.

An `ENDGAME` of the same turn comes after the score. It leaves reason 6 behind, for which the score is asked again later in the round (*static*). This is the order the *lab report* of #890 saw. The round close itself is replaced by the counter in this probe.

**In the engine** the round's end is now two halves, `WorldState::close_round` (up to the new number) and `open_round` (from the events on). Between them `Game::look_at_deadline` keeps the board of that moment:

- `HumanSession::deadline() -> Option<&engine::deadline::Deadline>`, with `turn` and `board: Box<WorldState>`. It stays for the rest of the game.
- **Nothing is scored and nothing ends.** For the lab: `objective_score(&deadline.board, seat, rule)` at any later time gives the score of that moment; `victory.rs` is untouched. Whoever wants to act in the moment itself does it at the end of `look_at_deadline`.
- An `ENDGAME` of that turn ends the game as before; the deadline is there beside it.

No world state, log line, checkpoint or format changes; a replay reaches the same deadline again. A game without a limit never copies its board and goes byte for byte as before; so does one with a limit.

*Not done:* the original also puts the date test, without counting, when a save is resumed on the very turn of its deadline (`0x4743d0`; *static*). The warning five turns before (`SCENARIOENDS`) belongs to the same moment and is not kept.

**Integration:** B native probe; C, D 1,004 contexts; E every round close of a `Game`, the staged recipes included; F a session's turn with TURN, RANDOMTURN and ENDGAME on the deadline; G nothing shown.

## A smaller session

`HumanSession` keeps the saved position it checks moves against on the heap (`saved_move_state`). In unoptimised builds `installed_original_inspection_reports_the_saved_human_view` holds dozens of sessions on the stack and needed about 2,048 KiB, all a test thread has; the new fields of this row put it over. It needs under 1,600 KiB now. Nothing else changes.

## Bribing a unit, and BRIBEUNIT (#883)

**What the original does** (*native probe*, `tools/bribe_check.py`: 2,500 contexts of `0x4a88c9(envoy, unit, briber)`, which the move routine calls when a unit of role 6 steps onto units of another civ outside a city; the bribe `0x4a7eb3`, the palace distance, the nearest city, the parser, the evaluator `0x574aeb` and the dispatcher run unpatched):

- **For sale** is a unit alone on its tile, unless its type has the minimum bribe -1 or its owner is a Democracy (a person is told that).
- **The price** is `(owner's gold + 750) / (distance to the owner's nearest Palace + 2) * cost`, 30,000 when negative; halved but for role 5; at least the type's minimum bribe. The distance is at most 16, and at most 10 when the **briber** is a Communism. Inciting a city asks the owner's government there; this routine asks the briber's.
- **A computer civ** pays when it knows the advance of type 46 and holds twice the price; it buys no unit of role 7.
- **A person** sees the price, and can pay when the gold covers it.
- **The unit** gets full movement, no orders and a home in the nearest city if that is the briber's, else none; damage stays. The briber's civ word `+0x1c` rises by one, both counts of the type change, the tile becomes the briber's. No treaty is asked and none is broken.
- **BRIBEUNIT** then runs for the type's number, `who` the briber and `whom` the old owner.
- **A person's Spy**, in a game with persistent damage (game flag `0x10`), is first asked whether to bribe or to sabotage. Sabotage takes half of the hit points left and runs the Spy's escape `0x4a46c6(spy, 0, -1)`; the step ends.

- **A computer civ also bribes from afar.** Its unit AI weighs the eight tiles beside a land unit; when an attack on a lone fortified unit is hopeless (`0x51a622`, one draw in four) or where its own rules pass a lone unit by (`0x51a00b`, conditions in `ai_ferry/seize.rs`; one draw in eight, always when the nearest city is a person's), it asks for that unit by the same routine, whatever type it is itself. The walk then goes on over the changed tile.

*Static:* after a bribe the step goes on (`0x54d12f`), so the envoy stands on the tile it bought, or aboard the ship. If the unit stays foreign, the envoy loses its orders and nothing else (`0x54d5ed`).

**In the engine:** `crates/engine/src/bribe.rs`, replayed by `native_bribe_vectors`.

- *A person* in both clients: the Spy's choice, the price with "Forget it." or "Pay", or the reason why not; `Command::BribeUnit`, journal word `bribe-unit`, `Order::BribeUnit`; the agent adapter has `bribe_unit`.
- *`original-units-1`:* inside its step, and in the middle of the direction loop. **Held against the original's whole unit loop:** `tools/ai_visit_staged_check.py` runs the bribe natively now and stages 800 more visits, by envoys beside units and ships and by weak attackers beside a unit dug in. All agree run by run: place, movement, orders, both generators, and what is left elsewhere. The two visits row 7 left out are among them; in both the civ does not pay. 113 bribes in all. Two exact exceptions, both older policy: the engine shows a civ what the unit just bought has around it, the original not before it moves (33 visits, repeated without that unit's sight, which then agree whole), and a passenger's mark `0x1000` and old goal row are not kept (1 visit).
- *`builtin-1`* does not bribe, as told by the orchestrator.

**The long games** (`tools/ai_visit_live_check.py`, `ai-visit-live.json` made anew): with the bribe the eight games go another way from the first one on. 9,961 visits: 9,852 equal, 78 equal once the original is given the derived noticed byte, 31 ships that read stack garbage. No other cause. `ai-settler-live` was not made anew; its games are those before the bribe.

**Policy:** where the original is silent (a stack, a type not for sale), the clients say why. A person's Go To stops before a foreign unit, as before; the bribe is the next step.

**Not done:** a person whose unit a computer civ bribes is not told (`@DESERTED`); no policy that bribes plays against persons. Network games. The original keeps who has noticed the unit; the engine derives it.

**Checkpoints.** Persons' games and `builtin-1` replay as they did: the bribe is a new command. Checkpoints of the unreleased `original-units-1` in which an envoy met a unit in the open do not (decision 0010: a policy id is frozen at release). Such a checkpoint is refused, never played on differently: loading replays it and compares world, order log and transcript with the file (*static*, `human/checkpoint.rs`, `campaign.rs`). The message names the mismatch in technical words, not the changed policy.

## Registry texts

## `docs/evidence/README.md`

In the CREATEUNIT text of row23.md, end the sentence after "Replayed by `native_create_unit_vectors`": the count of 56 cases is gone. Add:

> ### What the installed event files ask for (row 23)
>
> [`event-inventory.json`](event-inventory.json) counts triggers, actions and options of each installed `Events.txt` and lists what the engine lacks.
>
> ```sh
> CIVTOT_HOME=/path/to/CIVTOT python3 tools/event_inventory.py --report docs/evidence/event-inventory.json
> ```

After §NEGOTIATION (#870) add:

> ### Negotiator (row 23)
>
> [`negotiator.json`](negotiator.json) and [`negotiator-vectors.txt`](negotiator-vectors.txt) retain 803 event files read by the original's parser, whose events act through the dispatcher `0x4d3ae8` and the handler `0x5759da`, with both words of every clause after each step and the evaluator's answers between them.
> Replayed by `native_negotiator_vectors`; on the installed file by `the_roman_civil_wars_lift_the_ban_on_the_gauls`.
>
> ```sh
> CIVTOT_HOME=/path/to/CIVTOT python3 tools/negotiator_check.py --report docs/evidence/negotiator.json --vectors docs/evidence/negotiator-vectors.txt
> ```

> ### Options of UNITKILLED and CITYTAKEN (row 23)
>
> [`event-options.json`](event-options.json) and [`event-options-vectors.txt`](event-options-vectors.txt) retain 1,509 event files read by the original's parser and asked by `0x4d32f7` and `0x4d399d`. `Defender Only` passes over a unit that dies in its own civ's turn; `Map=` is cut to the last map; `UnitType=Spy` is tested on the first event of the file alone. Replayed by `native_event_options_vectors`.
>
> ```sh
> CIVTOT_HOME=/path/to/CIVTOT python3 tools/event_options_check.py --report docs/evidence/event-options.json --vectors docs/evidence/event-options-vectors.txt
> ```

> ### The events of a scenario's first turn (row 23)
>
> [`scenario-opening.json`](scenario-opening.json) and [`scenario-opening-vectors.txt`](scenario-opening-vectors.txt) retain 1,200 starts from the round's guard `0x4744ed` on: a scenario that begins asks the seven routines of a round before the player's turn, a resumed save none. Replayed by `native_scenario_opening_vectors`; on the installed file by `installed_opening_events_lift_the_ban_on_the_gauls`.
>
> ```sh
> CIVTOT_HOME=/path/to/CIVTOT python3 tools/scenario_opening_check.py --report docs/evidence/scenario-opening.json --vectors docs/evidence/scenario-opening-vectors.txt
> ```

> ### Cities and reputation in events (row 23)
>
> [`event-cities.json`](event-cities.json) and [`event-cities-vectors.txt`](event-cities-vectors.txt) retain 1,800 event files read by the original's parser and asked by CITYPRODUCTION `0x5747e0` and CITYDESTROYED `0x5749f5`, or run by ModifyReputation `0x5755fc`; the report adds a FLAG that stands as a trigger and never runs. Replayed by `native_event_cities_vectors`.
>
> ```sh
> CIVTOT_HOME=/path/to/CIVTOT python3 tools/event_cities_check.py --report docs/evidence/event-cities.json --vectors docs/evidence/event-cities-vectors.txt
> ```

> ### Gifts and advance groups in events (row 23)
>
> [`event-gifts.json`](event-gifts.json) and [`event-gifts-vectors.txt`](event-gifts-vectors.txt) retain 2,000 event files read by the original's parser and run by BestowImprovement `0x575159` or EnableTechnology `0x567ba2`. Replayed by `native_event_gifts_vectors`.
>
> ```sh
> CIVTOT_HOME=/path/to/CIVTOT python3 tools/event_gifts_check.py --report docs/evidence/event-gifts.json --vectors docs/evidence/event-gifts-vectors.txt
> ```

> ### Bribing a unit (#883, row 23)
>
> [`bribe.json`](bribe.json) and [`bribe-vectors.txt`](bribe-vectors.txt) retain 2,500 contexts of `0x4a88c9`, the step of a Diplomat or Spy onto units in the open: who can be bribed, the price, who pays, the unit after it, a Spy's sabotage, and the events of BRIBEUNIT `0x574aeb`. Replayed by `native_bribe_vectors`; within whole visits by `native_staged_visits`.
>
> ```sh
> CIVTOT_HOME=/path/to/CIVTOT python3 tools/bribe_check.py --report docs/evidence/bribe.json --vectors docs/evidence/bribe-vectors.txt
> ```

In the text on whole unit visits, "2,000 staged visits" becomes 2,800, and the remark that a bribe is left out goes. Under "**Still unsupported:**" drop BRIBEUNIT.

After "The end of a scenario (#875)" add:

> #### The deadline and the events of its turn (#890)
>
> [`scenario-deadline-order.json`](scenario-deadline-order.json) and [`scenario-deadline-order-vectors.txt`](scenario-deadline-order-vectors.txt) retain 1,004 rounds of the main loop from `0x4743b8`: counter, date test, score, then the events of the new turn. Replayed by `native_scenario_deadline_order_vectors`; through a session by `the_deadline_is_seen_before_the_events_of_its_turn`.
>
> ```sh
> CIVTOT_HOME=/path/to/CIVTOT python3 tools/scenario_deadline_order_check.py --report docs/evidence/scenario-deadline-order.json --vectors docs/evidence/scenario-deadline-order-vectors.txt
> ```

In §NEGOTIATION and under "**Still unsupported:**" drop "and the action Negotiator".

## `docs/evidence/mutations/README.md`

`create-unit.json` now has 20 entries, not 17. `negotiation.json` keeps 15, written anew for the moved code.

| `negotiator.json` | `crates/engine/src/negotiation.rs` | `native_negotiator` | 10 |
| `negotiator-events.json` | `crates/engine/src/events.rs` | `native_negotiator` | 4 |
| `event-options.json` | `crates/engine/src/events.rs` | `native_event_options` | 11 |
| `event-cities.json` | `crates/engine/src/events.rs` | `native_event_cities` | 10 |
| `event-cities-reputation.json` | `crates/engine/src/effects.rs` | `native_event_cities` | 5 |
| `event-gifts.json` | `crates/engine/src/effects.rs` | `native_event_gifts` | 15 |
| `event-gifts-groups.json` | `crates/engine/src/research.rs` | `native_event_gifts` | 2 |
| `bribe.json` | `crates/engine/src/bribe.rs` | `bribe::` | 21 |
| `bribe-ai.json` | `crates/engine/src/native_ai/frame.rs` | `native_staged` | 2 |
| `bribe-events.json` | `crates/engine/src/events.rs` | `native_bribe` | 3 |
| `scenario-deadline-order.json` | `crates/engine/src/deadline.rs` | `deadline::` | 6 |
| `scenario-deadline-order-round.json` | `crates/engine/src/player.rs` | `the_deadline_is_seen` | 3 |
| `scenario-opening.json` | `crates/engine/src/player.rs` | `opening` | 7 |
| `scenario-opening-session.json` | `crates/engine/src/human.rs` | `a_new_scenario_may_ask` | 2 |

## `CHANGELOG.md` (Unreleased)

- A scenario's `InCapital` units arrive in the capital even when none of the listed places will do, as in the original. A saved scenario game that met this case may no longer load.
- A scenario's events can lift or renew a ban on talks (Negotiator), as in the Roman Civil Wars for the Gauls.
- A new scenario runs the events of the turn it begins on, as the original does; games saved before play on without them.
- Scenario events answer to what a city completes and to a city's end, and can change a civ's reputation. A saved Midgard or Fantasy game in which such an event is due may no longer load.
- Scenario events can give a city an improvement or a wonder, and open or close groups of advances. A saved Fantasy or Midgard game in which that is due may no longer load.
- A Diplomat or Spy can bribe a unit that stands alone outside a city: step onto it, see the price, pay or not. A Spy may sabotage it instead in games where damage lasts (#883). Scenario events for a bribed unit now run.
- Computer civs of the experimental `original-units-1` bribe units as the original's do (#883). This changes how the policy plays: a checkpoint of this policy from an earlier build is refused when loaded if an envoy met a unit in the open in it.
- Events for a fallen unit heed `Defender Only` and `Map=`. A saved scenario game where such an event ran against its option may no longer load.

## `Makefile` (`py_compile` list)

`tools/event_inventory.py tools/negotiator_check.py tools/event_options_check.py tools/scenario_opening_check.py tools/event_cities_check.py tools/scenario_deadline_order_check.py tools/event_gifts_check.py tools/bribe_check.py`

## `docs/scenario-engine-baseline.json`

Stale after InCapital: `crates/engine/src/effects.rs`. After Negotiator and the options: `crates/engine/src/effects.rs`, `crates/engine/src/events.rs`, `crates/engine/src/scenario.rs`, `crates/engine/src/turn.rs`, `crates/engine/src/human/diplomacy.rs`. After the opening events: `crates/engine/src/human.rs`, `crates/engine/src/human/checkpoint.rs`, `crates/engine/src/player.rs`, `crates/engine/src/turn.rs`, `crates/totui/src/client/scenario.rs`. After the city events: `crates/engine/src/effects.rs`, `crates/engine/src/events.rs`, `crates/engine/src/lib.rs`, `crates/engine/src/movement.rs`, `crates/engine/src/player.rs`, `crates/engine/src/scenario.rs`, `crates/engine/src/turn.rs`, `crates/engine/src/human.rs`, `crates/engine/src/human/saved_view.rs`, `crates/engine/src/human/staged_round.rs`. After #890: `crates/engine/src/human.rs`, `crates/engine/src/lib.rs`, `crates/engine/src/player.rs`, `crates/engine/src/turn.rs`. After the bribe also `crates/engine/src/player.rs`, `crates/engine/src/human.rs`, `crates/engine/src/human/checkpoint.rs`. After the gifts: `crates/engine/src/effects.rs`, `crates/engine/src/events.rs`, `crates/engine/src/lib.rs`, `crates/engine/src/movement.rs`, `crates/engine/src/scenario.rs`.
