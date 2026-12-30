# Campaign tools for the human seat

Start with `report`. Check the score against the threshold, then inspect the most exposed objective. Use `checklist` before deciding whether to enter `e`. Nothing here ends a turn or requires a recommendation to be followed.

[Capabilities](capabilities.md) · [Tactical reference](tactics.md) · [Replay diagnostics](diagnostics.md) · [Babylon investigation](babylon-postmortem.md) · [Shared army skill](design.md) · [Validation and next games](validation.md)

## Getting started

Build the stock seat and set `CIVTOT_HOME` to a working installation with the chosen scenario. Use a fresh socket. Example for Alexander on the file's native Deity / Restless Tribes settings, replacing SEED with an unused integer.

```sh
cargo build --release -p totui --example seat
python3 tools/player/hand.py serve /tmp/alex.sock Scenario/ALEXANDR/Alexandr.scn 1 SEED
```

In a second terminal, ask only for analysis.

```sh
printf 's\nreport\nobjectives\njson defence Pella\nchecklist\n' | python3 tools/player/hand.py ask /tmp/alex.sock
```

Use `?` for a command list. Plain reports show a selection. Prefix a command with `json` for its full result in a single object with `command`, `turn` and `data`. Invalid arguments return `error` instead of `data`. An explicit `advice` prefix also restricts dispatch to analysis. Use indexes from the latest observation. A missing value means unknown or inapplicable. An empty list means no observed matches. Never infer that a square is safe from an empty contact list.

## Command reference

| Commands | What to check |
| --- | --- |
| `report`, `urgent`, `checklist` | Same summary with points, margin in JSON, garrison gaps, danger, recent sightings, time since losing objectives, build prices, city trouble, idle count and stationary moves. Inspect details before acting. |
| `victory`, `objectives` | File thresholds, deadline, points held and effect of losing each objective. Totals are an upper bound until the player observes destruction. The original objective list is static. Other protagonists, script conditions, newly created objectives, critical units and special scoring can require reading the scenario's own briefing. |
| `changes`, `history` | Recent events and turn totals or the full notebook, including opening garrisons and travelling unit slots. The previous turn is its last observation. |
| `threats [CITY]`, `fronts`, `enemies` | Potential attackers, plain-ground times and contact details. Specifying a city adds known land routes as described in the tactical reference. Last sightings stay separate from current enemies. Reports flag sightings for three turns. IDs of foreigners are slots and may be reused. |
| `exposed`, `losses` | Own groups outside cities within three steps of visible armed foreigners, including peaceful contacts. Repeated losses group two or more reported defensive casualties or failed attacks at a square over ten turns. A lost attack is recorded at its target. |
| `blocked`, `idle` | Move requests without immediate displacement since the last position change and units with movement and no orders. Delayed goto, refusals and waiting can all look like a stall. |
| `economy`, `budget` | Treasury, city taxes less upkeep and five turns at that rate. The budget highlights the first quoted current build in a short-handed threatened or objective city. Check that the build would actually help. |
| `production [CITY]`, `spending [CITY]`, `support [CITY]`, `rush [CITY]` | Current builds, turns, shields, support, disorder, food and gold after buying. Rush filters for actual seat quotes. Use `defence CITY` for defender choices. Prices change after production switches. |
| `sellable` | Non-wonder candidates only. The seat does not guarantee sale eligibility, proceeds or the impact on defence. |
| `diplomacy`, `diplomats`, `missions [CITY]`, `bribes [CITY]`, `incite-info [CITY]` | Relations, role-6 units, known foreign cities, point value, prior ownership, distance and any last quote against the build reserve. A specific city adds known paths to contact. Unit bribe prices are unknown. Only the player's existing `price U CITY` requests a new quote. **`incite U CITY` still acts.** |
| [23 tactical commands](tactics.md) | Defence, reinforcements, duel and assault odds, reachable ground, safer paths, objectives, concentration, naval lift and landing sites. |

## Boundaries and use from Python

The player track owns the Python seat front end. Analysis borrows a projection of already received observations and rules, plus existing skill calculations. No Rust policy, engine, scenario or opponent changed. The view lacks order methods, streams and a game RNG. New observations update memory outside queries. No model is given a hidden map, private orders or future rolls.

```python
from advisor import Memory, View, query
memory = Memory()
view = View(seat)
memory.observe(view)
summary = query(view, memory, "report")
```

Feed subsequent observations after the player's actions as in `hand.Prompt.act`. Human checkpoint metadata preserves the notebook alongside the local save. Keep checkpoints and their sidecars private. Export canonical play with `Seat.recorded()` or the stock recorder. Loading an older checkpoint starts a fresh notebook. Replay recovers observations from accepted orders, without rejected attempts and unrecorded price checks.

The development track is [#1005](https://github.com/diegoami/totengine/issues/1005). [Advisor #1006](https://github.com/diegoami/totengine/issues/1006) and [diagnostics #1007](https://github.com/diegoami/totengine/issues/1007) support [validation and retries #1008](https://github.com/diegoami/totengine/issues/1008).

## Before the next game

Use `conditions` or `json conditions` for current and native difficulty, barbarian level, ordinary battle strength adjustments, objective gap, disorder, no food surplus and fully funded projects. A funded farmer can still wait on population. Verify the city before buying. The command reports facts and does not issue orders.

Use `campaign_checkpoints.py` to replay actual orders with the matching seat. Without `--require` it emits a JSON row per record with start-of-turn city, unit and treasury snapshots. Guards count land units with positive defense, including civilians that have defense. Nearby counts visible foreign units within two steps irrespective of treaties. With `--require` the output counts simultaneous holdings, absent cities and missing observations separately. Keep policies, settings and sides separate. Partial games have no verified final hash. See the [matched experiment](../campaign-climb/README.md).

```sh
python3 tools/player/campaign_checkpoints.py docs/play/campaign-climb/alex-climb-*.orders --turns 6,8,10 --require 2,4 4,20 2,14 14,16 12,20
python3 tools/player/campaign_checkpoints.py docs/play/ae-openings/*.orders --turns 2,10,25,40
```
