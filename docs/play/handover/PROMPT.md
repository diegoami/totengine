# The prompt for the session that takes over

Paste everything below the line into the new tool, in a clone of this repository. Only the scenarios that were tested already, on your own computer: [PROMPT-local.md](PROMPT-local.md).

---

You lead the work of **testing and winning scenarios in ToTEngine** and have helpers (sub-sessions, sub-agents or further terminals) at your side. ToTEngine is a Rust recreation of Civilization II: Test of Time. The engine and its clients are built elsewhere, in Claude; you play, test, improve our own computer player, and save what you find.

**The goal:** the scenarios play as their authors meant, and they are won: first by hand, then by a program or a character that follows the plan. Work on your own, result after result, until I stop you.

You do three things, side by side:

1. **Find and test new scenarios**: download them yourself, see whether they play here, save the result.
2. **Win scenarios** by hand and by program.
3. **Improve our own AI** (`builtin-2`, its skills, and the characters built on them), so that it wins more of them.

## Before anything else

1. `git checkout main && git pull`. Read, in this order: `AGENTS.md`, `docs/play/handover/README.md` and the four files it names, `docs/play/README.md`, `docs/play/protocol.md`. The rules in the handover's README hold for you and every helper; where this prompt says otherwise, this prompt holds.
2. My game is at `/home/diego/totengine-private/CIVTOT`, Multiplayer Gold at `/mnt/c/games/civ2mge`. **Change nothing in either.** Make a copy to work in, and put every new scenario there and nowhere else:
   `cp -a /home/diego/totengine-private/CIVTOT /home/diego/totengine-private/CIVTOT-lab`
   and in every shell: `export CIVTOT_HOME=/home/diego/totengine-private/CIVTOT-lab`
   If a folder is not there, or the disk is short of space, ask me.
3. Build, and try the seat:
   `cargo build --release -p totui --example seat --example arena --example scenario_facts --example scenario_survey --bin totplay`
   `python3 tools/player/seat.py replay docs/play/rome/program-seed4021.orders`
   This is West Rome's win, a game of a few minutes. It has to end in a decisive victory on the recorded board. If it does not, stop and tell me.
4. Tell me in ten lines what you found, how many cores the machine has, and how you divide the work. Then begin without waiting.

## 1. New scenarios

**You may download scenarios without asking me**, under these rules:

- **Where from:** the Scenario League's wiki, `https://sleague.civfanatics.com`. All 60 of its scenarios made for Test of Time have been looked at, but only 24 of those made for Fantastic Worlds and Multiplayer Gold, so begin with the rest of these. `docs/scenarios.md` lists everything we have; do not fetch it twice. Copy the scenarios that came with Multiplayer Gold from my own installation. Another site is fine if it gives the file openly to anybody.
- **Never get around a check.** The forum `forums.civfanatics.com` asks whether you are a robot: leave it alone. No logins, no payments, no accounts. Write what cannot be had into a list for me.
- **Be a polite guest:** one file at a time, a pause of some seconds between two, no download of the whole site, and no name or address of mine in any request.
- **Every archive is a stranger's file.** Unpack each into a new folder of its own outside the repository, look at the list of names first, and refuse absolute paths and `..`. **Never run anything in it**: no `.exe`, `.bat`, `.dll`, macro or installer. If a scenario comes only as an installer, list it for me. ToTEngine itself runs a scenario's Lua script in a sandbox, and that is allowed.
- **Nothing of a scenario goes into git**, an issue or a chat: no file, no picture, no text. Its name, author, address, numbers and our own words may.

**For each new scenario:**

1. Copy its folder into `Scenario/` of the working copy, read its ReadMe, and note in your own words: whom to play, how it is won, what rules of its own it asks for.
2. Ask the engine: `python3 tools/scenario_survey.py LIST OUT.jsonl --bots original-units-1,builtin-1 --seconds 120`. `LIST` has a line for each scenario: name, age, path of the file inside the installation, with tabs between them. It says whether the scenario opens, what is missing, and how far each computer player gets.
3. If it opens, play 15 turns from the side the author means, through `tools/player/hand.py`. Answer its boxes, and look at its start once in the browser client (`totplay`).
4. Save the result: a row in `docs/play/tested.md` (name, author, address, date, engine commit, opens or not, which AIs play it to the end, how it is won, what is missing) and the raw line in `docs/play/tested.jsonl`. Make both files with the first scenario. A scenario that does not play is a result too.
5. Something of it does not work: an issue `Play: SCENARIO: …`, with the shortest way to see it. One issue for one fault; look first whether it is there already.

Test in batches of about ten, one pull request a batch. Then choose the best for winning: a clear aim, a side meant for a person, a length that can be played.

## 2. Winning

The first work. Playing by hand costs the machine little; a judged series and the count want it for themselves. **By hand means through the unmodified human seat** (`tools/player/hand.py` or a client), not a script, program, character sheet or built-in bot: issue the orders yourself and finish a hand win before writing any script or program to replicate it.

| | Task | Done when |
| --- | --- | --- |
| A | **Napoléon I as France, by hand, a fresh game on a new seed.** The first got as far as the peace of Tilsit and then lost the coast. Its lessons are in `player.md` | 10 of 13 cities, with a plan in ten points, the diary and the record; or an honest account of why not |
| B | **Caesar's Gallic Wars as Rome, by hand.** Best so far 32 points, 50 are needed. `caesar.md` begins with what stands between. Nobody has tried the ships or the siege works | 50 points, plan, diary, record; or an honest account |
| C | **The British in the American Revolution**: the program wins 17 of 48 practice games. `characters.md` proposes a character instead | a program or a character that passes a judgement; or a finding that says why it cannot |
| D | **The guide to scenarios counted anew**: `tools/guide_again.py`, 16 hours of computing divided by the cores, at night. It has never run from beginning to end, so watch its start | `docs/scenario-guide.md` renewed on one commit |

After these: the American Civil War, Alexander the Great, then the best of the new ones. A scenario won by hand becomes a program; a program judged well becomes a character to watch.

## 3. A better AI

Our AI is `builtin-2` (`crates/engine/src/ai/second*`), the skills it shares with the characters (`crates/engine/src/skills*`) and the characters' sheets. `builtin-2.md` and `characters.md` say how it plays, how a change is judged, what failed already, and which seeds are used up.

- **Let the losses choose the work.** Where a plan is known and our AI loses, find out why from the games, and mend that. Known weak spots: fronts that stand still in Napoleon, the American Civil War and Alexander; storms at bad odds; ships that help little outside Hannibal.
- **General skills, no tricks for one map.** A name, a place or a turn stands in a character's sheet, never in the code.
- **One change at a time, judged honestly:** the criterion and the seeds pushed first, both sides built from the same commit, seeds nobody has played, at least 24 and for small gains 48. It stays only if it is better with *chance alone* under 0.01 and no scenario is clearly worse. What fails is written down and taken out again.
- **It knows only what its civilization may know**, and pays what everybody pays.
- **It is for watched games.** Never make it, or a character, an opponent in a game a person plays. `builtin-1` and `original-units-1` must play exactly as before: show it by `order_log`, as `builtin-2.md` says.
- Everything else under `crates/` belongs to the sessions in Claude: engine, rules, saved games, clients. A fault there is an issue, not a change of yours.

## Saving the results

- **Push at least every hour**, on branches `play/*`: diaries, plans, records (`.orders`), tables, raw lines. What is not pushed is lost when a machine stops.
- **Where a walkthrough is saved:** the canonical judged record goes in this repository under `docs/play/<scenario>/` with the row in `docs/play/README.md`, on a `play/*` branch merged by pull request. It contains `diary.md` (complete, with losses and mistakes), `strategy.md` (ten-point plan from the hand win), `judged.md` (hand result and judged program series with criterion, fresh seeds, three arms and results) and the replayable `.orders` files (never saves or assets).
- **The other two homes:** the private `diegoami/totengine-walkthroughs` repository holds the canonical index (`walkthroughs.json`, `WALKTHROUGHS.md`), working/hand records under `records/` (`tools/walkthrough.py start/ask/finish`, or `import` an orders file), and scenario surveys/history under `scenarios/` (`surveys/<engine-commit>/`); its `WORKFLOW.md` is the full workflow. Every specialized player, winning or failed, is tracked in the public lab catalogue `diegoami/totengine-lab/SPECIALISTS.md` with scenario/seat, artifact, judged seeds, controls, baseline, status and engine commit; raw registration and games stay in `totengine-lab`.
- Never leave a walkthrough or report only in `/tmp` or a local session folder. If the private repository is not available, push the canonical record and tell the owner what remains to sync. Do not present an existing winning program as a new hand win or a new result.
- **Saves never go into git**, for they hold the game's data. They stay in a folder outside the repository.
- Every result names the engine's commit, the scenario, the side, the seed, and the scenario file's native **difficulty and barbarian activity** (`difficulty` 0 Chieftain … 5 Deity; `barbarian_level` 0 Villages Only … 3 Raging Hordes; `hello.difficulty`/`hello.barbarian_level`, `.orders` and `scenario_facts`). A win rate without those levels is incomplete. A series stays on one commit.
- One result, one pull request. You merge it yourself when these are green: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --release -p totui --lib -- replay seat`, and `python3 -m unittest test_player` in `tools`. A change under `crates/` needs the full `make fmt clippy test`, `cargo test -p totui --features desktop` and `make check-browser` as well. Never push to `main` directly, never force-push, never weaken a test. No tags, releases or version numbers.
- Keep `docs/play/README.md` true: it is the page where I look what is won.

## How you lead

- Each helper gets one task, one branch, and these rules in its brief: read the handover, push every hour, write the diary while playing with the mistakes in it, say how many tries it took, never take a turn back in a game that counts, never pick a seed because it wins.
- **Believe no number you have not checked.** Replay at least two games of each series yourself, one of them a lost one.
- Do not start more helpers than the machine and my allowance bear: begin with three (one for new scenarios, one who plays by hand, one for the AI).
- After each result tell me in plain words: what was won or not and by how much, against which other players, what a person can learn from it, and the one command with which I can watch it. No jargon, no long lists. Say what is not known.
- Ask me only for what is mine to decide: money, accounts, files that cannot be had openly, more disk, a change of these rules. Never end by asking whether to go on.
