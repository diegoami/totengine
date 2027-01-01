# The Fall of Rome as the West Romans: start and win

This is the short guide for starting **The Fall of Rome as the West Romans (seat 1)** in either ToTEngine client
and winning it. The detailed plan, diary and judged results are in [`strategy.md`](strategy.md), [`diary.md`](diary.md)
and [`judged.md`](judged.md).

## What you need

- Your own Civilization II: Test of Time installation, with the `FallRome` folder in it. `CIVTOT_HOME` names the
  installation directory (or enter it on the setup screen).
- This scenario file is **Deity (difficulty 5) with Raging Hordes (barbarian level 3)**; those levels come from the
  scenario file, not from the setup screen's difficulty box (which is for generated games). They are shown by
  `scenario_facts` and in the seat's `hello`/`s` line and must be named with any result (see
  [difficulty names](../protocol.md)).
- The West Romans' version must be the one loaded: `FallRome/ROMFALL.scn` should be the West Romans' scenario and
  `FallRome/Rules.txt` the West Romans' rules (`SCN/ROMFALL_WRE.scn` and `Rules/Rules_WRE.txt`). The author's
  `FallRome.bat`, choice 1, copies these into place in a working copy; if your folder has another civilization's
  version, use a copy of the installation and do that, or copy those two files onto `ROMFALL.scn` and `Rules.txt` in
  your working copy. Leave the author's ToTPP rules on — they are the scenario's default.
- Build from the checkout (Linux; for the browser only the first command is needed; desktop also needs SDL2, e.g.
  `libsdl2-dev` on Debian/Ubuntu):

  ```bash
  cargo build --release -p totui --bin totplay
  cargo build --release -p totui --features desktop --bin totdesktop
  export CIVTOT_HOME=/path/to/CIVTOT
  ```

On Windows PowerShell the path is `$env:CIVTOT_HOME = "D:\games\CIVTOT"`; the packaged programs are `totplay.exe`
and `totdesktop.exe`.

The deadline is **turn 111**: starting from 35 of 100 points and 43 cities, **37 points is a marginal victory** and
**42 a decisive victory**.

## Start and play by hand — browser

```bash
CIVTOT_HOME=/path/to/CIVTOT cargo run --release -p totui --bin totplay
```

1. The setup screen opens in your browser. Confirm the Test of Time directory if it is not already filled in.
2. Click **Open scenario (experimental)** and choose `FallRome/ROMFALL.scn` from the list.
3. In the scenario box set **You play** to **West Romans**; leave ToTPP's rules as the scenario asks, and click
   **Begin** (Enter).
4. Play turns with the map and city window (double-click an own city, **Enter** ends the turn, **?** opens keys;
   full controls are in the [user guide](../../manual.md)).
5. Follow the winning plan in [`strategy.md`](strategy.md): sell buildings that do not earn their keep and use
   Diplomats and gold to buy cities; make peace with the Francs and Visigoths when offered; keep your soldiers off the land
   about their cities, or they strike; do not attack Byzantium
   before the end; buy back lost cities; keep money and Diplomats ready for the last turns, send every Diplomat near a
   city with points from turn 98, sell everything in the last six turns and buy on turn 110, friends' cities at the double price
   (that is no war). The detailed ten points and the diary's
   mistakes are there.

## Start and play by hand — desktop

```bash
CIVTOT_HOME=/path/to/CIVTOT cargo run --release -p totui --features desktop --bin totdesktop
```

The desktop client opens its own window and needs no browser or server. It has the same setup screen: click **Open
scenario (experimental)**, choose `FallRome/ROMFALL.scn`, set **You play** to **West Romans**, leave ToTPP's rules on
and press **Begin** (Enter). The controls, city window, checkpoints and save folder are the same as the browser
client (`Ctrl+S` / `Ctrl+L`; saves stay outside the repository). Follow the same [`strategy.md`](strategy.md) plan.

## Watch the West Romans win without playing

Both clients can start a watched game immediately from the command line. The shipped West Romans character
(`character-1`) has won 54 of 60 judged games and 23 of 24 in its final test; here seed 6149 is a recorded decisive
victory (with `original-units-1` in the same seat it ends in a decisive defeat).

Browser:

```bash
CIVTOT_HOME=/path/to/CIVTOT cargo run --release -p totui --bin totplay -- \
  --watch=FallRome/ROMFALL.scn --seed=6149 --follow=1 --bots=original-units-1,1=character-1
```

Desktop:

```bash
CIVTOT_HOME=/path/to/CIVTOT cargo run --release -p totui --features desktop --bin totdesktop -- \
  --watch=FallRome/ROMFALL.scn --seed=6149 --follow=1 --bots=original-units-1,1=character-1
```

You can also start **Watch** from the scenario box and choose the character under **Options > Who plays whom…**.
`--speed=1..4`, `--turn=N` and `--film` work in both clients; see [Watch a scenario](../../watching.md).

## Replay the recorded program win (`rome.py`)

The program `tools/player/rome.py` follows the same plan. In today's new games it won 21 of 24 fresh ones (19 decisive), seeds 27401–27424;
an older series won 23 of 24 fresh games (19 decisive)
on seeds 5001–5024 at engine `81a3d6e`. The recorded game is `docs/play/rome/program-seed4021.orders` (49 points, seed
4021). Orders belong to the engine build recorded inside the file (`"commit": "4d5b8244"`, corrections `8267925`).
Replay it on that build, in either client:

```bash
git checkout 4d5b8244
cargo run --release -p totui --bin totplay -- --replay=docs/play/rome/program-seed4021.orders --film
cargo run --release -p totui --features desktop --bin totdesktop -- --replay=docs/play/rome/program-seed4021.orders --film
```

Or check the result without graphics:

```bash
python3 tools/player/seat.py replay docs/play/rome/program-seed4021.orders
```

To play the program on a fresh seed yourself:

```bash
python3 tools/player/judge.py rome 20001-20012 --orders /tmp/rome-orders
```

The scenario must be in `CIVTOT_HOME`; the program uses the seat interface and never sees hidden information.
See [`judged.md`](judged.md) for all runs, seeds and controls. Where the results and records belong is described in
[the handover's saving rules](../handover/README.md#where-walkthrough-records-are-saved).
