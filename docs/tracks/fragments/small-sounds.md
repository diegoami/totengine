# The last small sounds

Owner, by way of the coordinating session, 2026-12-28, after "Both are good" about sound and music.

- The start menu's loop (`Menuloop`), a choice confirmed in the boxes before a game (`Menuok`) and the game's begin (`Menuend`): `docs/sounds.md`, section 7. They come from the entered folder's `Sound`; without one all is silent. A saved game that is loaded begins without `Menuend`: what lies behind a load is not heard.
- The last screen of a person's game plays track 3, as the hall of fame does, if its file is there and it does not play already.
- Game > Pick Music (`Game.txt` `@PICKMUSICTOT`): the tracks whose files are there; a click or Enter plays one at once, and the lot goes on after it.
- An attack by a unit without one is refused with `Neg1`.
- Tried in the browser: loop, confirmations, end, then Warring States' own music. Checks: `docs/evidence/mutations/small-sounds.json` (`crates/totui/src/client/sound.rs`, `-p totui --lib`, filter `sound::`).

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **The start menu has the original's sounds**, the last screen its music, and Game > Pick Music plays a track of your choice.
