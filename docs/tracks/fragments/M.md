# Track M fragment: a destroyed tribe is restarted (#97)

## Slice 1: map of inputs and effects (read from the disassembly and the existing port; nothing new executed)

### When native restarts

`0x48bb52(civ, killer)` runs inside the action that destroys the civ (callers: capture `0x53ed67`, starvation `0x4c6abb`,
lost last settler `0x56ac98`, combat `0x544881`/`0x547f4e`, events `0x4d2b87`, `0x4b8f50`/`0x4b8f91`, `0x4c5c6e`,
`0x46c128`, `0x50847c`, `0x51ff5b`). Nothing waits for the round: the restart is immediate. The engine does it in
`Game::check_endings`, which runs after every order and round close.

After removing the units, in this order: every city forgets the civ (`0x42fb16`: known bit cleared); a destroyed human
with no other human in the game stops here; otherwise every tile's visibility bit of the civ is cleared
(`0x5711c9(x, y, 1 << civ, 0, 1, map)`), then `0x488499(civ)`.

**Contradiction with the brief:** the test at `0x48c09b..0x48c09f` is `~(1 << civ) & human_mask != 0`. With **no human
at all** the original also returns before `0x488499`, so an all-AI game would restart nobody. The original has no
normal all-AI mode; the brief asks for AI-only restarts, so **engine policy: an all-AI game restarts too**.
A destroyed human is never restarted (brief; also the original's `turn != 0` head of `0x488499`).

### Inputs of `new_civ_setup` (slice A)

| Input | Engine value / policy |
| --- | --- |
| civ, human_mask, turn, difficulty | world |
| alive_mask | civs 1..7 the destroyed test keeps, civs destroyed in the same check and not yet processed, civs already restarted, the civ itself, bit 0 |
| net_mode, game_mode, box_word | 0 (single player; box words unused) |
| leaders: owner | `@LEADERS` column 3 (the colour, 1..7), as the loader `0x414664` stores it; rules without 21 leaders: `index % 7 + 1` (the civil war's policy) |
| leaders: used | engine history, see below |
| leaders: alt | `@LEADERS` column 2; names words only feed unmodelled writes (0) |
| preset `0x5d5718` | all -1 (only read at turn 0) |
| discoverer | 0 (not tracked, as the civil war) |
| knowers | civs' technology blocks |
| flags | `ai_state.civ_flags` |
| name byte, AI slots, notes | 0 / empty (not held) |
| filter `0x4a2098` | the engine's technology-group flag == 0 (or group -1) |
| `rand()` | `combat_rng`, in the native order |

**Leader use counts** decide whether a tribe restarts: a computer civ whose picked leader was used before fails when
`rand() % (used + 1) != 0`. The `.SAV` keeps only the human leaders' records and the engine picks no leaders for a
generated game, so **policy**: at boot, each civ in play counts one leader once (its saved leader id when that leader
is of its colour, else the first leader of its colour); every civil war or restart adds its pick. A replay rebuilds it.

### Inputs of `start_search` (slice B)

| Input | Engine value / policy |
| --- | --- |
| civ, human_mask, alive_mask, turn, flat, width, height | world |
| units | live units (read at turn 0 only) |
| landmass_words `0x61bcaa` | per landmass, the live map's plains and grassland tiles (what `0x40328f` counts at map setup; the saved word is not kept) |
| landmass_cities `0x5f6e70` | cities of civs 1..7 per landmass, from the live cities |
| leader_byte `0x606f80` | unused: the map selector is not ported, the surface map only |
| map helpers | `SiteMap::from_world` (its landing-table and hut policies) |

### Inputs of `finish_civ` (slice C)

| Input | Engine value / policy |
| --- | --- |
| civ, masks, turn, difficulty, width, height, active map | world |
| game_flags `0x607638`, option_word `0x607640` | `world.game_flags` (bit `0x100` = no restart), `research_settings.flags` |
| leader, saved_leader, roll | slice A; the id on entry |
| preset positions | all off the map (the executable's table is -1 for leaders 0..20) |
| sweep offsets | the city radius `RADIUS_DX`/`RADIUS_DY` (the same numbers as `0x5d1620`/`0x5d1650`) |
| leader trait (`colour`) | `@LEADERS` column 9, else 0 |
| first, second unit type | `@INITIAL_SETTINGS` columns 1 and 2, else 0 and 3 (the loader's defaults) |
| units | live world units (the barbarians' within 8 go) |
| current civ | -1 (only an unmodelled screen word) |
| `visible` / `can_build` | `map.visible` / `can_build_unit` |
| palette reads | zeros (the palette is not modelled) |

### Recorded calls

| Call | Applied |
| --- | --- |
| `delete:slot` | the unit is removed |
| `unit:type:civ:x:y:map` | `allocate_unit`, unhomed, full moves; a type the rules do not have is dropped |
| `can:civ:-1:type` | answered, not an effect |
| `rgb:8`, `shade`, `colour` | dropped: palette |
| `sweep-start` / `sweep-end` | dropped: screen batching |
| `claim:x:y:mask:1:1:map` | the tiles become visible to the civ |
| grants (`0x49dedf`) | `grant_advance` |
| AI notes `0x4796d0` | dropped: empty |

### Writes the engine does not model

`apply_new_civ_writes` covers treasury, government, attitudes, treaty words (contact, treaties, embassy: all
cleared both ways, so none carries over), reputation, civ word `+0x1c`, leader id, flag word, city count,
population and alive mask. The restart additionally applies: science and tax rates (`0x5f68bb`/`bc`), the
technology block and research state (cleared, then the grants), `free_research`, the civ's `city_landmasses` and
`landmass_flags` caches. Dropped: counter tables `0x5f68f0`/`f8`, stamps, per-type arrays, kill counters, the
capital column, name byte and leader-table name words.

### Engine state outside the original's records

Cities' knowledge of the civ and the civ's sight and remembered improvements are cleared (above). Wonders and trade
routes belong to cities, which the destroyed civ no longer has. Names: a generated game's labels (`Civilization N`)
stay; other games take the new leader's plural from `@LEADERS`. Sessions drop the old player (with its plans) and
give the slot a new one.

### Stop condition

Every input that decides whether or where a tribe restarts is derivable from the world, the rules and the engine's
own history, with the one policy above for the initial leader use counts.
