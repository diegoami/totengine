# Row 23, second part: InCapital, and what the installed event files still lack

Goes on from [row23.md](row23.md), whose registry texts are applied separately. Labels as there; *file* = counted in the installed files by `tools/event_inventory.py`.

## InCapital needs no valid location (#873)

The original puts an InCapital unit into the owner's first Palace city whether or not a location is valid (*native probe*, `tools/create_unit_check.py`; a ship only if that city is coastal). The engine now does the same, and `native_create_unit_vectors` replays all 3,010 cases without an exception. This replaces "Left open" under #873 in row23.md.

**A checkpoint of a scenario that met this case in an older build may no longer replay.** InCapital stands in the events of Fantasy (8), Midgard (7) and the Roman Civil Wars (17). Ordinary and generated games have no events.

## Inventory

Eleven event files, ten of them different (`FallRome` stands twice). Warring States has none; it uses Lua.

**Triggers and actions the engine lacks, by use:**

| Uses | Word | Where | What it needs |
| --- | --- | --- | --- |
| 20 | action TRANSPORT | Scifi 20 | several maps: **left** |
| 19 | trigger ALPHACENTAURIARRIVAL | ExtendedOriginal 11, Fantasy 4, Midgard 4 | a spaceship: **left** |
| 19 | trigger BRIBEUNIT | Midgard 15, Fantasy 2, Roman Civil Wars 2 | bribing units; the engine has every priced mission of the Diplomat but this one |
| 16 | action NEGOTIATOR | Roman Civil Wars 12, ExtendedOriginal 2, Scifi 2 | nothing new: it sets and clears the masks of NEGOTIATION |
| 9 | trigger CITYPRODUCTION | Scifi 6, Midgard 2, Fantasy 1 | nothing new |
| 9 | action MODIFYREPUTATION | Fantasy 7, Midgard 2 | nothing new |
| 7 | action BESTOWIMPROVEMENT | Fantasy 7 | the original's rating of cities |
| 4 | action ENABLETECHNOLOGY | Scifi 2, ExtendedOriginal 1, Midgard 1 | the technology groups by civ |
| 2 | FLAG where a trigger should stand | Midgard 2 | what the original's parser makes of it is open |
| 1 | trigger CITYDESTROYED | Midgard 1 | nothing new |

**MOVEUNIT, DESTROYACIVILIZATION and ENDGAMEOVERRIDE are used by no installed file**, although the queue names MOVEUNIT.

**Options the engine reads past without a word.** These are worse than a missing trigger: the event fires where it should not, and the preflight does not say so.

| Uses | Option | Where |
| --- | --- | --- |
| 35 | UNITKILLED with `Defender Only` | Roman Civil Wars 28, Scifi 6, Fantasy 1 |
| 8 | CITYTAKEN with `UnitType=Spy` | Midgard 8 |
| 2 | UNITKILLED with a map other than 0 | Midgard 2: several maps |

Several maps also stand behind 536 locations of CREATEUNIT (Fantasy 230, Scifi 120, ExtendedOriginal 100, Midgard 86) and 11 CHANGETERRAIN.

**Which files are ever asked.** The engine plays events in scenario sessions only. Scifi and ExtendedOriginal have an event file but no scenario or save in the installation, so a port for them alone changes nothing that can be played here. That leaves the Roman Civil Wars and Midgard, and Fantasy through its saves.

**NEGOTIATOR has become urgent.** Since #870 the engine keeps the prohibitions of the Roman Civil Wars, which bar the Gauls and four other leaders from talking. The scenario lifts and restores that with NEGOTIATOR, which does nothing yet. So a prohibition the scenario would lift stays for good.

**Proposed order** (use, weighed by what can be played):

1. `Defender Only` and `UnitType=Spy`, because they fire wrongly today.
2. NEGOTIATOR.
3. CITYPRODUCTION, MODIFYREPUTATION, CITYDESTROYED, and FLAG as a trigger.
4. BESTOWIMPROVEMENT, ENABLETECHNOLOGY.
5. BRIBEUNIT last, although it has more uses: it needs the mission itself, a slice of its own.

Left and named: TRANSPORT, ALPHACENTAURIARRIVAL, locations, terrain changes and kills on other maps, and events in games that are no scenario.

## Registry texts

## `docs/evidence/README.md`

In the CREATEUNIT text of row23.md, end the sentence after "Replayed by `native_create_unit_vectors`": the count of 56 cases is gone. Add:

> ### What the installed event files ask for (row 23)
>
> [`event-inventory.json`](event-inventory.json) counts triggers, actions and options of each installed `Events.txt` and lists what the engine lacks.
>
> ```sh
> CIVTOT_HOME=/path/to/CIVTOT python3 tools/event_inventory.py --report docs/evidence/event-inventory.json
> ```

## `docs/evidence/mutations/README.md`

`create-unit.json` now has 20 entries, not 17.

## `CHANGELOG.md` (Unreleased)

- A scenario's `InCapital` units arrive in the capital even when none of the listed places will do, as in the original. A saved scenario game that met this case may no longer load.

## `Makefile` (`py_compile` list)

`tools/event_inventory.py`

## `docs/scenario-engine-baseline.json`

Stale after this part: `crates/engine/src/effects.rs`.
