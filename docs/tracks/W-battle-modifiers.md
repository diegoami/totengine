# Track W — the missing battle modifiers (owner, 2026-12-25)

Difficulty: H (parity of core combat, both clients' text). Model: the strongest available. Issue #815.
Follow `docs/tracks/README.md`, its supplementary rules included.

## What

`WorldState::attack` leaves out what `WorldState::attack_odds` already has and what the original's battle routine `0x541425` does: Coastal Fortress, SAM battery and SDI Defense for the defender, Partisans' eight-fold attack on a type without attack,
the paradropped attacker's half more, and any other modifier of that routine that the probe shows missing (the module's head lists some: AEGIS and naval firepower among them). They become the default for everybody.

1. **A native probe of real battles** (`0x541425(unit, direction, 1)`): each modifier alone and in combination, attackers of all three domains, with the rounds and the random draws compared, not only the strengths. 2,000 contexts or more.
2. **The Rust battle** follows it. One place computes strengths for the odds and for the battle, if the original does so too.
3. **What the player is told**: the city window's and the Civilopedia's text for these buildings, and the manual, where they say or suggest otherwise.

## Owns

`crates/engine/src/combat.rs`; `losses.rs`, `air.rs` and `airdrop.rs` only where the battle needs an input from them; tests whose expected numbers change; `crates/totui/src/client/**` for text alone; `docs/manual.md`, `docs/ui/**`; new
`tools/battle_modifiers_check.py`, `docs/evidence/battle-modifiers*`, `docs/evidence/mutations/battle-modifiers*.json`; `docs/tracks/fragments/W.md`.

## Rules

- The existing battle vectors, the six oracle battles and the odds vectors still match. A changed expectation or golden is listed with its native reason.
- The staged scenario code gives the same results; if it cannot, stop and report.
- The built-in players choose attacks by what they know: report how their games change (captures, cities, units lost, over fixed seeds, before and after). No AI change here.
- Older saves replay their orders: say what share of test saves is refused. No format or version change.
