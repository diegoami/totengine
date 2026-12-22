# Track K: experiment batches (#204, generated worlds)

## CHANGELOG.md

- **Experiment batches** (#204, generated worlds): `totctl experiment resume`
  finishes an interrupted run byte-identically and refuses a changed manifest;
  `compare` names the first round and order where two campaign recordings
  diverge; `report` lists stop reasons, stalls and failures, with objectives
  left unknown. `run` now also writes `batch.json`; recordings and summaries
  are unchanged. Scenario starts stay open (#197). See
  docs/experiment-manifests.md.

## AGENTS.md

- `totctl experiment check|run|resume|compare|report` runs headless
  generated-world batches (#203/#204): docs/experiment-manifests.md. Scenario
  starts wait for #197.

## docs/manual.md

No change: the user guide does not cover `totctl experiment`.
