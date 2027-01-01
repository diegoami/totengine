# Generated-world campaigns

This command's generated-world scope remains as documented below. The broader
[mission](mission.md) adds headless scenario parameter experiments under
[#184](https://github.com/diegoami/totengine/issues/184), dependent on admitted
scenario support [#183](https://github.com/diegoami/totengine/issues/183), with
observation/recording through #185/#186. A campaign checkpoint is an existing
foundation, not a claim that these scenario/recording packages are implemented.

`totctl campaign` boots an engine-designed surface world directly from a
seed and Rules. It uses no reference save. The v0.10 `builtin-1` opponent
drives every civilization; `--policy ai-v1` selects the legacy policy. `--policy original-units-1` (experimental, #117)
plays by the original's rules: units, cities, purchases, governments, rates and research.

```sh
cargo run -p totctl -- campaign "$CIVTOT_HOME/Original/Rules.txt" \
  --seed 7 --turns 100 --checkpoint /tmp/campaign.ctc --log /tmp/campaign.log
# Resume for another 50 rounds, with the same Rules:
cargo run -p totctl -- campaign "$CIVTOT_HOME/Original/Rules.txt" \
  --resume /tmp/campaign.ctc --turns 50 --checkpoint /tmp/campaign-150.ctc
# Asset-free authored test rules also work:
cargo run -p totctl -- campaign crates/engine/tests/fixtures/campaign-rules.txt \
  --policy ai-v1 --seed 7 --turns 100
```

Options: `--seed` (sets world and gameplay seeds), `--width`, `--height`,
`--land-percent`, `--civs` (2–7), `--difficulty` (0–5), `--turns`,
`--checkpoint`, `--log`, `--stream`, `--policy ai-v1|builtin-1`, and `--resume`. Resume uses its recorded setup and
rejects setup overrides. Outputs refuse to overwrite an existing file.
New-game choices (#567), each optional: `--barbarians 0..3`; `--tribes on|off`
gives every civilization a tribe; `--tribe 0..20` puts that leader in the
civilization slot of its `@LEADERS` colour, with `--female on|off`, `--city-style 0..3`
`--leader-name NAME`, `--people NAME`, `--adjective NAME` (at most 23 characters each)
and `--titles A,B,C,D,E,F,G`, the leader's titles under the seven governments, an empty one as in the rules; `--opponents L,-,L`, the leaders of the other
civilizations by their slots, `-` for one by lot; `--land-form`, `--climate`,
`--temperature` and `--age`, each `-1`, `0` or `1`; `--bloodlust on`, a game without the space race; `--start-turn 21` or `41`, the accelerated startup. Any choice gives a version 2
setup line; without one the setup, world and log are those of version 1.
`--stream OUT` writes an [observer stream v1](browser-observer.md#stream-v1)
NDJSON file: one frame for the state this invocation starts from, then one per
completed round (all fog views plus the full-state spectator view). On resume
the first frame is the restored state and carries no events. Capturing frames
never changes the run: stdout, checkpoint and log are identical with or without
it. `--record OUT.totrec [--record-every K]` writes a verifiable
[recording bundle](recording-bundles.md), keeping a recoverable journal while the
run is in progress.
The default is an 80×50 logical world, 47% land, five AI civs, difficulty 2,
seed 1, and 100 rounds. Generator bounds are documented by `totctl worldgen`;
campaign setup can additionally reject excessive land/sea regions or a
placement that fails to yield distinct land starts. At most 30,000 rounds
are supported per campaign.

## Initialization policy v1

Terrain and rivers come from generator v2. Eight-neighbor connected land and
water components receive distinct region IDs (1–254); the original's region
assignment, which can associate coastal water with land, is not reproduced.
Water regions retain their tile count for sea-arrival admission. The start
sampler receives each land region's plains/grassland count as its +2 input.
Fertility is the original's own pass over that map (`0x40328f`): 8–15 on plains
and grassland, from the city radius around the tile, and 0 on every other
terrain. Site bits start zero; foundings, worked tiles and captures write them
as in the original. The terrain itself and the regions are engine policy, and
original-generation or original-initialization parity is not claimed.

The decoded placement sampler chooses one unhomed, initially buildable
land settler per civ. Each civ starts in Despotism with zero treasury,
60% science, 40% tax and no cities or improvements. Then the original's rule
(`0x487ea9`) scores every start by its room, its rivals on the same landmass and
its rivers or grassland: for each point behind the best one a civ knows an
advance, and one more than three points behind has a second settler, which
counts for three. A person has the second settler on Deity in any case, and 50
gold on Chieftain. One advance counts as acquired from the start. Rules without
the tables of the original's research choice give no advances. Names are
engine labels unless tribes are chosen; either way each civ has one of the
leaders of its colour, whose traits the AI reads. Huts and hashed special resources are enabled; recurring
barbarian arrivals default to the zero activity level (`--barbarians`). RNG streams for
terrain, placement, tribes, gameplay and AI are separate. Power and landmass caches
are derived from the fresh world before play.

Only the standard surface terrain IDs and classic unit/advance capacities
are supported. Scenario events, authored scenario starts and multiplayer
setup are outside this command's scope. The built-in policy requires the classic
research/leader tables; the smaller authored campaign fixture supports AI v1.
See [decision 0007](decisions/0007-original-like-ai.md) for behavioral scope.

## Checkpoint contract

`.ctc` is a versioned **engine replay checkpoint**, not a native `.SAV`.
Format 1 retains AI v1. Format 2 records the explicit `builtin-1` policy;
unknown policies and policy overrides during resume are rejected.
It records initialization/generator versions, setup, engine package version,
Rules identity, the full order log and the final world fingerprint. Restore
rebuilds the initial world and AI players, replays the deterministic AI
prefix, and requires identical log/checkpoint bytes. This restores private
AI random state as well as the world's state, at a cost proportional to the
number of recorded rounds. Rules must be supplied again. Changed Rules,
unsupported versions, truncated/tampered transcripts and divergent state
are rejected. Checkpoints are reproducible for the same supported build;
cross-version compatibility is not promised.

`TurnLimit` means the requested rounds were consumed with multiple civs
remaining. `DateLimit` means the original's date limit (the year 2020) ended the
game first; no further round is played or counted. The other outcomes report one
or zero civilizations remaining. Those are observed conditions, not claims that the original's victory
rules have fired.

## Verification

The authored-rules 100-round golden contains the complete order transcript
and final fingerprint in `docs/evidence/generated-campaign-v1.ctc`.
Regular tests compare it byte for byte. The scheduled workflow runs both policies across 32 seeds
for 100 rounds each, comparing uninterrupted play against checkpoint restore
at round 37 plus 63 more rounds and independently replaying each order log.

```sh
cargo test -p engine --test generated_campaign
cargo test -p engine --test generated_campaign --release -- --include-ignored
cargo test -p totctl --test campaign
# Install-backed fresh-game test (uses Rules, never a save):
CIVTOT_HOME=/path/to/CIVTOT cargo test -p engine --test generated_campaign_install
```

The test Rules are authored by this project and have synthetic balance.
They are not a copy of original game data. Numeric trajectories using both
those Rules and the user's Original Rules are retained in `docs/evidence`.
