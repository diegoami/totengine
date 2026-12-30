# Alexander the Great · Macedonian Greeks, seat 1

Both attempts used the scenario file’s own settings, **Deity (5)** and **Restless Tribes (2)**. The original order records predate the optional difficulty fields and inherit these settings from the file.

Codex played both games by hand on [51f43cd9](https://github.com/diegoami/totengine/commit/51f43cd9f56740dd69c67586e70bc5535b012653) against `original-units-1` in every other seat. The scenario starts with 30 objective points. Marginal victory requires 21 and decisive victory requires 28.

| Seed | Highest observed | Result | Record |
| --- | ---: | --- | --- |
| 20001 | 17 | Decisive defeat on turn 150. Pella was worth 3 of the 20 remaining points. | [Diary](diary-20001.md) · [Orders](hand-20001.orders) |
| 20002 | 14 | Defeat on turn 138. The early ending supplied no final objective count. | [Diary](diary-20002.md) · [Orders](hand-20002.orders) |

The unmodified human prompt handled diplomatic questions with its defaults. The player entered movement, production, city management and turn orders manually, with no reloads. Several consecutive turn ends were sometimes entered together. The diaries group some losses where the exact turn was unclear.

In the first game, revolts secured cities with their garrisons. Recovering Athens after taking Tyre and Gaza brought the score to 17. Selling buildings and walls to fund more revolts made the cities harder to hold. In the second game, more defenders kept Athens longer. Egyptian catapults destroyed both landing parties at Tyre before either could attack.

## Replay and watch

Use the original installation with `Scenario/ALEXANDR/Alexandr.scn` under `CIVTOT_HOME`. Keep the records in the current checkout and build the recorded engine in a separate worktree. Run from the repository root.

```sh
records="$PWD/docs/play/alexander-hand"
git worktree add --detach ../totengine-51f43cd9 51f43cd9f56740dd69c67586e70bc5535b012653
cd ../totengine-51f43cd9
cargo build --release -p totui --example seat --bin totplay
python3 tools/player/seat.py replay "$records/hand-20001.orders"
python3 tools/player/seat.py replay "$records/hand-20002.orders"
target/release/totplay --replay="$records/hand-20001.orders" --film
target/release/totplay --replay="$records/hand-20002.orders" --film
```

The first replay matched board `28a48af500a75810`. The second reproduced the turn and defeat. Its early ending has no board checksum to compare.
