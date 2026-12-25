# Track X slice 11 — transient production state (#119)

## Evidence and integration

**Static reading.** The forced `0x4c5268` call replaces the city-total
globals and publishes its city in `0x5d75b8`. The unforced comparison
compares that marker with itself and reads the last numeric totals. City
phase finalization at `0x4cb6f4` compares the signed 32-bit value
`2 * shields - support` with the civilization's signed 16-bit record at
`0x5f7370`, stores the low word when the candidate reaches the record,
and clears the marker without clearing the totals. The start of that
civilization's round resets its record at `0x4709f1`.

**Engine projection.** `production_totals_snapshot` takes the result of the
engine's successful city refresh supplied by the caller. It restores the
pre-corruption trade field from net trade plus the separately computed
corruption and keeps waste separate from shields. The snapshot uses the
existing shield row routine. It counts every live owned homed unit of role
below 6 toward support, including units charged no shield. Armed units
count toward aggression outside the home city, other city tiles or nearby
friendly fortresses. Aircraft use the separately decoded role and game-family
gates. The new tracker stores the numeric totals and their source separately
from the native active marker.

The production counter row comes from `CivTables::building` after the
strategy pass and remains available between passes. It uses wrapping byte
decrement for the current unit before a chooser call and wrapping byte
increment for the production that remains after the answer. Negative
improvement codes have no unit counter. When slice 10's wrapper applies
both updates, the tracker accepts the returned row without applying its
own deltas a second time.

**Static reading.** Founding scans the eight neighbours and then the centre.
Any ocean sets `0x80`. The signed sea-size word at `0x61bcac` must exceed 1
to set `0x200000`. Overflow region 255 also requires that `0x80` was already
set at that step. A river or mountains sets `0x800`. The read-only map
projection uses the retained sea table and reports a missing sea-size row.

The work request at `0x4cad56` visits the twenty outer radius tiles in
order. A polluted tile without a city gets a kind-`0x15` note of value 6.
Any such note sets `0x80000` and bypasses the normal land search. The other
paths use advance 67, human ownership, the previously cached goal, the
size and the Palace. The advance's early failed search preserves the
incoming flag. The ordinary failed search clears it. `0x4ca873` site
search and insertion into the plan-note table remain explicit boundaries.
The adapter returns the flags, scratch and note requests without applying them.

**Native probe.** `tools/original_production_state_check.py` executes the
state seams in unpatched ToT 1.1 (`civ2.bak`). The vectors cover 1,088
contexts across the six state families. There are 256 founding cases, 256
work requests, 64 civilization resets, 128 best-production updates, 192
wrapper count updates, 32 last-city cache sequences and 160 support scans.
Eight work cases called the native site search and 137 called the directed
search boundary. Sixty-four used the pollution path. Note calls were
recorded at their insertion boundary. The original wrapper used a supplied
chooser result and the established UI entry stubs. The native count cases
witnessed 14 decrements wrapping from 0 and 24 increments wrapping from 255.
Every cache sequence changed the totals at its second forced computation.

**Engine policy.** Missing city totals have a named error until the caller
publishes a successful refresh. Network, several-map and active space-race
contexts also have named errors. The WorldState adapter is read-only. The
tracker is opt-in and transient, with no serialization or current call site.
No saved mid-round production cache is inferred. The native regression uses
the original city's computation. The adapter reuses the current engine
refresh, so it inherits the engine's city-economy limits. These checks cover
the state handoff, rather than a new end-to-end city computation port.

| Integration level | Result |
| --- | --- |
| A. Specification identified | The native cache, state updates and flag seams in `docs/evidence/original-production.md`. |
| B. Original behaviour established | Native on the six sets of synthetic surface contexts. |
| C. Independent Rust kernel | `engine::original_production::state` and its read-only WorldState adapter. |
| D. Compared against the original | 1,088 native witnesses for the state logic; lookup adapters use the existing engine inputs. |
| E. Called by the engine | No. Slice 12 owns the experimental connection. |
| F. Exercised in ordinary play | No. The actual call order and site-search provider remain integration work. |
| G. Exposed in either client | No. |

Neither OpenCiv2 reference contributed code or expected values. Future
production needs explicit refresh publication, a civilization-round reset,
the wrapped counts and a work-site search provider at the native call points
in #119. The case report gives the executable identity and rerun command.

## `docs/evidence/README.md`

> Track X slice 11 adds an unwired production-state tracker and read-only
> WorldState adapter (#119). `original-production-state.json` identifies
> the native source of the last-city cache, best production, counter byte
> updates, founding flags, work requests and support ordinals.

## `docs/evidence/mutations/README.md`

| `original-production-state.json` | `crates/engine/src/original_production/state.rs` | `native_production_state` | 56 |

## `Makefile`

Add `tools/original_production_state_check.py` to the probe `py_compile` inputs.

## `AGENTS.md` and `docs/tracks/STATUS.md`

Register Track X slice 11 as the unwired production tracker and state
adapter. No pinned file, scenario inventory, checkpoint or save changed.
