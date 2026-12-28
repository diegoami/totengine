# Sound in both clients (#322), first part

Owner, 2026-12-28.

- What plays when: `docs/sounds.md`, sections 1 to 9 from the original's program, section 10 what the clients do and what is ours.
- Sounds are for the ear alone: no part of an identity, a checkpoint, a view or an order. `PLAYWAVEFILE` and `civ.playSound` are kept apart in the engine (`HumanSession::scenario_sounds`), as texts are.
- A cue has a number; an adapter plays those above the last it has heard, so a refresh, a second page or a loaded game plays nothing again.
- Desktop: SDL's own audio and a mixer of ours, no further library in the package. The device is opened at the first sound; a failure is one line in the status.
- Tried with a PulseAudio server that only `PULSE_SERVER` names, as WSLg has it, and with none; not on WSLg itself.
- Mended on the way: in the browser the upper row's 1 to 4 did not set a watched game's speed since scripts have those keys under a name of their own.
- Checks: `docs/evidence/mutations/sound.json` (`client/sound.rs`, `-p totui --lib`, filter `sound`).

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **Sound** in both clients: the installation's and the scenario's own WAV files, for steps, fights, cities, wonders and more, chosen as the original chooses them, and what scenarios play by events and scripts. Shift+S, and a volume in Game Options. No music yet.
- Second part: an audience's fanfare, drums and answers, partisans, a second sale, a city that the unit cannot take, the city window's pages, the bang after the Manhattan Project. A sound that goes on is part of the frame (`Frame::drums`) until it ends.
