# Soft edges between kinds of ground

Branch `claude/row9-original-ai-clients`. Only what is seen changes: no rule, format or version. No original game was run.

## How the original does it

*Static*, and *native* in `tools/ground_edges_check.py` (evidence [`ground-edges.json`](../../evidence/ground-edges.json)).

* `Terrain1` has a cell "Dither" below the railroads: a clear diamond with black dots along its sides. When the sheets are loaded (`0x43b13a..0x43b33d`) the first picture of every ground is laid under it and is kept **where the mask is black**, cut into four quarters. Two more cells of that row are treated the same way: "Blank", for the unexplored, and a ground that land shows towards the sea.
* A tile (`0x46549f..0x4657a0`) shows the quarter of each diagonal neighbour of another ground: north-east, south-east, south-west, north-west. The same ground gives none, nor does the end of the map. A sea tile has its coast instead. Woods, hills, rivers and roads lie over the edges.
* The unexplored lies over everything on the tile (`0x4661b9..0x466433`), on the sea too.
* Zoom: down to level -4, the unexplored down to -3.
* The mask covers nothing outside the diamond, because the original trims a picture row by row. A ground with something in its cell's corners shows it there.
* **Sixteen terrains:** ToTPP treats them the same way. Static, `TOTPP.dll` `0x1001cf0a` and `0x1001cf8e`: the cells stand at `33 x terrains + 84` (447 with eleven, 612 with sixteen), and the edges of all grounds are made.

## The comparison

| Tiles painted by civ2.bak from an installed sheet | | Equal in every pixel, 15-bit colour |
| --- | --- | --- |
| Eight sheets of eleven terrains: cut, composed and painted by the original's own blocks | 480 | **480** |
| Hannibal and Warring States: the original's loop and blits at ToTPP's places, the choice of the quarters the probe's own | 120 | **120** |

`native_ground_edges_vectors` checks the choice of the edges everywhere and the pixels where the installation is; `native_edges_of_sixteen_grounds` the other two sheets. Mutations: `ground-edges.json` (10, `client/mod.rs`) and `ground-edges-pictures.json` (12, `client/atlas.rs`), test filter `edges`, with `CIVTOT_HOME`.

**Client policy:** the ground of a tile nobody has seen is not told, as with joined woods. The original paints it under the unexplored's dots, which cover it, except at level -4 and for single pixels in a cell's corner.

**Not done:** the small map in the city window keeps its simple pictures. The open demo's artwork has no such cells and stays as it was.

## Speed

A ground with its edges is one picture, put together once (`Atlas::picture`, name `terrain-2-1~3...s`). The browser page does that itself from 59 small pictures more, and it now also draws the pictures that lie on one tile (ground, river, field, roads) as one. **Engine run**, headless Chromium without a graphics card, film view of 1920 x 1080, milliseconds to draw, median of three runs, before and after:

| | Size 1 | Size 1/2 (level -4, the last with edges) | Size 1/4 (no edges) |
| --- | --- | --- | --- |
| Fall of Rome | 18.7 / **17.0** | 22.9 / **22.3** | 33.4 / **19.0** |
| Hannibal | 15.4 / **13.0** | 20.1 / **19.2** | 27.1 / **23.6** |
| Warring States | 19.0 / **12.8** | 26.2 / **21.5** | 76.2 / **45.4** |

The time the host needs for a frame is the same within a millisecond or two. Drawn together and drawn singly give the same screen, 0 of 2,073,600 pixels different in nine scenes; 3,150 grounds put together by the page equal those of `Atlas::picture`.

**The desktop client** paints with SDL's software renderer everywhere, so a virtual screen of 1920 x 1080 shows what a computer without one does. Film view, milliseconds to draw, median of three runs of 120 frames: before the edges, with them, and with a tile's pictures drawn as one (`atlas::together`), which brought it back where the edges had cost up to 2 ms.

| | Size 1 | Size 1/2 | Size 1/4 |
| --- | --- | --- | --- |
| Fall of Rome | 65.5 / 65.8 / **47.9** | 31.3 / 31.9 / **30.0** | 36.1 / 36.5 / **31.8** |
| Hannibal | 57.5 / 58.0 / **46.1** | 22.6 / 22.4 / **21.6** | 30.6 / 29.2 / **27.6** |
| Warring States | 55.6 / 58.1 / **36.7** | 27.5 / 29.6 / **25.4** | 71.2 / 71.0 / **49.2** |

Drawn together and drawn singly in the same process give the same screen in nine scenes. The last column of pixels is left out of that: read back from the renderer it changes from frame to frame, drawn either way.

## Texts for the registries

* `CHANGELOG.md`: "Two kinds of ground now run into each other as in the original, and known land fades into the unexplored, in every game and with the sheets of sixteen terrains. The browser map draws faster."
* `docs/evidence/README.md`: "Soft edges (`ground-edges.json`, `ground-edges-vectors.txt`, `tools/ground_edges_check.py`): 600 tiles painted by civ2.bak, equal in every pixel; 22 mutations." The atlas manifest is `client-atlas-v8.json`: 59 new pictures (`edge-*`, `dark-*`), the 353 of v7 unchanged. `import-dependencies.json` counts 412.
* `docs/evidence/mutations/README.md`: the two lists above, and `tile-together.json` (7, `client/atlas.rs`, test `drawn_as_one`).
