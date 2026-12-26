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

Use one writer per directory. Restart the identical command to reuse completed jobs including failures. A partial temporary directory is ignored. The manifest pins the actual binary, runner and rules by SHA-256. Each summary records the final report, timings and recording identity. The driver invokes record verify in a fresh process for every exported session. Verification means the recording replays, even when the policy stopped early. Treat raw output as private. The integration check simulates an interrupted run and tests rejection of a modified recording.

## Measurements

Linux x86-64 on shared AMD EPYC 9V74, release totctl e6ebfef71f31, rules 81f90157e936, seeds 3, 7, 11. The six small games above all reached turn 521 in 2020 by date limit. All six verified and none won. Cumulative play time ranged from 0.009–0.018 s at ten transitions, 0.075–0.261 s at 100, 0.358–0.715 s at 250 and 0.915–2.383 s at 520. Export added about 0.26–1.60 s and verification 0.27–1.63 s per game. Recordings were 111,559–125,457 bytes. Startup was not isolated. These are tiny generated campaigns with a weak policy. See [the comparison](experiment-comparison.md) for limits.
