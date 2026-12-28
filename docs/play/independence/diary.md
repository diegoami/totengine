# The American Revolution, the British: how I learned it

Played by hand through the player's seat: `Scenario/INDEPEND/independ.scn`, seed 41, all other seats the original's computer player. **No turn was
taken back.** What is asked: 24 of 34 points for a marginal victory, 31 for a decisive one, 78 turns. The British start with 6.

**One thing I knew that a player would not:** before the first turn I had printed part of the scenario's events file, and so knew the dates of
some reinforcements and that taking New York brings the Americans new Continentals. The rest I saw as the seat sees it.

| Turn | Points | What happened, and what I learned |
| ---: | ---: | --- |
| 1 | 6 | The fleet shoots the two guns outside New York. The army lands in threes: a beaten stack dies as one here. A warship is lost against Charlestown: some ports have batteries the odds do not know. |
| 2 | 9 | The Continentals run against my Hessians at night. Two guns wear Washington down, a Hessian finishes him: **New York**. |
| 3 | 12 | **Charlestown** stands empty after two attacks; the Hessian walks in. |
| 6 | 13 | Hartford. |
| 8 | 14 | Savannah. **Springfield burns:** each beaten defender costs a town without walls one citizen, conquest one more. A town needs two citizens more than it has defenders. |
| 12, 13 | 18 | Albany, and **Boston** with four veteran guns and two warships. |
| 15 | 19 | Newport. |
| 21 | 22 | **Philadelphia**, for eleven units. The last Continental, with one point of strength left, falls to a war party of 10 shields. |
| 28 | 23 | Wilmington from the sea. |
| 29 | 23 | Dragoons ride down a camp of four before York. **One warship sinks four French warships on one square.** |
| 35 | **24** | Cornwallis beats off four attacks in one night, and **York** falls the next morning. The line of the marginal victory. |
| 37, 41, 46 | 27 | Manchester, Baltimore, Wyoming Valley: towns that had been too small had grown. |
| 54 | 26 | Savannah lost to a gun and the French. |
| 56 | 28 | Yorktown and **Richmond** on the same day. |
| 58 | 27 | **Wilmington lost and burned.** From here 31 points could no longer be reached unless a tiny town grew. |
| 58, 60 | 27 | Two transports with six guns and a Regular sunk on the way south. |
| 62 | 28 | Hillsboro by the road from Richmond. |
| 78 | **28** | **Marginal Victory**, 28 of the 32 points that were left (Springfield and Wilmington are gone). |

`hand-seed41.orders` holds all 3,646 orders. On commit `31b4e9b` `seat.py replay` ends on the recorded board (`f25af6f50162a01a`), and the viewer says
"The board is the recorded one, to the last unit". I looked at its end, from turn 75 on, not at every turn.

## What it cost me

1. **Three on one square, three dead**, four times. The best defender decides alone, so Cornwallis (defence 4, 30 strength) belongs on top.
2. **Ships sent by their destination alone.** One ran into a French transport, another stopped beside a French warship.
3. **Idle men again:** five in Albany until turn 32, seven guns in Halifax until turn 48.
4. **War parties are cheap but not free:** each costs its town a shield, and New York disbanded a gun because of them. A frigate shot six in Newport in one night.
5. **Selling the coastal batteries** brought 480 gold and later cost defenders at Savannah, Charlestown and Newport.

One game on one seed: it shows that it can be won, not how often.
