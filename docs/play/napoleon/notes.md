# Napoléon I, 1805 to 1815: notes for a player

By tootall, for the Test of Time Patch Project of TheNamelessOne; version 1.3 of the files (`Scenario/Napoleon/Napoleon.scn`).
Played here as France against the original's AI: one game lost with Paris on turn 22, and one of 45 turns without orders, in which
a copy of the script gave France the cities that the treaties ask for. Nobody has won it here yet.

## How it is won and lost

* 11 of the 13 objective cities: a decisive victory at once.
* Paris taken, or Napoléon killed a second time: the end.
* Austria makes peace when Wien, Prag and Venezia are French at the beginning of a turn. Prussia comes in between turns 10 and 15,
  and makes peace, Russia with it, for Berlin, Dresden, Königsberg, Lublin, Magdeburg, Münster, Thorn and Warszawa.
* For the seas: 20 British ships sunk for fewer than 10 of one's own, before January 1808 (turn 30).

## What one has to know

* **`k` does most.** With a gun in hand it makes a shell for 3 to 9 francs, which is then the unit in hand and hits a square beside
  it. Napoléon in Paris gets money and research by it, or two regiments; Davout, Lannes and Soult raise one in Strasbourg or
  Toulouse, Murat in Hanover.
* **`1` to `6`, `F3` and `Backspace`** are the author's boards: losses, blockade, what each ally and each war asks for, tips.
* **Money goes fast**: shells, the navy, 15 francs a month for each enemy ship in the blockade zones, and what a lost city takes
  along. 1,740 francs were gone in five turns of buying.
* **Winter** is from November to March: roads two steps instead of three, slower ships, and units outside a city lose health, the weak
  ones their lives. Have the army in cities by turn 4.
* **The rules change by themselves.** The box that asks to save, leave and run a program can be closed; the next message says
  that it is done.
* **The allies' recruits** come on the second map (European Powers). They walk one square a turn along their track to its end and go over with
  `n`: Danes to København, others likewise. So do fallen marshals, guards and Hussars who come back. All French on foot
  or horse can use these squares, but no Gendarmes.
* **From 44 lost units on** new regiments are no veterans any more; from 100 on the infantry no longer passes zones of control.
* **Taken cities are in disorder**; it needs troops in them, or luxuries.

## Traps in the scenario itself

* Cities that a treaty gives back are given back a turn later. Whoever stands in them is lost, and a captured Prussian gun left in
  Berlin stops the script for that turn, with everything else it would have done (`events.lua:5982`). Lead all units out.
* When an ally is lost, his city on the second map starves: the script turns its fields into sea.
* Seven of its eight sounds are not in the author's archive, so it is silent there: `FUNERAL`, `Gendarmes`, `IntroductorySong`,
  `Marseillaise 1`, `MilitaryFANFARE_1`, `RuleBritannia`, `Spring`.

## Where ToTEngine is not as the original yet

* The civs before France move once before her first turn: Austria attacks and takes some regiments. In the original the first
  round begins with the player.
* Out of a city no unit goes to the other map.

A program plays by `tools/player/seat.py`; `key`, `pick` and `cross` in [the protocol](../protocol.md) are for scenarios like this one.
