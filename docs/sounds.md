# Which sound the original plays for what (#322)

Source: `civ2.bak` (Test of Time 1.1, no ToTPP), read with capstone. **Everything here is
*static*** unless a line says *run* (that piece of the program was executed under Unicorn by
`tools/sounds_check.py`; result `docs/evidence/sounds.json`). Nobody listened to the
original for this file. Addresses are those of `civ2.bak`; those of `TOTPP.dll` (0.18.4) begin with `0x1001`.

**Local player** below means the civ of the person at this screen (`0x67a6e0`), and **quiet
game** the word `0x6031b8` that suppresses notices.

## 1. The play routine

`0x45a4b0(number, mode, loop, callback)`. 229 calls, all covered by sections 4, 5 and 7. *Run*: names for all numbers, the
`CHEERS` lot, the folder order, the switched-off option and the stop.

1. A negative number stops the sound with that number (`0x594a18`). This works even with sounds off.
2. Option **Sound Effects** off (bit `0x10` of byte `0x60763a`): nothing plays.
3. A number of `0x85` or more: nothing plays.
4. The name is the entry in a table at `0x5d3c60`, nine bytes an entry (section 2).
5. The name `CHEERS` gets a digit, 1 to 3, by lot, so `CHEERS1`, `CHEERS2` or `CHEERS3`.
   The draw is `0x554aa0`. **It is not the rules' generator** (`0x5b11d0`), but it is the one
   the unit AI draws from (`docs/decisions/0010-unit-ai-wiring.md`). For us: draw outside the
   game's state, so that hearing a sound never changes a game.
6. `.WAV` is added and the file is looked for (section 3).

`mode` does not change which file plays. `loop` 1 repeats until stopped; only the menu music
and the negotiation drums use it. Up to **five** sounds play at once; a sixth is dropped
(`0x59490b`). A new sound does not cut off an older one.

## 2. The table of names

Numbers in hex. `CHEERS` fills 28 entries, so many events that once had their own sound now cheer.

| Number | Name | Number | Name | Number | Name |
|---|---|---|---|---|---|
| 00 | AIRCOMBT | 01 | AIRPLANE | 03, 13, 35 | CRWDBUGL |
| 04 | AQUEDUCT | 05 | BARRACKS | 06 | BIGGUN |
| 07 | BLDCITY | 08 | BLDSPCSH | 09 | BOATSINK |
| 0a | CATAPULT | 0b | CATHEDRL | 0c | CAVALRY |
| 0e | CIVDISOR | 11, 14, 15, 1d, 2b, 3d | NEWGOVT | 16 | DIESEL |
| 17 | DIVCRASH | 18 | DIVEBOMB | 19 | ELEPHANT |
| 1a | ENGNSPUT | 1c | FIRE--- | 20 | HELICPTR |
| 21 | HELISHOT | 22 | INFANTRY | 23 | LARGEXPL |
| 26 | MCHNGUNS | 27 | MEDEXPL | 28 | MEDGUN |
| 29 | MISSILE | 2a | MRKTPLCE | 2e | NAVBTTLE |
| 2f | NEWBANK | 30 | NEWONDER | 32 | NUKEXPLO |
| 3e | REVOLT | 3f | RIFLE | 43 | SMALLEXP |
| 44 | SPYSOUND | 45 | STKMARKT | 46 | SUBMRINE |
| 49 | SWORDFGT | 4a | SWRDHORS | 4b | TANKMOTR |
| 4d | TORPEDOS | 4e | JETSPUTR | 4f | JETCRASH |
| 50 | JETBOMB | 51 | JETPLANE | 52 | JETCOMBT |
| 53–5a | FANFARE1–8 | 5b–62 | FEEDBK01–08 | 63 | MOVPIECE |
| 64 | ENDOTURN | 65–67 | CUSTOM1–3 | 68 | POS1 |
| 69 | NEG1 | 6a | MENUOK | 6b | MENULOOP |
| 6c | MENUEND | 6d | BUY | 6e | SELL |
| 6f | GUILLOTN | 70–73 | DRUMAL, AY, A0, AN | 74–77 | DRUMBL, BY, B0, BN |
| 78–7b | DRUMCL, CY, C0, CN | 7c | LETTER | 7d–84 | EXTRA1–8 |

Every number not in the table is `CHEERS`.

Where the shipped files are:

- Only in `Original/Sound`: AIRCOMBT, BIGGUN, CAVALRY, DIVCRASH, DIVEBOMB, ENGNSPUT, FIRE---,
  HELISHOT, INFANTRY, LARGEXPL, MCHNGUNS, MEDGUN, MISSILE, NAVBTTLE, NUKEXPLO, SWORDFGT,
  SWRDHORS, TORPEDOS, JETCRASH, JETBOMB, JETCOMBT. JETSPUTR is also in `Fantasy/Sound`.
  In a SciFi or Fantasy game the others are therefore **silent**, unless the scenario brings them.
- Nowhere: AIRPLANE, HELICPTR, REVOLT, RIFLE, SUBMRINE, TANKMOTR, JETPLANE, FEEDBK01, 02,
  05–08, CUSTOM1–3, BUY, EXTRA1–8. A scenario may bring them (FallRome has an `EXTRA7`).
- The rest is in `Sound`. `Scifi/Sound` has its own AQUEDUCT, CATHEDRL, MRKTPLCE, NEWBANK and
  STKMARKT, and `Fantasy/Sound` its own MOVPIECE; these come first there.

## 3. Where a file is looked for

First hit wins (`0x45a5ce..0x45a79c`; the same three folders for unit sounds and events):

1. `<folder of the game or scenario>\SOUND\<name>` (`0x5f5cf8`)
2. `<folder of the family>\SOUND\<name>` (`0x606a30`: Original, SciFi or Fantasy)
3. `<installation>\SOUND\<name>` (`0x61e4b0`)
4. Table sounds only: the disc's `CIV2\SOUND\` (`0x52be3d`). Leave this out.

No file: no sound, no message. Names are compared without case (Windows), and the files on disk
do differ in case (`sound`, `Sound`, `.Wav`, `.WAV`), so the lookup must ignore it.

## 4. Events of the game

### Moving

| Event | Condition | File | Evidence |
|---|---|---|---|
| A unit steps to another tile | see "When a step is heard" below; once a step | MOVPIECE | `0x54f7f7`, `0x54fd16`; conditions `0x54f1e6..0x54f4be` |
| The order to move is refused: closed terrain, zone of control | the local player's own unit, not in a quiet game (`0x65b640`), moved by a direct order | NEG1 | `0x54ccb4` (terrain), `0x54cd77` (ZOC); the Go To forms `0x572224`, `0x572335` |
| A unit without attack is told to attack (`NONCOMBAT`) | as above | NEG1 | `0x54d6a8` |
| A unit that cannot occupy is told to enter a foreign city (`OCCUPY`) | as above, attack below 99 | NEG1 | `0x54e78e` |
| Units expelled from a border (`UPMINE`, `UPYOURS`, `UPYOURSTOO`) | with the box | FEEDBK03 | `0x54dd4a..0x54e126` |
| An aircraft runs out of fuel and is lost | the local player's own, not in a quiet game | type below 30: ENGNSPUT; 30 and up: JETSPUTR | `0x55044c`, `0x550461` |
| A trireme is lost at sea | as above | BOATSINK | `0x55070b` |

**When a step is heard.** The local player sees the unit: it is theirs, they have it in view, or it
steps next to a tile of theirs (`0x570599` answers their civ), or the map is revealed. Then:

- Shift held: silent (the step is not animated either).
- A **foreign** unit: only with the option *Show enemy moves* (`0x60763a` bit `0x1000`), or when its goal is a
  city; and not when the step costs nothing (railroad).
- An **own** unit: always, except one under a Go To order (`+0x11 == 0xc`) that is an air unit or whose step costs nothing.

### Turn, cities, research, government

| Event | Condition | File | Evidence |
|---|---|---|---|
| No unit is left to move | each time the turn falls from "moving units" into waiting. It is **not** the key that ends the turn. In view mode nothing plays | ENDOTURN | `0x4738ad` |
| A city is founded | by a person's own command, with the box `FOUNDED`; not a computer's | BLDCITY | `0x547b68` |
| A wonder is finished | **any** civ's, not in a quiet game | NEWONDER | `0x4c7c5b`, condition `0x4c7b19..0x4c7b54`; file *run* |
| Manhattan Project finished | the local player owns or knows the city; after NEWONDER | LARGEXPL | `0x4c8f11` |
| A spaceship part is finished (improvements 36–38) | **any** civ's, not in a quiet game | BLDSPCSH | `0x4c7c84`; file *run* |
| Another improvement is finished | the local player's city, not in a quiet game | by improvement: 2 Barracks BARRACKS, 9 Aqueduct AQUEDUCT, 10 Bank NEWBANK, 11 Cathedral CATHEDRL, 22 Stock Exchange STKMARKT, **all others CHEERS** | `0x4c7d5c`, table `0x4c7d3d`; *run* |
| A **unit** is finished | | none | no call |
| Civil disorder, new or going on | each turn, the local player's city, not in a quiet game, unless the message option for it is off (bit `0x10` of `0x607642`) | CIVDISOR | `0x4c9a0c` |
| Order restored, "We love the king" day | | none; the king's day changes the **music**, section 6 | no call |
| **An advance is discovered** | | none in the program itself | no call |
| Revolution begun | after "yes" | REVOLT (no such file: silent) | `0x40bf16` |
| A new government is chosen | a person's, on the choice in `PICKGOVT` | NEWGOVT | `0x525763` |
| An improvement is sold | after "yes" (`HOCKTHIS`) | SELL | `0x4e488d`, `0x4e4948` |
| It cannot be sold (`ALREADYSOLD`, `CANTHOCKTHIS`) | | NEG1 | `0x4e4628`, `0x4e4713` |
| Production is bought | after "yes" | POS1 (not BUY) | `0x4eb844` |
| A city is renamed | after "OK" | POS1 | `0x4ed189` |
| City window: a key or button that changes the view | | MOVPIECE | `0x4ed280..0x4ed4dc` |
| A city is taken | the local player takes or loses it | BARRACKS | `0x53de03` |
| Partisans appear | the local player took or lost the city | INFANTRY | `0x53f2c5` |
| A caravan's trade route | a person's caravan arrives; or another civ's arrives in a person's city (`CARAVANOTHER`) | Caravan (and other types) MRKTPLCE; type 49, Freight, DIESEL | `0x433eb1`, `0x434379` |
| A caravan helps build a wonder | a person's | type 49 DIESEL, others CHEERS | `0x54c416`, `0x54c42b` |
| Throne room: improvement offered / built | | CHEERS | `0x43f25a`, `0x43f396` |
| Throne room: a click that is not possible | | FEEDBK04 | `0x44104d..0x441288` |

### Diplomats, spies, diplomacy

The local player is the doer or the victim, except where noted.

| Event | File | Evidence |
|---|---|---|
| Embassy, investigate, steal, poison the water, incite, plant a nuclear device | SPYSOUND | `0x4a5c4a`, `0x4a5da5`, `0x4a636a..0x4a6719`, `0x4a71f4`, `0x4a7bd7`, `0x4a7c27` |
| Sabotage in a city | MEDEXPL if the doer is the local player and knows advance `0x23`, else SPYSOUND | `0x4a6d51`, `0x4a6d66` |
| Bribe a unit | SPYSOUND | `0x4a85d4` |
| Sabotage a unit | SMALLEXP | `0x4a89c7` |
| An audience opens (herald window) | one of FANFARE1–8: (resource seed + number of the other civ) mod 8. The seed is the fifth word of the map header (`0x6705a8`), with several maps that of the map in use (`0x56e4a6`); on one map **a civ keeps its fanfare for the whole game** | `0x47a28d`, `0x47ab5a`, `0x498dc5` |
| ... and when the fanfare is over | a drum loop DRUM?L until the audience ends | `0x47a1d1`, `0x47a534` |

`DRUM` + culture (A, B or C) + `L` loop, `Y`, `0`, `N` answers. The culture letter comes from the
byte table `0x5c5ea8`, by the absolute value of the civ's leader word at `0x5f68ae + civ * 3348`. In the
order of `@LEADERS`, rows 0 to 20: `C B C A C C A C A C A B C B C B C C B C A`.

During the audience an answer sounds with the text, by its tone (`0x47a54b`, 90 calls). `tones.keys` in
`docs/evidence/sounds.json` has all 92 keys of `Game.txt`, `tones.calls` the call behind each (*static*, followed by
`tools/sounds_check.py`; every key has one tone only, and all 92 exist in the four `Game.txt` of the installation):

- **Y** (17 keys) agrees or is friendly: `ACCEPT`, `ALLIANCE`, `TREATY`, `CEASEFIRE`, `WELCOME...`, `HOWDY...`, `GIVEMORE...`.
- **0** (32) is lukewarm: `NOEXCHANGEMEDIUM`, `EXCHANGEPETTY`, `PERHAPS...` (but `PERHAPSDIDNTPROVE` is N), `NOCONTACT`.
- **N** (43) refuses, demands or threatens: `PROVOKE0` to `2`, `TRIBUTE0` to `9`, `CANCELALLY`, `NOPEACE`, `NOEXCHANGEMAD`.

A key that is not in the list has no answer. The answer comes just before its box, and only while the herald stands idle:
one that falls into his entrance or into another answer is dropped, not queued (`0x47a5ba..0x47a5df`). So `DOODY`, for
which the program asks Y and then 0, sounds Y. Fanfare, drums and answers
need the graphic option *Diplomacy Screen* (`0x60763c` bit 4), and the loop begins only when the fanfare is over.

## 5. Combat

A fight is heard when it is shown (`0x542543..0x5426e6`): the local player attacks, defends or
sees one of the two units (or the whole map).

### The attack

One sound when the attack begins, by the **attacker's** type (`0x542ee4..0x5435cb`). *Run* for the 80 types
of all three families, with and without `@SOUNDS`, against land and air.

1. **The section `@SOUNDS` of `Rules.txt`** (read by `0x413c19..`): 80 lines, one a unit type, in the
   order of `@UNITS`. A name is cut at the first space, tab, comma or `;`; without a dot it gets
   `.wav`. A line that begins with `<` (`<none>`) names nothing. An empty line or one that begins with
   `;` ends the section. If the type has a name, that file plays, looked up in the folders 1–3 of
   section 3, and **nothing of the rest of this section applies**, even when the file is missing.
2. Without a name, the program's own choice, first line that fits:

| Unit type | File |
|---|---|
| 54–61 | EXTRA1–8 |
| 51–53 | CUSTOM1–3 |
| destroyed after attacking (flag), attack below 99 | MISSILE |
| destroyed after attacking, attack 99 or more | nothing here; the explosion plays NUKEXPLO |
| air, against an air unit | AIRCOMBT; type 30 and up JETCOMBT |
| air with range 0 (helicopter), against others | HELISHOT |
| air, against others | DIVEBOMB; type 30 and up JETBOMB |
| sea, with the submarine flag | TORPEDOS |
| sea, others | nothing at the start; **gun NAVBTTLE** for types 37–40, **gun BIGGUN** for the others |
| 17 Elephant | ELEPHANT |
| 15, 16, 18, 19 (Horsemen, Chariot, Crusaders, Knights) | SWRDHORS |
| 20, 21 (Dragoons, Cavalry) | CAVALRY |
| 7, 9, 10, 11 (Musketeers, Partisans, Alpine, Riflemen) | INFANTRY |
| 8, 12, 13, 14 (Fanatics, Marines, Paratroopers, Mech. Inf.) | MCHNGUNS |
| 23 Catapult | CATAPULT |
| 24, 25, 26 (Cannon, Artillery, Howitzer) | FIRE---, and gun MEDGUN |
| 22 Armor | nothing at the start; gun MEDGUN |
| all others | SWORDFGT |

**Gun**: this sound plays with each explosion drawn on either unit during the fight
(`0x5400a0`), that is each time its damage crosses a step of 10 (5 when both units have fewer than
30 hit points). Without a gun the explosions are silent.

The section `@ATTACKS` has **nothing to do with sounds**. No file of the installation has it; it
is ToTPP's number of attacks a turn (section 6).

### The end (`0x54401c..0x544185`, *run*)

| Who falls | File |
|---|---|
| an air unit that attacked, or defended outside a city; not a missile | DIVCRASH; type 30 and up JETCRASH |
| any other, if the attacker has a gun (above) | LARGEXPL |
| any other | nothing |

There is no sound for winning and none for a ship that sinks in battle beyond LARGEXPL.

A nuclear explosion (`0x540726`) plays NUKEXPLO if the local player sees the tile.

## 6. Events, options, ToTPP

**`PLAYWAVEFILE`** (`0x4d1818`): the file named, in the folders 1–3 of section 3; it needs Sound
Effects on. It uses the name as it stands: no `.wav` is added. A missing file is silent. It plays
whatever the local player can see. The family's folder matters: Midgard's `Shortking.wav` lies only in `Fantasy/Sound`.

**`PLAYCDTRACK`** (`0x4d19d7`): track 2 to 14, and only with the game's own disc in the drive (14 tracks).
It cuts off the track that plays, even if it is the same one; afterwards the music goes on by lot. It needs Music on.

**Options** (`@GAMEOPTIONS`, `0x4bb535`): Sound Effects (`0x60763a`, bit `0x10`) and Music (bit `0x08`). There is
no option by kind of sound and no volume.

### Music (`0x45aa97`, `0x45a8ae`)

| When | Track |
|---|---|
| in the background, one after the other | by lot from 4 to 14, never the same twice running. The lot is the rules' generator `rand()` (`0x5b11d0`); ours must not be |
| a civ is destroyed (`DESTROYED`), and the scene of the archaeologists after one's own end | 2, at once |
| "We love the king" day begins in a city of the local player, message on | 3, if it does not play already |
| Hall of fame | 3 |
| Credits | 13 |
| Menu *Pick Music* | the one picked, line + 2 |

Tracks 2 to 14: Funeral March, Ode to Joy, Crusade, Alien, Mongol Horde, The Apocalypse, Jurassic Jungle, New World,
Tolkien, Mars Expedition, Jules Verne, They're Here, The Dome.

The installation has no music files, only the disc has.

### What ToTPP 0.18.4 changes (*static*, `TOTPP.dll`)

| Patch in `TOTPP.ini` | What it does |
|---|---|
| `[DirectShowAudio]` (on in the owner's installation), `0x1001a35e` | The seven calls that play a file (table, unit, event) go to Windows' DirectShow: **any format Windows can read**, any rate, 16 bits. The limit of five sounds no longer holds for them. Looped sounds and the fanfare still use the old mixer (`0x1001a680`). Folders, names and options stay the same. Key `DisableMenuLoop=1` silences the menu music |
| `[DirectShowMusic]` (off there), `0x1001574e` | The tracks are files in `<installation>\Music\`: `Funeral March.mp3`, `Ode to Joy.mp3`, ... (the names above + `.mp3`). No disc is needed. The background lot is 4 to 14 from ToTPP's own generator, and may repeat |
| `[Units]` | `@SOUNDS` may have as many lines as there are unit types (`0x1001fccc`) |
| `[AttacksPerTurn]` | reads `@ATTACKS`: attacks a turn by unit type, no sound |

Lua:

- `civ.playSound(name)` (`0x1000b8f6`) runs the routine of `PLAYWAVEFILE`: same folders, same option.
- `civ.playMusic(number)` (`0x1000b80d`) runs that of `PLAYCDTRACK`. `civ.playMusic(name)` plays an absolute path, or
  `<scenario>\Music\name`, then `<installation>\Music\name`; the patch `[DirectShowMusic]` must be on.
- `civ.scen.onSelectMusic` is asked before each track (`docs/refs/totpp-api-zerobrane.lua`).

There is no volume anywhere.

## 7. Menus

| Event | File | Evidence |
|---|---|---|
| Start menu | MENULOOP, looped | `0x419e44`, `0x419659` |
| A choice confirmed in the dialogs before a game | MENUOK | 60 or so calls, `0x4120e2..0x56ee5d` |
| The menus are left for the game | MENULOOP stops, MENUEND | `0x412969` |
| Network games: "our turn to move" | NEWONDER | `0x475668`, `0x563f9b`, `0x5651fb` |

The boxes *during* a game have no sound of their own.

## 8. The files

334 WAV files in the installation; all are uncompressed PCM at **22050 Hz**.

| Format | Files |
|---|---|
| 8 bits, mono | 266 |
| 8 bits, stereo | 66 |
| 16 bits, mono | 1 (`Scenario/Roman Civil Wars/Sound`) |
| empty, 0 bytes | 1 (`Scenario/ToT_Constantine/Sound/Nukexplo.wav`) |

The original takes 22050 Hz and 8 bits only and opens a box "This Sound format is not supported"
otherwise (`0x5935cd`, `0x593213`); for us, play what can be read and be silent for the rest. Readers must skip foreign chunks (`smpl`, `cue `,
`plst`, `alia`, `mark`, `DISP`) and accept garbage after the end of the `RIFF` body (4 files).

## 9. Unknown or assumed

- **Nobody heard it.** Sections 4 and 7 rest on reading: the conditions in front of a call were not run.
- REVOLT, BUY and the other numbers without a file: assumed silent on purpose.
- GUILLOTN (`0x4f3cf9`): nothing in the program calls that routine directly. LETTER: no call found.
- The network client repeats some of these sounds when a message arrives (`0x4f0c32`, `0x4683f8`); not worked out.
- When a sound of a computer's turn comes relative to its animation: not measured.
- A mistake we may keep out: with a missing file named in `@SOUNDS` the original is silent. Falling back to the
  built-in choice would be friendlier, but it is not what the original does.

## 10. What ToTEngine plays

Both clients, since #322. Code: `crates/totui/src/sounds.rs` (the files), `client/sound.rs` (what is heard),
`client/speaker.rs` (desktop), `play.js` (browser). The owner has listened to sound and music, 2026-12-28: "Both are good";
loudness, amount and timing stay as they are. Checked besides are the names against `docs/evidence/sounds.json` (the attacks of all 80 types of the three families, each with and without `@SOUNDS`,
against land and air), what the desktop mixer writes with SDL's disk driver, and what the browser's Web Audio is told to
begin.

As above: a step, a step that a zone of control or closed terrain forbids, the last unit moved, a city founded, taken or
lost, wonders of any civ, improvements, disorder, a new government, sale, purchase, renaming, caravans, the envoys' missions,
fuel, a trireme lost, the attack by the attacker's type, who falls, `PLAYWAVEFILE` and `civ.playSound`. An advance, a unit that is
finished and "We love the king" day are silent, as in the original.

Ours, not the original's:

- The gun is heard twice in a fight, after 0.3 and 0.75 seconds, and the end after 1.2: these clients draw no explosions.
- At most four new sounds a second, one at the fastest speed of a watched game, the weightiest first; three of the scenario's
  own besides. A watched game lets hear what is in the picture, and nothing while it jumps to a turn or to the end.
- The enemies' steps are silent in a person's own game, where they are not drawn.
- The sum of what sounds is kept below the full loudness: the desktop mixer turns it down at 0.95, the browser has a compressor
  and a curve after it.
- The attack is looked up in the Rules in force: some scenarios exchange them, and `@SOUNDS` with them, during the game.
- A volume, a test sound of two notes made by the client, and Shift+S for on and off (Game > Game Options; kept for both clients).
- The folder that lends to a scenario's versions comes after the scenario's own.

Also audiences (the civ's fanfare, its drums until the audience ends, answers by their tone, each once, whether the herald is
busy or not), partisans, LARGEXPL 1.2 seconds after the Manhattan Project's NEWONDER, a second sale in a turn, a city that the unit
cannot take, the city window's pages.

Before a game: the start menu's loop, a choice confirmed, and its end when the game begins, from the folder that is entered. Shift+S
silences it like all else. In the browser it begins with the first key or click. An attack by a unit that cannot is refused with a
sound too.

Not there: the throne room, which these clients do not have; units expelled from a border; a sale that is never possible.

**Music** (`client/music.rs`): the background's lot of tracks 4 to 14, `PLAYCDTRACK`, `civ.playMusic`, track 2 when a civ is destroyed,
3 when "We love the king" day begins in a city. Files: the scenario's `Music`, then the installation's, by ToTPP's names. The lot is
the client's own. `onSelectMusic` is asked of a second machine for the scripts, on a copy of the board that is thrown away; tests
hold that a game that was asked and its twin that was not are the same to the last word. That machine knows the files of the
scripts and its own past, not what the game's machine has come to. The desktop client decodes with `nanomp3` (MIT or Apache-2.0),
all 46 files of Warring States without an error. The last screen of a person's game has the hall of fame's track 3. Game > Pick
Music lists those of the 13 tracks whose files are there. There are no credits with a track here.

Videos (`PLAYAVIFILE`) need a decoder of the disc's old AVI formats.
