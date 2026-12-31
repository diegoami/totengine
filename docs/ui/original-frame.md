# The original's top-band map frame (decision 0009, #439)

Status: delivered on both clients — the map screen's top band and the
floating city window. Owner acceptance on both clients is still open.

## Reference

- `docs/manual/screenshots/original/map.png` (1024×768): the frame this slice
  targets. The user guide's reference section is the owner's scoped exception
  for original screenshots; no original art is committed.
- `docs/manual/screenshots/original/moving-units.png` (1024×742): the Moving
  Units branch with a selected unit, captured 2026-11-27 from the original
  ToTPP build. Recipe: launch `civ2.exe` on a private Xvfb, choose
  `Load a Saved Game`, double-click `Original/Ph_Auto2.SAV`, accept the
  difficulty plate, then resize the world window to 1024×768 (no in-world
  input is needed). The panel shows a unit icon, `Moves: 1`, the order
  `NONE`, the nationality `Spanish` and `Archers (Hills)`; `Loc:` is absent
  while Moving Units.
- [Discovery U04](discovery.md): "Menu strip; empire figures upper left,
  selected-unit details and mode across top, overview upper right, diamond map
  below."
- [Original controls](original-controls.md) for keys and modes.
- Measured from the capture: a light menu bar at the top, then a stone band
  with the status panel at the left, the info panel across the middle and a
  dark circular overview at the right; the map runs the full width below.

## What the clients now draw

Both clients draw one shared `Draw` list (`totui::client`), so a change lands
in the browser and desktop clients together.

- **Menu bar**: the original's light bar with dark text and the client's
  existing menus (Game, Kingdom, View, Orders, Advisors, World, Civilopedia).
  The serif treatment is shared by both clients.
- **Top band** (`chrome.rs`), three stone panels over a full-width map:
  - **Status panel**: population (`10,000 People`), cities/units with the
    scenario date, gold with the tax/luxury/science digits (`2 Gold 4.0.6`)
    and the install's measured 20x20 science-flask icon with topic and
    progress.
  - **Info panel**: the mode centered (`Viewing Pieces` / `Moving Units` /
    `Opponents Playing`), the inspected tile and terrain, the active unit,
    the `End of Turn (Press ENTER)` prompt (the prompt area is the click
    target), the stack's `Activate unit N` keys and two stone scroll keys.
  - **Moving Units branch**: with a unit under orders the panel shows the
    icon with a health bar over it, `Moves:`, the order and the nationality
    beside it, and `Unit` / `(Terrain)` under it, and no `Loc:` line or
    bottom prompt, as the capture above. `Viewing Pieces` keeps the inspected
    tile. The nationality comes from the viewer's own slot; foreign slots in
    `Observation::civ_names` stay empty.
  - **Circular overview**: the known world clipped to a dark disc, unit/city
    dots, the map view outline, and a click that recentres the map.
  - The band's keyboard-reachable keys draw a gold focus ring while Tab
    focuses them, and the lower-left End Turn slot exists only while the real
    `End of Turn (Press ENTER)` prompt is visible; a mode caption is never an
    End Turn target.
- **Full-width map** below the band; the map's stone surround stays visible at
  the edges. The provisional right column, its city buttons and the bottom
  status bar are gone from the map screen. The client's one-line feedback
  stays as map text over the stone surround.
- **Dialog chrome**: with a game loaded, every modal (science advisor, rates,
  reports, Civilopedia, save/load, confirmations) is the original's raised
  stone panel from the install's own texture instead of the provisional flat
  olive box. The setup screen, which has no atlas, keeps the flat panel. The
  dialog title stays on our shared heading line (some modals place buttons on
  that line, so a centred title would collide); the original centres its
  per-screen title, a layout difference left for the #283 review.
- **Cities open from their tile** (single click selects; double-click opens),
  as in the original. The sidebar's `Manage city` / `Choose production`
  entries are gone; `Kingdom > Cities` still cycles city windows.
- **Opt-ins keep their owner decisions and are re-placed**:
  - the order strip stays under the map (off by default);
  - the message dock becomes a floating stone panel over the map's right side
    (off by default);
  - the new-messages overlay is unchanged;
  - the wide-screen side column (on by default from 1264 logical pixels) sits
    below the band at the right, and the map ends before it.

## City window (second slice)

The city screen floats stone panels over the map, as the original:

- **City Resources** top left: since 2026-12-31 rows of icons for food, trade,
  tax, luxury and science, and shields, as in the original's row code
  ([fragment](../tracks/fragments/city-window.md)); before, the five net
  figures of the capture. The happy/upkeep detail stays below them.
- **Build** at the left: the current item, progress bar, the unit picture,
  shields and turns, and `Choose production` / `Buy production` with its
  price / `Improvements / sell`.
- **Radius map** in the centre, enlarged toward the original's size, with the
  selected-tile outline and the yield icons of the worked squares.
- **Title** top right: the name, `Population N`, `Treasury: N Gold` and the
  PgUp/PgDn city keys.
- **Info / Support / Improvements / Happy** stacked keys and the information
  pane at the right, with the same lists, sorting, paging and sale
  confirmations.
- **Food Storage** bottom right: the bar, the store and `Next Citizen`.
- **Citizen strip** along the bottom: a face for each citizen, worker and
  specialist counts; the specialists' faces are the keys that change their work.

Every Layout B panel, command and immediate-edit rule is kept; the footer
Save/Load/Research and Previous/Next city buttons are gone, as the original's
city window does not show them. Ctrl+S/Ctrl+L and PageUp/PageDown work inside
the city; F6 and the menu bar do not (the bar is visible but inert, pinned by
a client test). A player closes the city with Esc or Close before reaching
Science, Save/Load or Research from the menus. As in the capture, the menu bar and the band's
first lines (status, `Loc:`, the centre prompt) stay visible above the city
surface; the surface then covers the band before the panels begin. The cut
sits on a band text line boundary (`city::CITY_TOP`) so no prompt is left
half-visible between panels; a client test pins that.

**Supplies and demands (track J, #566).** The information pane's `Info` panel
starts with `Supplies: A, B, C` and `Demands: D, E, F`, with the commodity
names from the rules' `@CARAVAN`, once the city's owner knows Trade. This is the
original's Info pane (`0x4e5d1e`): labels 86 and 87, `': '`, `', '` and, for a
negative byte (a commodity a route already carries), `(` `)`; the gate is
`0x49c820(owner, 0x54)`. Zero cannot be negated, so the first commodity
(Hides) is never bracketed. The committed `city.png` shows a new city before
Trade, so it has no lines to compare. Ours: the lines share the pane with the
selected-tile text, and a long list breaks after a comma.

**Trade routes (track N, #566).** Below the goods, `Info` lists the city's trade
routes in slot order: `Rom Dye: +3` with the trade icon, or `Rom Food Supplies: -1`
with the food icon. This is the original's list (`0x4e628c..0x4e6520`, read, not
executed): the first three characters of the partner's name, the `@CARAVAN` name
and the route's arrows `0x653810`, or label 192 and `-1` for a negative commodity.
The gate on Trade covers the goods only, not the routes. The figure is the
arrows before the city's corruption. Only the three letters of a foreign
partner reach the client. Ours: the icon stands at the pane's right edge
(the original draws it after the text), a goods name is cut at 14 characters,
and with routes the rows close up and the two help lines go when needed, so
that everything stays above the units present.

**Unit rows (track J, #561).** Each row of the `Support` list and of the units
present in `Info` has a `Unit…` key. It opens a `Unit Information` choice:
activate the unit and close the city screen (the original's choice 9 of the
popup `0x4e5643` builds, `0x5d16b0` label 191), or disband it, which asks first
and issues the ordinary `Disband` order. Ours: the key (the original clicks the
unit), only these two of the popup's choices, and offering them in the Support
list, where the original shows `@CHILDCLICK` (centre the map, return home).
Disbanding here cannot leave the civilization without a city, so it cannot end
the game.

**Rename (track J, #610).** The original's `Rename` key (label 42,
`0x4edd41` to `0x4ecf8a`, the human's own cities only) opens `@RENAMECITY`, a
field holding the current name with a 15-character limit; the dialog turns
leading blanks into underscores (`0x4f695b`) and the city record holds the name
NUL-terminated. Ours does the same through a checkpointed `RenameCity` command:
1 to 15 printable Latin-1 characters, leading blanks to underscores, trailing
blanks dropped and an empty name refused (the original's caller does not check;
ours). The key sits below the panel keys, and the dialog's title and prompt are
our words. Names given at founding keep the engine's 63-byte limit.

**Game Options (track J, #610).** `Ctrl+O` and the Game menu open a dialog
with the two rows of `@GAMEOPTIONS` that have an effect here: moving units with
the mouse, and Enter closing the city window. Both start on, the client's
behaviour before the dialog existed (the original's defaults are not
established). The other nine rows are not offered:

| `@GAMEOPTIONS` row | What it would need here |
| --- | --- |
| Sound Effects, Music | an audio path in both adapters and sound assets from the install |
| Always wait at end of turn | an automatic end of turn when no unit has moves (today the player always ends it) |
| Autosave each turn | a checkpoint written at each turn start, with a naming and overwrite rule |
| Show enemy moves, No pause after enemy moves | animation or replay of opponents' moves during their turns |
| Fast piece slide | a movement animation at all |
| Instant advice, Tutorial help | the advice and tutorial texts and their triggers |

**Yield and improvement icons (track J, #568).** The radius map draws each
worked square's yields, and the centre's, as the original's icons: the 10x10
food, shield and trade cells of `Icons.bmp` at (49, 60, 71; 334), drawn 15x15
as in `city.png` (matched there at pitch 16: food at x = 455, 471, shield at
487). The layout is the original's (`0x4de52e..0x4de8c7`, step `0x51b770`):
food, shields, trade in one row centred on the square, one icon plus a pixel
apart; a row that does not fit between the margins (12 pixels, ours of a
120-wide square) overlaps, each icon over the one before. A square with no
output draws the sheet's fourth cell. The other squares show none, as the
original; the `Info` panel keeps the selected square's figures. The gold
worked marker of the earlier window is gone. The `Improvements` panel shows
each improvement's and wonder's 36x20 picture (cells in `@IMPROVE` order,
eight to a row from (343, 1)) beside its name; the original's list layout is
not measured. The Isotrident fallback authors both sets of pictures. The
measured 20x20 crops still draw the five City Resources markers and the map's
research flask. The city bitmap font is the same gap as the map screen; the
exact panel stone crop is approximated as on the map screen.

## Type and texture

The original's UI face reads as Times New Roman, the Windows serif of its era;
the install exposes no font resource of its own. Both clients therefore use a
Times-style face rather than a generic serif: the browser asks for Times New
Roman, then Liberation Serif / Tinos (metric-compatible clones), then DejaVu
Serif / Georgia; the desktop client loads `times.ttf` on Windows and
`LiberationSerif-Regular.ttf` on Linux, then DejaVu Serif, falling back to the
sans face when none is present. This keeps the original's widths and shapes as
closely as a system font can; it still does not claim the original's bitmap
rasterisation, which remains a gap.

The band stone is derived from the install's own `City.gif` panel crop that the
client already used for its panels (`atlas.rs`). The reference capture shows a
dark, visibly speckled band, not a smooth one: a sampled status-panel region
(`docs/manual/screenshots/original/moving-units.png`, 20,100–210,135) averages
about 60 grey with a standard deviation near 20, and the sunken info panel is
equally dark. The two variants (`band` for raised stone, `panel-mid` for the
sunken info panel and the side column) therefore keep the source speckle
around those measured mid tones. The atlas evidence
(`docs/evidence/client-atlas-v2.json`) is regenerated for the sprite hashes.

The original menu bar's entries are specified by the install's own
`Menu.txt` (`@GAME`, `@KINGDOM`, `@VIEW`, `@ORDERS`, `@ADVISORS`, `@WORLD`,
`@CHEAT`, `@MAP`, `@PEDIA`); the client's menu labels and shortcuts follow it
where a command exists (for example `Build &Road|r`, `&Fortify|f`,
`Toggle Cheat Mode|Ctrl+K`).

## Explicit remaining differences

- **Menus**: the captured bar also shows `Cheat` and `Map`. `Menu.txt` lists
  their native entries (`Toggle Cheat Mode`, `Create Unit`, `Reveal Map`, the
  scenario editors; `Select Map`, `Import Map`, `Export Map`). The client has
  no commands for them yet — no cheat/scenario-edit contract and no multiple
  map support — so they are omitted rather than drawn inert.
- **Fonts**: a Times-style system face with matching widths, not the
  original's bitmap rasterisation (above).
- **Map planes**: the original's `Loc:` line carries the plane number and the
  arrows switch planes. The client omits the number, and in place of the arrows
  a key at the overview names the map shown and goes to the next one, in games
  with more than one map.
- **Selected-unit details**: the branch follows the capture's stack (icon,
  health bar, `Moves:`, order, nationality, then `Unit` / `(Terrain)`), but
  the panel is our stone texture rather than the original's, and the stack's
  `Activate unit N` keys occupy the panel's right side where the reference
  leaves it empty. The order names are mapped only for the measured bytes:
  `0xff` none, `1` fortifying, `2` fortified (native combat/observation
  evidence) and low nibble `12` go to (the native goto wake clears it, and
  `Menu.txt` names the command `Go To`). Other orders show a dash until their
  names are decoded.
- **Panel textures**: the band uses the install's `City.gif` stone centred on
  the capture's measured tone; the exact source tile and native tiling are not
  identified, so the speckle pattern is not necessarily the same pixels.
- **Dialogs**: the frame material follows the original and the title stays on
  our shared heading line (the original centres it), but
  each dialog's internal layout is still ours (the original sizes and places
  its per-screen lists, portraits and buttons differently); the type ladder
  is also ours pending the #283 review.
- **Window chrome**: the original capture includes its OS window border; the
  browser/desktop stage has none.
- **Menu-bar title**: the client's scenario/rules title and date at the right
  of the menu bar are ours; the original's window title carries them.

## Verification in this slice

- `cargo test -p totui`: 88 passed, 12 ignored (install-backed), including the
  menu/band route test, the city-surface boundary, the city-window panels and
  the real-input route tests.
- The desktop client rendered the band, the research dialog and the serif TTF
  path under Xvfb. Manual XTest clicks first missed because SDL centres its
  1024×768 window on a larger display and the absolute coordinates ignored
  that offset; with xfwm4 the window sat at the origin and the city route
  (load a checkpoint, double-click the city tile, inspect the panels, choose
  production) was driven and captured on the desktop client too. The Linux
  real-input check computes the window offset itself and drives the same route
  on its own Xvfb without a window manager. It passes at 1400×1000 including
  the generated population-five fixture (specialist cycling, auto-workers,
  resume and navigation with byte-identical checkpoints).
- The retained packaged-client fixtures are version-bound; the panel/selection
  scripts were updated to the new route and text but were not rerun here (the
  retained v0.15 checkpoints do not load in this engine version).
- `python3 -m unittest discover -s tools -p 'test_*.py'`: 90 passed.
- `docs/scenario-engine-baseline.json` and
  `docs/evidence/scenario-inventory-v1.json` refreshed for the presentation
  changes in `client/mod.rs`, `chrome.rs`, `desktop.rs` and `play.js`; the audit
  still reports `matches_current_source` and no coverage change.
- Screenshots taken against the original capture at 1024×768 and on a 16:9
  stage; the real-input scripts (`tools/check_client_{browser,linux,windows}`,
  `check_city_panels`, `manual_screenshots`) now open a city from its map tile
  instead of clicking the removed sidebar button, and locate the city title
  and panels by content rather than the old fixed coordinates.
- The Moving Units branch has a client test: with a unit active it draws
  `Moves:`, the order, the nationality, the unit name and `(Terrain)`, and no
  `Loc:`; after `v` (Viewing Pieces) the `Loc:` line returns. The new view
  fields are `Observation::unit_orders` (own visible units only, so foreign
  orders stay hidden) and `Observation::civ_names` (the viewer's own name
  only; foreign slots are empty). A second test pins the
  order-name table to the measured bytes and shows a dash for an unmeasured
  one.

## Acceptance checklist (#439)

Map screen:
- [x] menu bar with the client's menus;
- [x] top band: status panel, info panel, circular overview over a full-width
      map;
- [x] provisional right column, sidebar city buttons and bottom status bar
      removed; feedback stays as map text;
- [x] cities open from their map tile (double-click), the original's route;
- [x] opt-ins preserved and re-placed; wide-screen message column at the right;
- [ ] `Cheat` and `Map` menu entries (the client has no commands for them);
- [ ] the original's bitmap font (serif system face approximated);
- [x] selected-unit reference capture (`moving-units.png`), content recorded
      above;
- [x] the Moving Units branch (unit icon, health, order, nationality, `Loc:`
      hidden), with the viewer's own nationality only;
- [ ] `Loc:` plane number and the arrows' measured behavior.

City window:
- [x] floating stone panels: City Resources, Build, radius map, title/info
      pane, Food Storage, citizen strip;
- [x] every Layout B list, page, sort, sale confirmation and immediate
      worker/specialist edit kept; footer-only buttons removed with their keys
      (keyboard shortcuts stay; a pointer user closes the city to reach the
      menus);
- [x] the five City Resources markers, the map research flask, the per-tile
      yield icons and the improvement pictures from measured `Icons.bmp` crops;
- [ ] the exact panel stone crop.

Both clients:
- [x] one shared Draw list; browser walkthrough at 1024 and 1365;
- [x] desktop client renders the band, dialogs and serif TTF path under Xvfb;
- [x] desktop city route driven with real X input at 1024 (manual Xvfb +
      xfwm4) and at 1400×1000 (the Linux check on its own Xvfb);
- [ ] owner acceptance on both clients, including the final side-by-side
      comparison.
