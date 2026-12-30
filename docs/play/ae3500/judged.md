# Ancient Empires 3500 BC • Assyria

**No win in 24 fresh games.** Assyria never held a second capital at the end of its orders. All 24 program games ended before turn 352. The original AI in that seat reached three capitals eight times. A marginal victory takes five and a decisive one takes seven.

The [registration](https://github.com/diegoami/totengine-lab/commit/5345e9cd20d7e3b9ea67b42feba8b90763ab4314) required one victory. I used the same staged Assyrian scenario and release build of `65afc19c44df532b26d850ce0a54491941c3f1f9` for all 72 games (engine sources at `fbab9f1d`). All six opponents used `original-units-1`. There were no crashes or hangs. Early endings without a verdict count as losses. The [old baseline](https://github.com/diegoami/totengine-lab/tree/main/results/04-one-seat-wins) was 0/12 for each seat on an earlier engine and other seeds.

| Assyrian seat | Wins | Reached deadline | Median ending turn |
|---|---:|---:|---:|
| [Siege program](../../../tools/player/ae3500.py) | 0/24 | 0 | 278 |
| Idle | 0/24 | 1 | 281 |
| Original AI | 0/24 | 24 | 352 |

The program outlasted idle on ten seeds, ended earlier on thirteen and tied on one. Its largest empire had 16 towns. The first target was Ecbatana. Only seed 23524 directed any accepted moves at the capital. Replay showed twelve ladder attacks on turns 117, 118, 177, 178, 182 and 196. All twelve lost. Counting four units within two tiles let an attacker go alone before the others had movement to join it. A better test would require enough healthy units **able to attack on the same turn**, with an escort on the approach. This result leaves the other seats unjudged.

## Repeat the series

From the engine checkout at the frozen commit, with the verified staged folders in CIVTOT_HOME, run the following. Keep the output outside Git.

```sh
cargo build --release -p totui --example arena --example seat --example scenario_facts --bin totplay
export JOBS=4
python3 tools/player/judge.py ae3500 23501-23524 /tmp/program.jsonl --orders /tmp/assyria
python3 tools/player/judge.py ae3500 23501-23524 /tmp/idle.jsonl --idle
target/release/examples/arena "$CIVTOT_HOME/Scenario/Ancient Empires 3500 BC (Assyrians)/AE-3500B.SCN" original-units-1 23501-23524 4 > /tmp/original.jsonl
```

## Watch the registered record

Use the orders file from this report with that build. With no deadline game the rule selects the first seed, 23501. The replay ended in defeat on turn 253. Early endings have no board checksum. The warning on replay is expected. On this seed the ladders lost 25 battles outside visible towns and eight of nine against visible towns.

```sh
python3 tools/player/seat.py replay docs/play/ae3500/assyria.orders
target/release/totplay --replay=docs/play/ae3500/assyria.orders --film
```

## Every seed

The peaks are measured after the program's orders. Closest order is the distance in tiles from the destination of an accepted move to Ecbatana, including attacks. It does not imply occupation. The original column reports objectives at turn 352. Idle held one on 23521, its only deadline game.

| Seed | Program end turn | Peak towns | Peak objectives | Closest order | Idle end turn | Original objectives |
|---:|---:|---:|---:|---:|---:|---:|
| 23501 | 253 | 10 | 1 | 3 | 310 | 3 |
| 23502 | 348 | 3 | 1 | 6 | 322 | 1 |
| 23503 | 275 | 13 | 1 | 6 | 275 | 2 |
| 23504 | 279 | 16 | 1 | 5 | 280 | 0 |
| 23505 | 261 | 6 | 1 | 13 | 253 | 0 |
| 23506 | 310 | 15 | 1 | 6 | 255 | 1 |
| 23507 | 209 | 14 | 1 | 6 | 300 | 2 |
| 23508 | 271 | 9 | 1 | 12 | 291 | 0 |
| 23509 | 250 | 8 | 1 | 12 | 273 | 0 |
| 23510 | 290 | 14 | 1 | 5 | 291 | 0 |
| 23511 | 246 | 15 | 1 | 6 | 265 | 1 |
| 23512 | 241 | 15 | 1 | 6 | 273 | 0 |
| 23513 | 312 | 14 | 1 | 1 | 273 | 3 |
| 23514 | 278 | 14 | 1 | 1 | 237 | 3 |
| 23515 | 240 | 13 | 1 | 7 | 265 | 3 |
| 23516 | 328 | 12 | 1 | 2 | 282 | 3 |
| 23517 | 309 | 8 | 1 | 6 | 282 | 3 |
| 23518 | 294 | 13 | 1 | 1 | 286 | 0 |
| 23519 | 278 | 15 | 1 | 7 | 286 | 1 |
| 23520 | 261 | 14 | 1 | 1 | 334 | 1 |
| 23521 | 288 | 14 | 1 | 5 | 352 | 3 |
| 23522 | 275 | 15 | 1 | 6 | 257 | 3 |
| 23523 | 345 | 13 | 1 | 1 | 251 | 2 |
| 23524 | 284 | 14 | 1 | 0 | 344 | 1 |
