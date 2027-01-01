# Ptolemaic practice

Three separate openings on practice seed 1 at engine `983c90f7`, played through the stock human seat with Deity (5), Restless Tribes (2) and `original-units-1` in every other seat. Each started from turn 0. Orders came from the seat's visible position. The [baseline diagnosis](where-it-goes-wrong.md) uses the whole board for measurement.

| Opening | Last turn | What happened |
| --- | ---: | --- |
| [Early eastern push](ptolemy-east-seed1.orders) | 15 | Bought the Memphis Diplomat for 81 gold and sent an envoy with the eastern column. Damascus, a staging town worth no objective points, quoted 524 gold against 288 on turn 8. The forward force and envoy were lost piecemeal. Raphia fell on turn 15 despite infantry reinforcements. |
| [Raphia walls and fleet](ptolemy-walls-and-fleet-seed1.orders) | 30 | Rushed Raphia's walls, kept its original defenders and counterattacked from the city. Raphia held. Two Triremes reached Syracuse with a Diplomat, who landed on turn 20. The quote was refused for proximity to the capital. Carthage took Cyrene on turn 18 and Alexandria on turn 27. The embarked Archer disappeared after its home city fell. |
| [Defended ports](ptolemy-defended-ports-seed1.orders) | 51 | Raphia, Cyrene and Alexandria had walls by turns 1, 3 and 26 respectively. Alexandria finished the Lighthouse on turn 17. Both Triremes reached Rhodes, where a Diplomat landed on turn 32 and received a quote of 1,792 gold against a treasury of 198. Raphia and all four other starting cities held through turn 51. A second eastern push again lost its envoy and attackers. It took no foreign objective. |

The tested land approach needed more protection beyond Raphia. The escorted crossings landed an envoy at each island after completing the Lighthouse. Early incitement was unavailable at Syracuse and exceeded the treasury at Rhodes. The port losses in the second opening put the fleet and its cargo at risk through their home cities. The third opening kept those cities while giving the navy a route. Spending on fixed defenses also delayed the cash needed for incitement. Each opening changed several orders on one practice seed, so the results measure those openings as played.

The nine unfinished records here and in [the other civilizations' trials](other-civs.md) replayed to the same board checksums as their saved positions. The prompt's unfinished `.orders` format stores accepted orders and edition details. The checksums were verified separately against local checkpoints.

## Judgement criterion

For the future Ptolemaic correction file, require at least 12 marginal or decisive victories at the scenario deadline in 24 games. Use seeds 51101–51124, Deity (5), Restless Tribes (2) and `original-units-1` on all other sides. Play the unchanged standard AI in the Ptolemaic seat on the same seeds and report the two arms side by side. A crash or hang counts as a miss. Freeze and publish the exact engine and correction commit before running either arm, and publish the losses with their common features. These holdout seeds are unused in this work.

City care is on `main` as of `23f26413`. Paired tests of individual corrections await the standard-AI correction runner and common fix table. The openings above are practice results.
