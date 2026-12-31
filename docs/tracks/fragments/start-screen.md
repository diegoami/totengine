# The start screen

Owner, 2026-12-31: the first screen was "a boring starting screen if there ever was one". The design, a gallery, is ours and no copy of the original's.

- `client/gallery.rs` is the screen: the last game above, the cards below, and the two other pages, Watch and Options. The old form is the page of options. It is drawn while no game is open and no box; every box opened from there leads back to it.
- `resources/gallery.rs` reads the scenarios (`catalogue`) and the pictures. A file belongs to the scenario beside or above it that has the same name in the file; a second copy of a whole folder is left out (saved games and `Report.txt` do not count). A file without a name of its own takes the first line of its ReadMe. Reading a scenario file takes less than a millisecond, so no list of them is kept.
- Pictures are not kept either: the names (`title-card-…`, `title-hero-…`, `title-back-…`) say what for, whose and for which room, and `Client::start_picture` makes one when a client asks. One that cannot be read comes back empty, and the card's quiet colours show. The scenes are those of `Intro.dll`; which goes behind which box of a new game is our choice, not the original's.
- `client/saves.rs` has the boxes to save and to load. What the lists say of a saved game stands in `saves/.about/NAME.json` and belongs to it by its length; the saved game itself is unchanged. `last-game.json` beside the saves has the last game and the scenarios by when they were played. Games that are watched are not in it.
- `Frame::lit` holds the areas that brighten under the pointer at once, `Entry::all` that a field's words are a proposal and the first letter replaces them. Both clients draw both.
- Keys typed there are never lost: with `Frame::typing` the page queues them in their order and waits for no picture, and the desktop client takes a whole batch. What comes after the key that leaves the search is dropped. `tools/check_browser_paint.cjs` types faster than its host answers.
- `resources/gallery.rs`, `banner`: the whole title picture at the height of the upper part, with faded sides, over a shadow of itself; the dots of 256 colours are drawn together.
- The boxes of a new game are as large as their words (`Wizard::places`), a scene above them, their buttons always at the same place.
- During a game, Open Scenario lists the same scenarios by name; the single files are listed from the options.
- The desktop client places letters by their own width, and a letter that reaches under another leaves it whole (`ink`). Its text library gives each whole pixels, and with DejaVu Serif at 1024 x 768 the author's words ran into the title picture.
- A scenario's page names the opponents on the button of its options, first of all.
- Tests: `client/tests/gallery.rs` lays out every state on three widths; mutations `start-screen.json` and `saves.json`.

**Labels that changed:** "Load engine checkpoint" is **Load**; "Human: N" is "You play number N"; the difficulty has its name instead of a number; "Save pending choice" and "Load checkpoint" are "Save game" and "Load game"; the status "Engine checkpoint saved: N" is "Game saved: N", and after loading "Loaded: N (scenario)". The fields and buttons of the first form are one click further, behind **Options**.

**Met on the way:** `demographics_of_the_fall_of_rome` failed on `main` in 24 of 240 runs. It began the scenario with a random seed, and the land of the West Romans is 1003 or 1005 with some of them. The test has a fixed seed now, its values are as they were; why the land goes by the seed at the opening is not looked into.
