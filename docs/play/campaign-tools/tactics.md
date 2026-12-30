# Tactical queries

Use an own unit index for U. A city argument can be a known city index, its complete name or X,Y. A target can also be a tile given as X,Y. For two places use separate indexes or coordinates. Prefix with `json` for full data. For example, `json route 4 22,16` asks for a route without issuing it.

| Query | Interpretation |
| --- | --- |
| `garrisons`, `defence CITY` | Own cities sorted by shortage, nearby threats, objective value, then size of shortage. Detail adds fortification, terrain, unit choices and the price of the **current** build. |
| `reserves`, `reinforce CITY` | Land defenders outside cities or above the local quota. Check current orders (12 means goto), escorts and local risks before withdrawing them. The destination of a goto is absent from the unit observation. |
| `odds U TARGET`, `combat U TARGET` | Conditional duel against a strong visible defender. Check adjacency, movement, diplomacy and attack legality separately. A null probability means the estimate was withheld. |
| `assault CITY`, `bombard CITY` | Adjacent land candidates or sea and air candidates respectively. Check the stack each would leave, possible retaliation, occupation and the city's size. A successful attack can cost population or the objective itself. |
| `counterattack CITY` | Possible duels from an own city against adjacent foreigners. Includes peaceful contacts. |
| `distance A B`, `reach U`, `route U TARGET`, `eta U TARGET` | Straight steps, estimated reachable tiles and contacts, or a path with movement costs and a less exposed alternative when found. |
| `targets`, `opportunities`, `campaign` | Known foreign cities ranked by points, distance to closest home city on that map, then fewest visible units. Check relations and path before treating one as an opportunity. |
| `operation CITY`, `assemble CITY` | Time to bring one land attacker per visible defender plus one reserve to contact, with deadline check. This rough lower target does not predict a win. |
| `fleet`, `cargo`, `transport`, `supply` | Ships, capacity, potential escorts, nearby risk, co-located land units, ports and units at sea without visible lift. Co-location cannot establish actual cargo. Special cargo ships do not count as land lift. |
| `landing CITY` | Adds up to three reachable coastal approaches per transport beside the city, ranked by defensive terrain then distance. Sailing times exclude loading, unloading, combat and return. |

## Assumptions to check before ordering

* The guard quota starts at one, adds one each for an objective and nearby potential attackers, then one per three such attackers. Like LandWar, keep the strongest shields using defence, veteran status and relative health. Count land soldiers in roles 0 and 1 with defence and no cargo capacity. Other units are listed separately. Shield sums are a comparison before terrain and wall modifiers. Threats use five steps or nominal movement if greater, excluding peace, alliance and ceasefire. Plain-ground times assume full movement with no roads or obstacles. Fast approaches by rail, a change of treaty or an unseen unit can defeat this screen.
* Distances use seat geometry. The search uses known terrain, active map rules, roads, rail, rivers and visible zones from non-allies. A land step between two zones onto an empty square is excluded unless flag 2 applies. A foreign city or unit is a terminal contact, even under a treaty. The alternate path adds three movement points per step adjacent to visible potential attackers. Zero turns means this turn. Future turns use nominal movement and wait instead of gambling on partial moves. Reach is conservative for an expensive first step. Unknown rules such as special alpine costs, damage, wonders, scripted movement, fuel safety and mixed transport or inter-map transfers need a separate check. Missing paths describe the observation and model only.
* The duel uses `skills.Player.defence`, `round_chance` and `battle`, with visible HP, terrain, river, walls and current attack fragments. As in `engine/src/skills/odds.rs`, assume city defenders are fortified. Foreign orders, exact defender selection, fortresses, air interception, difficulty, custom multipliers and other hidden effects can change results. Expected HP lost counts death as losing all current HP. For a visible land garrison, `assault` runs the existing player forecast for 256 trials with its own local seed 0. No unseen units are added. It assumes one strike per candidate and no retaliation between battles. No forecast implies readiness to occupy. In the open, losing one unit can destroy a stack.
* Queries read observation fields directly on a view with no order interface. They call pure geometry and skill functions and `Fleet.landings`. They never start a second game or use gameplay randomness.

## Checks

Run `python3 -m unittest discover -s tools/player -p test_tactics.py`. The one-HP equal-strength test enumerates the result of the strict comparison (120 wins of 256 possible pairs) to within 0.00005 of the displayed estimate. This tests the basic battle model only.

Development smoke check on the stock seat built from 95cbbc2e, Fall of Rome, civ 1, original-units-1, seed 20001, native Deity and Raging Hordes. At turn 0 all 23 queries ran on 3,516 known tiles, 162 own units and 32 foreign units in sight. The test selected the first own unit and first own and foreign cities in the observation. Query and JSON encoding took 1.66 seconds total on one run, excluding startup. Serialized seat state was identical afterwards and the order list stayed empty. This measures a single observation, not replay correctness or a game result.
