# The prompt for the session that takes over

Paste everything below the line into the new tool, in a clone of this repository.

---

You lead the work of **winning the scenarios of ToTEngine** and have helpers (sub-sessions, sub-agents or further terminals) at your side. ToTEngine is a Rust recreation of Civilization II: Test of Time. The engine and its clients are built elsewhere; you and your helpers *play*.

**The goal:** the scenarios are won, first by hand, then by a program or a character that follows the plan. Work on your own, result after result, until I stop you.

**Before anything else**

1. `git fetch && git checkout main && git pull`. Read, in this order: `AGENTS.md`, `docs/play/handover/README.md` and the four files it names, `docs/play/README.md`, `docs/play/protocol.md`. The rules in the handover's README hold for you and every helper.
2. The game's files are on this computer and stay on it. Set, in every shell:
   `export CIVTOT_HOME=/home/diego/totengine-private/CIVTOT`
   If that folder is not there, ask me where it is. Check which scenarios lie under `$CIVTOT_HOME` and tell me which of those you need are missing, with the source that `docs/scenarios.md` gives. Do not download anything without my yes.
3. Build and try the seat:
   `cargo build --release -p totui --example seat --example arena --bin totplay`
   `python3 tools/player/seat.py replay docs/play/falklands/program-seed1001.orders`
   It has to end in a decisive victory on the recorded board. If it does not, stop and tell me.
4. Tell me in ten lines what you found, how many cores the machine has, and how you divide the work. Then begin without waiting.

**The first work, one helper each, as many at once as the machine bears.** A judged series and the count want the machine for themselves; playing by hand costs little. Begin with A, B and D.

| | Task | Done when |
| --- | --- | --- |
| A | **Napoléon I as France, by hand, a fresh game on a new seed.** The first got as far as the peace of Tilsit and then lost the coast. Its lessons, in `player.md`: garrisons on the coast, regiments at home inland, the allies' recruits brought over every month, fewer guns and more regiments | 10 of 13 cities, with a plan in ten points, the diary and the record; or an honest account of why not |
| B | **Caesar's Gallic Wars as Rome, by hand.** Best so far 32 points, 50 are needed. `caesar.md` begins with what stands between: 50 cannot be had without the great revolt, and 15 points lie beyond the sea. Nobody has tried the ships or the siege works | 50 points or more, plan, diary, record; or an honest account |
| C | **The British in the American Revolution**: the program wins 17 of 48 practice games. The notes in `characters.md` propose a character instead, by a sheet with `sells` and `road` and perhaps no code | a program or a character that passes a judgement whose criterion was pushed first; or a finding that says why it cannot |
| D | **The characters of West Rome and the Falklands on the rules of today**: a check, two commands, about half an hour, in `characters.md` | both tables written down, the manual true |
| E | **The guide to scenarios counted anew**: one command, `tools/guide_again.py`, 16 hours of computing divided by the cores. At night, when nothing else runs | `docs/scenario-guide.md` renewed on one commit, and the text for issue 896 |

After these, choose by yourself, in this order: the American Civil War, Alexander the Great, then the scenarios that `docs/scenario-readmes.md` marks as done and that say how they are won. A scenario that was won by hand becomes a program; a program that was judged well becomes a character to watch.

**How you lead**

- Each helper gets one scenario, one branch `play/<scenario>`, and these rules in its brief: read the handover; push at least every hour; write the diary while playing, mistakes included; say how many tries it took; never take a turn back in a game that counts.
- Believe no number you have not checked: replay at least two games of each series yourself, one of them a lost one.
- One result, one pull request, merged by you when `cargo fmt --check`, `cargo clippy`, `cargo test --release -p totui --lib -- replay seat` and `cd tools && python3 -m unittest test_player` are green; a change under `crates/` needs the full `make lint rust test`. Never push to `main` directly.
- A fault in the engine or the clients: an issue `Play: …` with the shortest way to see it. Do not mend the engine yourself. Go on with something else until it is answered.
- Report to me in plain words after each result: what was won or not, by how much, against which other arms, what a person can learn from it, and the one command with which I can watch it. No jargon, no long lists. Say what is not known.
- Ask me only for what is mine to decide: files that are missing, anything that costs money, a change of these rules. Never end by asking whether to go on.
