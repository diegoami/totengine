# Napoléon I, 1805 to 1815: notes for a player

By tootall, for the Test of Time Patch Project of TheNamelessOne; version 1.3 of the files (`Scenario/Napoleon/Napoleon.scn`).
Nobody has won it here yet. Played as France against the original's AI, with the player's round first as in the original:

| How | Seeds | Paris falls on turn |
|---|---|---|
| Without an order | 1 | 20 |
| The whole army forward into Bavaria and Italy, no thought for money | 1, 2, 3 | 26, 23, 23 |
| The cities held (below), the allies left on their map | 1, 2, 3 | not by 46, 33, 30 |
| The cities held, the allies fetched over | 1, 2, 3 | 40, 27, not by 46 |

So the opening can be lived through, and holding alone does not win: 8 to 13 of the 48 cities are left after 45 turns. Three games
each are too few to say what the allies are worth.

**Holding the cities**: taxes 7, luxuries 3 from the first turn (it begins with 4 and 2, and spends the treasure in nine turns);
Régiments de Ligne built everywhere; no army stands in the open overnight; whatever steps beside a city is shot at from it (`k`), then
attacked if that is likely to win. The army that marches out on turn 1 meets the
whole Austrian one before Ulm and Verona, and its stacks are beaten there one after another.

## How it is won and lost

* 11 of the 13 objective cities: a decisive victory at once.
* Paris taken, or Napoléon killed a second time: the end.
* Austria makes peace when Wien, Prag and Venezia are French at the beginning of a turn. Prussia comes in between turns 10 and 15,
  and makes peace, Russia with it, for Berlin, Dresden, Königsberg, Lublin, Magdeburg, Münster, Thorn and Warszawa.
* For the seas: 20 British ships sunk for fewer than 10 of one's own, before January 1808 (turn 30).

## The first morning

Asked for by a player before the first game. What the others have was seen by sitting in their seats on turn 1; a French player does
not see it.

* **The calendar**: 120 turns of a month each, turn 1 is August 1805. Winter comes with turn 4 (November), summer with turn 9 (April);
  Prussia between May and October 1806 (turns 10 to 15); January 1808 is turn 30; the last month is July 1815.
* **France**: 48 cities (8 of them the allies' on the second map, which only bring money), 109 land units, 4 ships. By corps: Napoléon
  with 11 units at (74,62) before Strasbourg, Soult with 9 at (69,61) before Metz, Davout with 6 in Mainz, Lannes with 10 in Milano; 7 more
  in Strasbourg, 5 each in Metz and Firenze. Paris has two Gendarmes.
* **Money**: 1,740 francs. With the taxes as they stand the treasure falls by 160 to 250 a month, with 7 for taxes and 3 for
  luxuries it rose by 27 in the first. Each ship costs 3 to 12 francs a month. **Selling** one building a town each
  month (schools, banks, churches, forts of the interior) has brought 4,060, 3,960 and 2,640 francs in the first three.
* **Austria** (650 francs, 64 units) stands with 11 units in Ulm, 12 in Venezia, 5 in Innsbruck, 3 in Prag and at most 2 in any other city:
  Wien too, and Verona and München. An army of 12 is five Line Infantry, two Light, three guns and two of cavalry. So France has more
  men there, and Wien has two units; what stops it is the garrisons of Ulm and Venezia, dug in; line, light infantry and
  the Guard ignore walls. A French player has taken Stuttgart, Frankfurt, Verona and Nürnberg on turn 1 and the rest of southern
  Germany by turn 5: the towns behind the front hold one or two units each on turns 1 to 3, so speed counts more than strength.
* **Russia** comes from Brest-Litovsky (12, with Kutusov) and Lublin (9). **Prussia** has a single unit in each city until it declares war.
* **The objective cities**: Paris (ours); Venezia (Austria); Hanover, Leipzig, Danzig, Warszawa (Prussia); Madrid, Cadiz (Spain, an ally at
  first); Moskva, Sankt-Peterburg (Russia); London, Lisboa (England); Istanbul (Ottomans). One point each; 11 are a decisive victory, 10
  a marginal one, 7 a marginal defeat, 6 a decisive one.
* **A shell** is a unit of attack 3 (6 pounder) or 4 (8 pounder), more beside a marshal, and is spent by its one shot. The gun pays one move
  for each, so an 8 pounder that has not marched shoots twice a month and horse artillery three times; a gun without movement cannot
  shoot. Shells won 245 of 326 shots at stacks in the open, but only about one in four at Ulm behind its walls.
  Before Ulm no gun shoots on turn 1, because `(80,66)` is a river bed; from `(77,63)` at Stuttgart, `(79,57)` at Frankfurt and `(82,80)`
  at Verona they do.
* **Stacks**: one battle costs one unit, in the open as in a city, for both sides. The scenario switches the death of whole stacks
  off (`NoStackKills` in its Rules), so a big stack in the open is safer than in other games.
* **Boxes and keys**: no key ever has to be pressed. Every box of the script is a question, and the game waits for the answer; `seat.py` gives the
  default, the first choice, if the program says nothing. The boxes about files and programs want nothing else.

## What one has to know

* **`k` does most.** With a gun in hand that still has movement it makes a shell for 3 to 9 francs, which is then the unit in hand and hits a square beside
  it. Napoléon in Paris gets money and research by it, or two regiments; Davout, Lannes and Soult raise one in Strasbourg or
  Toulouse, Murat in Hanover.
* **`1` to `6`, `F3` and `Backspace`** are the author's boards: losses, blockade, what each ally and each war asks for, tips.
* **Money goes fast**: shells, the navy, 15 francs a month for each enemy ship in the blockade zones, and what a lost city takes
  along. 1,740 francs were gone in five turns of buying.
* **Winter** is from November to March: roads two steps instead of three, slower ships, and units outside a city lose health, the weak
  ones their lives. Have the army in cities by turn 4.
* **The rules change by themselves.** The box that asks to save, leave and run a program can be closed; the next message says
  that it is done.
* **The allies' recruits** come on the second map (European Powers). They walk one square a turn along their track towards their
  city, and from the square just before it (Transit Point) they go over with `n`, ten turns after they came: Danes to
  København, others likewise. So do fallen marshals, Napoléon, guards and Hussars who come back (to Paris). Nobody goes
  over while an enemy holds the city there. All French on foot or horse can use these squares, but no Gendarmes.
* That map has its own terrain by the same numbers: what is a mountain on the first is a road there. A program asks
  `Seat.ground`.
* **From 44 lost units on** new regiments are no veterans any more; from 100 on the infantry no longer passes zones of control.
* **Taken cities are in disorder**; it needs troops in them, or luxuries.

## Traps in the scenario itself

* Cities that a treaty gives back are given back a turn later. Whoever stands in them is lost, and a captured Prussian gun left in
  Berlin stops the script for that turn, with everything else it would have done (`events.lua:5982`). Lead all units out.
* When an ally is lost, his city on the second map starves: the script turns its fields into sea.
* Seven of its eight sounds are not in the author's archive, so it is silent there: `FUNERAL`, `Gendarmes`, `IntroductorySong`,
  `Marseillaise 1`, `MilitaryFANFARE_1`, `RuleBritannia`, `Spring`.

## Where ToTEngine is not as the original yet

* Out of a city no unit goes to the other map.

A program plays by `tools/player/seat.py`; `key`, `pick` and `cross` in [the protocol](../protocol.md) are for scenarios like this one.
