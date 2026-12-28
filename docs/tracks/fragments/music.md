# Music in both clients (#322)

Decisions of the coordinating session, 2026-12-28: `nanomp3`, a switch and a volume of its own, on at first and lower than the sounds, `onSelectMusic` only if a test shows that it cannot reach the game.

- What and how: `docs/sounds.md`, section 10. The adapters play the piece that the frame names and say when it is over (`Input::MusicOver`, accepted at any revision, by its number, so two pages end one piece once).
- The browser fetches a piece whole: the host serves one request at a time, and a page that reads slowly would hold the game up.
- Tried: Warring States in the browser (its scripts choose, the next piece follows at the end) and in the desktop client with SDL's disk driver (a minute of music written). An audience in both: fanfare, drums after it, silence on leaving. The owner has listened to sound and music, 2026-12-28: "Both are good".
- `crates/totui/src/client/tests/data/tone.mp3` is a quarter of a second of 440 Hz, made for the tests.
- Checks: `docs/evidence/mutations/music.json` (`client/music.rs`, `-p totui --lib`, filter `music`).
- The screen of an end by an event has the author's words larger, and the round's text box goes when it opens.

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **Music**: MP3 files of a scenario (Warring States has 46) or of a folder `Music` in the installation, chosen as the original and the scenario's scripts choose. Shift+M, and a volume of its own.
