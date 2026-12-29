# Napoléon I by hand: the diary

`Scenario/Napoleon/Napoleon.scn`, version 1.3 of the author's files, France. The facts about the scenario are in [notes.md](notes.md).
**No game has been finished yet.** What follows is a learning game, in which going back is allowed (it has not been needed), up to turn 7.

## What wins a battle here

Chance to beat one Austrian line regiment (defence 5, 10 points, dug in), reckoned from the rules' tables by `skills.py`. On the board it held so far: on turn 2 all 13 shells at stacks in the open won. After that it was 3 of 7, and 0 of 3 against Archduke Charles. A star is a veteran.

| Attacker | in a town, regiment green | in a town, regiment veteran | in the open |
| --- | ---: | ---: | ---: |
| Régiment de Ligne * | 0 | 0 | 0.06 |
| Infanterie Légère * | 0.01 | 0 | 0.17 |
| Cuirassiers * | 0.02 | 0 | 0.98 |
| Lanciers * | 0.13 | 0.03 | 0.97 |
| Garde Impériale * | 0.77 | 0.22 | 1.00 |
| 6-pounder shell * | 0.51 | 0.19 | 0.87 |
| 8-pounder shell * (green 0.40) | 0.79 | 0.41 | 0.98 |
| 12-pounder shell * | 0.98 | 0.80 | 1.00 |

So before the first game I expect: **the infantry only holds and walks in; guns take the towns; cavalry kills what stands in the open; the Guard is for the last man in a town.** Walls do not count for
French infantry, the Guard and the shells (flag 64), but it helps the infantry nothing. "In the open" is grass, dug in.

## The learning game, seed 1, turns 1 to 7

| Turn | What happened |
| ---: | --- |
| 1, August 1805 | Sold a building in each town: 4,060 francs in one day, and the upkeep fell from 471 to 387. Taxes 7, luxuries 3. **Stuttgart, Frankfurt, Verona and Nürnberg taken on the first day**: one or two units in each, mostly militia. |
| 2 | Austria attacks with all it has, 17 times, and takes nothing; seven regiments of mine die in Verona and Stuttgart. Its men stand in the open afterwards: **15 of them shot and ridden down in one day.** |
| 3, October | **Ulm, Venezia, München.** Firenze lost, for I had left it empty. |
| 4, winter | Archduke Charles killed in the open. Firenze again, Trieste, Ratisbon. |
| 5 | Innsbruck. The march on Wien and Prag begins, too late. |
| 6, 7 | Winter: a march of four squares takes two months, and men outside a town lose a tenth to a third of their strength each month. The first Russians. Four regiments are gone on the march to Wien, probably into Russians they did not see. |

After seven months: 58 towns, 125 units, 18 lost by the scenario's own count, 3,179 francs after buying nine guns. Prag and Wien are not taken, so Austria makes no peace.

### What I learned

1. **Sell at once.** Schools, universities, banks, churches, theatres, and the fortifications of towns in the interior brought 4,060, 3,960 and 2,640 francs in the first three months; taxes less upkeep bring a few hundred a month. With taxes at 7
   and luxuries at 3 there was no lasting disorder at home.
2. **The money can only become guns in Paris, Toulouse and Lyon** (Cannon Foundry), and regiments in nine towns with a Recruitment Center. Order today, pay next month: an empty box costs 3,200 for a gun, Paris with
   its month's work 900.
3. **Strike on the first day.** From (77,63) the guns can still shoot at Stuttgart, from (79,57) at Frankfurt, from (82,80) at Verona. Whoever takes a town sleeps in it.
4. **Never leave a gun its last half march outside a town**, and no town empty, not even far behind.
5. **One battle costs one unit, in the open too, for both sides**: the scenario's Rules say `NoStackKills, 1` (looked up by the session that keeps the notes, after I had seen it on the board).
6. **Prag and Wien must fall before turn 4.** From Nürnberg to Prag it is five and a half marches in summer, from München to Wien six. By the notes Wien had two units and Prag three on turn 1; I did not see either
   town before turn 6, when Prag had two. So a part of the army should have marched there on turns 2 and 3. That is a plan, not yet tried.
7. A gap in the scenario's script: the finance minister builds sold Recruitment Centers, dockyards and constabularies again for half of what their sale brings. Selling them every month would make money from nothing.
   I do not use it. By the author's script it would be so in the original too (read, not tried there).

## The real game, seed 2: nothing taken back

Begun on 2026-12-28, stands at turn 51 of 120. It is **not finished and not won, and it is not on the way to a victory**: 5 of the 13 objective cities are French (Paris, Venezia, Hanover, Leipzig, Warszawa), 10 are needed.

| Turn | What happened |
| ---: | --- |
| 1, August 1805 | Stuttgart, Frankfurt, Verona, Nürnberg, without a loss. Light infantry against the militias; the Guard, with Napoléon on its square, against the regiment in Nürnberg. |
| 2 | Austria attacks 13 times and takes nothing. 17 of its units die in the open the same day; all 15 shells at them hit. The Emperor sets out for Prag. |
| 3 | Venezia and Ulm. Archduke Charles, alone in Ulm with a quarter of his strength, costs me eight units. |
| 4, winter | München. The first storm on Prag fails: four units lost, among them three of cavalry, the last at odds of 0.89. |
| 5, December | **Prag**, with the Guard and two regiments beside the Emperor. Trieste, Ratisbon, Innsbruck. |
| 6 | The Emperor marches from Prag, Soult from Ratisbon, on Wien. |
| 7, February 1806 | **Wien**: three shells from the Emperor's square, one regiment. |
| 8, March | **Austria makes peace** (Pressburg). Wien, Prag and Trieste must be left within a month. One regiment of the Guard could not get out of Prag and is lost; Kutusov beats the rearguard. |
| 9, April | Summer. 58 towns, 139 units, 3,805 francs. War with Russia and England; Prussia still at peace. |
| 10 to 12 | Prussia is still at peace, so the army waits at its border and heals. Lannes takes Napoli from the English with five shells. The Russians take Ratisbon, which I had covered too weakly. Plunder (200 shields) is disbanded in Lyon and pays half a gun. |
| 13, August 1806 | **Prussia attacks** and takes Köln, which stood empty; Nürnberg holds. Murat's corps takes Kassel the same day, Lannes' rearguard Taranto. The Emperor rides ahead of his guns and stands alone among five Prussian units; the guns shoot two batteries away and the infantry reaches him at the last moment. |
| 14 | Six attacks on his square fail. Soult is wounded and goes to France. Mainz lost and retaken. The Prussian army is shot in the open, and **Hanover** falls to three shells. |
| 15, 16 | On turn 15 all ten shells hit, before Leipzig and Hanover; on turn 16 four of ten at Leipzig and beside it. But every regiment on the Emperor's square dies, and after 44 lost units France's recruits are no longer veterans. |
| 17, December | Kutusov takes München, which I had left to one regiment of cavalry and two guns. **Leipzig**: Blücher is beaten by eight shells from the Emperor's square. Brunswick and Köln in the same month. |
| 18, January 1807 | The Russians take Ulm, which stood empty. 61 towns, 131 units, 404 francs. |
| 19, 20 | **Dresden**, Magdeburg and **Berlin**: guns beside the Emperor first, infantry in behind them. Hanover, left empty, is lost and retaken a month later. |
| 21 to 24 | Küstrin, Stettin, Hamburg, Posen, Lübeck. Denmark joins. München is left to Kutusov: twelve shells in two months bring him down to 22 of 40 points, and a month later he has 38 again. |
| 26, 27 | Thorn taken, lost and retaken. The British land at empty Calais and take Amiens. A command of mine that sends reserves forward had taken the men out of Flanders, and once out of Paris itself; I saw that in time. |
| 29, December 1807 | **Warszawa** by four shells. The Poles join. |
| 30, 31 | Münster and **Lublin**. |
| 32 to 34, May 1808 | Königsberg, three months, 14 shells. At the same time the British take Amsterdam, Bruxelles, Anvers and Liège. |
| 35, June | **Treaty of Tilsit: peace with Prussia and Russia.** 1,000 francs; Berlin, Stettin and Königsberg go back. Spain joins the Allies. Murat is beaten in Lübeck and goes to Napoli; Le Havre is lost. |
| 36, July | The army marches west. British troops hold nine towns in France, the Netherlands and Germany. 61 towns, 182 units, 344 francs. |
| 37, August 1808 | The worst month: 15 units lost. Infantry in the open beside British batteries dies. |
| 39 | Bordeaux falls, and regiments vanish in Posen, Köln, Warszawa and Amiens: **a fallen town takes all the units it supports with it.** |
| 40 | Liège, Calais and Bruxelles retaken. |
| 41, December | A helper command of mine, meant for the British, fired on Danzig and a Prussian village, although Prussia was at peace. For the rest of that month Prussia, Russia and Austria counted as enemies; the scenario restored the peace by itself. A mistake, not a plan, and nothing was gained by it. |
| 42 to 45, April 1809 | **Anvers**, four months and 36 shells, then **Amsterdam** the same day with two. |
| 46 | I find 44 units waiting on the second map. **24 of them cross at once.** They had come month by month since the beginning. |
| 48 | Davout falls for good, Lannes is wounded, Lyon and Amiens are lost; Tours is retaken. |
| 48 to 51, October | Amiens and Lyon retaken, Torino lost. 52 towns, 127 units, 280 francs. |

What it taught beyond the learning game:

1. **A leader's square is worth more than a second gun.** With Napoléon beside it a veteran line regiment beats a wounded or green one in a town about every second time. Each man has to be taken in hand (`pick`) first.
2. **Never throw men at a leader** (Charles: defence 5, 40 points). Leave him to the guns, or walk round him.
3. **The way from Nürnberg to Prag** goes over the hills (90,58) and (92,58). The road goes through Prussia, which the peace forbids, and the Prussian border posts have zones of control: go where one of your own stands.
4. **Plan the way out before the peace.** The treaty comes at the beginning of the month after the third town has fallen, and gives one month to leave.
5. **Prussia's war can be prepared.** It came on turn 13. From Nürnberg it is one and a half marches to Leipzig, from Frankfurt one to Kassel and three to Hanover. I did not strike first: the author's briefing forbids entering
   Prussia while peace lasts.
6. **The infantry must keep up with the guns.** In the five months from August to December I lost 30 units, many of them in the open around the Emperor. I had bought too many guns and too little to stand before them.
7. **An empty town is a lost town** (Firenze, Köln, Ulm), and a town with guns alone is nearly one (Ratisbon, München). My worst habit in this game.
8. **The peace of Tilsit returns only Berlin, Breslau, Königsberg and Stettin.** Hanover, Leipzig and Warszawa, which count for the victory, stay French. Danzig stays Prussian if it has not been taken before; I did not take it, and that may have been a mistake.
9. **The whole coast needs garrisons while the army is far away.** One regiment each in Calais, Amsterdam, Anvers and Le Havre is not enough: the British come with several batteries.
10. **Bring the allies over every month.** Their recruits stand on the second map until somebody presses `n` for them. Forgotten for almost four years, that was the biggest mistake of this game.
11. **Give regiments a home inland.** The ports recruit them and the ports fall first. A regiment standing in a safe town with shields to spare changes its home there with `h`.
12. **Do not sell what earns.** Income after costs fell from about 430 francs in July 1807 to about 270 in October 1809; that buys one or two regiments a month, and I lose more than that.

## Where the game stands, soberly

In June 1808 France had 65 towns and 164 units, in October 1809 it has 52 and 127. Nine towns were retaken in that time, and more were lost. The army wins nearly every battle it chooses and loses the places where it is not. Five more
objective cities are needed in 69 months: Madrid, Cadiz, Lisboa, London and one more. Without holding the coast none of them is in reach.

The mistakes that led here were made before turn 35: no garrisons on the coast, the allies forgotten, too many guns and too few regiments. They cannot be mended from here within the rule that nothing is taken back.

While looking for the reason why units vanished I opened the scenario's script, since I suspected a fault of the engine. I read the parts that remove units, and with them one passage a player would not know: when
the Confederation of the Rhine can fall apart. I have not used it.

**A small fault of the engine's news:** units that disappear with their home town, or by a script, are reported as "attacked" by an unnamed unit of the power whose turn it is (`crates/engine/src/human/dispatch.rs`, the last loop,
`kind: None`). Reproduction: this game, turns 37 and 39.

The record is `seed2-to-turn-51.orders`; replayed from the start it gives turn 51, 280 francs, 52 towns and 127 units again.
