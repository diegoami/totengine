# Colour schemes

The owner (2027-01-01): "we need option to change color scheme / palette. Black background may be not everybody taste, we need
different color schemes as options". Both clients have six, by one table. They only show: no rule, order, recording or checksum depends
on them.

## Where things are

- `crates/totui/src/client/schemes.rs` is the table: about a hundred roles, and a block of values for each scheme. `style::text()` is the
  colour of a role in the scheme that is on. A new scheme is one more block and nothing else.
- `schemes::fixed` has what is no interface: signs and smoke painted on the map, the glass of the film, the stand-ins for missing
  pictures. `style::on_map()` is the dark scheme, for letters and markers on the map: the map is the same picture in every scheme.
- `client/colours.rs`: which scheme is on, the box with the small pictures, and the pictures that have something of a scheme.
- The choice is `colours` in `enhancements.json`, by the scheme's name; nothing there, or a name nobody knows, is Dark.
- `Frame::page` has the colours of the browser's page around the picture, and is left out in Dark.

## How it is done

- The scheme is chosen for the thread that draws, at the beginning of `Client::frame`. While an input is worked off the dark one is on:
  the list of events keeps its lines in colours, always the dark one's, and `schemes::of_dark` gives them those of the scheme as they
  are drawn.
- The mark of the pictures (`assets`) has the scheme's number in it, so that both clients ask for them anew when it changes. Of the scheme
  are: what the title pictures fade into, the dots at the edge of the seen (black in the sheets), the knob of a switch, the ground nobody
  has seen on the small map, and the pictures behind the report windows, which are dark for light letters: a light scheme leaves 8 % of
  them, High contrast nothing.
- `style::stone` lays the installation's stone in Dark and Stone, and the scheme's flat colour in the others. Before a game is loaded no
  installation's stone is there; then Stone has our own (`isotrident`).
- A film is always dark, whatever is chosen.

## Readable

`client/tests/colours.rs` walks through the screens, finds for each line of letters what lies below it, and measures the contrast: at least
4.5 to 1, and 3 to 1 for letters of size 24 and for what cannot be had now. That is done for the five new schemes, with the fixture and with
The Fall of Rome. Letters that stand directly on a picture cannot be measured so and are passed over. Dark was not to change; what it lacks is
this: red letters of a civilization on the stone of F11 (4.30), and the
letters of a chosen key (4.44).

Another test reads the clients' sources: no colour word stands outside the table but for the civilizations' own.

## Dark is as it was

Both builds, the one before (`8f5e973b`) and the one with the table, ran the client's whole suite with a line for each frame that was made: a hash of
all that the clients get, without the revision, which counts how often a test has waited, and with the same random numbers. Of 11,646 frames
with the table 9,450 are byte for byte among those before. The other 2,196 come from 26 tests whose frames hang on the clock; 25 of them
differ just so between two runs of the build before. The last one gives the same two pictures in both
builds when it is repeated. The two places with the key "Colours…" are new: Game Options and Options on
the start screen.

## Checked

`client/tests/colours.rs`, the lists `docs/evidence/mutations/colours.json` and `schemes.json`, and a case in `tools/check_browser_paint.cjs` for the
page around the picture.
