# Where to run human-seat experiments

## Working decision for #859

Recommend [OpenCiv2 Lab](https://github.com/diegoami/openciv2_lab/blob/main/docs/LAB.md) for MGE walkthroughs, [Civ2-clone Lab](https://github.com/diegoami/Civ2-clone_Lab/blob/master/Lab/README.md) for independent compatibility and policy experiments, and ToTEngine for native ToT verification and generated human-seat experiments. The split uses the working MGE replay pipeline, the clone's successful Original ToT replay, and ToTEngine's import checks and recording verifier. Defer an OpenCiv2 ToT port. The owner decides ToTEngine's scope. [Parallel work](parallel-work.md)

| Criterion | OpenCiv2 C++ | Civ2-clone | ToTEngine |
|---|---|---|---|
| Native ToT | MGE single map layout fails at the edition boundary | Classic reader understands several maps and links. Event and outcome parity unproven | Dedicated formats and native probes. Scenario-specific gaps remain |
| Opponents | Reconstructed MGE behavior | Clone Lua AI | builtin-1 in the experiment. Original AI fidelity tracked separately |
| Seat | Bot messages, player orders and questions | Restricted scalar Lua, founding and skipping, trusted scripts | Filtered MCP view and validated commands on generated campaigns |
| Result | Seat-specific score tiers for objective deadlines | Diagnostic only | Explicit own conquest only in the batch |
| Verification | Repeat bot protocol and export HTML | Replay local orders, selected state digests | Record verifier without agent |
| Browser | Web client, standalone replay | Lab requires .NET | Browser client and CLI are separate |
| Reuse and upkeep | MIT reconstruction, pin upstream and test C++ and Wasm changes | GPL, separate executable and tests | MIT, Rust across clients and format probes |

## Evidence protocol for #860

Use the linked commands on the same host, Linux AMD EPYC 9V74 here. Record revision, binary and rules hashes, save hash, options, opponent type, seat, difficulty, seed and policy. Keep originals local. Start three fresh processes per matched case. Compare initial date, side, map dimensions, units and cities, then the first founding, enemy visibility, movement, event, objective ownership and deadline relative to the original. Stop claiming parity at the first discrepancy. Record startup separately from play, export and verification when instrumented. Preserve errors in the denominator.

* MGE fixture ED588E884E4D51C0E426610BAD85A836BE029E432EB66FD296A2C759E25A883B, seed 7, seat 1, saved difficulty. Clone a85dc99, bundled test resources, three 100-transition runs in 3.68–3.94 s excluding startup. Replay took 2.95 s. All ended at the cap with identical logs. The original executable was unavailable.
* Same MGE save in OpenCiv2 binary 9647214bca98, replacement data a09095140e9c, reconstructed opponents, one founding attempt when possible then hold. Three runs to turn 101 took 6.48–6.98 s including startup and recording under load. All three 247,049-byte prefixes had the same digest. The seat saw one owned city and eight owned units at the cap. Clone totals cover the whole world. No matched full-state comparison or victory claim.
* Generated ToTEngine on authored rules, two civilizations, 32×16, level 2, seat 1, three seeds per policy. [Timings and sizes](agent-batch.md). Six date limits and zero victories. Different rules, opponents and workloads preclude a speed ranking.

The original comparison above ran without the private installations. See the restored-fixture results below and the [historical inventory](evidence/scenario-inventory-v1.json). OpenCiv2's native runner is MGE. ToTEngine's generated MCP agent runner accepts generated campaigns, and its resume inspector diagnoses a prepared Original save.

## Effort and reversal tests

Planning ranges in person-days for one developer, low confidence until the first private trace. These are incremental pilot budgets. Full engine parity has no credible estimate.

* Continuing all tracks in parallel still leaves roughly 10–25 days for one native scenario through verified playback and 5–12 more for a player-safe walkthrough. Client work competes for that time.
* Specializing experiment work here reuses probes and recordings. Spend 2–5 days first on a matched Fall of Rome load, capture and deadline for both sides. Budget another 5–15 for a constrained multi-map crossing and 10–30 for one scripted event chain depending on missing APIs.
* Porting the C++ engine duplicates the reader, map identity, AI and scripting work. Allow 20–40 days for a single-map pilot alone. Revisit only with evidence of a compatible upstream ToT implementation.
* Allow 3–5 days to compare clone fixtures and 10–25 more for a scoped scoring and events pilot. If it matches both sides and an inter-map event with reproducible player-only replay, reassess maintaining duplicate simulation.
* A tools-only path costs roughly 2–5 days to pin toolchains, archive hashes and test restoration. It leaves no validated native player runner here. Keep the oracle scripts, private fixture manifests, tagged verifier binaries, rules hashes and known-good recordings together even if active client development stops. Never transfer GPL source or private assets into this repository.

## Follow-up evidence from OpenCiv2 Lab

The [ordinary runs](https://github.com/diegoami/openciv2_lab/blob/main/docs/LAB.md) used the same binary and replacement data as the MGE prefix above. Level 0, player 1, three civilizations and a small generated map. Five distinct strategy and seed combinations produced three verified conquests, one verified loss and one 750-second timeout. The two strategies had identical opening observations on each shared seed. Repeating seed 3 under a different worker schedule produced identical recordings for each strategy. The repeats are excluded from the five attempts.

On seed 7 the rush won on turn 233 (253 seconds plus 155 to verify and render) and the science strategy lost on turn 539 (131 seconds plus 72 to verify). On seed 3 expansion won 47 turns earlier than the rush. This small, selected sample establishes a working offline publication path. It cannot predict win rates or native ToT outcomes. A separate fabricated MGE scenario exercised an event and opposite objective results at the same deadline. It does not replace a historical scenario comparison.

## Restored-fixture results, December 26

The verified Drive restores supplied ToT 1.1, the user's ToTPP runtime, MGE 5.4.0f Patch 3 and the unpatched MGE 5.2.5f disc installation. Both editions ran from separate writable copies or a read-only resource search path. ToT includes 24 saves, 23 scenario files and nine Lua files. MGE includes WWII, Rome and the scenario collections. Extended Original and Science Fiction resources were present without a matched starting save in this inventory. The underlying data and recordings stay private. [Install identities](editions.md)

The two original Windows executables failed before an interactive game window was reached with Wine 10 and 11. This guest rejects a standalone 32-bit Linux executable, and the 32-bit Wine attempt through QEMU failed to start its loader. The 50-case ToT native Sabotage probe and the install-backed golden corpus reproduced. These probes cannot certify parity for a whole scenario, original opponent behavior or the end screen.

| Workload | Repeated measurements | What was verified |
|---|---|---|
| MGE, same version-44 save, original resources, seat 1, seed 7, first 100 transitions, OpenCiv2 `d37b83b` | Three runs, 5.50–5.66 s wall, 243,294 bytes each | Identical player-protocol prefixes. First founding attempt, then hold. Reconstructed opponents. |
| MGE, same save, installation, seat and seed, Civ2-clone `a9deca32` plus deleted-slot fix | Three runs, 5.75–11.25 s wall, 4.66–5.19 s child CPU, 93,888 bytes each | Local scout/founding policy with clone opponents. Independent order replay took 8.90 s wall. All four transcripts matched. |
| ToT Original `Ph_Auto2.SAV`, Civ2-clone, native version 0x32, seat 4, seed 7 | Three runs, 6.50–9.35 s simulation and recording for 100 transitions | Identical order and observation logs, including a 2.50 s replay. Round limit. |
| ToT generated 32×16, two civilizations, authored rules, level 2, `a120d7b54863eac25b5ce4b5780b883f37a06db8` | Six 520-transition runs, 0.59–2.67 s play, 0.17–1.75 s replay, 111,563–125,457 bytes | Six date limits. The selected engine and rules remained pinned. |
| ToT generated 80×50, five civilizations, original ToT rules, hold, same pinned engine commit | Three 100-transition runs, 0.94–1.20 s play, 0.42–0.53 s replay, 22,672 bytes each | All three recordings matched, with round-limit stops. |
| ToT generated 32×16, two civilizations, authored rules, same pinned engine commit, 50 seeds × two policies | Three one-worker runs took 13.30–15.30 s per 100 attempts. Three four-worker runs took 5.75–5.96 s. Total child CPU was 12.08–13.91 s and 14.79–15.30 s respectively. | All 600 sessions replay-verified and reached 100 transitions. Each corresponding recording digest matched across worker counts. Each batch retained 2,306,611 bytes of recordings. |
| ToT Fall of Rome, native scenario, all seats `builtin-1`, seed 7, same pinned engine commit | Three 10-turn runs, 23.87–25.94 s play, 218,853 bytes each. A separate 100-turn attempt timed out after 140 s, with turn 78 the last completed output row. | Three identical order logs at 10 turns. A fresh replay took 0.70 s and matched the final checksum `22ba09ce215ce972`. No human-seat or victory result. [Runtime issue](https://github.com/diegoami/totengine/issues/868) |
| MGE WWII, Allies, original 150×120 logical grid, objectives, seeds 3, 7, 11 | Three runs with garrisons, 53.15–57.49 s play and 40.38–46.83 s replay, 12.50–13.88 MB | Three draws at the scenario deadline. Axis baseline separately captured and lost Paris before defeat. |
| MGE Alexander, Persia, original scenario, objectives, seeds 3, 7, 11 | Three runs, 15.91–30.35 s play and 14.49–43.64 s replay, 20.60–21.82 MB | Three decisive wins at the supplied deadline. Macedonia held one point in each, below a decisive defeat threshold of 10. Separate reserve-policy repetitions also won. |
| MGE American Civil War, Confederate, original scenario, objectives, seed 7 | 24.25 s play and 34.45 s replay, 11.16 MB | Marginal victory by the opposite-side deadline tier. A different reserve policy drew. |
| MGE ordinary small world, Chieftain, elephant strategy, seed 7 | Three runs, 81.24–237.11 s play and 143.21–364.25 s including independent verification and export, 37.43 MB each | Roman conquest at turn 246, AD 900, with byte-identical recordings. The first run shared a heavier background load. |

These are separate workloads. Some ran concurrently. Startup, peak memory and sustained worker throughput were not isolated across every engine. The MGE prefix compares the same starting file and original installation, with different opponent policies, seat policies and transcript spans. No victory or overall engine speed can be inferred from that prefix.

### Native ToT position checks

| Input | ToTEngine headless | Civ2-clone Lab |
|---|---|---|
| Original `Ph_Auto2.SAV` | Turn 43, 40×50 stored grid, ten cities, 38 unit slots. Checked experimental checkpoint written. Faithful admission remains false. | Seat 4, 37 live units, ten cities. The deleted-slot fix cleared the first parsing failure. |
| Fall of Rome `ROMFALL.scn` | One 75×120 grid, 146 cities and 710 unit slots before any comparison of objective transfers. | Supplied rules stop at a binary token in the movement adjustments. The separate `ORACLE1.SAV` reads 146 cities and 711 live units with Original rules in both interpreters. |
| Fantasy `Ya_Auto.SAV` | Four 40×50 maps, two cities and eight unit slots. | Four maps, two cities and six live units after skipping deleted slots. |
| Midgard `Midgard.SCN` | Four 61×163 maps, reported four cities and 75 unit slots. | Four maps, reported eight cities and 70 live units. Counts use different conventions and the city discrepancy remains open. |
| Warring States `Warring States.scn`, `deiQin.sav`, `deiYan.sav` | Two 112×250 maps, version 0x33. The boot command reports zero cities and therefore cannot supply a faithful playable opening for these extended records. | The `Warring States.scn` rules import fails at terrain code `Ccc`. |

Successful imports do not establish transporter crossing, Lua callbacks, both-side scoring or terminal-state fidelity. Civ2-clone can independently replay an Original start. Its tested Fall of Rome and Warring States import failures block general scenario use. ToTEngine reaches more formats and offers verified workflows with different constraints. Keep both readers for comparison. Give priority to a reproducible Fall of Rome capture and both-side deadline, then repeat against the other engine and an original interactive start before revisiting scope. [Extended save blocker](https://github.com/diegoami/totengine/issues/864)

### Capacity estimates

Using the observed verified MGE ordinary duration, one continuously occupied worker would take about 10, 101 or 1,012 hours for 100, 1,000 or 10,000 similarly long games. Four ideal workers reduce wall time to roughly 2.5, 25 and 253 hours. At an illustrative $0.04 per worker-hour the corresponding compute costs are about $0.40, $4 and $40. That is a workload illustration with one observed full-duration row and excludes timeouts, storage and transfer. At 37.43 MB per transcript, retaining every raw run would take about 3.74 GB, 37.43 GB and 374.3 GB respectively.

Using the Persian scenario's measured play and replay range of roughly 30–71 seconds, 1,000 such runs would take 8–20 worker-hours before export. For the generated ToT 100-transition workload, the four-worker measurements extrapolate to roughly 6 seconds, one minute and ten minutes for 100, 1,000 and 10,000 attempts, with about 2.3 MB, 23 MB and 231 MB of recordings. At the same illustrative rate, the compute-only estimate for 10,000 is about $0.03. That workload has no demonstrated cost relationship to faithful native historical runs. Persistent workers and lighter record formats need controlled throughput and verification tests before replacing fresh-process isolation.
