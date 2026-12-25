# Track E6 — notes from city work, capture, battle and pillage

Part of #117 and row 2 in the [standing goal](../../codex-goal.md). This part connects four live callers. The unit refresh and the land-work search are separate parts of the same row.

## Calls in the game

| Live caller | Native call | Runtime effect |
| --- | --- | --- |
| City phase with polluted radius tiles | `0x4cae54` → `0x4796d0` | Kind `0x15` with value 6 in the owning AI table, in radius order. The work flag is set in the same city phase. |
| Surviving capture | `0x53dc8f` → `0x4792e5` | Clear the captor’s kind-5 plan notes within radius 4. |
| Battle or AI odds with a Submarine-flagged attacker and a computer defender | `0x541b0a` and `0x541b34` | Clear the defender’s kind-`0x12` plan notes within radius 3, then insert kind `0x12`, value 2 at the defended tile. |
| Pillage in another civilization’s city radius | `0x4a3962` → `0x4796d0` | Kind 0 with value 4 at the pillaged tile, in the pillager’s AI table. |

**Native probe.** The unpatched ToT 1.1 regenerated the existing 2,000 city work, 2,000 capture, 2,400 pillage, 2,000 odds and 4,000 refresh contexts. All 340 pillage note calls use the unit owner and all 1,873 surviving captures record the captor’s plan clear. `python3 tools/ai_odds_check.py --check-battle-note-prefix` reuses the 2,000 odds overlays with the real-battle argument. The original reaches `0x541b3c` before combat resolution in 1,970 contexts and returns earlier in 30. Both modes issue the same ordered pair in 166 contexts. The actual damage and resolution remain covered by the separate battle corpus.

**Static reading.** `0x4a3962` reads the pillaging unit’s owner byte. The nearest city’s owner controls whether it calls the note writer. The AI table is immediately visible to the native strategy and unit driver. The capture and submarine calls instead operate on the plan table.

**Engine policy.** These hooks use the existing tables of civilizations owned by `original-units-1`, on the surface map within the policy’s current scope. The native unit decision temporarily owns its mover’s AI table. When that decision pillages, it writes to the held table and restores it with the other decision state. Normal pillage takes the same worker path with the table still attached to the world. The city phase uses the retained pollution projection while the `0x4ca873` land-work search is pending. The 4,000 refresh cases still replay the isolated refresh kernel.

## Checks

`cargo test -p engine --lib native_e6` exercises the pollution city phase, survival and destruction on capture, human and computer defenders, direct pillage, and the 2,000-case work-note replay. `cargo test -p engine --lib a_unit_pillages_beside_a_persons_city` covers the dispatch path while the AI’s table is held outside the world. The five `ai-live-*` mutation lists target the live calls and the plan writes.

## Eight installed campaigns

**Engine run.** The installed Original Rules games for seeds 1–8 ran to round 520 with the default map and five civilizations. The E8 baseline and this slice matched every reported round’s observations. At round 520 both finished with 1,255 land fighters, 230 ships, 406 settlers, 116 envoys, 30 living civilizations, 525 cities, 2,171 population, 3,163 buildings, 154 wonders, 1,066 advances and 149 city handovers. Both runs reported zero missing locals and 19 visit cutoffs. The strategy pass’s unit dispatch tally moved from 105,029 to 105,221. The full exact-head gate and all seven mutations passed.
