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
normal all-AI mode; the brief asks for AI-only restarts, so **engine policy: an all-AI game restarts too**, a
departure held in one condition (`restart::RESTART_IN_ALL_AI_GAMES`).
A destroyed human is never restarted (brief; also the original's `turn != 0` head of `0x488499`).

### Inputs of `new_civ_setup` (slice A)

| Input | Engine value / policy |
| --- | --- |
| civ, human_mask, turn, difficulty | world |
| alive_mask | the saved mask with the civ's own bit set: nothing else in it has an effect the engine keeps (it only picks a return code and a game-end write, which the engine's own conquest test replaces) |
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
The counts feed the restart only: a civil war keeps its own `used` input and results. This policy and the landmass
words below are **not native-checked**. The counts and the restart counters are not part of the world fingerprint.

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

## Slice 2: engine

`crates/engine/src/restart.rs` wires the three ported kernels; `Game::check_endings` (`victory.rs`) walks the
destroyed civs in ascending order, removes units and city knowledge, hides the map and runs the restart. The test for
conquest counts restarted civs, so a tribe whose first unit is not a settler still keeps the game on.
`civil_war.rs` only shares its input builder (`new_civ_inputs`); civil war results and tests are unchanged.

No new native claim and no new probe: the order of effects and the human test are read from the disassembly, the
three parts of `0x488499` are the existing probe-checked ports.

## Slice 3: sessions

A restarted slot loses its player. In the plain game loop (`Game::play_turn`: `totctl play` and `observe`, the MCP
observe route, the `totui` observer) the game keeps a fresh copy of it (`Player::fresh`, built from nothing the old
tribe saw) and seats it at the next round; campaigns do the same with their policy, human sessions give one at once.
A slot that never had a player stays without one. If the restart happens during the civ's own turn, that turn ends. One existing test helper changed:
`before_round_close` in `human/tests.rs` now sets the no-restart bit, because the conquest tests that use it destroy
a civ the restart would otherwise bring back.

Checkpoints replay their order log and carry the engine version, which is **not** bumped here. A checkpoint of the
base build whose game destroyed a computer tribe is refused on restore ("checkpoint differs from deterministic
campaign playback" for a campaign; a human checkpoint fails one of its reconstruction checks). One without a
destruction restores (checked for a campaign: seed 4, builtin-1, 30 rounds).

## Slice 4: evidence

- `restart::tests`, `human::tests::restart_*` and `totui`'s `the_live_observer_seats_a_restarted_tribes_player`.
- Mutations: `tribe-restart.json` (46) and `tribe-restart-endings.json` (10), all killed. Left out as equivalent: the
  barbarian bit of the boot count (no leader has colour 0, so civ 0 never counts one).
- Installed scenarios: 22 of the 23 `.scn` files set `0x607638 & 0x100` (no restart); only `Midgard.SCN` does not.
  Loaded through `Game::new` with a civ wiped by hand: Midgard restarted it; `RomCivWars.SCN` and `Const.scn` refused.

`totctl campaign`, 300 rounds, default setup, base `03d64ca` against this branch (rounds are where the destruction
was seen; "stays dead" = the initializer refused):

| Policy, seed | Base: destroyed | Branch |
| --- | --- | --- |
| ai-v1, 1..6 | nobody | nobody; same fingerprints as the base |
| builtin-1, 1 | civ 1 (42), civ 3 (112) | civ 1 (42) restarted; five civs at the end (base: three) |
| builtin-1, 2 | civ 1 (243), 6 (250), 7 (254) | 1 (243) and 6 (251) restarted, 7 (254) stays dead |
| builtin-1, 3 | civ 7 (212) | 7 (212) restarted |
| builtin-1, 4 | civ 5 (35), 1 (201), 7 (213), 4 (259) | 5 (35) restarted, 5 (134) stays dead; 1 (205) restarted, 7 (218) stays dead |
| builtin-1, 5 | civ 3 (66) | 3 (66) and 2 (140) stay dead; 6 (152) restarted, again destroyed (158) and stays dead; 7 (213) restarted |
| builtin-1, 6 | civ 5 (81), 7 (195), 6 (205), 3 (231) | 5 (81) stays dead; 3 (259) restarted; 7 (267) stays dead |

After the first restart the two runs are different games, so later entries do not pair up. Every "stays dead" above
is the initializer's position test (start row within 3 of the top or bottom, or more than 2000 attempts): the
generated map's end rows are ice and tundra, and late on they are often the only tiles far enough from every city.

## Differences from the original, by choice

- An AI-only game restarts tribes (see slice 1).
- The leader use counts are rebuilt from the engine's own history (see slice 1).
- A campaign's new tribe first acts in the next round; a restart during the civ's own turn ends that turn.
- **Gap:** a generated game's civ labels stay `Civilization N`, so a player cannot tell the new tribe from the dead
  one by name. To be solved with the tribe choice of #567.
- The conquest test counts the civs in play after the restarts, not the original's alive mask.
- **Gap (older than this track):** in the plain game loop a civil war's new civ is driven by whatever player its
  slot holds, including an earlier dead tribe's memory; a slot with no player stays idle.

## `CHANGELOG.md` (under `[Unreleased]`, `### Ending a game`)

```markdown
- A destroyed computer civilization is restarted by a new tribe in its slot, as in the original, unless the
  scenario forbids it, the game is too far on or there is no leader or start position for it (#97). Saved
  checkpoints of games in which a computer tribe was destroyed no longer restore.
```

## `docs/evidence/README.md` (under `## Ending a game (#97)`)

```markdown
The restart of a destroyed computer tribe (`engine::restart`) composes the probe-checked new-civ kernels; its wiring
is covered by `restart::tests` and by `mutations/tribe-restart.json` and `tribe-restart-endings.json`, not by a probe.
The inputs the world does not hold and the policy for each are in `docs/tracks/fragments/M.md`.
```

## `docs/evidence/mutations/README.md` (table rows)

```markdown
| `tribe-restart.json` | `crates/engine/src/restart.rs` | `restart` | 46 |
| `tribe-restart-endings.json` | `crates/engine/src/victory.rs` | `restart` | 10 |
```

## `docs/ui/coverage-matrix.md`

In the "Ending a game" row, drop "the restart of destroyed tribes" from what remains. In
`docs/tracks/fragments/H.md` the gap "a destroyed computer tribe is not restarted" is closed by this track.
