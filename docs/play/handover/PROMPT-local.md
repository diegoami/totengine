# The prompt for getting the tested scenarios onto one's own computer

Paste everything below the line into the tool, in a clone of this repository. One session is enough. The larger work, new scenarios, winning and a better AI, is [PROMPT.md](PROMPT.md); it can go on from the folder this one makes.

---

Get the scenarios that ToTEngine has already been tested with onto this computer, install them in a copy of my game, and check that each one starts and plays here as it did in the tests. ToTEngine is a Rust recreation of Civilization II: Test of Time; this folder is its source. Work through to the end by yourself.

## Before anything else

1. `git checkout main && git pull`. Read `docs/scenarios.md` (what there is and where each file goes) and "Installing the four scenarios" in `docs/play/handover/caesar.md` (four that need more than unpacking).
2. My game is at `/home/diego/totengine-private/CIVTOT`, Multiplayer Gold at `/mnt/c/games/civ2mge`. **Change nothing in either.** Work in a copy, unless it is there already:
   `cp -a /home/diego/totengine-private/CIVTOT /home/diego/totengine-private/CIVTOT-lab`
   and in every shell: `export CIVTOT_HOME=/home/diego/totengine-private/CIVTOT-lab`
   Look at the free disk space first. If a folder is missing, ask me.
3. Build: `cargo build --release -p totui --example scenario_survey --example seat --example arena --bin totplay`
   Then `python3 tools/player/seat.py replay docs/play/rome/program-seed4021.orders`: it has to end in a decisive victory after a few minutes. If it does not, stop and tell me.
4. You need `7z` with support for RAR (or `unar`) for 20 of the archives. If it is missing, tell me the one command that installs it; go on with the ZIP files meanwhile.

## 1. Download

The exact addresses are in the project: column `downloads` of `docs/lab/scenarios-by-age.tsv` (those made for Test of Time) and column `archive` of `docs/lab/older-scenarios.tsv` (the older ones). Together 99 files, about 210 MB, all on `sleague.civfanatics.com`; all of them answered on 2026-12-29.

- You may download these without asking me. One at a time, with a pause of some seconds, and none twice. Keep the archives in `/home/diego/totengine-private/downloads`.
- An address that no longer works: look on the scenario's wiki page, once. Otherwise put it on a list for me. Leave the forum `forums.civfanatics.com` alone: it asks whether you are a robot. No logins, no accounts.
- **Every archive is a stranger's file.** Unpack each into a new folder of its own under `downloads`, look at the names first, and refuse absolute paths and `..`. Never run anything in it: no `.exe`, `.bat`, `.dll` or installer.

## 2. Install, in the copy only

- **Scenario League:** each scenario into a folder of its own under `$CIVTOT_HOME/Scenario/`, the folder that holds its `.scn` with everything beside it. No two folders whose names differ only in capitals, and nothing written over what is already there. Where a scenario has several archives (updates, scripts, pictures), `caesar.md` or the wiki page says in which order.
- **Multiplayer Gold:** the scenarios that the second table of `docs/scenarios.md` names, copied from my own installation as it is described there. If some are missing in it, list them.
- Those that came with Test of Time are in the copy already. Say which of the first table are missing.

## 3. Check

1. Write the list: a line for each scenario with its name, its age and the path of the file inside the installation, with tabs between them. Then:
   `python3 tools/scenario_survey.py LIST OUT.jsonl --bots original-units-1,builtin-1 --seconds 60 --jobs N`
   with N the number of cores, less one. Four cores need about an hour for all; it goes on where it was stopped.
2. Compare each line with the earlier test (`docs/lab/scenarios-by-age.tsv`): does it open, are the civilizations, units, cities, maps and the last turn the same, do both computer players play it? How far a game comes in the time depends on the computer and is no difference. ToTEngine has learned much since that test, so something that plays now and did not then is good news and no fault.
3. Open five in the browser client, of different ages and one with a Lua script, and look whether map, units and texts are right.

## 4. What I get

- **A page for me**, `/home/diego/totengine-private/MY-SCENARIOS.md`: by age, each scenario with its author's side to play (`docs/scenario-readmes.md`), how it is won in a few words, and two commands ready to copy: one to play it, one to watch it. How the commands look: `docs/manual.md` and issue 905. Try three of each kind yourself.
- **The result for the project**, on the branch `play/local-check`: `docs/play/tested.md` with a row for each scenario (name, date, engine commit, opens or not, which computer players play it, what is missing) and the raw lines in `docs/play/tested.jsonl`. Names and numbers only: no file, picture or text of a scenario goes into git, an issue or a chat. Push it and open a pull request; merge it when GitHub's checks are green. Change nothing else in the project, and never push to `main` directly.
- **Scenario history and walkthrough workflow:** the private `diegoami/totengine-walkthroughs` repository keeps scenario management and survey history under `scenarios/` (dated reports under `scenarios/surveys/<engine-commit>/`, never only `/tmp`), the list of walkthrough records in `walkthroughs.json`/`WALKTHROUGHS.md`, working records in `records/`, and the full walkthrough workflow in `WORKFLOW.md`. If that repository is available in your session, update it too; if not, name in the report what still needs syncing.
- **A fault:** an issue `Play: SCENARIO: …` for each, with the shortest way to see it; look first whether it is there already.
- **A report in plain words:** how many were installed, how many play, which do not and why, what could not be had. Ten lines, no jargon.
