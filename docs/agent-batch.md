# Human-seat experiments with generated campaigns

This is an external MCP client for the scope of decision 0008. One player uses HumanSession. The opponents use builtin-1. Install Python 3.10+ and Rust, then run from the repository root.

```sh
cargo build --release -p totctl
python3 tools/check_agent_batch.py target/release/totctl
python3 tools/agent_batch.py /tmp/paired --width 32 --height 16 --civs 2 --rounds 600 --timeout 150
python3 tools/agent_batch.py /tmp/original --rules "$CIVTOT_HOME/Original/Rules.txt" --rounds 100
```

Use the local filename casing for Original. The first demonstration combines the authored campaign rules and built-in settings under engine tests. The last command requires private rules and has not been measured. Neither command loads a save or a scenario.

Each seed starts two separate processes at level 2 with player 1. Both policies attempt founding and defender production. Advance also sends spare units towards remembered cities and tries occupation. The client reads the filtered view during play. The engine validates commands. Inspect the order log for refusals, especially blocked moves and defended cities. An unsupported choice ends the attempt. Only an explicit conquest by player 1 earns a win. Date limits can contain a civilization number. The field alone proves nothing.

Use one writer per directory. Restart the same experiment to reuse completed jobs including failures. `--workers 4` runs four separate engine processes and can be changed when resuming the batch. A partial temporary directory is ignored. The manifest pins the actual binary, runner and rules by SHA-256. Each summary records the final report, timings and recording identity. The driver invokes record verify in a fresh process for every exported session. Verification means the recording replays, even when the policy stopped early. Treat raw output as private. The integration check simulates an interrupted run and tests rejection of a modified recording.

## Offline walkthroughs

Build the chosen engine commit in a separate worktree. Pass that binary and its commit together for the entire series.

```sh
python3 tools/agent_batch.py "$OUT" --exe "$PINNED_TOTCTL" --engine-revision "$ENGINE_SHA" \
  --width 32 --height 16 --civs 2 --rounds 100 --seeds 7 --policies advance --walkthrough
```

Successful, independently replayed sessions produce `index.html` in each run directory. The page uses observed tiles, owned and visible pieces, known cities, treasury, government and research from the player API. It displays accepted order counts and turn-by-turn review. Inspect the result banner before sharing. A round limit or date limit stays a limit. The export includes the engine, rules and recording fingerprints, plus the optional engine commit. The live view frames come from the player API, while the independent verifier checks the recording. The runner records walkthrough capture and rendering times and validates the HTML digest on a resumed batch.

## Measurements

Linux x86-64 on shared AMD EPYC 9V74, release totctl e6ebfef71f31, rules 81f90157e936, seeds 3, 7, 11. The six small games above all reached turn 521 in 2020 by date limit. All six verified and none won. Cumulative play time ranged from 0.009–0.018 s at ten transitions, 0.075–0.261 s at 100, 0.358–0.715 s at 250 and 0.915–2.383 s at 520. Export added about 0.26–1.60 s and verification 0.27–1.63 s per game. Recordings were 111,559–125,457 bytes. Startup was not isolated. These are tiny generated campaigns with a weak policy. See [the comparison](experiment-comparison.md) for limits.

The December 26 series used engine commit `a120d7b54863eac25b5ce4b5780b883f37a06db8`. All six 32×16 authored campaigns reached the same date limit. Play took 0.59–2.67 s, replay verification 0.17–1.75 s, and recordings were 111,563–125,457 bytes. Three separate cap-100 walkthrough runs from the pinned worktree produced byte-identical 24,772-byte recordings and HTML. Play took 0.142–0.146 s including collecting the player frames, and verification took 0.032–0.033 s. With original ToT rules, a different workload of 80×50, five civilizations, hold, and a 100-transition cap took 0.94–1.20 s to play and 0.42–0.53 s to verify across three runs. All three 22,672-byte transcripts matched. Concurrent jobs shared four allocated CPU cores.

A throughput test used seeds 1–50, both policies, 32×16 maps, two civilizations, authored rules and the same pinned engine. Each batch stopped after 100 transitions per attempt. Three one-worker batches of 100 took 13.30–15.30 s. Three four-worker batches took 5.75–5.96 s. All 600 recordings verified, and the digest of each attempt matched its counterpart in every batch. Each batch retained about 2.31 MB of recordings. This measures capped runs with fresh play and replay processes.
