# The list of events in a person's own game

Owner, 2026-12-27: in a person's own game too a list of events at the right is better than boxes that must be clicked away where nothing is asked. It stands in place of the Messages column.

What was missing: against `builtin-1` a person was told nothing of the others' moves. In Fall of Rome the West Romans lost three cities in one turn and the column said "No messages yet".

- **`engine::human::Seen`** (`human/seen.rs`): the fights and the cities that changed hands which the seat saw while others moved, for every policy, by the comparison a watched game uses (`Sight`). What the civ does not see is not in it (`a_fight_out_of_sight_is_not_seen`). Not in a checkpoint; made again when one is replayed; reaches no rule and no random number.
- What the original tells stays `Dispatch` in the words of `totui::tidings`. A fight comes from the sight, everything else from the dispatch; for a fallen city the original's sentence stands, with the plundered gold.
- The barbarians' move after a refused ransom is now watched like their others: the city that falls then is told, as a dispatch as well.
- **`client::watch::own`** puts them into the list of `client::watch::list`, when the others have done with moving or wait for an answer. At most 30 entries of the others' a turn, those that weigh most; growth of cities is one entry.
- The list stands on every stage, 300 wide, 268 on a narrow one; **View > Hide the list of events** (`Enhancements::hide_events`, saved) brings the boxes and the old column back.
- Checks: `docs/evidence/mutations/own-list.json` (`-p totui --lib`, filter `own_list`, with `CIVTOT_HOME`) and `seen.json` (filter `human::seen`).

## Registry texts

### `CHANGELOG.md` (Unreleased)

- **The list of events in your own game**: what your civilization saw and heard while the others moved, against either computer player, with the scenario's messages and your cities' news, every name in its owner's colour; a click goes there. Boxes open only where something is asked.
