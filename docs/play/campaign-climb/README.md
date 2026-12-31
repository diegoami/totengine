# What must hold before the next Prince campaign?

[Walkthroughs and losses](diary.md) · [Earlier Chieftain hand plan](../alexander-assisted/strategy.md) · [Lab runs and opening comparisons](https://github.com/diegoami/totengine-lab/tree/main/results/climb)

The convoy player won two fresh Chieftain games and one fresh Warlord game. **Prince remains unsolved.** These are development results. No fresh-seed judgment or control comparison has been registered. We continued the script after the Chieftain hand win without a Warlord hand win. The higher levels test transfer only.

| Difficulty | Full scripted attempts | Wins | Best T150 | Seeds |
|---|---:|---:|---:|---|
| Chieftain 0 | 21 | 2 | 21/30 | 31201–31221 |
| Warlord 1 | 26 | 1 | 21/30 | 31401–31426 |
| Prince 2 | 32 | 0 | 16 | 31501–31532 |

Restless Tribes (2) throughout. The file is Deity (5). Nine Prince games ended early without final scores and count as failures. Use the same stock seat ebcf3c06 and installation to play a recording, for example

```sh
python3 tools/player/seat.py replay docs/play/campaign-climb/alexander_convoy-31419.orders
```

## Learn the position before repeating the campaign

**1. Read the rules that change the decision.** Use `conditions`, `victory`, `objectives`, `support` and `garrisons` in the human prompt. Ordinary AI attacks against the human seat have their strength halved through Warlord. Chieftain also doubles the human attack. Prince removes the remaining cushion. The [engine calculation](../../../crates/engine/src/combat.rs) applies integer scaling after movement. This changes strength, not the probability by a fixed factor. Barbarian attacks use separate rules. Budget the survival of the landing stack through the opposing turn as well as the initial duel.

**2. Identify the first loss of position.** On the same seeds 31501–31516 we compared the Warlord winner's policy on Prince with ten-turn openings on Warlord. For each Prince intervention we changed one initial deployment. The losing runs stay in the denominator. The table records the start of T10. The five cities are Pella, Athens, Thebes, Sardis and Ephesus. This is a proposed test of the coastal opening, not a rule that other winning routes must satisfy.

| Arm | Thebes | Athens | Sardis | All five |
|---|---:|---:|---:|---:|
| Warlord | 16 | 16 | 4 | 4 |
| Prince | 10 | 16 | 3 | 1 |
| Prince, keep phalanx 53 at Thebes | 11 | 16 | 3 | 1 |
| Prince, keep catapult 52 at Thebes | 10 | 16 | 0 | 0 |

All 16 Prince baseline games held Thebes at T6. Four had lost it at T8. The extra phalanx helped only one net game by T10. Withholding a gun cost all three Sardis captures without improving aggregate Thebes retention. Keep the two-gun option available. Inspect T4–8 attacks, terrain, the readiness of the landing force, and adjacent enemies before deciding whether to attack or buy Sardis. A pair of runs shares the initial seed. Different choices and combat results can change later random draws.

**3. Require a sustainable coast.** All 16 baseline Prince games took and subsequently lost both Ephesus and Miletus at least once. The last variant on eight different seeds never lost Ephesus but lost Miletus in six games and never took Memphis. Its multiple changes and different seeds prevent attributing the improvement to one decision. On the same development openings compare a T4–8 defensive sortie with an early local defender purchase, changing one decision at a time. Track the first lost guard, unspent movement, landing survival, treasury after local defense and quotes for Sardis. Test keeping all three home cities at T10, then both ports at T30 with sufficient funds for the next observed quote. Do not equate a T10 success with a campaign win.

**4. Test transport and recovery separately.** First compare arrivals on the coastal route through 16,30 and 22,30 against direct routing. Record actual passengers at departure, arrival and after the opposing turn. Next test an Egyptian landing from Gaza via 22,48 and 17,49, then 16,50 to land at 15,51. Check `support` before emptying Gaza. Verify that losing one home city cannot remove the whole Egyptian garrison. Check Tyre after each opponent turn. On 31419 its recovery took ten turns. If Tyre is razed, recompute the points required before continuing.

**5. Resume full runs only after the opening and supply tests improve together.** Keep exploratory seeds out of a later judgment. Freeze the player and engine, register unused matched seeds and controls and retain every failure. An isolated victory demonstrates possibility only.
