# Track status

Kept by the orchestrator. One row per track.

| Track | Session | Branch | Status | Merged SHA | Open issues |
|---|---|---|---|---|---|
| Population loss after city defense | Codex | `codex/824-city-population-after-combat` | native battle population changes and city removal ([PR 847](https://github.com/diegoami/totengine/pull/847)) | see PR | #824 |
| Missile attacks | Codex | `codex/823-missile-unit-strike` | detonation and interception on defended tiles ([PR 841](https://github.com/diegoami/totengine/pull/841)) | see PR | #823 |
| **OpenCiv2 wave (2026-12-24), briefs N to Q** | | | | | |
| wave-0 smoke | session_01DzM9LQbeMJLSHDiC3kWbyE (Sonnet) | - | done: OK (ToT fixtures restore in a child), archived | - | - |
| N slice 1 | session_01DzM9LRQQSqP3J8aUKMo3MX (Sonnet) | `claude/track-n1-preflight-text` | merged and registered ([PR 797](https://github.com/diegoami/totengine/pull/797)) | ddde95e3 | #799 (NOSCHISM); stale comments in `capital.rs`, `pillage.rs`, `treatymove.rs`, `capture.rs` (`fragments/N1.md`) |
| N slice 2 | session_01DzM9LQMz56nQShuzshRbvL (Opus) | `claude/track-n2-client-package` | merged and registered ([PR 801](https://github.com/diegoami/totengine/pull/801)); **owner acceptance open** on both clients | 6d18c037 | rest of #566, #561, #568, #610 |
| O | session_01DzM9LMFt8gZg3qQkdmw6EQ (Opus) | `claude/track-o-openciv2-adaptation` | merged and registered ([PR 798](https://github.com/diegoami/totengine/pull/798)); both kernels uncalled | b6196db7 | wiring: #23 (W05, needs a checkpoint field), track E (C06) |
| P | session_01DzM9LLw3J2E4GvqaRoXBsp (Opus) | `claude/track-p-edition-differential` | merged and registered ([PR 796](https://github.com/diegoami/totengine/pull/796)) | 15c54848, 3c09ba3c | #778, #779 (owner to judge); engine defects found: #803, #804 |
| Q | session_01DzM9LQk863Q3xTJ67QvcWk (Opus) | `claude/track-q-tot-specific` | merged and registered ([PR 802](https://github.com/diegoami/totengine/pull/802)); both kernels uncalled | f372e845 | #799 (wiring), #22, #183, #16 |
| R | session_01DzM9LPfwHLADVgyDJBimMq (Opus) | `claude/track-r-movement-costs` | merged and registered ([PR 805](https://github.com/diegoami/totengine/pull/805)); **owner acceptance open** on both clients | 5e12dc36 | #803 (Go To's search reads stale unit bits; three computer-only refusals; v0.30.0 saves) |
| E | session_01DzM9LQP3KV5HSsp3CYgvo7 (Opus) | `claude/track-e-wiring-design` | design merged ([PR 806](https://github.com/diegoami/totengine/pull/806), decision 0010); slices E1 to E12 not started | 63994449 | #117; owner choices in the record |
| E1 | session_01DzM9LR7BMncyC8stcNk6oi (Opus) | `claude/track-e1-unit-ai-campaign` | merged and registered ([PR 811](https://github.com/diegoami/totengine/pull/811)); headless only | 5de5a1ea | #117: garrisons never Fortified until the strategy pass is called |
| E1b | session_01DzM9LLrUD9ENYpZdnB7rY7 (Opus) | `claude/track-e1b-strategy-call` | merged and registered ([PR 817](https://github.com/diegoami/totengine/pull/817)) | 83b218e3 | armies shrink late in a game until #119 (seed 4) |
| E3 | session_01DzM9LPtfmHjyWLgVFmwpwS (Opus) | `claude/track-e3-strategy-tables` | kernel merged and registered ([PR 810](https://github.com/diegoami/totengine/pull/810)); the call is E1's | 7a6775c7 | #117 |
| E5 | session_01DzM9LMqZvCEwqCraWLmYjf (Opus) | `claude/track-e5-strategy-missions` | kernel merged and registered ([PR 814](https://github.com/diegoami/totengine/pull/814)); the call follows E1 | 615a647d | #117 |
| E2 | independent probe session | `track-e2-land-probe` | 2,000 composed land-unit decisions and E1 replay ([PR 839](https://github.com/diegoami/totengine/pull/839)) | bc27f6a1 | #117 |
| E4 probe | independent probe session | `track-e4-settler-probe` | 2,000 composed Settler decisions with rest-head and join replay ([PR 842](https://github.com/diegoami/totengine/pull/842)) | 85ee5ae8 | #117 |
| E4 driver | Codex | `codex/track-e4-role5-driver` | founding, joining, site and wait effects staged ([PR 844](https://github.com/diegoami/totengine/pull/844)) | see PR | #117: runtime completed in the E4 row below |
| E6 probe | Codex | `codex/track-e6-native-probe` | 2,000 native work requests through AI-note insertion ([PR 840](https://github.com/diegoami/totengine/pull/840)) | 3bb60667 | #117 |
| E6 live notes | Codex | `codex/track-e6-live-notes` | pollution, pillage, battle and capture note calls ([PR 850](https://github.com/diegoami/totengine/pull/850)) | 7f0ac49f | #117 |
| E6 work sites and refresh | Codex | `codex/track-e6-work-site` | land-work requests and movement and creation note calls ([PR 851](https://github.com/diegoami/totengine/pull/851)) | 55feca2c | #117 |
| E4 Settler runtime | Codex | `codex/track-e4-settlers-runtime` | native Settler decisions and job execution in generated games ([PR 852](https://github.com/diegoami/totengine/pull/852)) | 9bacaec7 | #117 |
| E9 ships and ferrying | Codex | `codex/track-e9-coastal-ferries` | native ships carried land units in all eight generated games ([PR 853](https://github.com/diegoami/totengine/pull/853)) | e433c321 | #117 |
| E10 aircraft and missiles | Codex | `codex/track-e10-aircraft` | native aircraft and missile decisions in test worlds ([PR 858](https://github.com/diegoami/totengine/pull/858)) | 40121b04 | #117 |
| E7 | Codex | `codex/track-e7-purchases` | generated computer purchases and campaign verification ([PR 843](https://github.com/diegoami/totengine/pull/843)) | 2e4f943a | #117 |
| E8 caravan evidence | Codex | `codex/track-e8-caravan-probe` | five native land exits and role-boundary replay on seven directed overlays ([PR 846](https://github.com/diegoami/totengine/pull/846)) | 6cf3a30b | #117 |
| E8 diplomat evidence | Codex | `codex/track-e8-diplomat-probe` | 12 directed native cases, all five land exits and role-boundary replay ([PR 848](https://github.com/diegoami/totengine/pull/848)) | 344eb7dd | #117 |
| E8 land envoy runtime | Codex | `codex/track-e8-envoys-runtime` | role 6 and 7 land decisions, trade deliveries and diplomatic missions in generated games ([PR 849](https://github.com/diegoami/totengine/pull/849)) | dd969526 | #117 |
| S | session_01DzM9LQsSsSC7ZHGF4Q6Qrs (Opus) | `claude/track-s-small-defects` | all three slices merged and registered ([PR 808](https://github.com/diegoami/totengine/pull/808), [PR 819](https://github.com/diegoami/totengine/pull/819)) | 49fc642a | done |
| T | session_01DzM9LRL5W3EQmWW1rUyKrB (Opus) | `claude/track-t-map-crossing` | merged and registered ([PR 807](https://github.com/diegoami/totengine/pull/807)); three kernels uncalled | 88e274e6 | #22, #183: whether several maps become a milestone (owner) |
| U | session_01DzM9LNUCKfWYKWTqqcmfCG (Opus) | `claude/track-u-pollution` | both slices merged and registered ([PR 812](https://github.com/diegoami/totengine/pull/812), [PR 816](https://github.com/diegoami/totengine/pull/816)); **owner acceptance open** on both clients | b380083c | #23 |
| V | session_01DzM9LR9S35VueyggovCdCm (Opus) | `claude/track-v-goto-freeze` | merged and registered (pull requests [821](https://github.com/diegoami/totengine/pull/821), [826](https://github.com/diegoami/totengine/pull/826)) | 4caf2d6f | the Go To box is not shown; a capital on another map |
| W | session_01DzM9LQdHaY8Tbzv6PKsCMB (Opus) | `claude/track-w-battle-modifiers` | merged and registered ([PR 820](https://github.com/diegoami/totengine/pull/820)) | 8a24205f | surprise attack ported, not applied; city of record 0 gets nothing, as in the original |
| X slice 1 | session_01DzM9LRGNkQx5HVyu7kSWqE (Opus) | `claude/track-x-original-production` | map merged and registered ([PR 825](https://github.com/diegoami/totengine/pull/825)), cut confirmed | 68de69b4 | #119 |
| X slice 2 | Codex | `codex/track-x-slice-2` | unwired situation kernel, merged and registered ([PR 827](https://github.com/diegoami/totengine/pull/827)) | 613ed553 | #119 |
| X slice 3 | Codex | `codex/track-x-eligibility` | unwired eligibility, merged and registered ([PR 828](https://github.com/diegoami/totengine/pull/828)) | 9e6ae433 | #119 |
| X slice 4 | Codex | `codex/track-x-effects` | unwired ring, sales and airlift, merged and registered ([PR 830](https://github.com/diegoami/totengine/pull/830)) | d30c25cd | #119 |
| X slice 5 | Codex | `codex/track-x-home-scores` | unwired home improvement scores and weights, merged and registered ([PR 831](https://github.com/diegoami/totengine/pull/831)) | f14f3058 | #119 |
| X slice 6 | Codex | `codex/track-x-war-coast` | unwired war and coastal scores, merged and registered ([PR 829](https://github.com/diegoami/totengine/pull/829)) | 202dc745 | #119 |
| X slice 7 | Codex | `codex/track-x-wonders` | unwired wonder scoring, merged and registered ([PR 832](https://github.com/diegoami/totengine/pull/832)) | 5874eedb | #119 |
| X slice 8 | Codex | `codex/track-x-envoys` | unwired envoy and trade-unit scores, merged and registered ([PR 833](https://github.com/diegoami/totengine/pull/833)) | b3da7c29 | #119 |
| X slice 9 | Codex | `codex/track-x-units` | unwired unit scoring, merged and registered ([PR 834](https://github.com/diegoami/totengine/pull/834)) | 2aa03001 | #119 |
| X slice 10 | Codex | `codex/track-x-compose` | unwired composed chooser and wrapper, merged and registered ([PR 836](https://github.com/diegoami/totengine/pull/836)) | 8108f16c | #119 |
| X slice 11 | Codex | `codex/track-x-state-bridge` | transient tracker and read-only world adapter, merged and registered ([PR 835](https://github.com/diegoami/totengine/pull/835)) | 7541fc28 | #119 |
| X slice 12 | Codex | `codex/track-x-slice-12` | production calls for generated `original-units-1` campaigns ([PR 837](https://github.com/diegoami/totengine/pull/837)) | e4613d49 | #119 |
| Wonder expiry | Codex | `perf/822-wonder-expiry` | cache and profile recorded ([PR 838](https://github.com/diegoami/totengine/pull/838)) | 69559c75 | #822 closed |
| 0 smoke | session_01DzM9LNvYqUPSgbdSa47Vxw | - | done: OK (fixtures restore in a child), archived | - | - |
| A | session_01DzM9LQPyPFNRyJa2TkSsPM | `claude/track-a-release-and-followups` | merged and registered | 7c503984 | - |
| B0 | session_01DzM9LNKiqmK8iPJqKcdNDm | `claude/track-b0-slot0-harness` | merged and registered | 40a3e94c | - |
| B1 | session_01DzM9LLiahUVPsikwHoshwP | `claude/track-b1-slot0-ring-ferry` | merged and registered | b5680407 | - |
| B2 | session_01DzM9LN6gWrh9cKg1mnXQpD | `claude/track-b2-slot0-settler` | merged and registered | ab725365 | - |
| B3 | session_01DzM9LNBC8YvXGy7DV6TjJ5 | `claude/track-b3-slot0-air-notes` | merged and registered | 3f89c8fe | - |
| B4 | session_01DzM9LQn1BuMQzzDGpRuXU7 | `claude/track-b4-slot0-role-blocks` | merged and registered | b824afaa | - |
| B5 | session_01DzM9LPHVAb9vUog6sBnzia | `claude/track-b5-slot0-direction-loop` | merged and registered | 7f9705fe | - |
| B6 | session_01DzM9LQEhXLXC97NUfmFPiV | `claude/track-b6-slot0-rest-roles` | merged and registered | 5f7cbaf1 | - |
| C | session_01DzM9LLuqcycg6UEVWtifvE | `claude/track-c-human-unit-loop` | merged and registered | 0e368586 | - |
| D | session_01DzM9LMTKDWByfkEuZvvDEE | `claude/track-d-composed-replay` | merged and registered ([PR 747](https://github.com/diegoami/totengine/pull/747), `0x517c24` to the return) | 5ec59ecf | `0x50ee31..0x517c24` not replayed in sequence |
| F | session_01DzM9LN4WYjRzqBER6tMtB1 | `claude/track-f-backlog-triage` | merged (report only, no registry text) | 4d7458f1 | one stale anchor left (`region-step-finder-survivors.json`; B1 fixed the other) |
| G | session_01DzM9LPTi5H7Cqqdkg8YxxR | `claude/track-g-browser-reliability` | merged and registered ([PR 746](https://github.com/diegoami/totengine/pull/746)) | 3e7c948b | #291 (owner acceptance, desktop title), #501 (needs `client/mod.rs`) |
| H | session_01DzM9LPnRxTeMwz6SnftnzJ | `claude/track-h-ending-a-game` | merged and registered ([PR 755](https://github.com/diegoami/totengine/pull/755)) | 7714ae25 | #97 (spaceship: owner's decision; tribe restart: follow-up slice) |
| I | session_01DzM9LMksu2LvRawgqe5gbb | `claude/track-i-follow-up-sweep` | merged and registered ([PR 756](https://github.com/diegoami/totengine/pull/756)) | 70c6bb5f | #500 (Windows download not launched), #569 (`AGENTS.md`: owner) |
| M | session_01DzM9LNS7Zf7eYQAud5x6fN | `claude/track-m-tribe-restart` | merged and registered ([PR 757](https://github.com/diegoami/totengine/pull/757)) | 96b36fe0 | player for a civil-war civ in the plain game loop; tribe names (#567) |
| J | session_01DzM9LQqaFUhty5Jyg9NNLH | `claude/track-j-city-window-gaps` | merged and registered ([PR 758](https://github.com/diegoami/totengine/pull/758)) | 0642a659 | parts of #561, #566, #568, #610 |
| K | session_01DzM9LQ2amLWaJGvLpUu1Mz | `claude/track-k-experiment-batches` | merged and registered ([PR 745](https://github.com/diegoami/totengine/pull/745)) | d35994fe | #204 (scenario starts) |
| L | session_01DzM9LQXucZ14NNUHsJ8qew | `claude/track-l-new-game-choices` | merged and registered ([PR 770](https://github.com/diegoami/totengine/pull/770)) | 79ac7050 | rest of #567: custom tribes, custom rules, ready-made maps, other game types, tribe city names and starting advances |

Wave 1 gate (2026-12-22): full `make test` green at `11f0e115` (784 Rust tests passed, 0 failed, 14 ignored; Python tests and golden corpus green).

Wave 2 gate (2026-12-22): full `make test` green at `ae6821ac` (784 Rust tests passed, 0 failed, 14 ignored; Python tests and golden corpus green).

Milestone gate (2026-12-22): full `make test` green at `9430b3b3` (track D on top of A-C, F, G and K: 791 Rust tests passed, 0 failed, 14 ignored; Python tests and golden corpus green). Only documents changed after it.

v0.28.0: released by the owner on 2026-12-23 at `2d8357f7` (review #748, round 3 AGREE).

Track H gate (2026-12-23): full `make test` green at `6d51d9c3` (814 Rust tests passed, 0 failed, 14 ignored; Python tests and golden corpus green), desktop suite 154 passed, `make check-browser` green. The merge has the same tree.

Track I gate (2026-12-23): full `make test` green at `8c1df24e` (818 Rust tests passed, 0 failed, 14 ignored; Python tests and golden corpus green), desktop suite 157 passed, `make check-browser` green. The merge has the same tree.

Track M gate (2026-12-23): full `make test` green at `0fa52e76` (856 Rust tests passed, 0 failed, 14 ignored; Python tests and golden corpus green), desktop suite 158 passed, `make check-browser` green. The merge has the same tree.

Track J gate (2026-12-23): full `make test` green at `01c417bc` (865 Rust tests passed, 0 failed, 14 ignored; Python tests and golden corpus green), desktop suite 165 passed, `make check-browser` green. The merge has the same tree.

v0.29.0: released by the owner on 2026-12-23 at `cf869e73` (review #760, round 3 AGREE).

After v0.29.0 (2026-12-23): #768 merged as `94049f2a` ([PR 769](https://github.com/diegoami/totengine/pull/769)): 872 Rust tests passed, 0 failed, 14 ignored; Python tests and golden corpus green, desktop suite 165 passed, `make check-browser` green.

Track L gate (2026-12-24): full `make test` green at `932839d3` (910 Rust tests passed, 0 failed, 14 ignored; Python tests and golden corpus green), desktop suite 172 passed, `make check-browser`, `tools/check_client_browser.cjs` (citizens and city-open fixtures) and `tools/new_game_browser.cjs` (install and open demo) green, release builds built. The merge has the same tree.

v0.30.0 candidate (2026-12-24): [readiness](../v0.30.0-readiness.md); the review, tag and release are the owner's.

OpenCiv2 wave baseline (2026-12-24, both editions restored): 911 Rust tests passed, 0 failed, 14 ignored. Two Python tests failed because they cleared `HOME` or `PATH` on a machine that has MGE and `rclone` in `~/.local/bin`; both tests now bring their own environment, and the rest of the recipe and the golden corpus are green.

OpenCiv2 wave gate, O and N slice 1 (2026-12-24): every step of `make test` green at `6e827690`, run as two parts (`make rust`, and the Python, compile and golden steps): 919 Rust tests passed, 0 failed, 14 ignored.

OpenCiv2 wave final gate (2026-12-24): at `ceaf0959`, all four tracks merged, `make rust` green (925 Rust tests passed, 0 failed, 14 ignored), desktop suite 174 passed, `make check-browser` green. Later commits change no Rust, only track P's records and tools and documents; the Python, compile and golden steps and track P's eight `--check` runs were run again on the commit that adds this line. [Result and proposed next wave](openciv2-wave-report.md).

Tracks R and S (slices 1 and 2) gate (2026-12-24): at `51984f22`, both merged, every step of `make test` green in parts (941 Rust tests passed, 0 failed, 14 ignored), desktop suite 180 passed, `make check-browser` green.

Track T gate (2026-12-24): at `08562105`, every step of `make test` green in parts (945 Rust tests passed, 0 failed, 14 ignored).

Track U slice 1 gate (2026-12-25): at `f8c09158`, every step of `make test` green in parts (961 Rust tests passed, 0 failed, 14 ignored), desktop suite 180 passed, `make check-browser` green. Track E3: 953 Rust tests passed at `95c8718b`.

Track E1 gate (2026-12-25): at `f5fce12b`, every step of `make test` green in parts (1,006 Rust tests passed, 0 failed, 15 ignored), desktop suite 180 passed, `make check-browser` green; two campaigns of `original-units-1` (Original Rules, seeds 1 and 11) played to the date limit.

Track U slice 2: 1,011 Rust tests passed at `19622b6f`. Track S slice 3 gate (2026-12-25): at `9c5bb207`, every step of `make test` green in parts (1,022 Rust tests passed, 0 failed, 15 ignored), desktop suite 185 passed, `make check-browser` green.

Track E1b gate (2026-12-25): at `bd09550a`, every step of `make test` green in parts (1,038 Rust tests passed, 0 failed, 15 ignored), desktop suite 185 passed, `make check-browser` green; seed 1 played to the date limit.

Track V slice 1 gate (2026-12-25): at `d8e4c6c3`, every step of `make test` green in parts (Rust: 1044 passed 0 failed 15 ignored), desktop suite 185 passed, `make check-browser` green; Constantine played as civ 5 from turn 4 to 22.

Tracks V (slices 2 and 3), W and X (slice 1) gate (2026-12-25): at `e051db36`, all merged, every step of `make test` green in parts (Rust: 1048 passed 0 failed 15 ignored), desktop suite: 186 passed 0 failed 12 ignored, `make check-browser` green. **The state handed over** in [handoff-2026-12-25.md](../handoff-2026-12-25.md).

Track X slice 2 gate (2026-12-25): at `370b88a6`, install-backed `make test` passed (1,050 Rust tests passed, 0 failed, 15 ignored, and 186 Python tests passed). The golden corpus matched. Formatting, strict Clippy and the registry checks passed. The native situation report and vectors regenerated byte for byte and all 28 mutations failed the replay.

Track X slice 3 gate (2026-12-25): install-backed `make test` passed at `9d06a381` (1,052 Rust tests passed, 0 failed, 15 ignored, and 186 Python tests passed). The golden corpus matched. All four GitHub checks passed on the registered PR head `22fefa48`. The eligibility evidence regenerated byte for byte and all 72 mutations failed the replay.

Track X slices 4–9 gate (2026-12-25): install-backed `make test` passed on registered head `9881e4dd` (1,065 Rust tests passed, 0 failed, 15 ignored, and 186 Python tests passed). Every installed golden matched. The earlier native report and scores regenerated byte for byte against 5,808 chooser calls and 1,374 wrapper-model calls, with zero differences.

Track X slices 10 and 11 gate (2026-12-25): all four GitHub checks passed on registered head `34f654a9` (1,080 Rust tests passed, 0 failed, 15 ignored). The Rust chooser matched 2,881 whole original calls, including all 870 available saved calls and 1,860 admitted Track P calls. The wrapper matched 1,130 admitted native cases, and the composed entry matched nine shared-world native calls. The state tracker matched 1,088 native cases. All retained native artifacts regenerated byte for byte. The owner later approved calling the chooser in the experimental policy.

Track X slice 12 gate (2026-12-25): at `3737f926c2b53609a73d63e1df0eff7997489787`, formatting, strict Clippy and all four GitHub checks passed. Install-backed `make test` passed with 1,083 Rust tests passed, 0 failed and 15 ignored, and all 186 Python tests passed. Every installed golden matched, including the 50-turn FallRome fingerprints. The desktop suite passed 186 tests, with 0 failed and 12 ignored. Chromium passed 23 paint cases and 25,000 seeded input steps. All six integration mutations were caught. Unpatched ToT 1.1 regenerated the retained chooser, wrapper, combined-entry and state records. The Rust chooser also matched all 2,730 regenerated legacy vectors. The optional Cleanroom upstream path check was skipped because its checkout was absent. The [runtime record](fragments/X.md#slice-12--experimental-production-calls) gives the campaign results and projected inputs. The later registry commits change only documentation.

Wonder expiry gate (#822): formatting, strict Clippy and the install-backed Rust
and desktop suites passed at `0d114735`. The workspace had 1,085 passing tests,
0 failures and 15 ignored. Desktop had 186 passing tests, 0 failures and
12 ignored. The Python suite passed 186 tests, all 27 installed golden checks
matched, and the browser suite passed 23 scripted checks and 25,000 seeded
input steps. All five mutations were caught. Focused tests, installed goldens
and GitHub CI also passed at `20bad8d0`. The
[wonder expiry report](fragments/822.md) records the Constantine timing and
fingerprint comparisons.

Track E2 and E4 probe gates: at `2bce8e972bdcb6ae3af6cb22280b2020d8784ad0` and `b0c6e0d7f1b0398b6f7a33701930f362c474a824`, both sets of 2,000 native decisions regenerated byte for byte. E2 caught all 10 mutations and passed 1,084 Rust tests with 16 ignored. E4 caught all six mutations and passed 1,088 Rust tests with 17 ignored. Both install-backed workspace runs passed all 186 Python tests and the golden corpus.

Track E4 driver checks at `cb25aabcda6d3eed625e48ad39448709d3b54eeb`: formatting, strict Clippy and the install-backed engine library passed with 728 tests, 0 failures and 4 ignored. The E2 and E4 evidence regenerated byte for byte and all five driver mutations were caught. See [the E4 driver fragment](fragments/E4-driver.md) and [PR 844](https://github.com/diegoami/totengine/pull/844).

Track E9 gate at `4309ee62`: 1,126 workspace Rust tests passed, 0 failed and 19 ignored. All 186 Python tests and 27 golden cases passed. The desktop suite passed 187 tests with 12 ignored. Chromium passed 23 paint cases and 25,000 seeded inputs. All 34 mutations and four CI checks passed. Six original corpora regenerated byte for byte. The [E9 fragment](fragments/E9.md) records the generated replay and scope.

Track E10 gate at `9f194ae3`: 1,130 workspace Rust tests passed, 0 failed and 19 ignored. All 186 Python tests and 27 goldens passed, along with 187 desktop tests, 23 browser paint cases, and 25,000 seeded inputs. Three original corpora regenerated byte for byte, and all 14 mutations and four CI checks passed. The [E10 fragment](fragments/E10.md) records the flight cases and generated-game comparison.

The fifth-row audit passed on 2026-12-26 at `6bc61aa4`. The workspace Rust suite had 1,130 passes,
0 failures and 19 ignored. All 186 Python tests and 27 installed golden cases passed. The desktop
suite had 187 passes, 0 failures and 12 ignored. Chromium passed 23 paint cases and 25,000 seeded
inputs. All eight 520-round logs matched the E10 measurements byte for byte. The legacy AI
replays and registry checks passed. The five completed rows match their merges and have no open
pull requests or unmerged branches. The earlier Track X drafts correspond to their registered
merges. The optional upstream path checks skipped because the Cleanroom checkout was absent.
GitHub CI passed. [CI run](https://github.com/diegoami/totengine/actions/runs/51886824996)

The intervening commit `f0726219` changed MCP reporting and batch tools. Formatting, strict
Clippy, all four MCP tests and the agent batch integration check passed on that commit.

Track E8 caravan evidence at `f72a5d35a0e3d5d78f5e735559445bf00dbe1d60`: seven directed original results and five exit paths regenerated byte for byte. The Rust boundary replay and existing 2,000-case caravan kernel replay passed. All six new mutations were caught. E2 and E4 reports and vectors regenerated byte for byte. The [E8 fragment](fragments/E8.md) details the fixture and runtime boundary.

Track E8 diplomat evidence at `32096a5a83d3908bb894d4b149442d6e2ac2c284`: formatting, engine test Clippy, Python compilation and the directed and legacy replays passed. The 12 native cases regenerated byte for byte, and the original advisor returned zero on all 15 live calls. All 10 mutations were caught. [Diplomat evidence](fragments/E8-diplomat.md)

Track E8 runtime gate at `9d5d80a9`: 1,110 workspace Rust tests passed, 0 failed, 19 ignored. All 186 Python tests and 27 goldens passed. The desktop suite passed 187 tests, with 0 failures and 12 ignored. Chromium passed 23 scripted paint cases and 25,000 seeded inputs. Formatting, strict Clippy and all four CI checks passed. Both 2,000-case role corpora regenerated from the original, 19 full-driver replays agreed and eight mutations were caught. The [runtime fragment](fragments/E8-runtime.md) records the eight-game comparison and fleet trace.

Track E6 live-call gate at `07a01849`: 1114 workspace Rust tests passed, 0 failed and 19 ignored. All 186 Python tests and 27 goldens passed. The desktop suite passed 187 tests, with 0 failures and 12 ignored. Chromium passed 23 scripted paint cases and 25000 seeded inputs. Seven mutations were caught. The [live-call fragment](fragments/E6-live-notes.md) records the eight-game comparison.

Track E6 probe gate: formatting, strict Clippy and install-backed `make test` passed at `508af53c` (1,084 Rust tests passed, 0 failed, 15 ignored, and all 186 Python tests passed). The installed golden corpus matched. The new vectors regenerated byte for byte and the replay caught all 21 mutations. The optional Cleanroom upstream path check was skipped. The [E6 fragment](fragments/E6.md) records the native note-table behavior and current runtime discrepancy.

Track E7 checks at `eab39294e4901d7eea3474b6e994629f9df1b915`: 1,093 install-backed Rust tests passed, with 0 failures and 17 ignored. All 186 Python tests passed. Chromium passed 23 paint cases and 25,000 seeded input steps. Unpatched ToT 1.1 regenerated the 2,000 purchase contexts and all five directed early-return cases byte for byte. The focused world tests caught all 13 driver mutations. The [E7 fragment](fragments/E7.md) records the campaign outcomes. The same full gate passed on final PR head `282dd07d442248b2bc652f0abf78a728703e2a33`: 1,093 Rust tests passed, with 0 failures and 17 ignored, 186 Python tests passed, all 27 goldens matched, and 186 desktop tests passed, with 0 failures and 12 ignored. Chromium passed 23 paint cases and 25,000 seeded steps again. [PR 843](https://github.com/diegoami/totengine/pull/843)

## Client checks after Track X

- Chromium and SDL at `1571da97` completed the seed-7 generated-game route through turn 11, including checkpoint save and reload for research, city founding and production. At `f7e50788`, direction key `6` moved the initial unit in both clients from the same starting checkpoint and produced byte-identical saves.
- At `1571da97`, both clients refused a step from `(47,81)` to `(49,81)` in a private scenario with a rival ground unit at `(48,82)`. Both showed `Civ Rules: Zones of Control` with the installed wording, and the mover kept its remaining move. Enter dismissed the box.
- At `1571da97`, both clients showed `Tyr Wool: +3` in Uruk and replaced it with `Car Dye: +2` in Ur. Uruk (city record 4) showed `2x vs aircraft`, `2x vs missiles` and `2x vs ships` after the three improvements were enabled in a private scenario copy. A second private scenario put a ground infantry beside undefended Sais. Direction key `6` opened the confirmation with all four effect lines, and Escape canceled it in both clients.
- At `1571da97`, SDL reached turn 1 in the documented `FallRome/SMOKY.scn` fixture and displayed a Newspaper with three named meltdowns and `3 more meltdowns`. World > Messages contained all six meltdowns and one pollution report. Chromium reached the 15-minute cutoff while opponents were still taking turn 0 on that fixture. It passed the opening route on a separate private copy with 548 non-West-Roman unit slots deactivated. Its Newspaper showed three named meltdowns and `4 more meltdowns`. World > Messages contained all seven meltdowns and four pollution reports. The later warming notices, terrain changes and Settler cleanup remain unverified in live clients.
- Fresh Unicorn runs against the unpatched ToT `civ2.bak` reproduced the archived vectors for battle modifiers (3,680 cases), pollution in the turn (1,600), trade-route income (288) and capture notices (2,000).

Browser input fixes at `2370960d` passed all 23 `make check-browser` paint cases and the seeded order check (25,000 input steps). The real browser host accepted exactly one New Game click after a held focus response (#786) and acknowledged the whole checkpoint name after a held older state response. The generated-game browser route passed again through turn 11.

Exact local gate at `d47d7a65`: formatting and strict Clippy passed. Install-backed `make test` passed with 1,080 Rust tests passed, zero failed and 15 ignored, and all 186 Python tests passed. Every golden matched. The SDL suite passed 186 tests, with zero failed and 12 ignored. The browser suite passed all 23 paint cases and 25,000 seeded input steps again. Refreshing the audit pin for `play.js` changed only the two expected inventory hashes.

## Population loss validation (#824)

At `978ade51`, the 584 native cases reproduced and all 12 mutations were
caught. Formatting and strict Clippy passed. The focused combat suite passed
17 tests, and the experimental campaign golden and installed campaign replay
passed one each with zero failures. All 186 Python tests and 27 installed
goldens matched. Chromium passed 23 scripted checks and 25,000 seeded input
steps. The [battle population probe](fragments/824.md) records the effects on
three paired `builtin-1` campaigns. The final install-backed merge gate is
recorded in [PR 847](https://github.com/diegoami/totengine/pull/847).

## Missile strike validation (#823)

GitHub CI and 32-seed autoplay passed at `7f5b94ee`. The matching local tree
passed formatting and strict Clippy, 1,091 workspace Rust tests (0 failed,
16 ignored), 187 desktop tests (0 failed, 12 ignored), 186 Python tests and
all 27 installed goldens. Chromium passed 23 scripted checks and 25,000
seeded input steps. The [native probe and replay](fragments/823.md) cover 121
contexts. All 15 mutations were caught at `410d2e54`. The 2,000 blast, 600
undefended-city strike and 3,680 ordinary battle vectors regenerated byte
for byte. The optional Cleanroom upstream path check and manual client play
were skipped.

Row 30 and the lab's Fall of Rome player, gate (2026-12-27): at `651ee048`, every step of `make test` green (Rust: 1314 passed 0 failed 28 ignored), desktop suite 223 passed, `make check-browser` green. Fall of Rome with `original-units-1` in every seat, seeds 1 to 24 on that commit: West Rome 4 to 40 objectives, victories with seeds 19 (40) and 10 (39).

Row 32, first part, gate (2026-12-27): at `a5719ea5`, every step of `make test` green (Rust: 1317 passed 0 failed 28 ignored), desktop suite 226 passed, `make check-browser` green. No play changes.

Row 31 and AE 1200 BC, gate (2026-12-27): at `5ea5a82e`, every step of `make test` green (Rust: 1323 passed 0 failed 28 ignored), desktop suite 226 passed, `make check-browser` green. With `original-units-1` in every seat on that commit: Fall of Rome, seeds 1 to 24, West Rome 14 to 35 objectives, median 25.5, no victory; AE 1200 BC, seeds 1 to 12, medians Egypt 16.5, Babylon and Assyria 6.5, Greeks 5, Minor Powers 4, Sea Peoples 3, Hittites 0.

Row 32, second part, gate (2026-12-27): at `d57fb81c`, every step of `make test` green (Rust: 1332 passed 0 failed 28 ignored), desktop suite 229 passed, `make check-browser` green. Fall of Rome with `original-units-1` in every seat at `5ea5a82e`, seeds 25 to 84: four West Roman victories, seeds 33 (40), 61 (38), 66 (38) and 27 (37); with seeds 1 to 24 that is 4 of 84.

Lab stream (scripted player, fight labels, every civ's verdict), gate (2026-12-27): at `91912994`, every step of `make test` green (Rust: 1335 passed 0 failed 28 ignored), desktop suite 232 passed, `make check-browser` green. The scripted victory (seed 2, 38 objectives) was played on `5b1b2e1c`, before the spent attackers; to be replayed on main.

The repaired unit table, the late first city, scenario sheets and the arena, gate (2026-12-27): at `4e55e3f9`, every step of `make test` green (Rust: 1341 passed 0 failed 28 ignored; a first run was stopped by its time limit beside a measurement and repeated alone), desktop suite 234 passed, `make check-browser` green. Arena on that commit, `original-units-1` in every seat: Fall of Rome, seeds 1 to 84, West Rome median 28, 9 to 40, 7 victories (67, 26, 56, 16, 76, 43, 10), 22 stalemates; AE 1200 BC, seeds 1 to 24, medians Egypt 16, Assyria 12.5, Greeks 5, Sea Peoples 4, Babylon 3.5, Minor Powers 3, Hittites 0 (without a city in 21). Figures of earlier commits come from games in which computer cities could build a remark of the file.

Row 32, a bot for each seat of a watched new world, gate (2026-12-27): at `009c67a4`, every step of `make test` green (Rust: 1342 passed 0 failed 28 ignored), desktop suite 235 passed, `make check-browser` green. No play changes. The container restarted in between; the Rust part and the browser check were run again in full on the same commit.

Caravans ashore, the irrigated tile, pillagers and the surprise attack, with event texts and the frozen lab player, gate (2026-12-27): at `07534c96`, every step of `make test` green (Rust: 1349 passed 0 failed 29 ignored), desktop suite 237 passed, `make check-browser` green. Play is frozen on this commit until the bench and the lab table are measured.

Soft edges between kinds of ground, gate (2026-12-27): at `e3f89637`, every step of `make test` green (Rust: 1351 passed 0 failed 29 ignored), desktop suite 239 passed, `make check-browser` green. No play changes. Arena at `07534c96`, `original-units-1` in every seat: Fall of Rome, seeds 1 to 84, West Rome median 28.5, 6 to 40, 6 victories (16, 20, 60, 43, 73, 40), 24 stalemates; AE 1200 BC, seeds 1 to 24, medians Egypt 16.5, Assyria 14, Greeks 5, Babylon 3, Minor Powers 3, Sea Peoples 2.5, Hittites 0, no victory.

Lab stream, final report merged (2026-12-27, documents only): the scripted West Rome wins seed 122 against `builtin-1` on play `07534c96`, 37 of 95 objectives, board `699be4065d7c6a56`; the orchestrator played and replayed it again in its own container with the same board. No victory against `original-units-1` in 120 seeds.

The 600-game bench and the faster desktop map, gate (2026-12-27): at `99d9570e` (pull request 893), every step of `make test` green (Rust: 1352 passed 0 failed 29 ignored), desktop suite 240 passed, `make check-browser` green.

Characters, step A, gate (2026-12-27): at `f7e68db8` (pull request 894), every step of `make test` green (Rust: 1364 passed 0 failed 29 ignored), desktop suite 242 passed, `make check-browser` green.

The older editions' scenarios, gate (2026-12-27): at `a2144bd8` (pull request 895), every step of `make test` green (Rust: 1375 passed 0 failed 29 ignored), desktop suite 245 passed, `make check-browser` green.

Events of each civilization, gate (2026-12-27): at `93b2b752` (pull request 897), every step of `make test` green (Rust: 1377 passed 0 failed 29 ignored), desktop suite 247 passed, `make check-browser` green.

A watched game from the command line, gate (2026-12-27): at `fde07854` (pull request 898), every step of `make test` green (Rust: 1382 passed 0 failed 29 ignored), desktop suite 252 passed, `make check-browser` green.

Option 0x8000 and more file versions, gate (2026-12-27): at `b29bf526` (pull request 899), every step of `make test` green (Rust: 1386 passed 0 failed 29 ignored), desktop suite 253 passed, `make check-browser` green.

City pictures, faster turns and Constantine's events, gate (2026-12-27): at `99cc3335` (pull request 900), every step of `make test` green (Rust: 1390 passed 0 failed 29 ignored), desktop suite 254 passed, `make check-browser` green. The 14 wins of issue 896 hold on it.

Every installed scenario by age, gate (2026-12-27): at `0dcff29d` (pull request 901), every step of `make test` green (Rust: 1392 passed 0 failed 29 ignored), desktop suite 256 passed, `make check-browser` green.

Pull request 902 merged: MOVEUNIT (correction bit 64), further unit types, scenarios of empty other maps. Gate at 0181814b: Rust 1402 passed, 0 failed, 29 ignored; desktop 258 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Replaying the 22 listed wins found that sent units marched in scenarios without the action; mended before the merge.

Pull request 903 merged: Multiplayer Gold's last file version (0x2c), faster observations, building beside a space race, MOVEUNIT for sent units only. Gate at b7b35b06: Rust 1405 passed, 0 failed, 29 ignored; desktop 258 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. The 22 listed wins replayed, no refused choice in any.

Pull request 904 merged: whole talks with the original's AI (correction bit 128), barred ground, faster views for builtin-1. Gate at 078a5492: Rust 1414 passed, 0 failed, 29 ignored; desktop 259 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. The 28 listed wins replayed with the same results.

Pull request 907 merged: nothing lies on the map when watching, L and M in a film; DESTROYACIVILIZATION (correction bit 512); building in a space race. Gate at c2559279: Rust 1421 passed, 0 failed, 29 ignored; desktop 261 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. The 28 listed wins (issue #896) replayed with the same results.

Pull request 908 merged: the scenario guide (row 36, first version). Gate at fde3d5bf: Rust 1421 passed, 0 failed, 29 ignored; desktop 261 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Every game the guide names was replayed by its session on the engine of #907; two of Constantine's by me.

Pull request 909 merged: the world with all its maps (correction bit 256, offered to nobody yet), slice 1a of row 33. Gate at ffcf0607: Rust 1426 passed, 0 failed, 29 ignored; desktop 261 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. 28 listed wins replayed with the same results.

Pull request 910 merged: saves and logs name a place on another map, and each map has its own terrain, resources and villages; no client offers several maps yet. Gate at 1f9ea09f: Rust 1427 passed, 0 failed, 29 ignored; desktop 261 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. 28 listed wins replayed with the same results.

Pull request 911 merged: the Falklands War won to a plan, by hand and by a program; the scenario guide's second version; a test for the terrain rows of each map. Gate at 37119cb4: Rust 1427 passed, 0 failed, 29 ignored; desktop 261 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. No change of play.

Pull request 912 merged: the original's AI remembers who has noticed a unit; 12,513 of 12,546 whole visits equal the original's. Gate at e4d3a0d0: Rust 1436 passed, 0 failed, 29 ignored; desktop 261 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. 28 listed wins: 24 by the same side, four with new seeds. Falklands program 47 of 48.

Pull request 913 merged: a recorded win is watched on the map (--replay); units cross between maps, offered to no client yet. Gate at b505500d: Rust 1449 passed, 0 failed, 29 ignored; desktop 266 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. No change of play in games on one map.

Pull request 914 merged: watching begins at the followed side's capital; recordings name the build they were made with. Gate at d0ec3263: Rust 1452 passed, 0 failed, 29 ignored; desktop 269 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. No change of play.

Pull request 915 merged: scenario events ask for a flag with an advance and wait a random time; the notes before a scenario tell misspelt event words from missing ones. Gate at 55769ba9: Rust 1455 passed, 0 failed, 29 ignored; desktop 269 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. The listed example games end as before.

Pull request 917 merged: a list of events beside a watched game in the civilizations' colours; going to any turn; a person is told of the computer's deeds; the round and the events by map. Gate at 82610beb: Rust 1487 passed, 0 failed, 29 ignored; desktop 279 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. The listed example games end as before.

Pull request 919 merged: no text of a scenario is lost at speed; one date, a lighter film view, events of the turns skipped. Gate at 0a891fc4: Rust 1493 passed, 0 failed, 29 ignored; desktop 285 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. No change of play.

Pull request 920 merged: scenarios play by the ToTPP rules they ask for (battles, citizens, defences, movement), and heed the file's own groups of advances. Gate at 87cea4de: Rust 1504 passed, 0 failed, 29 ignored; desktop 289 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Of the 30 replayed example games only the 18 of the Fall of Rome, Ancient Empires 1200 BC and Constantine changed.

Pull request 921 merged: a person's own game has the list of events, shields and plates, one title line and small question boxes; the engine starts games on all maps. Gate at d3ae24f3: Rust 1523 passed, 0 failed, 29 ignored; desktop 302 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. No client offers all maps yet.

Pull request 922 merged: the player's program wins the Fall of Rome as the West Romans by ToTPP's rules, 21 of 24. Gate at 7254232d: Rust 1523 passed, 0 failed, 29 ignored; desktop 302 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Its best game: docs/play/rome/program-seed4017.orders.

Pull request 923 merged: a watched scenario shows its result at any speed. Gate at 0f8b80a2: Rust 1527 passed, 0 failed, 29 ignored; desktop 306 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. The fault was there since pull request 917.

Pull request 924 merged: more ToTPP rules where a scenario asks (production, trade, limits), and a finished unit ends the shields in a person's city. Gate at 79611d64: Rust 1532 passed, 0 failed, 29 ignored; desktop 306 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. West Rome's program 19 of 24, the Falklands' 24 of 24 on it.

Pull request 925 merged: both clients can show a game on several maps, one at a time; none offers it yet. Gate at a9bfb3e1: Rust 1541 passed, 0 failed, 29 ignored; desktop 315 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. It waits for computer players that cross.

Pull request 926 merged: Hannibal is won by hand as the Carthaginians, and a program follows the plan; it is still to be judged. Gate at 5772c0d2: Rust 1541 passed, 0 failed, 29 ignored; desktop 315 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. The hand game plays on commit 00fc4a2.

Pull request 927 merged: a better computer player of our own (builtin-2) for watched scenarios, Midgard's own pictures, and the empty layer for characters. Gate at 30718355: Rust 1557 passed, 0 failed, 29 ignored; desktop 316 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Outside check of builtin-2: 5.3 -> 20.0 points, better in 32 of 32 games.

Pull request 928 merged: in new games the original's AI orders land units of every role, the barbarians have their limit, a ship disbanded at sea takes its square, and scenarios for ToTPP get what it mends unasked. Gate at 87f879c9: Rust 1570 passed, 0 failed, 29 ignored; desktop 317 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. West Rome's program 21 of 24 on it; the American Revolution is won by hand.

Pull request 929 merged: scenarios made for ToTPP run their Lua scripts, shut in and bounded (experimental). Gate at fc3ff7b9: Rust 1632 passed, 0 failed, 29 ignored; desktop 321 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Caesar's Gallic Wars was started in the browser client; ten attacks on the bounds all ended.

Pull request 930 merged: West Rome, our character, can be watched; a turn over an open choice opens it again; all sixteen grounds have their names. Gate at 60c35cd9: Rust 1644 passed, 0 failed, 29 ignored; desktop 323 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Judged 54 of 60 against 9 of 60; outside check 7 of 8 against 1 of 8.

Pull request 931 merged: barbarian cities bring no taxes in new games; a scenario's opening can be read in one box; a watched scenario's result stays. Gate at 9cb72a82: Rust 1649 passed, 0 failed, 29 ignored; desktop 327 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. West Rome's character passed its final test, 23 of 24.

Pull request 932 merged: Hannibal's program wins 24 of 24 as the Carthaginians. Gate at e59c549b: Rust 1649 passed, 0 failed, 29 ignored; desktop 327 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Outside check 4 of 4.

Pull request 933 merged: scenarios with scripts have room for 1,024 cities, and their scripts can make trade routes. Gate at 9ffb6e6d: Rust 1654 passed, 0 failed, 29 ignored; desktop 327 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Older games keep orders, results and checksums.

Pull request 934 merged: the original's AI orders land units that carry others; the owner's goal is written down. Gate at dc56b86a: Rust 1657 passed, 0 failed, 29 ignored; desktop 327 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. West Rome's program 19 of 24 on it.

Pull request 935 merged: a slow computer can no longer change a game with scripts; their boxes have pictures. Gate at 366561c1: Rust 1662 passed, 0 failed, 29 ignored; desktop 329 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Hannibal's wins are marked as against the first of its five parts.

Pull request 936 merged: the start box names what a scenario's author changes during the game and ToTEngine does not do yet. Gate at e4666d32: Rust 1664 passed, 0 failed, 29 ignored; desktop 331 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. The whole list is issue 937.

Pull request 938 merged: Hannibal goes on to its author's five parts by itself, and scenarios have the right files for a side or level. Gate at a2d7ae0c: Rust 1674 passed, 0 failed, 29 ignored; desktop 333 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Hannibal's program won 4 of 4 on it in a first look.

Pull request 939 merged: the British of the Falklands, our second character, can be watched; builtin-2 takes strong cities better. Gate at 03fec74e: Rust 1685 passed, 0 failed, 29 ignored; desktop 333 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Outside check 115 of 120 against 62.

Pull request 940 merged: special resources of scenarios with sixteen kinds of ground give what their rules say. Gate at 1929fdb5: Rust 1688 passed, 0 failed, 29 ignored; desktop 333 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. All 102 cities of Hannibal agree with the scenario's file.

Pull request 941 merged: attacks of a turn by ToTPP's table, winter pictures by script, and small things of the client. Gate at 407dc06c: Rust 1693 passed, 0 failed, 29 ignored; desktop 334 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Found by playing the four scripted scenarios as a person.

Pull request 942 merged: new games read a scenario's events as the original does; none is lost. Gate at a3dc3a50: Rust 1700 passed, 0 failed, 29 ignored; desktop 335 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Warlords of China has 75 events more.

Pull request 943 merged: eight more scenarios change their rules by themselves when the author's message comes. Gate at 2b2198c4: Rust 1705 passed, 0 failed, 29 ignored; desktop 337 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. No batch file is needed for them any more.

Pull request 944 merged: sound in both clients, chosen as the original chooses it. Gate at ce6fe832: Rust 1717 passed, 0 failed, 29 ignored; desktop 352 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. The owner's ears are still to judge loudness and timing.

Pull request 945 merged: Midgard on all four maps, with our bots or the original's AI. Gate at 9c9d64cd: Rust 1738 passed, 0 failed, 29 ignored; desktop 356 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Warring States offers the original's AI too.

Pull request 946 merged: a test sound, a limit on loudness, and Hannibal won on its author's road. Gate at 1e92dc50: Rust 1738 passed, 0 failed, 29 ignored; desktop 357 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. The road's judgement on fresh seeds is still to be played.

Pull request 947 merged: scenarios with scripts twice as fast; Hannibal's road won by hand. Gate at 7ae3acc2: Rust 1744 passed, 0 failed, 29 ignored; desktop 357 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. The plan stands in docs/play/hannibal/road-diary.md.

Pull request 948 merged: scenarios that change during the game change their looks too. Gate at 35ac61df: Rust 1746 passed, 0 failed, 29 ignored; desktop 359 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. A House Divided has snow in January.

Pull request 949 merged: the end of a scenario on a screen of its own, and more sounds. Gate at 86e4ea4c: Rust 1750 passed, 0 failed, 29 ignored; desktop 364 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. The author's own words come first.

Pull request 950 merged: the guide to 30 scenarios counted anew. Gate at 97a1f1b3: Rust 1750 passed, 0 failed, 29 ignored; desktop 364 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. The hint about sound stands quietly in the corner.

Pull request 951 merged: music in both clients, events drawn by lot, Napoléon's seasons. Gate at 6be007cc: Rust 1763 passed, 0 failed, 29 ignored; desktop 375 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Only Warring States brings music so far.

Pull request 952 merged: Hannibal's road judged, 24 of 24; Midgard's Buteos spread. Gate at d98cf73f: Rust 1767 passed, 0 failed, 30 ignored; desktop 375 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. The second run on fresh seeds is being played.

Pull request 953 merged: the player moves first, ships, people and mood as in the original, the author's introduction. Gate at 0b591fc2: Rust 1808 passed, 0 failed, 30 ignored; desktop 398 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Nearly every scenario game moves; the guide is played anew.

Pull request 954 merged: a road for characters, and Hannibal's sheet, not offered yet. Gate at 2019d893: Rust 1813 passed, 0 failed, 30 ignored; desktop 398 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Its judgement runs on 2019d893.

Pull request 955 merged: passages between maps, any number of grounds, Napoléon's guns. Gate at 36facc27: Rust 1822 passed, 0 failed, 30 ignored; desktop 401 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. The resources on the map follow.

Pull request 956 merged: special resources, villages and shields on the map; Kyokujitsu in its fourteen parts. Gate at ba384351: Rust 1828 passed, 0 failed, 30 ignored; desktop 407 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. docs/map-pictures.md says what is drawn.

Pull request 957 merged: Hannibal's character to watch, 60 of 60 and 23 of 24; the player programs play again. Gate at 6529dde8: Rust 1831 passed, 0 failed, 30 ignored; desktop 408 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. docs/screens.md says what our windows lack.

Pull request 958 merged: the authors' ReadMes in the game, and the sides they mean. Gate at c042531a: Rust 1843 passed, 0 failed, 30 ignored; desktop 420 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. docs/scenario-readmes.md holds what they ask against ToTEngine.

Pull request 959 merged: settlers work on all of ToTPP's grounds. Gate at 5ecca058: Rust 1844 passed, 0 failed, 30 ignored; desktop 420 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Caesar is not won yet; his diary says why.

Pull request 960 merged: Go To leads to other maps; transporters of cities; barbarians who cross. Gate at 03263d7f: Rust 1853 passed, 0 failed, 30 ignored; desktop 422 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Games on one map are untouched.

Pull request 961 merged: playing scenarios is handed over; builtin-2 goes over the sea. Gate at b76e1cb7: Rust 1854 passed, 0 failed, 30 ignored; desktop 422 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. docs/play/handover/PROMPT.md is the prompt.

Pull request 962 merged: cities speak up, fuller windows, cities fetch by Transporter. Gate at 88694399: Rust 1878 passed, 0 failed, 30 ignored; desktop 440 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. New: messages of the turn, minister, autosave.

Pull request 963 merged: lost units count in the score; corrections in 64 bits. Gate at 70de9457: Rust 1880 passed, 0 failed, 30 ignored; desktop 440 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Next free correction: 4294967296 is kept for the spaceship.

Pull request 964 merged: units lost with their town are told so. Gate at 6ce57c72: Rust 1881 passed, 0 failed, 30 ignored; desktop 440 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. News only.

Pull request 965 merged: a person's spaceship: parts, launch, arrival. Gate at c2b04ac6: Rust 1892 passed, 0 failed, 30 ignored; desktop 443 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Computers build none yet.

Pull request 966 merged: the spaceship's window. Gate at c14f2e2b: Rust 1897 passed, 0 failed, 30 ignored; desktop 448 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. F12.

Pull request 967 merged: the original's AI builds and launches spaceships. Gate at f3d3abee: Rust 1909 passed, 0 failed, 30 ignored; desktop 448 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Correction 2^33.

Pull request 968 merged: a new game without the space race. Gate at 76149836: Rust 1911 passed, 0 failed, 30 ignored; desktop 449 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. race=0 in the setup line.

Pull request 969 merged: a person sends emissaries: peace to gifts. Gate at baee95a2: Rust 1922 passed, 0 failed, 30 ignored; desktop 457 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. New words audience, audience-choice.

Pull request 970 merged: exchange of knowledge and war for a price in a person's talks. Gate at 11e4f9bc: Rust 1926 passed, 0 failed, 30 ignored; desktop 461 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. The audience is complete but for maps.

Pull request 971 merged: the handover covers new scenarios, winning and a better AI. Gate at 5d076735: Rust 1926 passed, 0 failed, 30 ignored; desktop 461 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. docs/play/handover/PROMPT.md.

Pull request 977 merged: a large text does not keep a scenario shut. Gate at 653e60c3: Rust 1927 passed, 0 failed, 30 ignored; desktop 462 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Issue 972.

Pull request 978 merged: more than 100 advances, as ToTPP has them. Gate at 5fe48ac5: Rust 1934 passed, 0 failed, 30 ignored; desktop 462 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Correction 2^34; issue 974.

Pull request 979 merged: Lua scripts know more than 100 advances. Gate at ff5babb7: Rust 1936 passed, 0 failed, 30 ignored; desktop 463 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Only a try with Colonialism is open.

Pull request 981 merged: city names with the letters of Windows are read. Gate at 13177f71: Rust 1937 passed, 0 failed, 30 ignored; desktop 463 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Issue 973, to be tried with the file.

Pull request 985 merged: rules outside of the original's bounds; four scenarios mended. Gate at 07c3e5c9: Rust 1944 passed, 0 failed, 31 ignored; desktop 463 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Correction 2^35.

Pull request 986 merged: a refused answer leaves the hand prompt in step. Gate at f60bbc03: Rust 1944 passed, 0 failed, 31 ignored; desktop 463 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Issue 983.

Pull request 987 merged: a scenario's difficulty and barbarians can be chosen. Gate at 07aad58a: Rust 1959 passed, 0 failed, 31 ignored; desktop 470 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. docs/settings-audit.md has what is missing still.

Pull request 991 merged: a scenario under one's own name; the levels stay when the maps are switched. Gate at 0456d6ea: Rust 1966 passed, 0 failed, 31 ignored; desktop 474 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Last client piece before v0.31.0.

Pull request 995 merged: the candidate for v0.31.0. Gate at 7e3d4a2a: Rust 1968 passed, 0 failed, 31 ignored; desktop 474 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. main is frozen but for the review's fixes.

Pull request 1010 merged: the findings of the review of v0.31.0. Gate at bd3a294f: Rust 1973 passed, 0 failed, 31 ignored; desktop 475 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Issues 997 to 1004.

Pull request 1011 merged: the release documents of v0.31.0. Gate at d09cc6fd: Rust 1973 passed, 0 failed, 31 ignored; desktop 475 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. The tag stands on its merge.

Pull request 1015 merged: more of the original's Game Options. Gate at 68a2e8e7: Rust 1982 passed, 0 failed, 31 ignored; desktop 484 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Instant advice stays open.

Pull request 1016 merged: the choices of a new game and the edges of a flat world. Gate at b3ab8b2f: Rust 1988 passed, 0 failed, 31 ignored; desktop 485 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Recorded games of Alexander, Hannibal and the Falklands end as on v0.31.0.

Pull request 1017 merged: the ten report windows as in the original. Gate at 85ab86f8: Rust 2002 passed, 0 failed, 31 ignored; desktop 497 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Open: who was first to discover an advance, the size of others' armies, the Casualty Timeline.

Pull request 1018 merged: reports open while a choice waits. Gate at 8e5ec455: Rust 2003 passed, 0 failed, 31 ignored; desktop 498 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. The arrows of the top bar are gone.

Pull request 1019 merged: two-square sight and hidden submarines. Gate at bfac8b06: Rust 2007 passed, 0 failed, 31 ignored; desktop 498 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Open in issue 1014: barbarian aircraft and submarines.

Pull request 1020 merged: battles you can see, and their odds. Gate at 3ab66cc9: Rust 2029 passed, 0 failed, 31 ignored; desktop 514 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Small things follow on claude/battles-2.

Pull request 1021 merged: the city window, production, units by name, objectives. Gate at 017d1c8a: Rust 2067 passed, 0 failed, 31 ignored; desktop 548 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. The map with the mouse and the start screen follow.

Pull request 1022 merged: the map with the mouse, scroll bars, bars to resize. Gate at 339e0b87: Rust 2095 passed, 0 failed, 31 ignored; desktop 577 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. The start screen as a gallery follows.

Pull request 1023 merged: a new start screen, a Civilopedia with pictures, Join City and warnings in time; scenarios begin against the original's AI. Gate at 6db72f84: Rust 2133 passed, 0 failed, 31 ignored; desktop 614 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Sixteen tests of watching first failed because they relied on the old default opponents; the helper now chooses them.

Pull request 1024 merged: the top bar tells of the realm, the unit in hand and its strength, the square and its units; the desktop's letters stand right. Gate at 4e097fb0: Rust 2143 passed, 0 failed, 31 ignored; desktop 622 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. With it a crash is mended: a destroyed foreign city that stood last in the list ended the program in scenarios of objectives.

Pull request 1025 merged: emissaries in scenarios, barbarian aircraft and warships that act (2^39), and the faster sight. Gate at 68f19598: Rust 2149 passed, 0 failed, 31 ignored; desktop 623 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Issue 1014 is closed with it.

Pull request 1026 merged: each opponent of a person's scenario can have its own computer player, characters included. Gate at 4ce7b0de: Rust 2167 passed, 0 failed, 31 ignored; desktop 633 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. With it the start screen's last corrections.

Pull request 1027 merged: a person plays The Fall of Rome together with the West Roman program, and every scenario game is recorded. Gate at efcc7116: Rust 2187 passed, 0 failed, 32 ignored; desktop 651 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. The page for the player is docs/play/together.md.

Pull request 1028 merged: the original's AI minds a person's troops near its cities, and envoys can be sent home (2^41, new games). Gate at 27d35f85: Rust 2195 passed, 0 failed, 32 ignored; desktop 653 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Not yet tried by hand in a window.

Pull request 1029 merged: each turn played with a program begins with the plan of the day; Hannibal and the Falklands War can be played together too. Gate at cd66d365: Rust 2206 passed, 0 failed, 32 ignored; desktop 661 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Whole games with every proposal taken are the programs' own.

Pull request 1030 merged: the scenario's page tells which program knows it, to play with or to watch; every program gives reasons. Gate at 6803b0c7: Rust 2208 passed, 0 failed, 33 ignored; desktop 663 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Enter begins the game again after a side with a program is clicked.

Pull request 1032 merged: a common game ends with the person's own result, the plan gives one reason for several rows, and a demand to withdraw shows its city. Gate at db811c67: Rust 2208 passed, 0 failed, 33 ignored; desktop 663 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. The top bar cuts no words with a wider font.

Pull request 1033 merged: the programs beside a person remember the ways they have searched; the plan stands sooner late in Hannibal. Gate at e8adcb3e: Rust 2208 passed, 0 failed, 33 ignored; desktop 663 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Their games are the same, order for order.

Pull request 1034 merged: each civ's cities are worked as its turn begins (2^40), ships only by open water (2^42), the West Roman program wins 21 of 24, and a new game has the original's last choices. Gate at 01b6ab16: Rust 2223 passed, 0 failed, 33 ignored; desktop 666 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. New games only; older ones play as before.

Pull request 1035 merged: the plan of the day stands three times sooner in the window. Gate at 6e19a680: Rust 2223 passed, 0 failed, 33 ignored; desktop 666 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. The Fall of Rome's first list: 5.6 seconds where it took 17.

Pull request 1036 merged: the card of an attack says whom it is against. Gate at 1df77ab5: Rust 2224 passed, 0 failed, 33 ignored; desktop 667 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. A test holds the longest card.

Pull request 1037 merged: a recorded game names the edition of its scenario. Gate at dc89f1a5: Rust 2233 passed, 0 failed, 33 ignored; desktop 676 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Tried with both real editions of Ancient Empires 3500 BC.

Pull request 1038 merged: a larger map of the world with switches, and a page of facts about the standard AI's games. Gate at 7f00f7c9: Rust 2255 passed, 0 failed, 34 ignored; desktop 698 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Looked at in the real desktop window at 2000x1170.

Pull request 1039 merged: the page of a scenario puts the AI partner first; the start screen sorts and scrolls; corrections of the overview map. Gate at 2e877685: Rust 2274 passed, 0 failed, 34 ignored; desktop 718 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Looked at in the real desktop window at 1882x1063 with 30 scenarios.

Pull request 1041 merged: the AI plays at a switch, with the controls of a recorder; each scenario says what the standard AI achieves. Gate at b50e7c4e: Rust 2298 passed, 0 failed, 36 ignored; desktop 742 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Played in the real desktop window at 2000x1170 from the start page on. (The browser checks ran one commit earlier; only a test's words changed since.)

Pull request 1044 merged: six colour schemes; the standard AI's figures are told for the side one is meant to play. Gate at 20d441f7: Rust 2308 passed, 0 failed, 36 ignored; desktop 752 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Looked at in the real desktop window in all schemes.

Pull request 1045 merged: the standard AI leads a person's side with a file of tweaks; a library of common fixes and a way to try them. Gate at 7659f5f5: Rust 2316 passed, 0 failed, 36 ignored; desktop 753 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Tried end to end: three lines win 5 of 8 practice games as the Confederates on Prince, where the AI alone wins 1.

Pull request 1046 merged: New Game is one page, with four kinds of game and modpacks; the original's AI is the usual opponent. Gate at b2dffef1: Rust 2350 passed, 0 failed, 36 ignored; desktop 773 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Looked at in the real desktop window with nine real modpacks.

Pull request 1049 merged: the Confederates of The American Civil War are the fourth AI partner; The Rise of Rome is solved on Prince; a person's seat computes a third to a half less. Gate at 698ed355: Rust 2364 passed, 0 failed, 36 ignored; desktop 784 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Played in the real desktop window from the start page on.

Pull request 1050 merged: the Ptolemies of The Rise of Rome are the fifth AI partner; a scenario can be shown with a modpack's pictures; large worlds compute about three times as fast. Gate at f1e8b305: Rust 2370 passed, 0 failed, 36 ignored; desktop 787 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Looked at in the real desktop window; both tweak partners play their judged games order for order.

Pull request 1051 merged: the standard AI can sit beside a person in every game, and the scenarios' cards say what it reaches. Gate at 22ec191b: Rust 2379 passed, 0 failed, 37 ignored; desktop 796 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Looked at in the real desktop window; both tweak partners play their judged games order for order.

Pull request 1054 merged: every scenario has a result of the standard AI on its card; the panel's controls stand still; the French of The American Revolution are a partner. Gate at 4096fbb8: Rust 2385 passed, 0 failed, 37 ignored; desktop 803 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Looked at in the real desktop window; both tweak partners play their judged games order for order.

Pull request 1055 merged: the Seleucids and the Carthaginians of The Rise of Rome are partners; three sides of that scenario have one. Gate at f011023b: Rust 2387 passed, 0 failed, 37 ignored; desktop 805 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Looked at in the real desktop window; all three tweak programs play a judged game order for order.

Pull request 1056 merged: the Americans of The American Revolution are a partner; the standard AI beside a person changes its government, and judged partners play on as judged. Gate at 758cb74e: Rust 2388 passed, 0 failed, 37 ignored; desktop 805 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. All judged programs led by tweaks play their games order for order.

Pull request 1057 merged: ten more sides have a partner, in The Great War, Zeus, Hidden, WW79, The Mongol Horde, East Wind and The Fall of Rome; the Vandals have a better AI without gold. Gate at 739dd723: Rust 2388 passed, 0 failed, 37 ignored; desktop 805 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Looked at in the real desktop window; all five tweak programs play a judged game order for order.

Pull request 1058 merged: Ancient Empires 1200 BC has one AI for five sides, far better than the standard AI, though none wins. Gate at 58dcd542: Rust 2388 passed, 0 failed, 37 ignored; desktop 805 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Looked at in the real desktop window; all six tweak programs play a judged game order for order.

Pull request 1059 merged: the scenarios' results are renewed with the standard AI that changes its government; the New Game page has a place for a partner; the partner check plays 21 judged games. Gate at a824fba9: Rust 2390 passed, 0 failed, 37 ignored; desktop 807 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. All 21 recorded games of the partners play order for order.

Pull request 1061 merged: a partner wins standard games, 17 of 24 by spaceship; every new game is recorded. Gate at fecfbff3: Rust 2398 passed, 0 failed, 38 ignored; desktop 813 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. Played in the real desktop window from the New Game page on; all 26 recorded games of the partners play order for order.

Pull request 1062 merged: a partner for the Romans in The Rise of Rome, 15 of 24, and three better AIs. Gate at 589a5224: Rust 2398 passed, 0 failed, 38 ignored; desktop 813 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. The four new programs won their recorded games from the client's built-in files alone.

Pull request 1063 merged: The Rise of Rome by peace and wonders: Seleucids 24 of 24, Macedonians 19 of 24. Gate at cef5762e: Rust 2398 passed, 0 failed, 38 ignored; desktop 813 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. All 36 recorded games of the partners play order for order.

Pull request 1064 merged: the partner for standard games, third version, 35 of 48. Gate at b264b1aa: Rust 2398 passed, 0 failed, 38 ignored; desktop 813 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. All 36 recorded games of the partners play order for order.

Pull request 1065 merged: a prompt for sides that never won and came near, on any level. Gate at 2b129bb1: Rust 2398 passed, 0 failed, 38 ignored; desktop 813 passed, 0 failed; browser, Python and goldens green; GitHub's checks green. The download commands of the prompt were run as they stand.

Rows 28 (second version) and 29, gate (2026-12-26): at `ce5f77e4`, every step of `make test` green (Rust: 1309 passed 0 failed 28 ignored), desktop suite 222 passed, `make check-browser` green; Fall of Rome watched headless with both bots gives the objectives it gave before (36 with seed 1, 13 with seed 7).

Row 28, first version, gate (2026-12-26): at `266bf6c2`, every step of `make test` green (Rust: 1305 passed 0 failed 27 ignored), desktop suite 221 passed, `make check-browser` green; Fall of Rome watched in the browser client to turn 113.

Row 8 and row 9, second part, gate (2026-12-26): at `0b9e1b10`, every step of `make test` green, desktop suite 212 passed, `make check-browser` green. The 14 long games of row 8 with a stuck transport were played again after the repair: 0 missing locals.

Row 9, first part, and row 10, gate (2026-12-26): at `ae3c91ca`, every step of `make test` green (Rust: 1276 passed 0 failed 25 ignored), desktop suite 211 passed, `make check-browser` green. Games of computer civs alone do not change (`fragments/row9.md`), so the eight games were not measured again.

Row 23, last part, gate (2026-12-26): at `81267ed2` (#883), every step of `make test` green (Rust: 1250 passed 0 failed 23 ignored), desktop suite 202 passed, `make check-browser` green; the eight games measured on that commit.

Rows 13, 27 and row 23, fourth part, gate (2026-12-26): at `49bf843a`, every step of `make test` green (Rust: 1244 passed 0 failed 23 ignored), desktop suite 201 passed, `make check-browser` green. No policy changes, so the eight games were not measured again.

Row 23, third part, gate (2026-12-26): at `7339506b`, every step of `make test` green (Rust: 1234 passed 0 failed 23 ignored), desktop suite 200 passed, `make check-browser` green. The first gate of this merge failed: a desktop test met an event box, and the check of the installed original save overflowed a test thread's stack; both repaired.

Row 7 and row 23, second part, gate (2026-12-26): at `a773ff8c`, every step of `make test` green (Rust: 1227 passed 0 failed 23 ignored), desktop suite 200 passed, `make check-browser` green; the staged visits and the four whole-decision comparisons match; the eight games measured on that commit.

Row 23, first part, gate (2026-12-26): at `a5cfc691` (#873, #870), every step of `make test` green (Rust: 1221 passed 0 failed 20 ignored), desktop suite 200 passed, `make check-browser` green. Generated games have no events and do not change.

Row 26 gate (2026-12-26): at `1dec932c` (#888), every step of `make test` green (Rust: 1217 passed 0 failed 20 ignored), desktop suite 200 passed, `make check-browser` green. No play changes.

Row 6 gate (2026-12-26): at `c510f7e6`, every step of `make test` green in parts (Rust: 1145 passed 0 failed 19 ignored), desktop suite 190 passed, `make check-browser` green.

Rows 3, 14, 15 and 18 to 20 gate (2026-12-26): at `2375b9e7`, all merged, every step of `make test` green in parts (Rust: 1173 passed 0 failed 20 ignored), desktop suite 197 passed, `make check-browser` green.

Rows 24 and 25 gate (2026-12-26): at `6453fb55` (#878, #876), every step of `make test` green (Rust: 1215 passed 0 failed 20 ignored), desktop suite 200 passed, `make check-browser` green. Headless campaigns never wake the barbarians, so the eight games were not measured again.

Row 25, first part, gate (2026-12-26): at `0a4dbe4e` (#875, #874), every step of `make test` green (Rust: 1205 passed 0 failed 20 ignored), desktop suite 198 passed, `make check-browser` green. No world of an ordinary game changes, so the eight games were not measured again.

Rows 16, 17, 21 and 22 gate (2026-12-26): at `19d04e63`, all merged, every step of `make test` green in parts (Rust: 1194 passed 0 failed 20 ignored), desktop suite 198 passed, `make check-browser` green; the eight games measured on that commit.
