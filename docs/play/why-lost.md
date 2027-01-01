# Why the standard AI does not win: the page of facts

Before one plays a scenario, or writes a player for it, one wants to know where the standard AI loses or leaves points. This tells it from whole games
that the AI plays by itself:

```sh
cargo build --release -p totui --example whole_game
export CIVTOT_HOME=/path/to/CIVTOT
python3 tools/player/why_lost.py "Scenario/Roman Civil Wars/RomCivWars.SCN" 1 1-6 --keep /tmp/games
```

The words are the scenario (in the installation), the side's number and the seeds. `--keep DIR` keeps the games, so that the next look, at another side too, takes
no time; a game takes from half a minute to two. They hold names of the installation: keep that folder outside the repository. `--lineup` takes
other players, as the arena does. The game of a seed is the one that the arena plays and that "Watch" shows, so a turn of the page can be looked at.

| Part of the page | What to read from it |
| --- | --- |
| How they ended | points at the end, how many were missing, and the best moment. A best that was enough means: win early, then hold |
| By turn | whether points are lost at once, slowly or in one blow; soldiers that stand idle; gold that nobody spends |
| Objectives that were ours and were lost | when, to whom, and how many land units were in it the turn before. 0 or 1 means it was not held at all |
| Objectives that are somebody else's | how far from the nearest city of ours at the start, whether there is a treaty, whether we ever attacked it, and how well it is held |
| Where soldiers stood | who could go elsewhere |
| Trouble at home | towns in disorder and starving, soldiers gone without a battle (with their home town, or disbanded for want of shields), attacks at bad odds |
| War and peace | which treaty was broken, and when |
| What stands out | the shortest summary, for the first tweak |
| Try | the [common fixes](common-fixes.md) for what was measured, by name; each can be tried at once with `try_fixes.py` |

What it does not know: which units could reach a place (a distance crosses the sea as it does land), and why the AI did something. It looks at the
whole board, which no side sees: a player program must find things out by what its own seat sees.

Where another side's objectives decide for everybody, the page says so; one's own points do not decide then.
