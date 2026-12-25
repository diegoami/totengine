# Track X slice 10, native chooser and wrapper together (#119)

`engine::original_production::chooser_wrapper::choose_and_apply` projects the wrapper's city, wonder-cost, ownership and group facts from the chooser snapshot. The application adds its pre-call unit counts, raw wonder locations, notice flags and autoplay status. The chooser receives the counts after the wrapper removes the queried city's old unit. Both outcomes survive the call, in application order, and the RNG is published after the wrapper accepts the chooser response. Queries operate on the caller's disposable staging view. The entry point has no gameplay caller.

The native probe runs `0x434d81` with the genuine chooser. It captures the original chooser's memory at entry and before the wrapper applies its answer. The independent chooser fact probe runs from that captured entry and reproduces all captured game data and scratch bytes at chooser return. The Rust test checks chooser scores, staged effects and RNG from that same entry, then checks the wrapper's final production counts and ordered writes against the complete original wrapper call. It uses no recorded chooser reply to drive the application.

Nine paired contexts cover the early unit and unit ceiling exits, a scored production change, wonder abandonment, irrigation, building sales and airlifts. The contexts include six old-unit queue decrements and five interception draws. A directed case crosses the high-attack unit's queue limit. The native chooser produces different unit scores with two queued before the call and one queued after the wrapper's decrement. Presentation stubs record notice requests. The comparison covers synthetic single-map computer contexts in the existing chooser scope. Wine, MGE and OpenCiv2 reference runs were outside this subtask.

## Registry entries

Register `original-production-chooser-wrapper.json` and `original-production-chooser-wrapper-vectors.txt` in `docs/evidence/README.md`. Run `tools/original_production_chooser_wrapper_check.py --check docs/evidence` with the original fixture and probe Python. Add the probe to the Makefile `py_compile` gate.

Register `docs/evidence/mutations/original-production-chooser-wrapper.json` with `crates/engine/src/original_production/chooser_wrapper.rs` and the test filter `native_chooser_wrapper`. The bridge mutations cover the decremented count handoff, the recommendation arguments, chooser effects and RNG, wrapper writes, and the wonder and presentation inputs.

In `AGENTS.md` and `docs/tracks/STATUS.md`, record the shared-world chooser-to-wrapper replay alongside the separate chooser and wrapper evidence. The repository-level module list registers `chooser_wrapper` for this unwired entry point.
