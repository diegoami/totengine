# The spaceship: plan

What the original does, read in `civ2.bak` (*static* throughout; each slice checks its part *natively* before it is built on), and in which slices ToTEngine gets it.

## What the original does

**The state** is 20 bytes of each civilization's block (`+0xafe..0xb12`, the same in a save): flags (1 a ship is begun, 2 launched, 8 kept, 16 kept), the year of arrival, the year of launch, the colonists, and six counts: structurals, two components, three modules. El Aurens begins with three and three components of the Entente.

**The parts** are the rows 36 to 38 of `@IMPROVE`. At most 39 structurals, 8 of each component, 4 of each module (`0x5dd418`), by weights of 1, 4 and 16. A person picks which component or module it is; a computer adds the one it has fewer of (`0x552c3e`). Too many: the shields go back, with a message.

**Who may build them**: the space race has to be on (`0x55376f`: the scenario's option 0x80 is off, and Apollo stands or a person knows Space Flight), and one has not launched yet. For the computers more (`0x5537c9`): not on the lowest level, not once the game is over; a person has launched, or one that knows Space Flight has parts worth at least as much.

**The ship's figures** (`0x5519b3`): parts count only as far as structurals carry them (`0x5515d0`; a computer's ship carries one of each module at most). Life support against habitation, solar panels against both, and propulsion against fuel give percentages; the chance of success is their product, less a tenth for each point of a flight beyond 15 years. The flight's length is the mass times the paradigm of `@COSMIC`, divided by the thrust. With Fusion Power at the time of building the paradigm is three quarters.

**The launch** (`0x551eb9`): the ship is under way, the first launch's turn is kept (`0x60764c`), everybody is told, and each computer with a ship that would come later breaks with the one who launched, by level. A computer launches (`0x552c3e`) when its ship is whole and good for 40 in a hundred, or would arrive before a person's, or is good for more than 75, or somebody is about to overtake it.

**The capital falls** (`0x53c765` to `0x487d82`): a ship under way returns, one in building is destroyed; the state is cleared. A new tribe begins without one.

**The arrival**: `0x4702fc` asks each turn whether the year has come (`0x487d2b`). Then the game ends (`0x4740f9`), unless a scenario's `ALPHACENTAURIARRIVAL` has fired (`0x5748d0`: by civilization, and by size, the lesser of habitation and life support): then its actions run and the game goes on.

**The score** (`0x486be8`): colonists times the chance times the scenario's number; if the flag 16 is set it stands in the place of the citizens' part.

**Not read yet**: where the chance of success is thrown, what sets the flag 16, and who is told what of others' ships. ToTPP changes none of it: its library only gives scripts `civ.spaceship`, `onCentauriArrival` and `scoreCentauri`.

## Slices

1. **State and figures.** The words read from saves and scenarios, `spaceship.rs` with the figures, the limits, who may build, the loss of the capital, the new tribe. Native vectors for each routine. Nothing plays otherwise.
2. **A person builds and launches.** Correction 4294967296, asked by every new game in which the race is not switched off. The parts in the production list, the choice of the part, the launch, the treaties after it.
3. **Arrival.** The end of the game, the event and its actions, the score's part. El Aurens, The Lost Colony, Necrociv and Midgard can be finished then.
4. **The computers.** The original's AI builds and launches: its chooser is ported with these answers held shut (`production/inputs.rs`), so they are opened, with its launch and its fear of a race. The built-in bots do not build a ship at first.
5. **What a player sees**, in both clients: the parts and the question which one, a page "Spaceship" with the figures and the launch, others' ships, the messages, the ending. With the design session.

## What a saved game needs

Two new words among the played inputs, as `cross` and `transporter` were: `ship-part` (which component or module) and `launch-ship`. Everything else follows from the file and what was played. Older games have no ship, as they went.
