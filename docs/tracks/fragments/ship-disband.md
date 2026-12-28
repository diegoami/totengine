# A ship disbanded at sea takes its square with it (correction 1048576)

**What was wrong.** A person's *Disband* removed the ship alone; its passengers stayed on the open sea. The original's command (`0x547c1d`) ends in `0x56c376(unit, 1)`, which at sea removes everything on the ship's square, other ships and their cargo too, as when a Trireme sinks. In port, or for a passenger or any other unit, it removes the one unit.

**Rules.** `losses::SHIP_TAKES_ALL`, in new games of every kind; older games go on as they did. The client's question says how many others go down with the ship (`HumanSession::lost_with`). Computer civs do not use this order.

**Evidence, native.** `tools/ship_disband_check.py` runs the routine on 400 contexts (`ship-disband-vectors.txt`): 137 ships at sea, 71 of them not alone, 100 ships ashore, 63 passengers, 100 land units on land. Replayed by `native_disbanded_ships`. Mutations: `ship-disband.json`, 5.

**Not done:** ToTPP's way, cargo alone, comes with what it changes unasked ([totpp.md](../../totpp.md), section 5).

## Texts for the shared registries

**docs/evidence/README.md**

> [`ship-disband.json`](ship-disband.json) (`tools/ship_disband_check.py`): what goes down with a unit that a person disbands, 400 contexts. [Fragment](../tracks/fragments/ship-disband.md).

**docs/evidence/mutations/README.md**

> `ship-disband.json` (`crates/engine/src/losses.rs`, test filter `native_disbanded`): 5, all noticed.

**CHANGELOG.md**, Fixed

> In new games a ship disbanded at sea takes the units on its square with it, as in the original, and the question says how many. They used to stay on the water.

**Makefile**, `py_compile`: `tools/ship_disband_check.py`. **AGENTS.md**, bits of `corrections`: 1048576 is `losses::SHIP_TAKES_ALL`.
