# Barbarian cities pay no taxes (correction 2097152)

**What was wrong.** The original credits a city's taxes in the routine for disorder and celebration (`0x4c998e`), which ends at once for owner 0 (`0x4c99af`). ToTEngine left the barbarians' cities out of disorder and celebration but paid their taxes all the same: some 157 gold a turn in the Roman Civil Wars, more than 11,000 at the end. They bought units with it, and whoever took one of their cities had a share.

**Rules.** `treasury::UNTAXED_BARBARIANS`, in new games of every kind; older games go on as they did.

**Evidence, native.** The 2,048 cases of `tools/mood_transition_check.py` were there already, 267 of them with owner 0: of these 224 have a government and taxes due, and none is paid. They are now replayed through the treasury too (`native_credits_of_every_owner`). Mutations: `barbarian-taxes.json`, 3.

**How it was found, and what it changes.** The Parthians of the Roman Civil Wars stayed behind OpenCiv2's lab. Mean objectives of 24 games: ours before, ours now, the lab with [its yield of airbases](../../lab/openciv2-airbase-yield.md) mended.

| | Before | Now | Lab mended |
| --- | ---: | ---: | ---: |
| Parthians | 9.2 | 10.6 | 10.9 |
| Barbarians | 7.9 | 6.6 | 6.5 |
| Senate | 14.8 | 14.7 | 14.7 |
| Egyptians | 10.1 | 10.1 | 10.9 |
| Gauls | 6.2 | 6.2 | 5.3 |
| Spanish Legions | 2.6 | 3.0 | 3.5 |
| Syrian Legions | 1.9 | 1.7 | 1.0 |
| Cisalpine Legions | 0.3 | 0.0 | 0.2 |

The Syrian Legions still differ (chance 0.007), and in cities the Senate (56, 50) and the barbarians (11, 16); cause unknown. Fall of Rome, 24 seeds, median objectives before and now: West Romans 31.5, 31 (chance 0.65), Byzantines 39, 40.5 (0.37), Huns 2.5, 3 (0.71).

## Texts for the shared registries

**docs/evidence/README.md**

> [`airbase-yield.json`](airbase-yield.json) (`tools/airbase_yield_check.py`): what a square with an airbase yields in Test of Time and in MGE, 30 squares; they differ on every one with an airbase. [Note for the lab](../lab/openciv2-airbase-yield.md).

**docs/evidence/mutations/README.md**

> `barbarian-taxes.json` (`crates/engine/src/treasury.rs`, test filter `native_credits`): 3, all noticed.

**CHANGELOG.md**, Fixed

> In new games the barbarians' cities bring them no taxes, as in the original. They used to grow rich and buy units.

**Makefile**, `py_compile`: `tools/airbase_yield_check.py`. **AGENTS.md**, bits of `corrections`: 2097152 is `treasury::UNTAXED_BARBARIANS`.
