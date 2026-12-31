# What later Civilization games added that is worth having here

Research, 2026-12-31. Nothing was built, started or compared on screen. "Today" rests on
[mission](../../mission.md), [screens](../../screens.md), [settings audit](../../settings-audit.md), the
[user guide](../../manual.md) and a few searches of the client code.

**How far the sources go.** Most web pages could not be opened from the research machine. The claims with a link
rest on a web search's summary of that page, not on a reading of it; only Unciv's change list was opened, in part.
Where a search drew on several patch notes and did not say which one holds a claim (Civilization VII), the link
is one of them. A **†** marks what comes from general knowledge of the games and was not checked. Which game had a feature *first*
is mostly †.

The panel with the odds of an attack (Civilization V) is being built already and is not counted below.
Players have warned that such a figure must be true: one forum thread reports Civ V's predicted damage
[not matching the result](https://forums.civfanatics.com/threads/dont-trust-the-likely-outcome-combat-predictor.564630),
and Civ IV players made a mod because the game [did not itemise the bonuses](https://forums.civfanatics.com/threads/pieceofminds-advanced-combat-odds.310415/).

## The fifteen best, in order

All fifteen leave the rules alone. The order is worth to a player of scenarios first, size of the work second.

1. **Warnings before it happens.** Which cities will starve, grow, stop at a size limit or fall into disorder at the
   next turn, which builds and research finish, whether the treasury runs out. Today the messages mostly tell it
   when it has happened. Scenarios give many cities at once, often with short time limits.
2. **Where a number comes from.** Rest the pointer on food, shields, trade, science, gold or a mood figure and see
   its parts, waste and corruption first. The city window does not show waste and corruption at all, which the
   original does.
3. **A list of all units, with search.** Every unit with its place, home city, moves, health and order; filter,
   sort, click to go there. A scenario starts you with an army that somebody else placed.
4. **Move a whole stack.** Select the units on a square, or some of them, and give one Go To. Each unit still walks
   by the ordinary rules. This removes the most clicks of anything here.
5. **Reach and danger on the map.** Shade where the chosen unit can get this turn, mark zones of control, and mark
   the squares that enemies *you can see* could attack. It helps to read ground that an author designed.
6. **Objectives on the map.** Mark the objective cities you know, with how many you hold, how many each result needs
   and the turns left. It serves the scenario itself; F9 has the counts but the map shows nothing.
7. **Yields on the map and before work is ordered.** A switch for food, shields and trade on every known square, and
   for a Settler: what this square gives now and after road, irrigation or mine.
8. **Production queue** ([#189](https://github.com/diegoami/totengine/issues/189)). Several items in a row for a
   city, with the turns of each, and lists that can be copied to other cities.
9. **Undo a move that told you nothing.** Take back a step only if it uncovered no square, met nobody, rolled no
   dice and set off no event. A wrong key press is otherwise final, and in a scenario it can lose the war.
10. **Rally point** ([#190](https://github.com/diegoami/totengine/issues/190)). New units of a city walk to a named
    place by themselves.
11. **Governor for a city's citizens.** One button that places the workers for most food, shields or trade, or
    "no disorder". It only makes the clicks you could make.
12. **Path to a research goal.** The advances drawn as a tree with the way to your goal and the turns to each. It
    matters where an author renamed the whole tree and nobody knows it by heart.
13. **War log and casualties over time.** Battles, cities taken and losses by turn and by civilization, from what
    you were told. The original's casualty timeline (Ctrl+D) is missing here.
14. **The end in pictures.** Graphs of the powers over the game and the map played back turn by turn, after the end.
15. **Colour is never the only sign.** A small shape or letter per civilization beside its colour, and a choice of
    colours. Scenarios can put many sides close together.

## The whole table

Worth: to a player of scenarios. Size: S, M, L. **Reveals?**: could it tell something the player may not know.

### A. Comfort and information, no change of rules

| Name | From (first or best) | What it does | Today | Worth | Size | Reveals? |
|---|---|---|---|---|---|---|
| Warnings before growth, famine, disorder | Civ IV with the BUG mod's [alerts and reminders](https://civilization.fandom.com/wiki/BUG_Mod_(Civ4)) (what each alert does †) | says beforehand what the next turn will do | city window: "Next Citizen: N turns", starvation risk (`city.rs`, `growth_text`); messages after the fact (screens.md, *Messages of the turn*) | high | M | own cities only |
| Growth and build turns at a glance | Civ IV [city bar](https://civilization.fandom.com/wiki/City_(Civ4)) | turns to grow and to finish, without opening the city | F1 has turns of the build, none of growth; the map shows size and name | high | S | own only |
| Where a number comes from | Civ IV †, Civ VII added [totals on the square's tooltip](https://support.civilization.com/hc/en-us/articles/41630356903443-Civilization-VII-Patch-Notes-May-27-2025) | breaks a figure into its parts | *Happy* panel has the steps; waste and corruption not shown (screens.md); optional map tooltips name ground, city, units | high | M | not for own figures; no breakdown of foreign cities |
| Unit list with search | Civ VII added a [unit list and map search](https://support.civilization.com/hc/en-us/articles/41630356903443-Civilization-VII-Patch-Notes-May-27-2025); Unciv's [sortable unit overview](https://raw.githubusercontent.com/yairm210/Unciv/refs/heads/master/changelog.md) | finds any unit and goes to it | F2 by unit type only; **A** opens a stack; units do not show in Find City | high | M | own units only |
| Move a stack | Civ III †, Call to Power's armies ([stacked combat](https://apolyton.net/forum/other-games/call-to-power-1/248508-ctp1-the-joy-of-combat)) | one order to many units | one unit at a time (guide, *Units*) | high | M | no; each unit must stop as it would alone |
| Reach and danger overlay | Civ V †, Civ VI's [lens mods](https://forums.civfanatics.com/threads/more-lenses.606150) | shades reach, zones and threatened squares | optional path preview with turns (`paths.rs`); zones are explained only when a step is refused | high | M | **yes** if unseen enemies count: use the seen ones only, and say it is a guess |
| Objectives on the map | Civ III Conquests' victory places † | marks what has to be taken or held | F9 has counts and thresholds; nothing on the map (not checked on screen) | high | S–M | **yes** for unexplored cities: mark known ones only |
| Yields on the map, improvement preview | Civ V's [yield switch](https://steamcommunity.com/app/289070/discussions/0/340412122401511004); district preview in Civ VI, [praised](https://www.pcgamer.com/14-tiny-things-that-drive-me-crazy-about-civ-6/) | shows what a square gives and would give | yields in the city's own squares only; tooltips have none | high | M | known squares only |
| Production queue, saved lists | Civ III †; [Civ IV keys](https://civfanatics.com/civ4/keyboard-shortcuts/); [Call to Power II saves lists](https://apolyton.net/forum/other-games/call-to-power-2/129432-ctp2-vs-civ-3-a-guide) | builds several things in turn | none; open as #189 | high | L (the engine must keep it) | no |
| Undo a move | [Old World](https://www.pcgamer.com/put-an-undo-button-in-every-strategy-game); Unciv ([asked for](https://github.com/yairm210/Unciv/issues/3591), later [added](https://github.com/yairm210/Unciv/blob/master/changelog.md), not after attacks) | takes back a harmless step | none; optional "confirm every move" | high | M | **yes** if a move that showed or met anything could be undone: forbid it |
| Rally point | [Civ IV](https://steamcommunity.com/sharedfiles/filedetails/?id=2313060416) | new units walk to a named place | Go To per unit; open as #190 | middle–high | M | no |
| Citizen governor | Civ III †; [Freeciv's](https://longturn.readthedocs.io/en/latest/Playing/cma.html) | places workers by a chosen aim | workers by hand, one click each | middle–high | M | no |
| Research tree with path | Civ IV † | shows the way to a goal | F6: goal, next advances; optional goal estimates | middle–high | M | no (the Civilopedia shows the tree anyway) |
| War log | Civ VI †; a wish against Alpha Centauri's [one-turn log](https://turnbasedlovers.com/review/sid-meiers-alpha-centauri-review/) | battles and losses by turn | event list and World > Messages; messages are not saved (guide, *Messages and help*) | middle | M | only what was told |
| Casualty timeline, end graphs, map replay | Civ III, IV †; [InfoAddict](https://forums.civfanatics.com/resources/info-addict.15725/) for Civ V | shows how the war went | own last screen; F11 and F9 are of the moment; watched games have no graphs | middle | L | only after the end; during play only what F11 gives |
| Colour-blind signs | general [guideline](https://gameaccessibilityguidelines.com/ensure-no-essential-information-is-conveyed-by-a-fixed-colour-alone/) | a second sign beside colour | one colour per civ (guide, *Who is who*) | middle (high for some) | S–M | no |
| Map notes | Civ IV signs †, Civ VI [pins](https://github.com/JamieNyanchi/CQUI_Community-Edition) | your own label on a square | none | middle | S–M | no |
| Idle and unfinished reminder | Civ V, VI next-turn button † | lists what still waits before the turn ends | "Always wait at end of turn"; units are offered one by one | middle | S | no |
| Message jumps and grouping | Civ V bundles † | one line for many like events, click to go | event list with click to the place: **there** | low | S | no |
| Resource and supply overlay | Civ V strategic view ([overlays](https://apolyton.net/forum/civilization-v/civilization-v-general/240922-strategic-view)) | marks resources or who trades what | F5 second page; city *Info* | low–middle | S–M | known squares and cities only |
| Trade planner | Civ VI [better trade screen mod](https://forums.civfanatics.com/resources/better-trade-screen.25406/) | what each destination would pay | the pay is seen on delivery; lists in city *Info* and F5 | low–middle | M | **yes**: a foreign city's demands may be unknown |
| Why a civ likes or dislikes you | [Civ IV](https://civilization.fandom.com/wiki/Diplomacy_(Civ4)) | lists the reasons | F3 gives the attitude word | low–middle | M | **yes**: hidden reasons; the original tells no such list |
| Auto-explore | Civ III †; Civ VII [added it after complaints](https://playday.one/2025/08/19/civ-7-patch-1-2-3-adds-auto-exploration-age-transition-improvements-and-a-lot-more/) | a unit uncovers the map by itself | none (**K** is for Settlers) | low–middle (many scenarios start mapped †) | S–M | no |
| Worker automation choices | Civ IV, V "keep old works" ([thread](https://forums.civfanatics.com/threads/workers-leave-old-improvments-forests-how-to-enable.383144/post-9664317)) | stops automation undoing your work | **K** runs the original's own AI (guide) | low–middle | M | no |
| Search and links in the Civilopedia | Civ V, VI † | find a word, jump between entries | by category, no pictures (screens.md) | low–middle | S | no |

### B. Optional rules for new games

Every one of these changes what a scenario's author balanced. **Recommendation: none of them as a player's
switch in a scenario.** Only the first two are worth a thought, for new ordinary games, or where an author asks
for it in the scenario's files.

| Name | From | What it does | Today | What it would do to scenarios | Verdict |
|---|---|---|---|---|---|
| Retreat of fast units | Civ III ([how players read it](https://forums.civfanatics.com/threads/how-do-retreats-work.100878)) | a beaten fast unit may escape | none | cavalry and tanks worth more; fewer kills, slower conquests, events tied to losses fire later | worth a thought, author's choice only |
| Stack limit | a middle way players propose ([thread](https://forums.civfanatics.com/threads/why-not-both-stacks-and-1upt-lessons-from-other-games.608240)) | at most N units on a square | none | opening armies may already break it; narrow fronts change | worth a thought, new ordinary games only |
| One unit per square | Civ V | ends stacks | none | breaks placed armies; [players are split](https://forums.civfanatics.com/threads/1-unit-per-hex-poll.389254/page-11) | refuse |
| Ranged attack | Civ V, Call to Power | hits without being hit | none | every unit's figures were set without it | refuse |
| Culture and borders | Civ III, [much praised](https://gamefaqs.gamespot.com/pc/922165-sid-meiers-civilization-iii-complete/reviews/28370) | cities claim land | none | changes where armies may walk; no scenario has culture | refuse |
| Great people, promotions to choose, religion, governors, ages | Civ IV to VII | new ways to grow and fight | none | outside the author's Rules and events | refuse |

**Borders drawn on the map** would be comfort, not a rule, if drawn from who holds a square. The engine knows a
tile owner (`airdrop.rs`, `tile_owner`), but whether that means "land of" anyone as a player would read it was not
checked. It should be checked before anybody promises it. Unseen squares and newer changes under fog must not show.

### C. For authors and watchers

| Name | From | What it does | Today | Worth | Size | Reveals? |
|---|---|---|---|---|---|---|
| Event inspector | ToTEngine's own need; Civ's [live tuner](https://modiki.civfanatics.com/index.php/Civ5_Useful_Programs) is the nearest | which events fired, which wait and on what | messages from events; a box when a script fails | high for authors | M | **yes**: spoils a scenario; authors and watchers only |
| Look at and change a running test game | Civ V, VI FireTuner ([use](https://forums.civfanatics.com/threads/what-is-fire-tuner.623811)) | set gold, units, turn and try an event | none (no cheat menu) | high for authors | L | yes, on purpose; mark such games |
| Map and unit editor | Civ IV WorldBuilder | builds the scenario | none; mission's workbench | high for authors | L | authors only |
| Graphs and a timeline to scrub in watching | Info graphs as in [InfoAddict](https://forums.civfanatics.com/resources/info-addict.15725/) | shows who is winning and jumps to a turn | jump to turn (**G**), next thing that matters (**N**), no graphs, back means replaying | high for watchers | M–L | watched games see all anyway |
| Many seeds, one table | ours, not theirs | how often each side wins | headless runs are a mission target | high for authors | M | no |

## What players praised and disliked

| Game | Praised | Disliked | Lesson for us |
|---|---|---|---|
| Civ III | [culture and borders, strategic resources](https://gamefaqs.gamespot.com/pc/922165-sid-meiers-civilization-iii-complete/reviews/28370) | [corruption; long, dull late turns](https://academickids.com/encyclopedia/index.php/Civilization_III) | cut late-game clicking (stacks, queues, governor) |
| Civ IV, BUG | a [streamlined interface](https://chicagomaroon.com/?p=4191), [city work from the map](https://www.gamespot.com/reviews/civilization-iv-review/1900-6136659/); BUG adds information [without changing rules](https://civ4bug.sourceforge.net/) | [a click or two too many](https://worthplaying.com/article/2006/1/13/reviews/30208); [pushy advisor boxes](https://forums.civfanatics.com/threads/stop-advisor-popups.676826) | BUG is the model: each addition can be switched off |
| Civ V | [an interface that stays out of the way](https://www.escapistmagazine.com/review-civilization-v/) | [weak AI](https://en.m.wikipedia.org/wiki/Civilization_V); [floods of notifications](https://forums.civfanatics.com/threads/notifications-discussion.688671/) | group notices; a warning must be rare enough to be read |
| Civ VI | [the bonus shown before you place](https://www.pcgamer.com/14-tiny-things-that-drive-me-crazy-about-civ-6/) | [information hidden or missing](https://www.pcworld.com/article/410798/civilization-vi-review-learning-from-some-but-not-all-of-historys-mistakes.html); [lenses that paint over the map, pin clutter](https://forums.civfanatics.com/threads/more-lenses.606150); a queue that [swaps instead of moving](https://forums.civfanatics.com/threads/my-immediate-ui-wishlist.694771/page-3) | thin overlays; show it where the decision is made |
| Civ VII | critics [found it accessible](https://www.windowscentral.com/gaming/civilization-7-review-roundup) | [the interface and the age changes](https://www.notebookcheck.net/Civilization-VII-s-rough-launch-sparks-backlash-developers-pledge-improvements.958568.0.html); [thin tooltips, no auto-explore at launch](https://www.thegamer.com/civilization-7-is-streamlined-but-not-simplistic/) | never ship a screen with less than the original says |
| Alpha Centauri | [easy to learn, much automation](https://www.mobygames.com/game/4/sid-meiers-alpha-centauri/user-review/2512236/) | [useful functions hidden](https://escapistmagazine.com/good-old-reviews-sid-meiers-alpha-centauri); [late micromanagement](https://www.justgamesretro.com/?p=8434) | a feature needs a visible button and a key |
| Call to Power | [stacked armies](https://apolyton.net/forum/civilization-iv/civilization-iv-general/120045-stacked-vs-single-unit-combat-the-battle-continues?p=3679757), saved build lists | stacks [called unrealistic and open to swarming](https://apolyton.net/forum/civilization-iv/civilization-iv-general/137265-%7Bthe-list%7D-combat) | take the handling, not the combat rules |
| Freeciv | [city report](https://tecfa.unige.ch/guides/games/freeciv/manual/client-4.html), [governor](https://longturn.readthedocs.io/en/latest/Manuals/Game/city-dialog.html) | the governor [heeds one city only](https://longturn.readthedocs.io/en/latest/Playing/cma.html); no interface review found | say what an automation will not consider |
| Unciv | [runs on weak machines, mods](https://yairm210.itch.io/unciv/comments?after=0) | a few comments dislike its look ([same page](https://yairm210.itch.io/unciv/comments?after=0)) | little evidence either way |

Across the games: automation that [undoes the player's own work](https://forums.civfanatics.com/threads/automated-worker-problems.242197/)
is resented. Anything automatic here should say what it will do, stop when something happens, and be easy to take back.

## Links

Listed with each claim above. The main ones: [BUG mod](https://civilization.fandom.com/wiki/BUG_Mod_(Civ4)),
[Civ IV keys](https://civfanatics.com/civ4/keyboard-shortcuts/),
[Civ VII patch notes](https://support.civilization.com/hc/en-us/articles/41630356903443-Civilization-VII-Patch-Notes-May-27-2025),
[undo in strategy games](https://www.pcgamer.com/put-an-undo-button-in-every-strategy-game),
[Unciv change list](https://github.com/yairm210/Unciv/blob/master/changelog.md),
[Freeciv21 manual](https://longturn.readthedocs.io/en/latest/),
[Call to Power II manual](https://cdn.akamai.steamstatic.com/steam/apps/572050/manuals/Call_to_Power_2_Manual.pdf) (not opened).

## Noticed on the way

The guide says under *Saving and loading* that there is no autosave; Game Options has "Autosave each turn" and
`client/autosave.rs` does it. The guide's sentence looks out of date. Not changed here.
