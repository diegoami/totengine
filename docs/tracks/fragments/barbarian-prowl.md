# Barbarian aircraft and warships (issue 1014, correction 549755813888, 2^39, `barbarian_unit::PROWLERS`)

They rested. Now they do what `0x50b725` (aircraft and missiles) and `0x50c6d0` (warships without a hold, submarines among them) do. Barbarians get such units from scenarios' events alone.

* A **missile** flies at the enemy worth most in range, or home.
* A **fighter or helicopter** hunts an enemy within five steps that it can beat, if it can come home after or has no home to lose. Else it flies home, rests there, or roams where the barbarians have no city.
* A **bomber** makes for the garrisoned city worth most within its moves, and turns home for its fuel.
* A **warship** hunts an enemy within five steps that it can beat, at sea or on the shore of its sea.
* Whoever finds nothing goes on with the common routine, over land in the air and at sea in a ship. After an aircraft has looked, that routine counts the distance to the barbarians' own nearest city, for the original keeps one number for both.

Native: 3,000 whole visits, every draw included, 3,000 equal (`barbarian_prowl_check.py`). The way home `0x4a3a6f` is recorded there and is the engine's proven `go_home` in play. In play: 1,500 of the same positions, each a whole turn of the unit; without the correction all rest.

An aircraft of the barbarians demands a ransom for an empty city too, as in the original, but only a helicopter can take it by the engine's rules; the turn of any other ends there.

A person is told of their attacks like of all others (`fights.rs`); a submarine that strikes unseen counts as hidden.

**The speed of sight** (`Rules::types_with_flag`): six rounds of The Fall of Rome took 21% more instructions with the sight of issue 1014 than before it, for the flags were read from the Rules' text for every unit and step. It is 5% now, the barbarians included (callgrind, one seed).

## Texts for the shared registries

**CHANGELOG**

> Barbarian aircraft, missiles and warships that a scenario brings act as in the original: they hunt, bomb and fly home.

**AGENTS.md**, bits of `corrections`: 549755813888 is `barbarian_unit::PROWLERS`; the next free one is 1099511627776 (2^40).

**docs/evidence/README.md**

> [`barbarian-prowl.json`](barbarian-prowl.json) and [`barbarian-prowl-vectors.txt`](barbarian-prowl-vectors.txt) (`tools/barbarian_prowl_check.py`): 3,000 visits of barbarian aircraft, missiles and warships; replayed by `native_barbarian_prowl_vectors`.

**docs/evidence/mutations/README.md**

> | `barbarian-prowl.json` | `crates/engine/src/barbarian_unit/prowl.rs` | `prowl` | 11 |
> | `barbarian-prowl-play.json` | `crates/engine/src/barbarian_turn.rs` | `prowl` | 1 |

**Makefile**: `tools/barbarian_prowl_check.py` to the compiled tools.
