# Track L fragment: new-game choices (#567)

## Design note (slice 1)

Addresses are read in the unpatched `civ2.bak` (disassembly only: **nothing here was executed by a probe, so no claim below is "native-checked"**).

### What the original's dialogs write (`0x415b74`; custom world `0x417a43`)

Order: size (`@SIZEOFMAP`, `0x417670`), then for "Customize World" land mass, land form, climate, temperature, age (`0x417a43`), then `0x415b74`: difficulty, competition, barbarians, rules, gender, tribe, leader name, city style (the menu calls them in that order, `0x4122e3..0x4122fc`).

| Choice | Write | Notes |
|---|---|---|
| Difficulty | byte `0x607658` | |
| Competition (`@ENEMIES`) | byte `0x60765d` = rivals = 6 - row | "Random" button: `rand() % 5 + 2` |
| Barbarians (`@BARBARITY`) | byte `0x607659` = 0..3, the engine's `seed_word & 255` | dialog default row 2 (Restless Tribes), then the last choice (`0x5f5e18`). "Random": difficulty <= 1: difficulty + 0/1; difficulty 2..4: 1..3; else 2..3 |
| Gender | the leader record byte `0x606f4c` (0 male, 1 female); the civ's `0x5f7390` gets leader + 21 when female | picks the male or female leader name (`0x606f58 + 2 * gender`) and government titles (`0x606f5c`) |
| Tribe (`@TRIBE`, 21 leaders) | human civ `0x607653` = the leader's colour (`@LEADERS` column 4, 1..7); civ leader word `0x5f68ae` = leader id; human mask `0x60765b` | **the tribe decides the civ slot** |
| Leader name (`@NAME`) | civ name record `0x5f5ef0 + civ * 242`, +2 (23 characters) | prefilled with the tribe's name for that gender |
| City style (`@CUSTOMCITY`, 4 rows) | word at `+0` of the same record | prefilled with `@LEADERS` column 5 (the leader's style) |
| Land mass / form / climate / temperature / age | `0x5ceaa8`, `0x5ceaac`, `0x5ceab4`, `0x5ceab0`, `0x5ceab8`, each row - 1 (-1, 0, 1) | dialog default is the middle row; "Random" button: `rand() % 3 - 1` (form: 0, or 1 in 3 the land mass value) |

**Rivals** (`0x417258..0x4172d5`): the alive mask starts as the human's bit plus barbarians; `rivals` further slots are drawn with `rand() & 7`, redrawn while taken. Each rival's leader is picked by the new-civ initializer `0x488499` (ported: `new_civ`): the leaders of the slot's colour, unused ones first, one `rand()` among them; the leader's default gender (`@LEADERS` column 3) is flipped when `rand() % 3 == 0`.

**City pictures** (`0x5381a5..0x538304`): the row of the `Cities` sheet is the leader's style, replaced by the human's choice for a human; then Invention gives row 6 (Renaissance), then Industrialization row 4, then Automobile with Electronics row 5 (later replaces earlier). The column comes from the city size with thresholds per row (styles 0..3: 3/5/7; row 4: 4/7/10; rows 5 and 6: 4/10/18).

### What a chosen leader changes in this engine

`ai_state.leader_ids` is read by: the built-in AI's research valuation (`@LEADERS` column 10; it runs only with scenario flags, which a generated game lacks, so it does not change a generated game), the technology-group flag (`@LEADERS2`, all zero in the standard rules), the trade-commodity supply/demand (`supply_demand`), the restart and civil-war leader choice. `civ_flags` bit 0x200 is "female". No other behaviour changes: every tribe game keeps the engine's initialization policy (one settler, no advances, Despotism, 60/40), which is **not** the original's (the original grants starting advances and units through `0x488499`).

### Descriptor

- A game with no new choice keeps today's nine-field version 1 text, world, order log and fingerprint byte for byte. Version 1 texts keep their meaning.
- Any new choice gives version 2: `2` followed by the same eight fields, then `key=value` words in this fixed order, only those that differ from neutral: `barbarians=1..3`, `tribes=1` (rivals get tribes), `tribe=0..20` (the human's leader id), `female=1`, `style=0..3`, `name=<percent-encoded, at most 23 characters>`, `form=-1|1`, `climate=-1|1`, `temperature=-1|1`, `age=-1|1`. Parsing accepts only the canonical spelling.
- A new civil-war civ takes the name of its leader (`tribes::name_new_civ`, called from `capital_phase`); a restarted tribe takes a leader of its slot's colour. Without tribes the new civ is `Civilization N` when its slot has no entry (#771). A save or scenario has an entry for every slot; where its name block is empty (the rivals in 5 of the 46 reference saves and scenarios) the slot stays nameless, as before.
- A `@LEADERS` table that leaves a slot without a leader (the open demo's gives all 21 colour 1) is read, in tribe games only, with leader `i` in slot `i % 7 + 1`.
- The `human N` line of checkpoints and logs must equal the chosen tribe's slot.

### What is ours (policy)

- The rival slot and leader draws use their own stream seeded from the gameplay seed (not the original's `rand()` order), so placement and combat draws do not move.
- World shape: the generator is engine-designed, so each setting is our own parameter shift (land form: smoothing passes of the elevation field; climate: moisture offset; temperature: latitude offset; age: relief offset). Land mass is the existing land percentage (Small/Normal/Large presets in the clients, Normal = today's 47).
- Without tribes (Quick start, CLI defaults) civilizations stay `Civilization N`, in slots 1..n, with leader id 0 and today's city picture.
- Wizard preselection follows the original's dialog defaults (barbarians Restless Tribes, middle world settings, male) and then the remembered last choices. So accepting every box is **not** the same game as Quick start: it has barbarians and tribes.
- **Owner decision, 2026-12-23** (relayed by the orchestrator): the boxes preselect the original's dialog defaults (barbarians Restless Tribes, tribes on). Quick Start, the command line and MCP keep today's game, and the setup screen says so. The preselected rows are one table, `PRESELECTED` in `client/setup.rs`.
- Rivals stay 2..7 civilizations total, as today (the original offers 3..7).

### World settings as built

Elevation smoothing passes 4 / 12 / 40 (archipelago / varied / continents); moisture -150 / 0 / +150 (arid / wet); latitude +100 / 0 / -100 (cool / warm);
relief +90 / 0 / -90 (young / old). Land percentage 30 / 47 / 65 (land mass, clients only). Sizes in the boxes are the original's: 80x50, 100x80, 150x120.
Tests in `worldgen.rs` check the direction of each setting over eight seeds; 1,080 generations over the three sizes, three land masses and three forms with
seven civilizations all placed their starts (a one-off survey, not a committed test).

### Unsupported (listed, not hidden)

Extended / Fantasy / Science-fiction game types; Customize Rules; the custom tribe box (`@CUSTOMTRIBE`: own tribe and adjective names, titles); pre-made world maps and custom map dimensions; the government titles of leaders (no screen shows them); the capital's extra city-picture column and walled city pictures (the clients draw no walls); city names by tribe (`City.txt`: cities are still `<tribe> N`); city-style pictures in the box itself and in the Isotrident art.

## `docs/evidence/README.md`

### City pictures by style and era (#567)

`client-atlas-v5.json` adds to v4 the 28 crops `city-<row>-<column>` of the `Cities` sheet: rows 0..5 at y = 39 + 49 row and row 6 at y = 347, columns at x = 1 + 65 column, each 64 x 48. The 301 sprites of `client-atlas-v4.json` are byte-identical in it, and row 1's first two columns equal the two pictures `city-0` and `city-1` used until now. The tests read v5.

## `CHANGELOG.md` (under `[Unreleased]`)

### New-game choices

- A generated game can be started with the original's choices: barbarian activity, tribe, leader name and gender, city style, and the world's land
  mass, land form, climate, temperature and age (#567). Both clients ask them one box after another, with Back ("New game…" and "Customize World…");
  Quick Start and "Start game" are unchanged. The world settings are ToTEngine's own, as its generator is.
- The tribe and leader show in the title, report titles, contacts and the ending screen (the women's title list included), and cities are drawn in
  their style, changing with Invention, Industrialization and Automobile with Electronics.
- `totctl campaign` (`--barbarians`, `--tribes`, `--tribe`, `--female`, `--city-style`, `--leader-name`, `--land-form`, `--climate`, `--temperature`,
  `--age`), experiment manifests and the MCP tools (`choices`) accept the same settings.
- A game with no new choice has the same setup text, world, order log and fingerprint as before.
- A civil war's new civilization in a game without tribes is named `Civilization N` like the others; before, it had no name and was missing from the contacts (#771).

## `docs/ui/coverage-matrix.md` (replace the `FLOW/New game wizard` row)

`| `FLOW/New game wizard` | partial | `engine::newgame`, `engine::tribes`, `client/setup.rs` | U15, `docs/tracks/fragments/L.md` | v0.30 | [#567](https://github.com/diegoami/totengine/issues/567) |`

Still unsupported: Extended, Fantasy and Science-fiction game types; Customize Rules; custom tribes; pre-made world maps and custom map dimensions;
starting advances and units by tribe; government titles.

## Checks

- `tools/new_game_browser.cjs` (with a running `totplay`): a leader name confirmed before the host answered reaches the game, and a second fast Enter
  does not skip the city-style box.
