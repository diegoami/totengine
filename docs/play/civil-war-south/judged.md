# The Confederates' partner: how it was judged

**24 won of 24** on fresh seeds, 15 of them decisively. The standard AI alone in the same seat and on the same seeds won 7. Criterion met.

- **Program:** the standard AI (`original-units-1` in the person's seat) with `["guard_objectives", "spend_gold", "calm_cities"]`, as `tools/player/tweaks/civil_war_south.py` has it.
- **Criterion, written and committed before any of these games** ([common-fixes.md](../common-fixes.md)): at least 12 wins of 24, and more than the standard AI alone.
- **Games:** seeds 28601 to 28624, never played before; 1 January 2027; commit `c0da72f` with a build of the same. **Prince (2)**, not the author's Deity; Roving Bands (1), the file's own. All others: `original-units-1`.
- **Result:** the Federals hold 40 points or fewer for a win, 33 or fewer for a decisive one.

| | Won | Decisive | Federals' points, mean | from | to |
| --- | ---: | ---: | ---: | ---: | ---: |
| with the three fixes | 24 of 24 | 15 | 32.9 | 30 | 40 |
| the standard AI alone | 7 of 24 | 2 | 40.2 | 30 | 43 |

Seed by seed the fixes were better in 22 games, the same in one and worse in one; 7.3 ± 0.8 points fewer for the Federals. In practice, on other seeds, it had been 10.3: the best of many tries looks better than it is.

**What this does not show.** Nothing was measured at the author's own level, Deity, nor at any other than Prince. It does not say which of the three fixes matters most; in practice the guards alone won 12 of 12. The fixes were chosen on
seeds 29001 to 29012.

Lines per game: `judged-28601.jsonl` and `standard-ai-28601.jsonl`. The file of tweaks was written after the judgement, which had put the fixes in by `judge.py --use`; on seeds 28601, 28602 and 28603 it gives the same orders to the last one.
After the judgement one thing changed in the library: a copy of the player no longer keeps its last look at the board. Those three seeds were played with that change.

Three games to watch: `program-seed28601.orders` (30 points, decisive), `program-seed28604.orders` (31, decisive) and `program-seed28607.orders` (40, the narrowest).

```sh
cargo run --release -p totui --bin totplay -- --replay=docs/play/civil-war-south/program-seed28601.orders --film
```

# Second judgement: without the hopeless attacks

**Why.** Beside a person the partner's first plan proposed attacks at 3 % and under 1 %. They look foolish and cost men.

**What is tried.** The same program with one fix more, `{"good_odds": {"least": 0.4, "wear": 0.4, "end": 0}}`: no attack is made whose chance, as far as the side can see, is under 40 %. Chosen in practice on seeds 29001 to 29012 out of
five settings; there both programs won 12 of 12, the Federals held 32.3 points in place of 31.8, and the attacks lost with under one chance in ten fell from 22.8 a game to 0.6.

**Criterion, written before any of its games (1 January 2027):** seeds 28701 to 28724, which nobody has played, Prince, commit `3592bf3d` with a build of the same, the new program and the one of the first judgement on the same seeds. The new one
takes its place if it wins **22 or more of 24** and loses **fewer attacks with under one chance in ten** (counted by `judge.py`) than the old. Otherwise the old one stays, and this is written here as a miss.

**Result: a miss. The old partner stays.** The new one lost 4 of 24 games; the old one won all 24 again, 20 of them decisively.

| | Won | Decisive | Federals' points, mean | Attacks made | lost | lost with under one chance in ten |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| with `good_odds` | 20 of 24 | 16 | 33.5 | 63 | 8 | 0.4 |
| as judged before | **24 of 24** | 20 | 31.4 | 93 | 35 | 21.6 |

The second half of the criterion was met, the first was not. Seed by seed the new one was better in 6, the same in 5 and worse in 13; 2.0 ± 1.1 points more for the Federals. **What looks foolish is not for nothing.** Why, nobody has measured: even
a lost attack wears down a besieger, and an attacker who is refused may stand where he is beaten the same night. In practice the two had looked alike.

For the old partner it is a second judgement: **48 of 48** on fresh seeds. Lines per game: `no-hopeless-attacks-28701.jsonl` and `judged-28701.jsonl`.
