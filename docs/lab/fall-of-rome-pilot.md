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

The native Civilization Score panel at the reloaded opening counted 100 objectives overall and 35 for West Rome. It showed marginal and decisive victory at 37 and 42, and marginal and decisive defeat at 31 and 26. It displayed stalemate for the current position. This was an in-progress score display. The scenario's actual termination and the result for the opposing seat require separate witnesses. The native briefing's endpoint also needs reconciling with the decoded `-1` turn-limit field. [Calendar](https://github.com/diegoami/totengine/issues/875) · [Ending classification](https://github.com/diegoami/totengine/issues/856)

On the first native interturn from the reload, the Jutes demanded 9,900 of West Rome's 9,919 gold to spare Eburacum. The lab selected refusal for this control. ToT then reported loss of Hadrianus' Wall and the capture of Eburacum, with 231 gold plundered. The engine control reached its next human turn without a ransom decision. This divergence changes both the orders needed for a matched replay and the defensive choices available to West Rome. [Ransom decision](https://github.com/diegoami/totengine/issues/876)

The pinned engine's experimental initializer from the native capture agreed on the date and West Roman unit and city counts. It added one known tile and four known cities. It exposed 194 unit records, compared with 321 in the decoded native saved-map projection. It had no pending decision or event text at that stage. The pinned checked-resume and saved-view guards reject the live save with its scenario bit set. The experimental initializer accepted one West Roman skip order from the captured input. A separate process reproduced that checkpoint exactly. [Checked resume](https://github.com/diegoami/totengine/issues/874)

## West Roman control on the pinned engine

The control loaded the private scenario and its adjacent rules and events with `Resources::load_scenario`, then opened a `HumanSession::scenario_initialized_current` at commit `a120d7b54863eac25b5ce4b5780b883f37a06db8`. West Rome occupied the human seat at Deity with seed 7. Other seats used `builtin-1`. The control sent only accepted `EndTurn` requests and stopped at its turn-52 bound. At turn 0 West Rome had 162 units and 43 cities. At turn 52 it had 115 units and 20 cities. The event serial rose from 15 to 18 between turns 49 and 50 and ended at 19. The session was still awaiting West Roman input and reported no ending.

A separate process reloaded the same scenario dependencies and re-executed the checkpoint journal through `HumanSession::restore_with`. It reproduced turn 52, event serial 19 and the exact checkpoint SHA-256 `4f15df84a9305b7cd6529b2c367c507a9ceb94752dc877d7bb2ed1beecb6cd0c`. This measures replay through the turn-50 script boundary from a fresh scenario file. Exact scripted placement and a West Roman victory remain unverified.

Preflight reports 22 negotiation triggers that never fire and 22 reinforcement actions whose placement omits the impassable-terrain check. Both gaps affect a reference comparison. The scenario file's calendar reports a signed turn-limit field of `-1`, so the 52-turn experimental bound carries no scenario result. The victory pilot still needs a witnessed native outcome for the selected seat. [Negotiation](https://github.com/diegoami/totengine/issues/870) · [Reinforcement placement](https://github.com/diegoami/totengine/issues/873) · [Ending classification](https://github.com/diegoami/totengine/issues/856)

The earlier all-AI control used the same pin. Three seed-7, 10-turn runs with all seats controlled by `builtin-1` produced identical order logs, and a separate process reproduced the turn-10 checksum. The 100-turn budget test stopped after 140 seconds with turn 78 as its last output. [Pilot](https://github.com/diegoami/totengine/issues/855) · [Runtime issue](https://github.com/diegoami/totengine/issues/868)
