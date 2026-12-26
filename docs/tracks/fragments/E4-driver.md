# Track E4 — Settlers in generated games

The experimental `original-units-1` unit loop owns land Settlers, their site choices and the work of their standing orders. [Probe PR #842](https://github.com/diegoami/totengine/pull/842) · [Driver PR #844](https://github.com/diegoami/totengine/pull/844) · [Decision 0010](../../decisions/0010-unit-ai-wiring.md)

## Decisions and effects

**Native probe.** The 2,000 composed [Settler vectors](../../evidence/ai-settler-whole-vectors.txt) include 43 founding calls, 35 joins and 174 road orders. The driver replays four founding, joining, site-hop and Go To witnesses and four additional road-order witnesses from that sample. The historical E2 and E4 exporters retain the original strategy-pass admission used to prepare their snapshots. Both corpora regenerate byte for byte.

**Native probe.** The [dispatcher corpus](../../evidence/ai-settler-dispatch.json) runs `0x51b2bf`, `0x4a399a` and `0x4a2560`. It supplies the preceding AI answer and, in the new-job cases, the order the AI issues. The original advanced 504 standing and 502 new jobs. Exhausted and refusing units advanced none in 994 contexts. A repeat dispatch in the same turn did no work, and 1,789 cases advanced on the next turn. The Rust replay checks orders, progress, moves spent, terrain and improvements after each of the three visits.

**Native probe.** The original [founding callback](../../evidence/ai-settler-founding.json) founded a size-one city and consumed the Settler with an existing city in each of the eight adjacent positions. The prepared scenario harness supplies display and city-name I/O. The engine's checked native callback uses the site's surface tile and rejects an occupied city tile. The player's ordinary founding command retains its spacing check.

**Static reading.** The role-5 rest head clears its kind-5 plan slot. The continuation at `0x511491` can found near a human city. The surface worker runs the job gate, the Go To and ferry request, the work destination and the work-site search. The driver applies their plan clears, AI notes, orders and missions before entering the original finishing, direction or city-settler continuation. The join gate reads the region's plains-and-grassland word `0x61bcaa` divided by eight. The work-site block also reads that word and the leader's expansion byte. The generated sea-arrival word at `+4` is zero on land and cannot supply either threshold.

**Engine run.** The turn-start pass leaves standing work to the native visit, and the fallback observes no movement allowance for admitted Settlers. A generated landmass test shows the same city that receives a Settler in the archived zero-word witness keeps the unit when the live region has open land. Separate focused executions verify that the founding and joining effects reach the live city and unit records with the AI state attached.

**Engine policy.** The driver projects the fertile land word from the live surface terrain, reusing the restart routine's count. The surface map has an empty link table and allows the surface nibble of the type mask. Generated starts have no preset scenario squares. Crossing water aboard a ship, several maps and a person's automated Settlers fall under their own tracks.

## Eight generated games

**Engine run.** `original_ai_games` used the installed Original Rules for seeds 1–8, round 520, four games at a time. The baseline is the E6 measurement at `b553215c`, whose play matches its merged head `50bc6c1b`.

| Total at round 520 | E6 | E4 |
| --- | ---: | ---: |
| Fighters and defenders | 1,274 | 688 |
| Ships | 279 | 46 |
| Aircraft | 0 | 0 |
| Settlers | 448 | 214 |
| Diplomats and caravans | 191 | 73 |
| Civilizations alive | 30 | 33 |
| Cities / population | 550 / 2,331 | 168 / 682 |
| Buildings / wonders | 3,571 / 163 | 894 / 108 |
| Advances / cities that changed hands | 1,081 / 120 | 789 / 45 |
| Unit visits / cutoffs | 423,052 / 209 | 295,718 / 418 |
| Missing locals / exits to unported code | 0 / 0 | 0 / 0 |

The native loop counted 89,108 Settler decisions, 228 foundings, seven joins, 11,922 terrain job turns and 2,957 completed jobs. The first integration had 1,113 joins because its region word was zero. The fertile-land projection corrected that error. The adjacent founding fix left all eight campaign reports byte-identical.

Seed 1 had the largest proportional city decline. Checking city IDs at round boundaries traced it to 21 new cities and six removals, compared with 91 new cities and 16 removals at the merged E6 head. The decline begins in the opening, with nine cities at round 100 against 24. E6's order log records 91 ordinary found orders. E4's Settlers make 21 native foundings, complete 305 terrain jobs and join no cities in this seed. The native site branch asks for settling only with qualifying land and a clear city guard. The original also spends visits moving to prospective sites and doing terrain work. The native runs kept 33 civilizations overall. The sea transport track still owns overseas expansion.

```sh
"$TOTENGINE_PROBES_VENV/bin/python" tools/ai_settler_dispatch_check.py --check docs/evidence
"$TOTENGINE_PROBES_VENV/bin/python" tools/ai_settler_founding_check.py --check docs/evidence/ai-settler-founding.json
cargo test -p engine --lib settler
python3 tools/mutation_check.py crates/engine/src/native_ai/run.rs native_settler_dispatch docs/evidence/mutations/ai-settler-dispatch.json
python3 tools/mutation_check.py crates/engine/src/native_ai/run.rs settler_whole_ docs/evidence/mutations/ai-settler-runtime.json
python3 tools/mutation_check.py crates/engine/src/native_ai/frame.rs settler_whole_generated_landmass docs/evidence/mutations/ai-settler-region.json
python3 tools/mutation_check.py crates/engine/src/native_ai.rs settler_whole_existing_road_job docs/evidence/mutations/ai-settler-admission.json
```
