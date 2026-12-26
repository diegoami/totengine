# Row 24 fragment: the purple background of scenario art (#878)

Branch `claude/row24-scenario-art`. No rule, save, checkpoint or version change. Both clients share the cropper (`resources::crop`, `client/atlas.rs`).

## The original's rule (native and static; no original game was run)

* **Cut `0x58c632`** (16-bit surface): a picture's transparent colour is the pixel at its rectangle's top left corner (the loaders pass flags 7 or 9). `-2` draws the whole picture; a value above 255 is that colour.
  **Native**, 3,000 synthetic cases (`tools/sprite_key_check.py`).
* **`0x58bad1`** turns magenta `0x7c1f` into it, and the unit loader also turns `0x4150` into it (`0x43dff5`, `0x58bc6d`). **Native**, same cases.
* Colours are five bits per channel (`0x5a5970`, **native**, 1,000 cases). `0x4150` is every shade from (128,80,128) to (135,87,135), so the (132,82,132) of `Original` and the (128,80,128) of scenario sheets are one colour.
  That GDI cuts a 24-bit BMP to 15 bits by dropping the low bits is **not probed** (policy; the constant above fits it).
* The draw routine hands the colour to the blitter (`0x58d6b8`), so it is left out anywhere in the picture: **static**.
* Rectangles (**static**): the terrain, unit and city rectangles of the client match the loaders'. Citizens are cut at x = 2 + 28 column, y = 6 + 31 row, 27 x 30 (`0x43cc25`); the client's was wrong.
  Improvement pictures are drawn whole (`0x43c717`, `0x43c7ba`, flags -2), as before.

**Why Constantine missed:** the client matched exact RGB values ((132,132,132) from the edges inward, and (132,82,132) for units). The scenario sheets are 24-bit and use (128,80,128).

## What a player notices

* Scenario pictures are drawn without their background purple.
* Swamp, jungle and pollution pictures are no longer clipped to the diamond: the original draws all of them.
* City portraits have no grid lines around them.

## Counts

Opaque pixels in the atlas (every keyed sprite), before → after:

| Art folder | Magenta | Purple |
| --- | --- | --- |
| Original, Midgard, Fantasy, FallRome/SCN, Hannibal/Part1 | 0 → 0 | 0 → 0 |
| Scenario/ToT_Constantine | 68 → 0 | 96,449 → 0 |
| Scenario/Hannibal | 578 → 0 | 76,212 → 0 |
| Scenario/china | 1 → 0 | 68,319 → 1,118 |
| FallRome, Scenario/FallRome | 578 → 0 | 63,165 → 1,053 |
| Scenario/ToT_AE-1200BC | 4 → 0 | 48,920 → 78 |
| Scenario/Roman Civil Wars | 14 → 0 | 6,113 → 33 |
| Scifi | 0 → 0 | 1 → 1 |

The purple that remains is paint of the sheet inside a picture whose corner is magenta, which the rule draws: FallRome's railroad hub corners (930) and "GB" signature (123), china's coast pictures (#886), specks of city pictures, one pixel.

Drawn frames (purple pixels of one 1024 x 768 map screen at the scenario's start, before at `1546aa3` → after), **engine run**:

| Scenario | SDL client | `totplay` |
| --- | --- | --- |
| Constantine | 35,550 → 0 | 35,090 → 0 |
| FallRome | 31,528 → 0 | 31,304 → 0 |
| Hannibal | 193,340 → 0 | 146,893 → 0 |
| Roman Civil Wars | 10,270 → 12 | 10,285 → 12 |
| AE 1200 BC | 917 → 0 | 920 → 0 |
| Midgard | 0 → 0 | 0 → 0 |
| Warring States | 132,096 → 1,071 | never paints, before and after (#886) |

Constantine's city window: 0 in both clients. Fantasy and Scifi hold saves only: counted in the atlas, not drawn.

## Engine choices and gaps

* `Original/People.bmp` has black at the cut's corner, so black is left out inside the portraits too (the original does the same by this rule).
* The citizen sprite stays 27 x 32, with a clear line above and below the original's 27 x 30, so no layout changed.
* Hannibal and Warring States have 16 terrain types and a taller sheet layout (#886): their coasts, roads and overlays are cut from the wrong cells, seen now as thin green grid lines on water.
* Wonder pictures from id 47 on are the wrong cells (#885), not changed.

## Changed goldens

* `docs/evidence/client-atlas-v6.json` replaces v5 in `installed_atlas_matches_retained_numeric_manifest`: same 329 sprites; keyed by the original's rule (diamond pictures gain the pixels the diamond mask cut, citizens are recut).
* `installed_original_crops_match_retained_browser_measurements`: the terrain1 crop has 1,088 opaque pixels (was 1,024 under the diamond mask); the other four counts are unchanged.
* The client tests' flat sheets now vary from pixel to pixel: by the original's rule a flat picture is all background.

## `docs/scenario-engine-baseline.json` and `docs/evidence/scenario-inventory-v1.json`

The one pinned file that changed is `crates/totui/src/resources.rs`: refresh it and regenerate the inventory. `test_scenario_inventory.py` fails until then.

## `docs/evidence/README.md`

### Which pixels of a picture the original leaves out (#878)

[`sprite-key-probe.json`](sprite-key-probe.json) and [`sprite-key-vectors.txt`](sprite-key-vectors.txt) retain 3,000 synthetic pictures and 1,000 colours from `tools/sprite_key_check.py`: the cut `0x58c632`, magenta `0x58bad1`, the unit recolour
`0x58bc6d(0x4150, key)` and `0x5a5970`, run from the unpatched `civ2.bak` with `SetRect`, `IntersectRect`, the allocator, locks and copies replaced. `engine::palette::{hidden_pixels, rgb555}` replay them. That the blitter skips the key anywhere
(`0x58d6b8`) and the loaders' rectangles are static readings. [`client-atlas-v6.json`](client-atlas-v6.json) is the Original atlas under this rule.

## `docs/evidence/mutations/README.md`

- [`sprite-key.json`](sprite-key.json): 11 mutations of `crates/engine/src/palette.rs`, test filter `palette`; all killed.

## `Makefile`

Add `tools/sprite_key_check.py` to the `py_compile` list.

## `CHANGELOG.md` (`[Unreleased]`, under `### Fixed`)

- Scenario pictures no longer show their purple background, in both clients: transparency follows the original's rule, the colour of each picture's corner (#878). Swamp, jungle and pollution pictures are no longer clipped, and city portraits lose their grid lines.

## `AGENTS.md`

- `engine::palette::hidden_pixels` is the original's transparent-colour rule (`tools/sprite_key_check.py`); the clients' atlas cuts keyed pictures with it.

## `docs/codex-goal.md`

Row 24: done. Log: the two defects found are #885 and #886.
