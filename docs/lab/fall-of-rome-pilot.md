# Fall of Rome human-seat pilot

Use the supplied `FallRome/ROMFALL.scn` and the West Roman seat, civilization 1, for the first single-map comparison. Keep the fixture and executable private. Use a fresh interactive start at the stored difficulty, then save at the first opportunity for the human player to act. Record the original executable hash, save hash and scenario dependency hashes. Start a second original session from the save for the reload comparison.

At `a120d7b54863eac25b5ce4b5780b883f37a06db8`, a headless boot with the supplied override reads version `0x32`, turn 0, calendar value 5159, difficulty 5, one stored 75×120 map, 710 unit slots and 146 cities. The first city entry is Roma, size 15, owner 1. This is a boot summary. `ORACLE1.SAV` has a different hash and 711 unit slots. The clone can read that snapshot with Original's rules, but fails earlier on the pristine scenario's rules override. It cannot substitute for the matched opening.

```sh
totctl boot "$CIVTOT_HOME/FallRome/ROMFALL.scn" --rules "$CIVTOT_HOME/FallRome/Rules.txt"
```

Compare the West Roman opening alert, owned units and cities, known foreign cities, map visibility and pending choices before admitting a headless controller. Verify one capture and one loss with an objective-bearing city, one scripted event and its persisted event state, then compare the deadline with the opposite player. Require the fixture and resource hashes on resume. The accepted action log must replay with the seat policy disconnected.

Treat rejection, timeout, unresolved outcome and victory as separate results. Conquest requires an explicit ending for the chosen seat. A script can end play without choosing a winner. An objective result needs the designated civilization's score and both-side threshold evidence. The supplied scenario may use its own calendar, so retain the raw date and the displayed date in the comparison.

## Native West Roman opening and reload

The supplied ToT 1.1 + ToTPP executable ran in a Linux guest with 32-bit Wine 8.0. In the copy used by the guest, DirectShow Audio and Video were disabled through ToTPP preferences. The scenario and rules were loaded from the supplied `FallRome` directory. The native briefing advertised Dec 429 through Mar 476. The start used the West Romans, Deity, and the default leader name and gender. At the opening, the Domestic Advisor warned of a food shortage and reported a population milestone. After dismissing both messages, the game was ready for the first West Roman order in Dec 429.

The first manual save and a second save from a fresh native process both decoded as classic `0x32`, turn 0, raw date 5159, player and active seat 1, human mask `0x02`, and 710 live units and 146 live cities across the map. West Rome had 162 units, 43 cities and 9,919 gold. The two saves differed by 510 bytes. They produced identical West Roman saved-map projections, city positions/owners/sizes, unit positions/types/owners/movement/status, treasuries and governments.

| Private input or capture | SHA-256 |
| --- | --- |
| ToT executable with supplied ToTPP | `dbbd24d8b72fd1ac56d81adf3a16273affc6ae3294dd5ad4a2c59d4d781c00b4` |
| ToTPP DLL | `f92c67b1c3e232330fa093328713970f88ca65011a68215da8394bbf12c9e5a3` |
| `FallRome/ROMFALL.scn` | `394449e92f7b2d73fcfe6cd21e5d688213619dad6b4bad5f836fe0f79a942d07` |
| `FallRome/Rules.txt` | `e2d841e2e6722095470eefb0ece1311643d6652ba300649d7bf0bc7800bf81be` |
| `FallRome/Events.txt` | `cf4afb907b0d9e59434de5ce9ba9820aeb314bed3c152eb11c05180009f52d75` |
| First playable turn | `f9363076d6c902e96d0c9527ba7f4e0f6c02dacc72ee8e9818dc5170f714e055` |
| Fresh process reload | `1a96b2a925a592c9a2d2a4dc44ec36fbc3cd065e75fbdc2f7b4677582ebea683` |

The native Civilization Score panel at the reloaded opening counted 100 objectives overall and 35 for West Rome. It showed marginal and decisive victory at 37 and 42, and marginal and decisive defeat at 31 and 26. It displayed stalemate for the current position. This was an in-progress score display. The scenario's actual termination and the result for the opposing seat require separate witnesses. [Ending classification](https://github.com/diegoami/totengine/issues/856)

On the first native interturn from the reload, the Jutes demanded 9,900 of West Rome's 9,919 gold to spare Eburacum. The lab selected refusal for this control. ToT then reported loss of Hadrianus' Wall and the capture of Eburacum, with 231 gold plundered. The engine control reached its next human turn without a ransom decision. This divergence changes both the orders needed for a matched replay and the defensive choices available to West Rome. [Ransom decision](https://github.com/diegoami/totengine/issues/876)

Later in the same native interturn, the Bulgars demanded 9,600 gold for Lindum. Paying reduced the treasury from 9,688 to 88. A later notice attributed Lindum's capture to barbarians and reported one gold plundered. At the first playable West Roman turn in May 430, the native save had 41 cities, 149 units and 79 gold. The score panel showed 34 of 100 objectives, down from 35 at the opening. The marginal-victory threshold remained 37. A fresh ToT process reloaded the May save and reproduced the objective score and all four thresholds. The May 430 capture is private and has SHA-256 `60587cd09b56eeb8fb507615dbeb74b3e2ef6ad3dd76d932cfe492bece744809`.

The save pair shows Eburacum and Lindum as the only West Roman city losses, with no gains. Eburacum carried the objective-city flag and hosted Hadrianus' Wall. The score pair measures the complete interturn. [Ransom decision](https://github.com/diegoami/totengine/issues/876)

The pinned engine's experimental initializer from the native capture agreed on the date and West Roman unit and city counts. It added one known tile and four known cities. It exposed 194 unit records, compared with 321 in the decoded native saved-map projection. It had no pending decision or event text at that stage. The pinned checked-resume and saved-view guards reject the live save with its scenario bit set. The experimental initializer accepted one West Roman skip order from the captured input. A separate process reproduced that checkpoint exactly. [Checked resume](https://github.com/diegoami/totengine/issues/874)

## West Roman control on the pinned engine

The control loaded the private scenario and its adjacent rules and events with `Resources::load_scenario`, then opened a `HumanSession::scenario_initialized_current` at commit `a120d7b54863eac25b5ce4b5780b883f37a06db8`. West Rome occupied the human seat at Deity with seed 7. Other seats used `builtin-1`. The control sent only accepted `EndTurn` requests and stopped at its turn-52 bound. At turn 0 West Rome had 162 units and 43 cities. At turn 52 it had 115 units and 20 cities. The event serial rose from 15 to 18 between turns 49 and 50 and ended at 19. The session was still awaiting West Roman input and reported no ending.

A separate process reloaded the same scenario dependencies and re-executed the checkpoint journal through `HumanSession::restore_with`. It reproduced turn 52, event serial 19 and the exact checkpoint SHA-256 `4f15df84a9305b7cd6529b2c367c507a9ceb94752dc877d7bb2ed1beecb6cd0c`. This measures replay through the turn-50 script boundary from a fresh scenario file. Exact scripted placement and a West Roman victory remain unverified.

Preflight reports 22 negotiation triggers that never fire and 22 reinforcement actions whose placement omits the impassable-terrain check. Both gaps affect a reference comparison. The 52-turn experimental bound precedes the native scenario's 111-turn limit. The victory pilot still needs a witnessed native outcome for the selected seat. [Negotiation](https://github.com/diegoami/totengine/issues/870) · [Reinforcement placement](https://github.com/diegoami/totengine/issues/873) · [Ending classification](https://github.com/diegoami/totengine/issues/856)

The earlier all-AI control used the same pin. Three seed-7, 10-turn runs with all seats controlled by `builtin-1` produced identical order logs, and a separate process reproduced the turn-10 checksum. The 100-turn budget test stopped after 140 seconds with turn 78 as its last output. [Pilot](https://github.com/diegoami/totengine/issues/855) · [Runtime issue](https://github.com/diegoami/totengine/issues/868)

## Defensive policy comparison

On the same pin and fresh SCN, four West Roman policies ran for 12 turns on seeds 7, 13 and 23. The policy used the seat's view, public unit rules and legal human-session orders. Fortify-only assigned standing orders to idle land garrisons. Local defense also allowed neighboring reinforcements and recapture attempts. Emergency defense added quoted spending on defensive units in cities adjacent to visible barbarians and kept a 300-gold reserve for those purchase decisions. Every run reached the turn cap without a game ending. An independent process replayed each of the 12 checkpoints to byte equality.

| Policy | Original cities retained, seeds 7 / 13 / 23 | Units at turn 12 | Gold at turn 12 |
| --- | --- | --- | --- |
| End turn only | 33 / 33 / 33 | 133 / 138 / 138 | 6,064 / 6,153 / 6,079 |
| Fortify only | 33 / 33 / 33 | 133 / 138 / 138 | 6,064 / 6,153 / 6,079 |
| Local defense | 33 / 33 / 34 | 132 / 138 / 139 | 6,067 / 6,153 / 6,233 |
| Emergency defense | 34 / 33 / 33 | 139 / 141 / 141 | 3,193 / 3,214 / 3,255 |

Emergency defense kept three to six additional units and one additional city on one seed. Local defense kept one additional city on a different seed. These are experimental counts from the pinned engine. A matched strategy needs the native interturn decisions and a verified scenario objective result.

The two active defenses continued to turn 52 on the original seed 7. Both reproduced their checkpoints in a separate process and both games still awaited West Roman input. The repeated end-turn control reproduced the original turn-52 checkpoint byte for byte. Local defense issued four reinforcement orders. Emergency defense hurried production 19 times. Neither logged a recapture order.

| Policy on seed 7 | Original cities retained at turn 52 | Units | Gold |
| --- | --- | --- | --- |
| End turn only | 20 | 115 | 1,921 |
| Local defense | 22 | 126 | 2,120 |
| Emergency defense | 21 | 123 | 61 |

## Native deadline and score boundary

The original scenario editor shows Maximum Turns 111. In a separate diagnostic session, changing that setting to 112 changed one byte between two same-turn saves. The value is a little-endian word at +88 in the scenario parameters, immediately after the starting year. The pristine scenario and native captures contain 111 there. The header word at file offset 672 stays `-1`. The pinned parser takes the scenario limit from that header word. [Calendar reproduction](https://github.com/diegoami/totengine/issues/875)

The original victory editor identifies West Rome as the objective protagonist. Objective victory is enabled and wonders are excluded. Changing the marginal threshold from 37 to 34 in the diagnostic session changed one byte at +94 in the same parameters block. The board stayed at 34 West Roman objectives. The native midgame score label changed from stalemate to marginal victory at equality and displayed the cheat-mode flag. The diagnostic supplied a score-boundary witness. A replay-verified victory still requires a genuine scenario ending. [Ending classification](https://github.com/diegoami/totengine/issues/856)

For a native deadline test, a copy of the May 430 save at turn 1 changed only the maximum-turn word from 111 to 2. Original ToT ran the next interturn and announced scenario completion. Its deadline score screen reported Oct 430, 34 of 100 West Roman objectives, a stalemate and 840 points. The rating and Hall of Fame followed. This observes the native deadline and seat-relative result with a shortened limit. The unchanged 111-turn pilot still needs a winning playthrough. [Native deadline witness](https://github.com/diegoami/totengine/issues/875)

ToT then resumed interturn processing and returned to a movable West Roman unit without a separate keep-playing prompt. A manual save decoded as turn 2, active seat 1 and game flags `0x0082`, with 38 West Roman cities, 143 units and 85 gold. The Frankish Warlord event appeared after adjudication. This save contained four live Frankish Warlords, up from three in the input, with the added unit at its first scripted location, `(39,51)`. The replay result must preserve the awarded score even when the game returns to play. [Deadline continuation](https://github.com/diegoami/totengine/issues/875) · [Spawn witness](https://github.com/diegoami/totengine/issues/873)

On the interturn in the same diagnostic, the Byzantine emissary received an audience and offered 100 gold for West Rome to declare war on the Visigoths. The lab declined. This is a matching Byzantine-to-West-Rome pair from the fixture's negotiation clauses. It shows that the clause permits this audience and offer under the observed conditions. [Negotiation witness](https://github.com/diegoami/totengine/issues/870)

## Counterattack trials

On the pinned engine, two further 12-turn strategies sought to retake former West Roman cities using the seat's visible map. Each strategy ran on seeds 7, 13 and 23 and replayed independently. Routing that accounted for visible zones of control reduced rejected steps from 52 to seven across the three seeds. That variant won six battles and lost three. Neither variant captured a city.

| Policy | Original cities retained, seeds 7 / 13 / 23 |
| --- | --- |
| End turn only | 33 / 33 / 33 |
| Counterattack | 33 / 32 / 34 |
| Counterattack with visible zones of control | 33 / 32 / 32 |

## Seed-7 defense at turn 111

The end-turn control and local defense ran to turn 111 from the same SCN and seed on the same pin. Both matched their earlier runs through turn 52, and a fresh process reproduced each turn-111 checkpoint. Both waited for West Roman input at the lab bound. The pinned engine supplied no ending at the turn number where native ToT is configured to adjudicate the original scenario.

| Policy | Original cities retained | Units | Gold |
| --- | --- | --- | --- |
| End turn only | 6 | 40 | 13 |
| Local defense | 16 | 108 | 137 |

## Checked resume after PR #881

The lab rebuilt the merge commit `9318010449b90419884210b9f347f3956ccf7998` in a detached worktree for this series. The experimental human-session initializer selected `SavedRound` and `SavedInitialThenEngineV1` for both private West Roman saves. Both resumed at Deity with West Rome in seat 1, revision zero, and no new opening event. The saved-view and resume guards both passed. The installed SCN still selects a fresh turn and the resume guard explains that the file begins a new game. [Merged fixes](https://github.com/diegoami/totengine/pull/881)

| Private save | Turn and date | West Roman cities and units | Saved tiles, visible units and known cities | Own moves checked | Accepted order |
| --- | --- | --- | --- | --- | --- |
| WestRomanStart | 0, Dec 429 | 43 / 162 | 3,515 / 321 / 124 | 162, including 124 with reduced movement | Skip slot 57 |
| WestRomanMay430 | 1, May 430 | 41 / 149 | 3,515 / 238 / 124 | 149 | Skip slot 60 |

The initial tile and entity slot sets agreed exactly. Every own unit's remaining movement agreed with the native saved spent byte after conversion from ToTPP fifteenths to engine thirds. Each skip advanced the session revision and a fresh process reproduced the checkpoint byte for byte. Both SAVs and the pristine SCN decoded Maximum Turns 111 and a briefing endpoint of Mar 476. [Checked resume](https://github.com/diegoami/totengine/issues/874) · [Calendar](https://github.com/diegoami/totengine/issues/875)

A seed-7 end-turn control from the checked December save accepted one order, then reached West Roman turn 1 with 42 cities, 150 units and 9,629 gold. The replay matched the checkpoint exactly. The interturn gave West Rome no ransom choice. The native control in this report encountered two demands and finished with 41 cities, 149 units and 79 gold. [Ransom decision](https://github.com/diegoami/totengine/issues/876)

The same engine pin resumed the identical one-byte deadline diagnostic used in native ToT. The briefing correctly displayed Oct 430 and the replay reached turn 2 with 38 West Roman cities, 143 units and 110 gold. The session awaited human input without an engine ending. The native witness recorded a stalemate before returning to play. The SCN and both unedited SAVs carry 1, 42, 37, 31 and 26 in the scenario parameter words at offsets +90 through +98. The engine's decoder drops those objective settings. [Objective inputs](https://github.com/diegoami/totengine/issues/888) · [Result classification](https://github.com/diegoami/totengine/issues/856)

## Ransom from the checked December opening

The lab pinned `85d3c53bac404e9cc08ce6c61f41e37a6d613af6` in a new worktree. Checked resume from the private December and May saves again matched the saved visibility and movement. Each single-order checkpoint replayed byte for byte. With seed 7, `builtin-1` opponents, and `WakeBarbarians` enabled before ending the December turn, the session asked for 9,600 of West Rome's 9,629 gold to spare Eburacum. A separate process reconstructed the pending question. [Ransom fix](https://github.com/diegoami/totengine/issues/876#issuecomment-8097249247)

Each branch started with that same pending decision and replayed independently. Payment deducted 9,600 gold and preserved Eburacum. Refusal lost the city, and the treasury fell by 198 gold during capture. A second demand asked 9,400 for Lindum. The third branch matched the native choice sequence by refusing Eburacum and paying Lindum. The amounts and resulting position differed from the original, which demanded 9,900 and 9,600 and returned control with 41 cities, 149 units and 79 gold.

| Orders in the first interturn | Cities at turn 1 | Units at turn 1 | Gold at turn 1 |
| --- | --- | --- | --- |
| Pay Eburacum | 42 | 149 | 29 |
| Refuse Eburacum and Lindum | 40 | 144 | 9,299 |
| Refuse Eburacum and pay Lindum | 40 | 144 | 31 |

The same local-defense policy continued each branch to turn 12. It refused any later ransom demands. Each checkpoint again replayed independently to byte equality and stopped awaiting human input. Each of the cities counted below was held at the original December opening.

| Orders in the first interturn | Original cities held at turn 12 | Units at turn 12 | Gold at turn 12 |
| --- | --- | --- | --- |
| Pay Eburacum | 30 | 129 | 42 |
| Refuse Eburacum and Lindum | 26 | 119 | 6,257 |
| Refuse Eburacum and pay Lindum | 30 | 128 | 30 |

The identical shortened deadline diagnostic still reaches Oct 430 without an engine result. In the unpatched executable, the main loop's deadline test call at `0x4743e0` and score handling at `0x47440d` precede the turn-event sequence at `0x47451b` through `0x47456f`. The engine currently runs new-turn events before its round-end checks. An objective verdict needs the board at the native adjudication point. [Deadline order](https://github.com/diegoami/totengine/issues/890) · [Objective inputs](https://github.com/diegoami/totengine/issues/888) · [Result classification](https://github.com/diegoami/totengine/issues/856)

## Objective scoring after the decoder fix

On commit `a64486755cb99ea9f12d7d1fbd92a6a50d2c202e`, the SCN and both native West Roman saves decoded protagonist 1 and the four objective thresholds 42, 37, 31 and 26. Both checked openings and both first-ransom answers replayed to the same bytes as on the previous pin. The private saves carry no cities with both objective flags. [Merged decoder](https://github.com/diegoami/totengine/issues/888#issuecomment-8098285347)

The unpatched game's score counts 11 of 46 objectives at the December opening and 10 of 46 in May. The installed ToTPP configuration enables MajorObjective. With that setting the corresponding counts are 35 and 34 out of 100, matching the native panels. Static inspection of the installed patch shows that the standard flag counts for one point when both flags are present. A major flag on its own counts for three. The lab scorer selects one of the two rules explicitly and reports the protagonist, thresholds, seat tally, deciding tally and verdict. [Objective scoring](https://github.com/diegoami/totengine/pull/892)

On the private instrumented pin `bec8008b6c7d0cb874c1b3fb7418d5da0ff10a93`, the December and May previews survived single-order replay. In the one-byte May diagnostic with the marginal-victory threshold set to 34, the preview and the independent replay both reported marginal victory at 34 objectives. The session stayed in play. The one-byte deadline diagnostic produced a 34-of-100 stalemate in the turn-2 preview and still awaited human input without adjudication. [Result classification](https://github.com/diegoami/totengine/issues/856) · [Deadline order](https://github.com/diegoami/totengine/issues/890)

The turn-12 defense continuations below all use that private instrumented pin, seed 7 and the checked December save. Each reproduced its checkpoint and its ToTPP score preview in a fresh process. Compared with the refusal control, the emergency policy hurried one defender and retained one additional objective while using the same opening ransom answers.

| Opening choice and continuation | West Roman objectives at turn 12 | Cities | Units | Gold |
| --- | --- | --- | --- | --- |
| Pay Eburacum, local defense | 30 / 96 | 30 | 129 | 42 |
| Refuse both, local defense | 29 / 95 | 26 | 119 | 6,257 |
| Refuse Eburacum and pay Lindum, local defense | 30 / 96 | 30 | 128 | 30 |
| Refuse both, emergency defense | 30 / 96 | 29 | 117 | 6,427 |

The pay-first and emergency-defense branches then reached turn 52 on the same pin. Both reproduced their turn-12 positions. A fresh replay reproduced each full checkpoint and objective preview. They ended the trial awaiting West Roman input.

| Opening choice and continuation | West Roman objectives at turn 52 | Cities | Units | Gold |
| --- | --- | --- | --- | --- |
| Pay Eburacum, local defense | 22 / 91 | 18 | 102 | 86 |
| Refuse both, emergency defense | 27 / 93 | 22 | 114 | 2,145 |

The emergency-defense branch resumed from its verified turn-52 checkpoint and reached turn 111. It held 12 of 90 objectives, 11 cities, 71 units and 118 gold. An independent replay reproduced the full checkpoint, the decisive-defeat score preview and the session awaiting West Roman input. The branch fell 25 objectives short of the marginal-victory threshold. An official result still requires the native adjudication point at the scenario deadline. [Deadline order](https://github.com/diegoami/totengine/issues/890)

## Pre-event deadline verification

The lab pinned `6a8a6b0b2497834657943b759b6e3ab07022b46b` after the deadline fix reached main. The two unedited native West Roman saves again matched saved visibility and movement for all 162 opening and 149 May units. The accepted skip from each save and both Eburacum ransom answers reproduced their checkpoints in separate processes. [Deadline fix](https://github.com/diegoami/totengine/issues/890#issuecomment-8100945523)

At turn 2 of the one-byte May diagnostic, the pre-event board reports Oct 430 and a ToTPP stalemate at 34 of 100 West Roman objectives, matching the original score screen. It gives the opposing seat the same stalemate. The unpatched counting rule reports 10 of 46 objectives and a decisive defeat. A fresh replay reproduced the deadline board checksum and both counting results. The engine returned to the playable West Roman phase. Seed 6 displayed a Frankish Warlord announcement on that turn, and its deadline board still contained the three pre-event Warlords. The native post-score save with the completion flag set also resumed and replayed an accepted order from turn 2. Its checkpoint carried no second deadline observation. [Native evidence](https://github.com/diegoami/totengine/blob/d6cda60e/docs/lab/fall-of-rome-pilot.md#native-deadline-and-score-boundary)

A separate engine diagnostic also lowers the marginal-victory threshold to 34. At its shortened deadline, the lab adjudicator reported marginal victory for West Rome and marginal defeat for the opposing seat. The replay reproduced both verdicts. The unedited campaign retains the 37-objective threshold and the 111-turn limit. [Result classification](https://github.com/diegoami/totengine/issues/856)

## Objective-focused policy trials

Three seed-7 continuations on `6a8a6b0b2497834657943b759b6e3ab07022b46b` branched from the same West Roman checkpoint after refusing the Eburacum and Lindum demands. At turn 24, the defense with objective priorities had hurried 13 defenders. Adding targeted counterattacks captured Caesaraugusta on turn 8 and Valentia on turn 18. All three turn-24 checkpoints replayed in separate processes. The objective column counts points held at sites known in the opening view.

| Policy | Known opening objective points held at turn 24 | Cities | Units | Gold |
| --- | --- | --- | --- | --- |
| Emergency defense | 30 | 26 | 126 | 5,027 |
| Defense with objective priorities | 30 | 29 | 139 | 3,268 |
| Objective defense and targeted counterattacks | 32 | 29 | 128 | 73 |

All five full campaigns used the unedited December save, seed 7 and the same engine pin. The last two policies began moving troops and preparing defenses before the first interturn. The City Walls variant hurried five wall projects. The table uses the captured pre-event board at the original turn-111 deadline in Mar 476. A new process replayed each full checkpoint and reproduced its board checksum and verdict.

| Policy | ToTPP objectives at the deadline | West Roman verdict |
| --- | --- | --- |
| Emergency defense | 6 / 85 | Decisive defeat |
| Defense with objective priorities | 12 / 78 | Decisive defeat |
| Objective defense and targeted counterattacks | 10 / 82 | Decisive defeat |
| Interception from the opening and targeted counterattacks | 13 / 82 | Decisive defeat |
| Opening interception with City Walls | 13 / 77 | Decisive defeat |

The separate diplomacy branch independently replayed through turn 24. Two engine contacts refused six peace offers. West Rome held 33 points from the known opening sites at that turn. [Ransom and outcome tracking](https://github.com/diegoami/totengine/issues/882)

## Treasury and frontier defense

These seed-7 trials use the unedited native December Deity save on `6a8a6b0b2497834657943b759b6e3ab07022b46b`. West Rome started with 402 taxes against 483 upkeep, marketplaces in all 43 cities and taxes already at their 70% cap. The budget policy switched spare production in safe garrisoned cities to Capitalization, sold science buildings selectively and kept a cash reserve for defense. A second policy also routed healthy spare troops toward threatened objective cities.

At turn 32, a fresh replay reproduced 28 points held at known opening objective sites, 2,465 gold and a projected surplus of 6 for the budget policy. The routed-reinforcement variant held 29 points, with 3,259 gold and a projected surplus of 13. The earlier City Walls policy held 32 points and 27 gold at that turn. The table uses the original March 476 deadline and the native ToTPP counting rule. A separate replay reproduced each listed policy's checkpoint, pre-event board checksum and verdict.

| Policy | ToTPP objectives at the deadline | Gold at the deadline | West Roman verdict |
| --- | --- | --- | --- |
| Defense with a cash reserve | 12 / 87 | 866 | Decisive defeat |
| Cash reserve and routed reinforcements | 12 / 89 | 407 | Decisive defeat |
| Earlier preparation of major objective cities | 20 / 92 | 860 | Decisive defeat |
| Budget continuation with diplomats | 20 / 85 | 146 | Decisive defeat |
| Earlier preparation followed by diplomats | 18 / 93 | 138 | Decisive defeat |

Earlier preparation increased the budget for urgent defenses, garrisoned major sites when hostile units were farther away and postponed long-range recaptures until turn 65. West Rome hurried 46 defenders. It held 30 known objective points, 25 cities and 119 units at turn 52, and 24 known objective points at turn 90. At the deadline it scored seven points more than the best previous trial and fell 17 short of marginal victory.

The diplomat policy branched from the verified budget checkpoint at turn 32. It purchased four revolts through the game’s ordinary mission menu and confirmed that all four objective cities transferred to West Rome. Most adjacent price checks found that the treasury could not cover the quoted price. The combined policy reproduced the frontier opening through the start of turn 32, then added the same diplomacy rules. It secured one city by revolt and scored 18 at the deadline.

The opening audit replayed the first two turns of that policy. Two walled objective cities worth four points fell by turn 2. One had a single defender at the opening and the other had four. A follow-up stopped interceptions that would draw troops out of objective cities and aimed for up to five defenders at pressured major sites during the first 12 turns. Its turn-12 checkpoint replayed independently. It held 34 known points at turn 2 and 30 at turn 12. The earlier preparation policy held 31 at both turns. [Pilot tracking](https://github.com/diegoami/totengine/issues/882)

## Caravan funding trial

On the same `6a8a6b0b2497834657943b759b6e3ab07022b46b` pin and seed 7, the frontier policy trained caravans in guarded cities and selected destinations through the human-seat route commands. Eight deliveries before turn 24 paid 68 gold. A continuation from the verified turn-24 checkpoint favored longer routes and skipped existing city pairs. It completed another 32 deliveries and reached the original March 476 deadline. All 40 delivery receipts matched the immediate treasury change and totaled 314 gold. The largest paid 32.

The full campaign replayed to the exact pre-event board and a decisive defeat at 20 of 89 ToTPP objectives. West Rome held 99 gold at the deadline. The earlier garrison policy on this pin scored 20 of 92 and held 860 gold. At turn 24 both had 31 known opening objective points. The trade policy had 122 units and 6,175 gold, while the garrison policy had 129 units and 5,036 gold. The starting spend and production differed, and delivery receipts account for 68 gold of the trade campaign's turn-24 position.

## Field-unit bribery on the newer engine pin

The lab pinned `87ae4e84ef5b6233f39587fde6f8b788b4a5b55b` in its own worktree. Both native West Roman saves again matched checked movement and saved visibility for 162 opening and 149 May units. Accepted opening and May orders and both first-ransom answers replayed independently. The shortened May witness reproduced the 34-of-100 pre-event stalemate. Seed 6 reproduced the later Frankish announcement. The native post-score save accepted and replayed an order without generating a second deadline result. [Merged field-unit bribery](https://github.com/diegoami/totengine/pull/883)

The seed-7 diplomacy trial used the visible parley quote to pay 548 gold for one hostile land unit in the open at turn 22. The human seat gained the unit, the envoy moved onto its tile and the treasury fell by the quoted amount. The trial also secured one city by revolt before turn 28. The fresh turn-28 replay reproduced the checkpoint, with 34 points at known opening objective sites, 30 cities, 127 units and 3,504 gold.

On this pin, both full campaigns independently replayed their original turn-111 pre-event boards and decisive-defeat verdicts.

| Strategy | ToTPP objectives at the deadline | Gold at the deadline |
| --- | ---: | ---: |
| Earlier garrisons at threatened major cities | 20 / 92 | 860 |
| Earlier diplomacy with field bribery and city revolts | 18 / 89 | 1,201 |

The diplomacy campaign secured three further cities by revolt after turn 28. At turn 52 it held 36 known opening objective points with 27 cities, 121 units and 2,507 gold. The same-pin garrison campaign held 30 known points at turn 52. The diplomacy campaign fell to 18 known points by turn 90. Its turn-52 checkpoint was saved and independently replayed for a later defense continuation. The 37-point marginal-victory threshold applies to the original deadline board.

## The player as public code, and a bench

From here on the player is `crates/engine/examples/lab_rome.rs`. The earlier programs were private and are not at hand, so no row below continues one of theirs. All runs start from the installed `FallRome/ROMFALL.scn` (Deity, turn 0), not from the native December save of the earlier tables: units have their full movement, and the opening events run. Objectives are counted on the pre-event board of turn 111 by ToTPP's rule. The rows of this section hold no victory of the pilot; the next section does.

**Bench: a computer in every seat, West Rome's too.** Engine `7a0e9e80`, seeds 1 to 24 for each AI, `examples/watch_scenario`. This says what an AI gets in that seat as a computer civilization, which a person's seat is not.

| AI in all seven seats | Objectives of West Rome: median | Lowest to highest | 37 or more |
| --- | --- | --- | --- |
| `original-units-1` | 29 | 4 to 40 | 2 of 24 |
| `builtin-1` | 13 | 7 to 37 | 1 of 24 |

**The scripted player in the person's seat.** The policy `hold` keeps garrisons by the worth of a city and the enemies in sight, builds walls in objective cities, hurries defenders, offers and accepts peace, and pays small sums. It knows the seat's view and which cities are objectives. Same rules of play as `7a0e9e80`, seeds 1 to 8. Each game was replayed from its checkpoint in a second process, with the same board checksum and result.

| Opponents | Seeds 1 to 8 | Median | Verdicts |
| --- | --- | --- | --- |
| `builtin-1` | 29, 29, 25, 33, 30, 25, 30, 27 | 29 | 1 stalemate, 5 marginal and 2 decisive defeats |
| `original-units-1` | 14, 14, 22, 15, 21, 11, 16, 12 | 14.5 | 8 decisive defeats |

End Turn alone, seed 1 only, not replayed: 7 against `builtin-1`, 9 against `original-units-1`.

**Caravans.** `trade` is `hold` with caravans built in safe cities and sent to own cities 6 to 20 tiles away. Seeds 1 to 4, not replayed.

| Opponents | `hold` | `trade` | Routes made |
| --- | --- | --- | --- |
| `builtin-1` | 29, 29, 25, 33 | 32, 24, 27, 26 | 103 to 133 |
| `original-units-1` | 14, 14, 22, 15 | 10, 8, 23, 21 | 54 to 102 |

No gain shows on four seeds, and four are too few to call it a loss. The player also wasted orders there: hundreds were refused while a long journey waited for its answer or no route was known.

A policy `retake`, which sends attackers to lost objectives, was tried on seed 1 only: 23 against `builtin-1`, 15 against `original-units-1`.

What stands out: every scripted game ends with 200 gold or less, and against the original's AI the same player does worse than that AI does in the seat itself.

## Victories: the policy `active`

Everything here is on engine commit `5b1b2e1c`, in which a new scenario game has closed terrain (since `1103dd60`). Rows from before that commit, those above, are not comparable. Opening: the installed `FallRome/ROMFALL.scn`, West Rome in the person's seat, Deity (difficulty 5 in the file), turn 0. Every order goes through `HumanSession::submit`, as a client's does; refused orders change nothing. The result is ToTPP's count on the pre-event board of turn 111. Each game was made again from its checkpoint in a second process and gave the same board checksum and result.

| Strategy | Opponents | Seeds | Median | Lowest to highest | 37 or more |
| --- | --- | --- | --- | --- | --- |
| `end-turn` | `original-units-1` | 1 to 8 | 6.5 | 3 to 10 | 0 |
| `hold` | `original-units-1` | 1 to 8 | 14.5 | 11 to 22 | 0 |
| `retake` | `original-units-1` | 1 to 8 | 16 | 11 to 29 | 0 |
| `trade` | `original-units-1` | 1 to 8 | 20 | 8 to 25 | 0 |
| `active` | `original-units-1` | 1 to 24 | 25 | 13 to 38 | 1 (seed 2: 38) |
| `active`, seeds not tuned on | `original-units-1` | 9 to 24 | 23 | 13 to 34 | 0 |
| `end-turn` | `builtin-1` | 1 to 8 | 9 | 6 to 15 | 0 |
| `hold` | `builtin-1` | 1 to 8 | 29 | 24 to 33 | 0 |
| `retake` | `builtin-1` | 1 to 8 | 30.5 | 25 to 40 | 1 (seed 4: 40) |
| `active` | `builtin-1` | 1 to 24 | 33 | 31 to 37 | 1 (seed 11: 37) |

`trade` against `builtin-1` was not finished. The victory of seed 2 has the board `8a3a29169fb0b26d`, 38 of 96 objectives. An earlier state of the player, `9e637d29`, won five of seeds 1 to 8 against `builtin-1` (38, 37, 37, 33, 38, 35, 31, 37, each replayed); what was added later for the harder opponent costs points there. On seeds it was not tuned on, `active` wins no game against `original-units-1`.

**These rows are superseded.** Main has since spent the Assassin after a victory, and a repair of what computer players may build is on its way; both change how games go. On `6fd6f1c7`, with the spent Assassin and with raids added to the player, seed 2 gave 37 of 95, a marginal victory, board `da40c9d04a4a22ac`, replayed. The final numbers are in the last section. None of 492 saved games of this player orders a row of `@UNITS` after the 61st, so its own orders do not depend on the repair; its opponents' do.

`active` differs from `hold` in what the trials below showed to matter:

- **Science goes to luxuries.** Rates of 70% tax and 30% luxury. With the opening's 30% science, 16 of 28 cities were in disorder on turn 45 of seed 9; with luxuries, 1 of 30, and taxes were 376 instead of 282.
- **Garrisons that arrive.** Objectives used to fall with no or one guard while 80 to 120 infantry stood elsewhere: units were sent across straits, or not at all because enemies stood at the besieged city. Now a unit goes to a city on its own landmass, up to 12 steps, when no enemy is near the way except on the last three steps. Six guards for a city of three points, three for one of one point, more for enemies in sight.
- **No marches in the open.** Sending attackers after every lost objective cost as many soldiers in the open as in the cities, about 130 a game. Only Arelate, which the barbarians hold weakly from the start, is taken back, on turn 4 or 5. That gives 37 with Eburacum lost.
- **Killing by the odds.** A unit attacks an enemy beside its city when the rounds of the fight promise it. One Assassin in each objective city, more under siege.
- **Money.** A building whose upkeep exceeds what it earns is sold, one a city a turn. In quiet cities only the last shields are bought (up to 120 gold), and never from an empty box.

Trials on the way, all against `original-units-1`, seeds 1 to 8, one change at a time but on successive states of the player, not replayed. They were run on uncommitted states between `9e637d29` and `5b1b2e1c`. Eight seeds spread by about five points, so differences of two or three are not findings.

| Change | Median | Mean |
| --- | --- | --- |
| Marches after lost cities within 12 steps | 19 | 19.0 |
| No such marches, transfers up to 4 steps | 24.5 | 23.8 |
| Only the last shields are bought (120 gold) | 26.5 | 25.5 |
| Flame Archers instead of Assassins | 19 | 17.9 |
| Early return to Arelate, one Assassin a city | 26.5 | 25.9 |
| Transfers up to 12 steps by a quiet way | 28 | 27.8 |
| Luxuries for science (seeds 1 to 16) | 28 | 27.7 |
| Ways to a besieged city, garrisons 6 and 3 | 31.5 | 30.3 |
| Garrisons 9 and 4 | 27 | 26.3 |
| Lost objectives attacked from turn 100 | 31 | 29.6 |

The settings were chosen on seeds 1 to 8 against `original-units-1`. Seeds 9 to 24 of that opponent, and all seeds of `builtin-1`, were not used to choose the final ones, except that seeds 9 to 16 were looked at once for the luxuries.

Two last rounds of tuning on engine `8e1b2162`, seeds 1 to 16 against `original-units-1`, not replayed, brought no gain. The spread between seeds is about six points, so a mean has an error of about 1.6. The player stays as it was on `5b1b2e1c`.

| Setting | Median | Mean |
| --- | --- | --- |
| **As it is: garrisons 6 and 3, Assassins, no raids** | 26 | 25.6 |
| Raids: spare guards and Assassins march together | 25.5 | 24.6 |
| Garrisons 4 and 2 | 22 | 22.5 |
| Garrisons 8 and 4 | 21.5 | 23.0 |
| Scholae instead of Assassins | 26 | 24.9 |
| No strikers | 28 | 25.1 |
| Purchases up to 250 gold | 24 | 23.8 |
| Bolder ways to besieged cities | 24.5 | 23.9 |
| Spare guards evened out between objective cities | 20.5 | 21.5 |
| The same without strikers | 24.5 | 24.4 |
| The same over 20 steps, major garrisons of 5 | 26 | 25.4 |

The code of the raids is in commit `6b89012e`, that of the evening out in `a4081645`.

Of the four questions: (a) the first five turns cost only Eburacum, which falls in the first round with twenty enemies within three steps, and Arelate, held by the barbarians from the start, comes back; (b) peace is made with the Francs and the Visigoths, while the Anglo-Saxons, Vandals and Huns offered no talks in the two games whose contacts were printed (seeds 5 and 9); (c) late retaking showed no gain; (d) inciting and bribing were not tried, as the gold is spent on garrisons by about turn 15.

## The final measurement

Everything in this section is on engine commit `6089c79f`; the player was frozen before any of these seeds was played. Opening: the installed `FallRome/ROMFALL.scn`, West Rome in the person's seat, Deity, turn 0. Orders go through `HumanSession::submit`. The count is ToTPP's on the pre-event board of turn 111. All 112 games of the table were made again in a second process with the same board and result.

| Strategy | Opponents | Seeds | Median | Lowest to highest | 37 or more |
| --- | --- | --- | --- | --- | --- |
| `end-turn` | `original-units-1` | 101 to 108 | 4.5 | 3 to 12 | 0 |
| `hold` | `original-units-1` | 101 to 108 | 13.5 | 10 to 22 | 0 |
| `retake` | `original-units-1` | 101 to 108 | 11.5 | 3 to 27 | 0 |
| `trade` | `original-units-1` | 101 to 108 | 17.5 | 12 to 23 | 0 |
| `active` | `original-units-1` | 101 to 124 | 24.5 | 13 to 35 | 0 |
| `end-turn` | `builtin-1` | 101 to 108 | 10.5 | 6 to 17 | 0 |
| `hold` | `builtin-1` | 101 to 108 | 29.5 | 24 to 32 | 0 |
| `retake` | `builtin-1` | 101 to 108 | 29.5 | 24 to 33 | 0 |
| `trade` | `builtin-1` | 101 to 108 | 28 | 25 to 32 | 0 |
| `active` | `builtin-1` | 101 to 124 | 33 | 28 to 37 | 1 |

**The verified victory** is seed 122 against `builtin-1`: 37 of 95 objectives, Marginal Victory, board `699be4065d7c6a56`, 1,661 orders, none refused. It is one of 24 seeds tried, and 37 is the least that wins.

**Against `original-units-1` there is no victory on this commit.** After the 24 seeds of the table, seeds 125 to 220 were searched too (not replayed, as none won). Over all 120 seeds the median is 24.5, the range 11 to 36: 10 stalemates, 39 marginal and 71 decisive defeats. The victories of seed 2 above belong to older commits, on which play was different, and seed 2 was a tuning seed.

**Against the original's AI in the same seat** (`tools/arena.py`, seeds 101 to 124, all other seats the same AI): median 23.5, mean 23.0, range 9 to 37, one victory (seed 105). The scripted player's mean is 24.7. The difference of 1.7 has an error of 2.2, and the player is ahead on 14 seeds and behind on 10: no difference is shown.

### What a person playing West Rome could learn

From the counts of these games; the trials behind them are on the commits named above. A script is no measure of what a good player can reach.

1. **Take Arelate at once.** The barbarians hold it weakly, and it is worth three points. The script took it back in all 24 games against the original's AI, by turn 5 or 6. With Eburacum lost that makes exactly the 37 of a marginal victory, so from there on it is a matter of losing nothing.
2. **Do not count on Eburacum or Narona.** They fell in all 24 games. Losing Narona too puts the count at 36, one short: some lost city has to be won back, and the script has no good answer to that.
3. **The defeat is slow.** The mean is 36 on turn 10, 33 on turn 40, 28 on turn 80 and 25 on turn 110. After Narona the most frequent losses are Leptis Magna and Caesarea to the Vandals (18 and 17 of 24 games) and Ravenna to the Huns (15).
4. **Put science into luxuries on the first turn.** Taxes stay at 70%. With science at 30%, half the cities were in disorder by turn 45 in the game looked at; nothing learned would help in time.
5. **Guard the objectives, not the map**: about six units in a city of three points and three in one of one point. Fewer and more both did worse.
6. **Do not chase.** Lone attackers sent through open country were the largest waste, and even seven units together were mostly wiped out in the night beside their target. Move by quiet ground, and strike from inside a city.
7. **Spend the 10,000 gold early but not on whole units.** Let a city build a turn first, then buy the rest: the price rises steeply with what is missing. Sell buildings that cost more than they earn.
8. **Talk to the Francs and the Visigoths.** Both made peace in the games looked at. The Huns, Vandals and Anglo-Saxons did not offer talks there.

Not tried: bribing units and inciting cities, the fleet, and a planned retreat to fewer cities.
