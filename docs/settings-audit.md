# What the original lets a player set, and whether ToTEngine does

Audit of 2026-12-30, by the owner's order, after a player could not choose the difficulty of a scenario. Compared were the boxes with choices in the installation's `Game.txt`, the menus in `Menu.txt` and, for the start of a scenario, the program itself (`civ2.bak`, static), with the start boxes and menus of both clients. Not examined yet: whether every rule behind a missing setting exists in the engine.

## Beginning a scenario

The program asks, one box after another (`0x418453` to `0x418993`): the scenario's box, which civilization, **the difficulty** with the file's own level chosen beforehand (`0x4186d4`), man or woman, the name.

| Setting | Here |
| --- | --- |
| Civilization | yes |
| Difficulty | yes, since 2026-12-30: the file's level beforehand, for playing and for watching |
| Man or woman; the leader's name | yes, since 2026-12-30: the file's beforehand, on a page of the start box |
| Barbarians | yes, since 2026-12-30, with the file's level beforehand. **This is an addition of ours, by the owner's wish**: the original asks `BARBARITY` for a new world alone (`0x415d71`, `0x4f715f`) and plays a scenario at its file's level |
| Opponents | not a setting of the original, which has one AI. Since 2026-12-31, by the owner's decision, a scenario begins against **the original's AI**; ToTEngine's own is one click away, and the last choice is offered again. Where the original's AI cannot play a file, ToTEngine's own does and the page says why. Since 2027-01-01, by the owner's decision, the same holds for a new world, played or watched, and a modpack's rules. Saves and recordings keep the players they were made with |

## A new game

| Setting (box) | Here |
| --- | --- |
| Size: small, normal, large (`SIZEOFMAP`) | yes |
| A size of one's own (its button *Custom*) | yes, since 2026-12-31 |
| Land mass, land form, climate, temperature, age | yes, with a world generator of our own |
| Difficulty, number of civilizations, barbarians | yes |
| Man or woman, tribe, name, city style | yes |
| One's own leader, people, adjective and titles (`CUSTOMTRIBE`) | yes, since 2027-01-01 |
| Custom rules (`ADVANCED`): Bloodlust | yes |
| Simplified Combat, Flat World, Don't Restart Eliminated Players | yes, since 2026-12-31 |
| Select Computer Opponents | yes, since 2027-01-01 |
| Accelerated Startup | yes, since 2027-01-01 |
| All of these on one page, each with its value, in place of one box after the other | ours, since 2027-01-01; the original's boxes open from it |
| **A ready-made world** (`MAINMENU2`) | **no** |
| Science Fiction, Fantasy and Extended Original game (`MAINMENU`) | yes, since 2027-01-01, each with its maps and events. Without the accelerated start of the first two |

## During a game

| Setting | Here |
| --- | --- |
| Game Options: sounds, music, autosave, moving with the mouse, Enter closes the city | yes |
| Always wait at end of turn, show enemy moves, no pause after enemy moves, fast piece slide, tutorial help | yes, since 2026-12-31 |
| **Instant advice** (the advisers' word beside each choice of production and research) | **no**: it needs the advisers' choice for a person's city, which the engine has for the computers alone |
| City Report Options | 9 of 11 |
| Pictures for great news, ours, among the Game Options | yes, since 2026-12-31 |
| Graphic Options: Civilopedia for Advances | yes, since 2026-12-31, among the Game Options |
| Graphic Options: diplomacy screen, animated units, animated terrain | no meaning here: the clients have still pictures, and talks have small boxes over the map |
| Production chosen by an advisor (`AUTOMODE`) | **no** |
| The Cheat menu, the editors | **no**, all of it |
| Two persons at one computer, network, mail | **no**; the owner's decision |

## The seat for programs and play by hand (`seat`, `hand.py`)

Civilization, seed, computer players, ToTPP's rules, difficulty (`difficulty=0..5`) and the barbarians' level (`barbarians=0..3`) can be set. The first message, the prompt and every record name the last two, also when they are the file's own.

## Order of work

1. A scenario's difficulty and barbarians, in both clients and the seat: **done**, and man or woman and the name in both clients.
2. A new game: the five custom rules, a size of one's own, one's own tribe.
3. Ready-made worlds.
4. The Game Options and the Graphic Options: **done** but for Instant advice, which waits for the engine.
5. The other kinds of new game: Extended, Science Fiction, Fantasy: **done** but for the accelerated start of the last two.
6. The Cheat menu, if the owner wants it.
