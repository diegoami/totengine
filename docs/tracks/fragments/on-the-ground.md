# Resources, villages and transporters on the map

By the coordinating session's order, 2026-12-28, after a find of the lab session: neither client drew special resources in any game. By the same doubt: nor the grassland's shield, villages, transporters and the fortified unit's palisade. The table is `docs/map-pictures.md`.

- `HumanSession::find_at` answers for squares the person knows; the observation, recordings and saved games are unchanged. No rule changed: the engine counted all of it in the yields before.
- The city window's squares are painted by the map's own painter, as in the original. Before, they had the ground, woods and one line for a road or river.
- Tests: `client/tests/on_the_ground.rs`; mutations `docs/evidence/mutations/on-the-ground.json` (`crates/totui/src/client/ground.rs`, `-p totui --lib`, filter `on_the_ground`).

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **The map shows what lies on it**: fish, coal, wheat and the other resources, the shield on grassland, villages, transporters, and the palisade of your fortified units. The city window's squares look like the map's, and the words of a square name its resource.
