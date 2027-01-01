# rome.py for the new order of cities, and for neighbours who mind our troops

- **CHANGELOG (Programs):** The West Roman program wins again: 21 of 24 fresh games in today's new games, where the old one wins 14. It keeps its soldiers off its
  neighbours' land, sends somebody into cities that stand empty with enemies beside them, and plays its last twenty turns anew: every envoy marches
  to a point that he can still reach, all prices are asked first, and friends are paid double, which is no war.
- **STATUS:** `docs/play/rome/judged.md`. Seeds 27301 to 27324 and 27401 to 27424 are used.
- **Found on the way:** the city order was hardly to blame. Since correction 2^41 (civs speak of troops near their cities) the old program won 30 of 48 games, without
  it 45. That is the original's rule; the program left an army beside a Frankish city after the peace.
- **Pinned files changed:** none of the engine's. `tools/player/purse.py` has one more factor, `daring`, 1 for all other programs.
