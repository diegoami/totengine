# The small map of the world

The owner (2027-01-01), of the round overview at the top right in The Fall of Rome: "this map looks kind of meh, I think it looks
better in the original civ, the town dots may be too big or there are too many dots", and "it is worth to have a better map screen
and to give it more space, just make space for it and add (small) icons to show / hide units, fleets, towns". Both clients have it,
by one drawing. It only shows: no rule, order, recording or checksum depends on it.

## Where things are

- `crates/totui/src/client/overview.rs`: place, drawing, switches, the large map, clicks. `Chart` is how the world lies in a place on
  the stage: units of half a square across and one down, and whole device pixels. Everything asks it, the click as well as the mark.
- `Client::column_rest()` is what is left of the column below it, for whatever stands there; `Client::band_end()` is where the top
  bar ends.
- Two kinds of draws are new: `Draw::Piece`, a part of a picture, and `Draw::Dot`, a rectangle, both on whole device pixels.
  `desktop.rs` and `play.js` draw them; `Draw::Rect` of the desktop knows only whole pixels of the stage.
- The choices are in `enhancements.json`: `overview_high`, `overview_folded`, `overview_scale`, and `overview_marks`, a bit for every mark
  that is not as usual.

## What is the original's, and what is ours

| What | Source |
|---|---|
| A square is whole pixels, twice as wide as high; a city is exactly one square in its owner's colour; of the units only the one in hand, which blinks; a world that wraps is centred on the view | *static*, Multiplayer Gold Edition `0x406e61` and `0x40733c`, given with the task. Test of Time's picture `docs/manual/screenshots/original/map.png` agrees in size. Nothing was run for it |
| Ground about as dark as grass `#395231`, plains `#5a5a29`, ocean `#39426b`, unknown `#181818` | measured in the same picture. Ours takes the mean of the scenario's own pictures, 45 % greyer, and darkens the light ones the more the lighter they are |
| The place, the switches, the large map, the edge around a city, the larger capital, the line over an objective, the ring of an enemy | ours |

Where the world fits only with a broken number of pixels to a unit, the squares differ by one pixel, unless a whole number makes the map
less than 12 % smaller: then that is taken. A city is never smaller than three pixels each way (two in the smallest maps).

## Nothing that the side does not know

Everything is made of the civ's filtered view. The land around a city is that which its citizens could work, for the cities that are
known, on the squares that are known: the engine's own borders are not asked. Only the own capital is told apart; the view does not
say where another's is. A city that the view has on a square nobody has seen (Ctesiphon in The Fall of Rome) stands on dark ground, as
on the main map. `no_switch_shows_what_is_not_known` goes through all 128 choices of switches.

## The ground is asked for once

It is one picture with a pixel to a unit. Its name is a hash of what it shows, so an adapter asks for it when the known world changes and
never else; the host keeps the last eight. Measured in a release build with The Fall of Rome (9,000 squares): the whole small map takes
about 0.13 ms of a frame's 3.3, a changed ground 0.06 ms, and 0.5 with every switch on; 40 KB of a frame's 427 in the browser.
In both real clients at 2000x1170 no difference to the folded map shows above the noise: Chromium draws the page in 14.3 to 15.6 ms with the
map and 13.6 to 14.6 without, and the desktop window takes 89 % of a core either way, for it paints the whole window again and again.
`cargo test --release -p totui --lib what_it_costs -- --ignored --nocapture` prints it.

## Decisions

- The map begins under the menus' line, not at the window's very edge: the title and the browser's licence link are there.
- While the hand drags on it, the small map keeps its place, or a round world would run away under the pointer.
- The top bar beside it keeps at least 720 pixels of the stage; the column cannot be dragged wider than that leaves.
- A stage without the column has the map at the right end of the top bar, with the way to the large one and no switches. A watched
  game keeps its place beside the list of the civs and shows the cities alone.
- An objective is a line over its city, not a star: a star has no room in six pixels by three. On the large map a star stands
  before the name as well.
- The large map begins with the known part (`known_part`, across the seam of a round world); one step of minus is the whole world. Where the
  known part is higher than wide for the window, as in The Fall of Rome, dark stays at its sides.
- Nothing in the top bar is cut at 1366x768 and 2000x1170: a line of the realm that is too long loses words ("Tax 70 · lux 0 · sci 30 %").

## Checked

`client/tests/overview.rs`, the list `docs/evidence/mutations/overview.json`, and `tools/check_play_input.js` (pieces and dots on the
pixels of a real Chromium at two broken sizes, the seam, the blinking, the dragged line, the ground asked for once). Changed on purpose:
the tests of the hand know a rectangle instead of a disc; `bars.rs` and `panels.rs` look at the top bar up to `band_end()`; `maps.rs` asks
the client and not the atlas for a picture.
