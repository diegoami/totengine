# A Go To takes an empty foreign city (correction 17592186044416, 2^44, `goto::TAKES_TOWNS`)

Found on 2 January 2027 with a bot in our seat: a unit under Go To walked into an empty foreign city and stood in it, and the city stayed the other's. The number keys were refused there ("occupy it instead") and both clients send the
capture for them; the Go To's last step had no such test.

- What the original does: [evidence](../../evidence/README.md#a-persons-go-to-into-a-foreign-city), `tools/goto_city_check.py`, 1,000 contexts.
- Engine: `goto::at_a_foreign_city` ends the walk before the city, and `enter_cities` takes it by the same order as a person's step, so that events, unrest and plunder are the same. The order's result is then `occupied`. It holds
  for the walks at a turn's beginning and after "Continue moving unit?" too.
- On in new games of every kind, off in recorded ones.

## Registry texts

**AGENTS.md**, bits of `corrections`: 17592186044416 is `goto::TAKES_TOWNS`; the next free one is 35184372088832 (2^45).

### `CHANGELOG.md` (Unreleased)

- **A Go To takes an empty enemy city.** Before, the unit stood in the city and it stayed the enemy's. Under a treaty the unit stops beside it.
