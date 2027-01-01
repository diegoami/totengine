# Ancient Empires 3500 BC on Prince

The campaign is closed. Babylon has a verified uninterrupted Prince win. Six other seats have verified Prince openings and hand-played practice branches. Earlier uninterrupted attempts are already public for Assyria, Persia, Egypt, the Minoans and the Hittites. The original publication reports their outcomes and independently verifies only the Babylonian win. The six other current campaign seeds have no verified uninterrupted completion. [Earlier hand attempts](../ae3500-hand/diary.md)

Every result here uses **Prince (2) / Roving Bands (1)** and the matching side-specific scenario events. The practice seeds are fixed by seat. The six other players use `original-units-1`. The verified original objectives are Hattusas (73,15), Ur (142,76), Nineveh (113,35), Memphis (55,87), Ecbatana (146,44), Mycenae (8,32) and Knossos (22,48).

| Civilization | Seed | Verified board after the response | Status and report |
| --- | ---: | --- | --- |
| Hittites | 32101 | **2/7 at T273**, Hattusas and Nineveh | [Practice review](hittites.md) |
| Babylonians | 20030 | **5/7 at T352**, Hattusas, Ur, Nineveh, Memphis and Ecbatana | [Uninterrupted hand win](babylonians.md) |
| Assyrians | 32103 | **2/7 at T317**, Nineveh and Ecbatana | [Practice review](assyrians.md) |
| Egyptians | 32104 | **2/7 at T242**, Memphis and Knossos | [Practice review](egyptians.md) |
| Persians | 32105 | **1/7 at T352**, Ecbatana | [Practice review](persians.md) |
| Greeks | 32106 | **2/7 at T258**, Mycenae and Knossos | [Practice review](greeks.md) |
| Minoans | 32107 | **1/7 at T86**, Knossos | [Practice review](minoans.md) |

Hittites, Assyrians, Egyptians, Persians and Greeks finished below the practice target of four original capitals held simultaneously after a full opposing round. The scenario scores at T352 and accepts final player orders on T351. Five capitals at the deadline earn a marginal victory, and all seven earn a decisive victory. Minoan practice is included for review separately from the four-capital target.

## Reproduce the boards

Use the local Test of Time installation with the correct staged scenario folder and matching side-specific events. The file must be the Test of Time edition (`AE-3500B.SCN`, format version 50, 179,001 bytes). The Scenario League's `AE-3500B.scn` for older editions (version 40, 152,139 bytes) plays another game: most of these records stop on it partway. Each order file names its scenario path, seat, seed, opponent policy, rules corrections, difficulty, barbarians and engine commit. The staged copies use 2 and 1 at scenario header offsets 684 and 685, counted from zero. Keep the supplied original scenario files in the local installation. The existing opening report lists the side-specific event files and staging instructions. [Prince openings](../ae-openings/README.md)

Build `seat` at `ebcf3c06` for the six practice lines. From that engine checkout, give the replay program the absolute path to the relevant `.orders` file in this review branch. `resume` writes a local checkpoint for unfinished games. `replay` verifies a terminal board fingerprint when the order file carries one. Babylon uses `97b819a0` and its existing terminal record.

```sh
cargo build --release -p totui --example seat
export CIVTOT_HOME=/path/to/CIVTOT
python3 tools/player/seat.py resume /path/to/assyrians-ecbatana-full-ceasefire.orders /tmp/assyrians-t317.cth
python3 tools/player/seat.py replay /path/to/persians-siege-of-confirmed-nineveh.orders
```

The practice records reproduce with the same orders and visible-state digest in the campaign recorder. Its digests preserve the seat-visible snapshot or terminal result. The public exports include the hand orders and metadata, and the digest index identifies the verified boards. Every accepted gameplay order, including each end turn, was chosen and entered individually. Read-only advice informed the practice. The review uses sibling branches as matched comparisons. [Replay provenance](replays/provenance.json)

On 1 January 2027 all 33 records were replayed on a second computer with `seat` at `ebcf3c06`. Each reached the turn in the provenance list, and the boards held the capitals the reports name; the finished Persian game ended on its recorded board `4c1390bdf8c181af`. Babylon's win ended on `0c8fcf53b8b6a350` at `97b819a0`. The digests of the visible state were not recomputed.

## What to review

[What is missing, including the Babylon–Persia comparison](feedback.md).

Pick a side and a named replay, then identify the earliest decision you would change. Give individual orders or a precise replacement policy for city production, research, diplomacy or movement. Name the turn at which the change should have a measurable effect, its cost, and the opposing response that would falsify the hypothesis. Prioritize a repeatable route to a third and fourth capital while preserving the original city objects and the existing garrisons. The individual reports describe the failed comparisons and the information available at the time.

## Alternatives for the next campaign

All three scenarios opened on the installed engine at Prince with their original barbarian settings. The evidence comes from different kinds of play.

| Scenario and seat | Evidence |
| --- | --- |
| **Constantine, Western Dyarchy** | The strongest candidate for a fresh hand campaign. Its marginal threshold is 12 points. The existing original-AI line-up won 22 of 24 games in the scenario guide and 3 of 3 in the later pilot. These are computer results on their recorded builds. [Scenario guide](../../scenario-guide.md#constantine) |
| **Hannibal, Carthaginians** | The strongest candidate for a known human route. The published Emperor game completed all five parts at T74. The author’s scripted ending and the recorded hand route give concrete milestones. [Hand replay and diary](../hannibal/road-diary.md) |
| **Ancient Empires 1200 BC, Sea Peoples** | The closest thematic candidate. Sea Peoples won 24 of 24 in the mixed-policy guide, but nobody won in the all-original-AI line-up. The hand route against original opponents still needs a test. [Scenario guide](../../scenario-guide.md#bronze-age-ancient-empires-1200-bc) |
