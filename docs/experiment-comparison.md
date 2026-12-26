# Where to run human-seat experiments

## Working decision for #859

Use [OpenCiv2 Lab](https://github.com/diegoami/openciv2_lab/blob/main/docs/LAB.md) first for ordinary MGE walkthroughs. Keep [Civ2-clone Lab](https://github.com/diegoami/Civ2-clone_Lab/blob/master/Lab/README.md) as an independent reader and policy test bed. Continue ToTEngine for native Test of Time simulation, scenario verification and reproducible recordings. Use [the external agent](agent-batch.md) for generated ToT campaigns now. Keep the existing playable-client commitments and decision 0008 in force. Defer a ToT port of OpenCiv2 and duplicate walkthrough renderers. No ownership or license changes.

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

Private MGE historical scenarios and native ToT starts were unavailable. The [historical inventory](evidence/scenario-inventory-v1.json) documents previous probes. Regression targets include Original, Fall of Rome (146 cities and 710 units, check first objective transfer), Midgard (four maps, 12 links, compare a crossing and passengers), science fiction (fixture required), and Warring States (extended format, compare first Lua callback). These are pending comparisons. OpenCiv2 cannot start native ToT and the generated MCP tool cannot play scenario files. A successful import alone gives no evidence for scoring.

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
