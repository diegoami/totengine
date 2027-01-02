# Mutation lists

Each file is a list of `[name, old_text, new_text]` for `tools/mutation_check.py`: break the port one
way at a time and require the named test to fail. Re-run one with

    python3 tools/mutation_check.py FILE TEST docs/evidence/mutations/NAME.json

(on a clean tree; the tool restores the file). These are the lists behind the "N of N breakages killed"
claims of the slices from the Spy missions on (v0.25.0 review #667, #669). Lists for the earlier slices
(air units, Pillage, Go To, the incident check) were not kept; the evidence README names their
breakages in prose. A list is tied to the source text at the time: when the port changes, an
`old_text` may stop matching (`NOMATCH`), which the tool reports. Counts here can exceed the prose's
when a later fix added breakages.

| List | File | Test filter | Breakages |
| --- | --- | --- | --- |
| `colours.json` | `crates/totui/src/client/colours.rs` | `client::tests::colours` | 9 |
| `schemes.json` | `crates/totui/src/client/schemes.rs` | `client::tests::colours` | 9 |
| `forecast.json` | `crates/engine/src/forecast.rs` | `forecast` | 20 |
| `battle-shown.json` | `crates/engine/src/fights.rs` | `fights` | 11 |
| `demographics.json` | `crates/engine/src/demographics.rs` | `demographics` | 34 |
| `battle-city-loss.json` | `crates/engine/src/combat.rs` | `native_battle_city_loss` | 12 |
| `battle-missile-move.json` | `crates/engine/src/movement.rs` | `battle_missile` | 7 |
| `battle-missile-strike.json` | `crates/engine/src/air.rs` | `battle_missile` | 6 |
| `battle-missile-order.json` | `crates/engine/src/player.rs` | `battle_missile` | 2 |
| `wonder-expiry-cache.json` | `crates/tot-kit/src/rules.rs` | `wonder_expiry_` | 5 |
| `original-production-situation.json` | `crates/engine/src/original_production/situation.rs` | `native_situation` | 28 |
| `original-production-eligibility.json` | `crates/engine/src/original_production/eligibility.rs` | `native_eligibility` | 72 |
| `original-production-effects.json` | `crates/engine/src/original_production/effects.rs` | `native_production_effects` | 67 |
| `original-production-home.json` | `crates/engine/src/original_production/home_improvements.rs` | `native_home_improvement` | 61 |
| `original-production-war-coast.json` | `crates/engine/src/original_production/war_coast_improvements.rs` | `native_war_coast` | 63 |
| `original-production-wonders.json` | `crates/engine/src/original_production/wonders.rs` | `native_wonders` | 82 |
| `original-production-envoys.json` | `crates/engine/src/original_production/envoys.rs` | `native_envoy` | 62 |
| `original-production-units.json` | `crates/engine/src/original_production/units.rs` | `native_production_units` | 112 |
| `original-production-composed.json` | `crates/engine/src/original_production/chooser.rs` | `native_composed` | 15 |
| `original-production-wrapper.json` | `crates/engine/src/original_production/wrapper.rs` | `native_production_wrapper` | 50 |
| `original-production-chooser-wrapper.json` | `crates/engine/src/original_production/chooser_wrapper.rs` | `native_chooser_wrapper` | 7 |
| `original-production-state.json` | `crates/engine/src/original_production/state.rs` | `native_production_state` | 56 |
| `ai-work-notes.json` | `crates/engine/src/ai_ferry/notes.rs` | `native_e6_work_notes` | 6 |
| `ai-live-city-notes.json` | `crates/engine/src/native_ai/production.rs` | `native_e6_city_phase` | 1 |
| `ai-live-plan-notes.json` | `crates/engine/src/native_ai/notes.rs` | `native_e6_` | 3 |
| `ai-live-battle-notes.json` | `crates/engine/src/combat.rs` | `native_e6_battle` | 1 |
| `ai-live-pillage-notes.json` | `crates/engine/src/pillage.rs` | `native_e6_manual_pillage` | 1 |
| `ai-live-pillage-driver.json` | `crates/engine/src/native_ai/run.rs` | `a_unit_pillages_beside_a_persons_city` | 1 |
| `ai-ship-support.json` | `crates/engine/src/ferry_helpers.rs` | `native_ship_support_vectors` | 20 |
| `ai-ship-cargo.json` | `crates/engine/src/transport.rs` | `native_ship_cargo_vectors` | 11 |
| `ai-ship-admission.json` | `crates/engine/src/native_ai.rs` | `native_ship_crosses_with_passengers` | 1 |
| `ai-ship-dispatch.json` | `crates/engine/src/native_ai/run.rs` | `native_ship_crosses_with_passengers` | 1 |
| `ai-ship-sailing.json` | `crates/engine/src/transport.rs` | `native_ship_crosses_with_passengers` | 1 |
| `ai-flight-dispatch.json` | `crates/engine/src/native_ai/run/flight.rs` | `native_flight_dispatch_vectors` | 10 |
| `ai-flight-recovery.json` | `crates/engine/src/native_ai/run/flight.rs` | `native_flight_returns_a_fighter_to_its_city` | 1 |
| `ai-flight-placement.json` | `crates/engine/src/native_ai/run/flight.rs` | `native_flight_launches_a_nuclear_missile` | 2 |
| `ai-flight-strike.json` | `crates/engine/src/native_ai/step.rs` | `native_flight_launches_a_nuclear_missile` | 1 |
| `ai-work-site.json` | `crates/engine/src/original_production/state/work_sites.rs` | `native_e6_land_work_sites` | 10 |
| `ai-work-scratch.json` | `crates/engine/src/original_production/state/work_sites.rs` | `native_e6_worked_tiles_supply` | 5 |
| `ai-refresh-live-move.json` | `crates/engine/src/movement.rs` | `native_e6_movement_and_creation` | 1 |
| `ai-refresh-live-create.json` | `crates/engine/src/allocation.rs` | `native_e6_movement_and_creation` | 1 |
| `ai-refresh-live-dispatch.json` | `crates/engine/src/native_ai/refresh.rs` | `native_e6_movement_and_creation` | 2 |
| `original-production-call.json` | `crates/engine/src/native_ai/production.rs` | `production_call_` | 6 |
| `capture-partisans.json` | `crates/engine/src/capture_partisans.rs` | `native_capture_partisan` | 51 |
| `capture-production.json` | `crates/engine/src/capture_production.rs` | `native_capture_production` | 29 |
| `capture-units.json` | `crates/engine/src/capture_units.rs` | `native_capture_units` | 22 |
| `capture-notices.json` | `crates/engine/src/capture_notices.rs` | `native_capture_notice` | 30 |
| `capture-effects.json` | `crates/engine/src/capture_effects.rs` | `native_capture_effects` | 50 |
| `civil-war.json` | `crates/engine/src/civil_war.rs` | `native_civil_war` | 42 |
| `unit-place.json` | `crates/engine/src/unit_place.rs` | `unit_place::` | 27 |
| `refresh.json` | `crates/engine/src/refresh.rs` | `refresh::` | 46 |
| `stack-integrity.json` | `crates/engine/src/stack_integrity.rs` | `stack_integrity::` | 17 |
| `palette.json` | `crates/engine/src/palette.rs` | `palette::` | 10 |
| `map-select.json` | `crates/engine/src/map_select.rs` | `map_select::` | 18 |
| `host-new-civ.json` | `crates/engine/src/civil_war.rs` | `civil_war::tests::hosting` | 10 |
| `displace-units.json` | `crates/engine/src/removal.rs` | `dispatcher_tests` | 8 |
| `unit-place-wiring.json` | `crates/engine/src/allocation.rs` | `unit_place::` | 4 |
| `staged-arrival-claim.json` | `crates/engine/src/player.rs` | `installed_turn49_exchange_approach` (install) | 2 |
| `unit-create.json` | `crates/engine/src/unit_create.rs` | `unit_create::` | 47 |
| `ai-missile.json` | `crates/engine/src/ai_missile.rs` | `native_missile_launch_vectors` | 21 (2 survivors: `ai-missile-survivors.json`) |
| `ai-diplomat.json` | `crates/engine/src/ai_diplomat.rs` | `native_diplomat_target_vectors` | 30 |
| `ai-diplomat-whole.json` | `crates/engine/src/ai_diplomat.rs` | `diplomat_whole_land_replay` | 10 |
| `ai-envoy-runtime.json` | `crates/engine/src/native_ai/run.rs` | `whole_runtime_returns` | 6 |
| `ai-envoy-arrival.json` | `crates/engine/src/native_ai/step.rs` | `native_step_` | 2 |
| `ai-caravan.json` | `crates/engine/src/ai_caravan.rs` | `native_caravan_city_choice_vectors` | 39 |
| `ai-caravan-whole.json` | `crates/engine/src/ai_caravan.rs` | `caravan_whole_land_replay` | 6 |
| `ai-rest.json` | `crates/engine/src/ai_rest.rs` | `native_rest_head_vectors` | 20 |
| `ai-rest-site.json` | `crates/engine/src/ai_rest.rs` | `native_rest_site_vectors` | 24 |
| `ai-rest-founder.json` | `crates/engine/src/ai_rest.rs` | `native_rest_founder_vectors` | 19 |
| `ai-rest-partisan.json` | `crates/engine/src/ai_rest.rs` | `native_rest_partisan_vectors` | 25 |
| `ai-rest-claim.json` | `crates/engine/src/ai_rest.rs` | `native_rest_claim_vectors` | 18 |
| `ai-rest-gates.json` | `crates/engine/src/ai_rest.rs` | `native_rest_gates_vectors` | 19 |
| `ai-rest-heal.json` | `crates/engine/src/ai_rest.rs` | `native_rest_heal_vectors` | 45 |
| `ai-ferry-stack.json` | `crates/engine/src/ai_ferry.rs` | `native_ferry_stack_vectors` | 33 |
| `ai-ferry-role4.json` | `crates/engine/src/ai_ferry.rs` | `native_ferry_role4_vectors` | 25 |
| `ai-ferry-role4b.json` | `crates/engine/src/ai_ferry.rs` | `native_ferry_role4b_vectors` | 54 |
| `ai-ferry-entry.json` | `crates/engine/src/ai_ferry.rs` | `native_ferry_entry_vectors` | 27 |
| `ai-ferry-city.json` | `crates/engine/src/ai_ferry.rs` | `native_ferry_city_vectors` | 36 (+2 equivalent: `ai-ferry-city-survivors.json`) |
| `ai-ferry-war-city.json` | `crates/engine/src/ai_ferry.rs` | `native_ferry_war_city_vectors` | 34 |
| `ai-ring-gate.json` | `crates/engine/src/ai_ferry/ring.rs` | `native_ring_gate` | 32 |
| `ai-ring-scan.json` | `crates/engine/src/ai_ferry/ring.rs` | `native_ring_scan` | 42 |
| `ai-ring-flag.json` | `crates/engine/src/ai_ferry/ring.rs` | `native_ring_flag` | 56 |
| `ai-ring-act.json` | `crates/engine/src/ai_ferry/ring.rs` | `native_ring_act` | 49 |
| `ai-ring-tail.json` | `crates/engine/src/ai_ferry/ring.rs` | `native_ring_tail` | 17 (+1 equivalent, below) |
| `ai-ring-search.json` | `crates/engine/src/ai_ferry/ring.rs` | `native_ring_search` | 31 (+1 equivalent, below) |
| `ai-ferry-foreign.json` | `crates/engine/src/ai_ferry/pickers.rs` | `native_ferry_foreign` | 55 (+2 equivalents, below) |
| `ai-ferry-trade.json` | `crates/engine/src/ai_ferry/pickers.rs` | `native_ferry_trade` | 47 (+2 equivalents, below) |
| `ai-ferry-own.json` | `crates/engine/src/ai_ferry/pickers.rs` | `native_ferry_own` | 25 |
| `ai-ferry-explore.json` | `crates/engine/src/ai_ferry/pickers.rs` | `native_ferry_explore` | 47 (+2 equivalents, below) |
| `ai-ferry-partisan.json` | `crates/engine/src/ai_ferry/pickers.rs` | `native_ferry_partisan` | 25 (+3 equivalents, below) |
| `ai-ferry-hunt.json` | `crates/engine/src/ai_ferry/pickers.rs` | `native_ferry_hunt` | 29 (+1 equivalent, below) |
| `ai-settler-site.json` | `crates/engine/src/ai_ferry/settler.rs` | `native_settler_site` | 50 (+5 equivalents, below) |
| `ai-settler-found.json` | `crates/engine/src/ai_ferry/settler.rs` | `native_settler_found` | 13 |
| `ai-settler-maps.json` | `crates/engine/src/ai_ferry/settler.rs` | `native_settler_maps` | 6 |
| `ai-settler-maps2.json` | `crates/engine/src/ai_ferry/settler.rs` | `native_settler_job` | 15 |
| `ai-settler-job.json` | `crates/engine/src/ai_ferry/settler.rs` | `native_settler_ask` | 58 (+3 equivalents, below) |
| `ai-settler-work.json` | `crates/engine/src/ai_ferry/settler.rs` | `native_settler_work` | 38 |
| `ai-settler-dest.json` | `crates/engine/src/ai_ferry/settler.rs` | `native_settler_dest` | 78 (+1 equivalent, below) |
| `ai-settler-site2.json` | `crates/engine/src/ai_ferry/settler.rs` | `native_settler_site2` | 82 (+4 equivalents, below) |
| `ai-settler-city.json` | `crates/engine/src/ai_ferry/settler.rs` | `native_settler_city` | 119 (+1 equivalent, below) |
| `ai-settler-driver.json` | `crates/engine/src/native_ai/run.rs` | `settler_whole_` | 5 |
| `ai-settler-dispatch.json` | `crates/engine/src/native_ai/run.rs` | `native_settler_dispatch` | 10 |
| `ai-settler-runtime.json` | `crates/engine/src/native_ai/run.rs` | `settler_whole_` | 2 |
| `ai-settler-region.json` | `crates/engine/src/native_ai/frame.rs` | `settler_whole_generated_landmass` | 1 |
| `ai-settler-admission.json` | `crates/engine/src/native_ai.rs` | `settler_whole_existing_road_job` | 1 |
| `ai-air-budget.json` | `crates/engine/src/ai_ferry/air.rs` | `native_air_budget` | 36 (+2 equivalents, below) |
| `ai-air-target.json` | `crates/engine/src/ai_ferry/air.rs` | `native_air_target` | 53 |
| `ai-air-land.json` | `crates/engine/src/ai_ferry/air.rs` | `native_air_land` | 43 (+1 equivalent, below) |
| `ai-air-bomb.json` | `crates/engine/src/ai_ferry/air.rs` | `native_air_bomb` | 68 (+1 equivalent, below) |
| `ai-air-approach.json` | `crates/engine/src/ai_ferry/air.rs` | `native_air_approach` | 57 (+2 equivalents, below) |
| `ai-air-fly.json` | `crates/engine/src/ai_ferry/air.rs` | `native_air_fly` | 57 (+3 equivalents, below) |
| `ai-air-raid.json` | `crates/engine/src/ai_ferry/air.rs` | `native_air_raid` | 62 (+11 not reachable or equivalent, below) |
| `ai-air.json` | `crates/engine/src/ai_ferry/air.rs` | `native_air_routine` | 41 (+4 not reachable or equivalent, below) |
| `ai-notes.json` | `crates/engine/src/ai_ferry/notes.rs` | `native_notes` | 67 (+3 equivalents, below) |
| `ai-tail.json` | `crates/engine/src/ai_ferry/tail.rs` | `native_tail` | 46 |
| `ai-apply.json` | `crates/engine/src/ai_ferry/tail.rs` | `native_apply` | 27 (+1 equivalent, below) |
| `ai-goto.json` | `crates/engine/src/ai_ferry/goto_block.rs` | `native_goto` | 49 (+2 equivalents, below) |
| `ai-role1.json` | `crates/engine/src/ai_ferry/role1.rs` | `native_role1` | 74 |
| `ai-join.json` | `crates/engine/src/ai_ferry/join.rs` | `native_join` | 32 |
| `ai-walk.json` | `crates/engine/src/ai_ferry/walk.rs` | `native_walk` | 42 |
| `ai-tile.json` | `crates/engine/src/ai_ferry/tile.rs` | `native_tile` | 57 (+2 equivalents, below) |
| `ai-score.json` | `crates/engine/src/ai_ferry/score.rs` | `native_score` | 103 (+1 equivalents, below) |
| `ai-dir.json` | `crates/engine/src/ai_ferry/penalty.rs` | `native_dir` | 21 (+2 equivalents, below) |
| `ai-terr.json` | `crates/engine/src/ai_ferry/terr.rs` | `native_terr` | 70 (+1 equivalents, below) |
| `ai-pick.json` | `crates/engine/src/ai_ferry/pick.rs` | `native_pick` | 48 |
| `ai-foe.json` | `crates/engine/src/ai_ferry/foe.rs` | `native_foe` | 38 (+1 equivalents, below) |
| `ai-hold.json` | `crates/engine/src/ai_ferry/hold.rs` | `native_hold` | 43 (+1 equivalents, below) |
| `ai-seize.json` | `crates/engine/src/ai_ferry/seize.rs` | `native_seize` | 60 (+2 equivalents, below) |
| `ai-strike.json` | `crates/engine/src/ai_ferry/strike.rs` | `native_strike` | 104 (+1 equivalents, below) |
| `ai-empty.json` | `crates/engine/src/ai_ferry/empty.rs` | `native_empty` | 29 (+1 equivalents, below) |
| `ai-shore.json` | `crates/engine/src/ai_ferry/shore.rs` | `native_shore` | 22 |
| `ai-ahead.json` | `crates/engine/src/ai_ferry/ahead.rs` | `native_ahead` | 44 (+1 equivalents, below) |
| `ai-dispatch.json` | `crates/engine/src/ai_ferry/dispatch.rs` | `native_dispatch` | 22 |
| `ai-loop.json` | `crates/engine/src/ai_ferry/units_loop.rs` | `native_loop` | 53 (+3 equivalents, below) |
| `ai-human-loop.json` | `crates/engine/src/ai_ferry/human_loop.rs` | `native_human` | 183 (+4 equivalents, below) |
| `ai-whole.json` | `crates/engine/src/ai_ferry/compose.rs` | `native_whole` | 267 (+2 equivalents, below) |
| `unit-create-wiring.json` | `crates/engine/src/unit_create.rs` | `unit_create::` | 3 |
| `new-civ-end.json` | `crates/engine/src/new_civ.rs` | `new_civ::tests` | 57 |
| `site-helpers.json` | `crates/engine/src/site.rs` | `site::` | 54 |
| `start-position.json` | `crates/engine/src/new_civ.rs` | `native_start_position_vectors` | 31 |
| `new-civ.json` | `crates/engine/src/new_civ.rs` | `native_new_civ_vectors` | 52 |
| `central-city.json` | `crates/engine/src/civil_war.rs` | `native_central_city_and_transfer_vectors` | 15 |
| `alliance-cascade.json` | `crates/engine/src/cascade.rs` | `native_alliance_cascade_vectors` | 24 |
| `cascade.json` | `crates/engine/src/cascade.rs` | `native_war_cascade_vectors` | 26 |
| `cascade-wiring.json` | `crates/engine/src/cascade.rs` | `a_humans_` | 5 |
| `steal-tech.json` | `crates/engine/src/steal.rs` | `native_steal_technology_vectors` | 44 |
| `sabotage.json` | `crates/engine/src/sabotage.rs` | `native_industrial_sabotage_vectors` | 26 |
| `poison.json` | `crates/engine/src/poison.rs` | `native_poison_water_vectors` | 18 |
| `steal-pick.json` | `crates/engine/src/steal.rs` | `native_steal_pick_vectors` | 17 |
| `sabotage-list.json` | `crates/engine/src/sabotage.rs` | `native_sabotage_list_vectors` | 17 |
| `capital.json` | `crates/engine/src/capital.rs` | `native_capital_vectors` | 20 |
| `capital-consequences.json` | `crates/engine/src/capital.rs` | `a_human_capture_runs` | 4 |
| `loss-incident.json` | `crates/engine/src/incident.rs` | `native_loss_incident_vectors` | 22 |
| `treaty-break.json` | `crates/engine/src/treaty_break.rs` | `native_treaty_break_vectors` | 22 |
| `incite.json` | `crates/engine/src/incite.rs` | `native_incite_vectors` | 27 |
| `incite-incident.json` | `crates/engine/src/incite.rs` | `a_plain_incite` | 4 |
| `nuclear.json` | `crates/engine/src/nuclear.rs` | `native_nuclear_vectors` | 20 |
| `plant-nuclear.json` | `crates/engine/src/nuclear.rs` | `native_plant_nuclear_vectors` | 12 |
| `steal-list.json` | `crates/engine/src/steal.rs` | `native_steal_list_vectors` | 19 |
| `pillage-consequences.json` | `crates/engine/src/pillage.rs` | `the_players_pillage` | 4 |
| `make-aggression-step.json` | `crates/engine/src/treatymove.rs` | `a_human_attack_under_peace_runs` | 1 |
| `make-aggression-effects.json` | `crates/engine/src/effects.rs` | `a_human_attack_under_peace_runs` | 4 |
| `missile-strike.json` | `crates/engine/src/air.rs` | `native_missile_strike_vectors` | 11 |
| `region.json` | `crates/engine/src/region.rs` | `native_region_vectors` | 31 |
| `region-step-finder.json` | `crates/engine/src/step_finder.rs` | `native_region_vectors` | 5 |
| `ai-pillage-2.json` | `crates/engine/src/pillage.rs` | `native_ai_pillage_block_2` | 25 |
| `automate.json` | `crates/engine/src/automate.rs` | `native_automate_vectors` | 11 |
| `unit-ai-prologue.json` | `crates/engine/src/unit_ai.rs` | `native_unit_ai_prologue_vectors` | 28 |
| `ferry-search.json` | `crates/engine/src/ferry_search.rs` | `native_ferry_search` | 22 (+4 unreachable or equivalent: `ferry-search-survivors.json`) |
| `ferry-helpers.json` | `crates/engine/src/ferry_helpers.rs` | `native_ferry_helper` | 10 (+3 equivalent: `ferry-helpers-survivors.json`) |
| `coast-goto.json` | `crates/engine/src/coast_goto.rs` | `native_coast_goto` | 16 (+1 equivalent: `coast-goto-survivors.json`, an off-map tile is never ocean) |
| `explore-dir.json` | `crates/engine/src/explore.rs` | `native_explore_dir` | 17 (+4 unobservable or unreachable: `explore-dir-survivors.json`) |
| `unit-ai-prologue-f.json` | `crates/engine/src/unit_ai.rs` | `native_unit_ai_prologue_f_vectors` | 15 (the x < 0x50 test is unreachable on the 20-wide harness map) |
| `unit-ai-prologue-e.json` | `crates/engine/src/unit_ai.rs` | `native_unit_ai_prologue_e_vectors` | 21 |
| `unit-ai-prologue-d.json` | `crates/engine/src/unit_ai.rs` | `native_unit_ai_prologue_d_vectors` | 19 (+1 equivalent: `unit-ai-prologue-d-survivors.json`, only domain 2 reaches the humans test) |
| `unit-ai-prologue-c.json` | `crates/engine/src/unit_ai.rs` | `native_unit_ai_prologue_c_vectors` | 15 (+1 equivalent: `unit-ai-prologue-c-survivors.json`, the `own != 0` test follows `> 12`) |
| `stack-walk.json` | `crates/engine/src/stack_walk.rs` | `native_stack_walk` | 19 (+1 unreachable: `stack-walk-survivors.json`, the `0x800` limit needs a total of exactly 2048, out of reach of 16 unit slots) |
| `unit-ai-prologue-b.json` | `crates/engine/src/unit_ai.rs` | `native_unit_ai_prologue_b_vectors` | 20 |
| `victory.json` | `crates/engine/src/victory.rs` | `victory` | 67 |
| `tribe-restart.json` | `crates/engine/src/restart.rs` | `restart` | 46 |
| `tribe-restart-endings.json` | `crates/engine/src/victory.rs` | `restart` | 12 |
| `round-liveness.json` | `crates/engine/src/player.rs` | `a_civ_` | 2 |
| `session-turn-start.json` | `crates/engine/src/human.rs` | `victory_` | 1 |
| `tribes.json` | `crates/engine/src/tribes.rs` | `tribes::` | 26 |
| `pollution.json` | `crates/engine/src/pollution.rs` | `pollution` | 81 |
| `ai-purchase.json` | `crates/engine/src/ai_purchase.rs` | `ai_purchase` | 44 (one equivalent, below) |
| `ai-purchase-driver.json` | `crates/engine/src/native_ai/production/purchases.rs` | `native_purchase` | 13 |
| `map-transit.json` | `crates/engine/src/map_transit.rs` | `map_transit::` | 37 (+2 equivalents: `map-transit-survivors.json`) |
| `map-choice.json` | `crates/engine/src/map_choice.rs` | `map_choice::` | 26 |
| `map-crossing.json` | `crates/engine/src/map_crossing.rs` | `map_crossing::` | 111 |
| `map-transporter.json` | `crates/engine/src/map_transporter.rs` | `map_transporter::` | 18 |
| `no-schism.json` | `crates/engine/src/no_schism.rs` | `no_schism::` | 26 |
| `no-schism-capture.json` | `crates/engine/src/capital.rs` | `no_schism` | 15 |
| `no-schism-events.json` | `crates/engine/src/events.rs` | `no_schism` | 9 |
| `no-schism-effects.json` | `crates/engine/src/effects.rs` | `no_schism` | 2 |
| `no-schism-routes.json` | `crates/engine/src/capture.rs` | `no_schism` | 5 |
| `movement-step.json` | `crates/engine/src/movement.rs` | `movement::` | 33 |
| `movement-step-ai.json` | `crates/engine/src/ai.rs` | `a_refused_step` | 2 |
| `nuclear-blast.json` | `crates/engine/src/nuclear.rs` | `nuclear::` | 21 |
| `palace-waste.json` | `crates/engine/src/yields.rs` | `yields::` | 19 |
| `strategy-tables-clear.json` | `crates/engine/src/strategy_tables.rs` | `native_strategy_clear` | 19 |
| `strategy-tables-founders.json` | `crates/engine/src/strategy_tables.rs` | `native_strategy_founders` | 17 |
| `strategy-tables-units.json` | `crates/engine/src/strategy_tables.rs` | `native_strategy_units` | 63 |
| `strategy-tables-cities.json` | `crates/engine/src/strategy_tables.rs` | `native_strategy_cities` | 33 |
| `strategy-tables-lands.json` | `crates/engine/src/strategy_tables.rs` | `native_strategy_lands` | 68 |
| `strategy-tables-round.json` | `crates/engine/src/strategy_tables.rs` | `native_strategy_round` | 12 |
| `strategy-missions-drops.json` | `crates/engine/src/strategy_missions.rs` | `native_mission_drops` | 31 |
| `strategy-missions-stance.json` | `crates/engine/src/strategy_missions.rs` | `native_mission_stance` | 39 |
| `strategy-missions-units.json` | `crates/engine/src/strategy_missions.rs` | `native_mission_units` | 176 |
| `strategy-missions-close.json` | `crates/engine/src/strategy_missions.rs` | `native_mission_close` | 19 |
| `strategy-missions-whole.json` | `crates/engine/src/strategy_missions.rs` | `native_mission_whole` | 6 |
| `battle-modifiers.json` | `crates/engine/src/combat.rs` | `combat::tests::native_battle` | 64 |
| `battle-modifiers-odds.json` | `crates/engine/src/combat.rs` | `combat::tests::native_attack_odds` | 53 |
| `native-ai-step.json` | `crates/engine/src/native_ai/step.rs` | `native_ai::` | 38 |
| `native-ai-run.json` | `crates/engine/src/native_ai/run.rs` | `native_ai::` | 42 |
| `native-ai.json` | `crates/engine/src/native_ai.rs` | `native_ai::` | 23 |
| `native-ai-frame.json` | `crates/engine/src/native_ai/frame.rs` | `native_ai::` | 18 |
| `goto-loop.json` | `crates/engine/src/goto.rs` | `goto::tests` | 15 of 16; "the start is no tile of the walk" survives, before and after row 14 |
| `city-look.json` | `crates/engine/src/city_look.rs` | `city_look` | 13 |
| `events-apart.json` | `crates/engine/src/events.rs` | `come_apart` | 6 |
| `save-frames.json` | `crates/tot-kit/src/sav.rs` | `sav::` (`-p tot-kit --lib`) | 16 |
| `staged-talks.json` | `crates/engine/src/native_ai/parley.rs` | `native_staged_talks` | 18 |
| `staged-loop.json` | `crates/engine/src/native_ai.rs` | `the_loop_visits` | 5 |
| `move-unit.json` | `crates/engine/src/effects.rs` | `native_move_unit` | 15 |
| `further-types.json` | `crates/engine/src/original_production/situation.rs` | `types_past_the` | 2 |
| `further-types-answer.json` | `crates/engine/src/original_production/chooser_wrapper.rs` | `types_past_the` | 1 |
| `further-types-checksum.json` | `crates/engine/src/original_production/state.rs` | `further_types_are` | 2 |
| `old-save-numbered.json` | `crates/tot-kit/src/old_save.rs` | `old_save` (`-p tot-kit --lib`) | 7 |
| `sent-units.json` | `crates/engine/src/unit_orders.rs` | `goto::` | 2 |
| `no-ships.json` | `crates/engine/src/native_ai/production/inputs.rs` | `the_apollo` | 4 |
| `space-race.json` | `crates/engine/src/original_production/home_improvements.rs` | `space_race` | 7 |
| `destroy-civ.json` | `crates/engine/src/removal.rs` | `wiped_out` (needs `CIVTOT_HOME`) | 9 |
| `destroy-civ-event.json` | `crates/engine/src/effects.rs` | `an_event_destroys` | 2 |
| `tidings.json` | `crates/engine/src/human/dispatch/tidings.rs` | `human::dispatch` | 18 |
| `totpp.json` | `crates/engine/src/totpp.rs` | `totpp` | 26 |
| `totpp-production.json` | `crates/engine/src/totpp/production.rs` | `totpp` | 7 |
| `unit-shields.json` | `crates/engine/src/production.rs` | `totpp` | 4 |
| `land-roles.json` | `crates/engine/src/native_ai.rs` | `land_type_of_any_role` | 6 |
| `barbarian-taxes.json` | `crates/engine/src/treasury.rs` | `native_credits` | 3 |
| `land-carriers.json` | `crates/engine/src/native_ai.rs` | `land_carrier` | 4 |
| `land-carriers-wake.json` | `crates/engine/src/combat.rs` | `land_carrier` | 1 |
| `barbarian-limit.json` | `crates/engine/src/barbarian_limit.rs` | `barbarian_limit::` | 10 |
| `ship-disband.json` | `crates/engine/src/losses.rs` | `native_disbanded` | 5 |
| `totpp-unasked.json` | `crates/engine/src/totpp/unasked.rs` | `unasked` | 2 |
| `totpp-unasked-effects.json` | `crates/engine/src/effects.rs` | `unasked` | 3 |
| `totpp-unasked-warming.json` | `crates/engine/src/pollution.rs` | `unasked` | 1 |
| `totpp-unasked-squares.json` | `crates/engine/src/workers.rs` | `unasked` | 1 |
| `totpp-unasked-battles.json` | `crates/engine/src/combat.rs` | `unasked` | 1 |
| `totpp-unasked-ships.json` | `crates/engine/src/losses.rs` | `unasked` | 1 |
| `totpp-ways.json` | `crates/engine/src/totpp/ways.rs` | `tot` | 13 |
| `filed-groups.json` | `crates/engine/src/research.rs` | `files_own_groups` | 3 |
| `event-rules.json` | `crates/engine/src/events.rs`, `player.rs` | `event_rules`, `random_delay` | 11 |
| `several-maps.json` | `crates/engine/src/several_maps.rs` | `several_maps` | 31 |
| `several-maps-*.json` (13 lists: the start, the round, and the events by map) | the module each names | `several_maps`; needs the installation (Midgard) | 34 |
| `client-maps*.json` (5 lists) | `crates/totui/src/client/maps.rs`, `watch/`, `resources/maps.rs` | `maps` (`-p totui --lib`); needs the installation (Midgard) | 23 |
| `crossing.json` | `crates/engine/src/crossing.rs` | `cross`; needs the installation (Midgard) | 18 |
| `look-on.json` | `crates/engine/src/human/watch.rs` | `looking_on` (`-p engine --lib`) | 4 |
| `recorded-win.json` | `crates/totui/src/client/watch/replay.rs` | `replay` (`-p totui --lib`) | 6 |
| `recorded-orders.json` | `crates/totui/src/seat.rs` | `replay` (`-p totui --lib`) | 5 |
| `watch-begins.json` | `crates/totui/src/client/watch.rs` | `watch` (`-p totui --lib`) | 1 |
| `watch-home.json` | `crates/engine/src/human/watch.rs` | `watch` (`-p engine --lib`) | 1 |
| `watch-places.json` | `crates/totui/src/client/watch/show.rs` | `watch` (`-p totui --lib`) | 5 |
| `watch-list.json` | `crates/totui/src/client/watch/list.rs` | `watch` (`-p totui --lib`) | 17 |
| `watch-choice.json` | `crates/totui/src/client/watch/show.rs` | `watch` (`-p totui --lib`) | 21 |
| `watch-pact.json` | `crates/engine/src/human/watch.rs` | `watch` (`-p engine --lib`) | 7 |
| `seen.json` | `crates/engine/src/human/seen.rs` | `human` (`-p engine --lib`) | 6 |
| `own-list.json` | `crates/totui/src/client/watch/own.rs` | `own_list` (`-p totui --lib`) | 12 |
| `marks.json`, `marks-units.json` | `crates/totui/src/client/marks.rs`, `selection.rs` | `marks` (`-p totui --lib`) | 6 |
| `menus.json` | `crates/totui/src/client/chrome.rs` | `client` (`-p totui --lib`) | 5 |
| `asking.json` | `crates/totui/src/client/asking.rs` | `asking` (`-p totui --lib`) | 7 |
| `put-off.json`, `ground-names.json` | `crates/totui/src/client/mod.rs`, `tips.rs` | `tests::asking` (`-p totui --lib`) | 4 |
| `reading.json`, `list-more.json` | `crates/totui/src/client/reading.rs`, `watch/list.rs` | `own_list` (`-p totui --lib`) | 11 |
| `watch-result.json` | `crates/totui/src/client/watch.rs` | `the_result_stays` (`-p totui --lib`) | 1 |
| `noticed.json`, `noticed-ai*.json`, `noticed-movement.json`, `-removal.json`, `-bribe.json`, `-airdrop.json`, `-capture.json` | `crates/engine/src/native_ai/noticed.rs`, `native_ai.rs`, `native_ai/…` and the module each names | `native_ai::` | 42 |
| `road-search.json` | `crates/engine/src/connections.rs` | `connections` | 6 |
| `whole-talks.json` | `crates/engine/src/native_ai/parley/whole.rs` | `native_ai::parley` | 92 |
| `whole-talks-joints.json` | `crates/engine/src/native_ai/parley.rs` | `native_ai::parley` | 17 |
| `barred-ground.json` | `crates/engine/src/site.rs` | `barred_ground` | 3 |
| `own-events.json` | `crates/totui/src/resources.rs` | `own_events` | 5 |
| `old-save.json` | `crates/tot-kit/src/old_save.rs` | `-p tot-kit` | 25 |
| `old-sheets.json` | `crates/totui/src/resources/old_sheets.rs` | `old_c` | 15 |
| `character.json` | `crates/engine/src/character.rs` | `character::` | 17 |
| `character-layer.json` | `crates/engine/src/character/layer.rs` | `character::` | 5 |
| `character-purchases.json` | `crates/engine/src/native_ai/production/purchases.rs` | `native_purchase_leaves` | 2 |
| `character-loop.json` | `crates/engine/src/native_ai.rs` | `character::` | 1 |
| `skills-purse.json` | `crates/engine/src/skills/purse.rs` | `skills::` | 9 |
| `skills-strike.json` | `crates/engine/src/skills/strike.rs` | `skills::` | 9 |
| `skills-odds-air.json` | `crates/engine/src/skills/odds.rs` | `skills::` | 5 |
| `skills-envoys.json` | `crates/engine/src/skills/envoys.rs` | `skills::` | 14 |
| `file-changes.json` | `crates/totui/src/resources/sets.rs` | `sets` (`-p totui --lib`); needs the League's scenarios in `CIVTOT_HOME` | 10 |
| `event-slips.json` | `crates/tot-kit/src/events.rs` | `native_slips` (`-p tot-kit --lib`) | 11 |
| `file-pictures.json`, `file-pictures-table.json` | `crates/totui/src/client/maps.rs`, `resources/sets.rs` | `pictures` (`-p totui --lib`); need the League's scenarios in `CIVTOT_HOME` | 7 |
| `file-rules.json` | `crates/engine/src/file_sets.rs` | `file_sets` | 8 |
| `file-parts.json`, `file-parts-events.json` | `crates/engine/src/file_sets.rs`, `events.rs` | `file_sets` | 13 |
| `client-family.json` | `crates/totui/src/resources/maps.rs` | `maps` (`-p totui --lib`) | 2 |
| `tile-together.json` | `crates/totui/src/client/atlas.rs` | `the_pictures_of_a_tile` | 7 |
| `ground-edges.json` | `crates/totui/src/client/mod.rs` | `native_ground_edges` | 10 |
| `ground-edges-pictures.json` | `crates/totui/src/client/atlas.rs` | `native_ground_edges` | 12 |
| `caravan-ashore.json` | `crates/engine/src/ai_caravan.rs` | `caravan_ashore` | 11 |
| `hungry-city-tile.json` | `crates/engine/src/original_production/effects.rs` | `hungry_city` | 13 |
| `work-bytes.json` | `crates/engine/src/native_ai/frame.rs` | `work_bytes` | 4 |
| `late-first-city.json` | `crates/engine/src/founding.rs` | `late_first_city` | 13 |
| `mixed-bots.json` | `crates/engine/src/native_ai/mixed.rs` | `mixed` | 12 |
| `spent-attacker.json` | `crates/engine/src/air.rs` | `spent_attacker` | 11 |
| `road-steps.json` | `crates/engine/src/movement.rs` | `movement::tests::native` | 11 |
| `city-names.json` | `crates/engine/src/city_names.rs` | `native_city_names` | 13 |
| `closed-terrain.json` | `crates/engine/src/movement.rs` | `closed_terrain_vectors` | 12 |
| `scenario-plans.json` | `crates/engine/src/native_ai/saved.rs` | `native_ai::tests::scenarios::a_scenario` | 31 |
| `scenario-closed-terrain.json` | `crates/engine/src/native_ai/step.rs` | `native_ai::tests::scenarios::a_unit` | 3 |
| `automated-units.json` | `crates/engine/src/native_ai/automated.rs` | `automated_` | 29 |
| `automated-units-step.json` | `crates/engine/src/native_ai/step.rs` | `automated_` | 3 |
| `automated-units-cities.json` | `crates/engine/src/city_phase.rs` | `automated_` | 1 |
| `automated-units-box.json` | `crates/engine/src/goto.rs` | `automated_` | 2 |
| `person-talks.json` | `crates/engine/src/native_ai/parley.rs` | `native_ai::parley` | 64 |
| `event-gifts.json` | `crates/engine/src/effects.rs` | `native_event_gifts` | 15 |
| `event-gifts-groups.json` | `crates/engine/src/research.rs` | `native_event_gifts` | 2 |
| `bribe.json` | `crates/engine/src/bribe.rs` | `bribe::` | 21 |
| `bribe-ai.json` | `crates/engine/src/native_ai/frame.rs` | `native_staged` | 2 |
| `bribe-events.json` | `crates/engine/src/events.rs` | `native_bribe` | 3 |
| `event-cities.json` | `crates/engine/src/events.rs` | `native_event_cities` | 10 |
| `event-cities-reputation.json` | `crates/engine/src/effects.rs` | `native_event_cities` | 5 |
| `scenario-deadline-order.json` | `crates/engine/src/deadline.rs` | `deadline::` | 6 |
| `scenario-deadline-order-round.json` | `crates/engine/src/player.rs` | `the_deadline_is_seen` | 3 |
| `goto-units.json` | `crates/engine/src/goto.rs` | `live_units` | 14 |
| `negotiator.json` | `crates/engine/src/negotiation.rs` | `native_negotiator` | 10 |
| `negotiator-events.json` | `crates/engine/src/events.rs` | `native_negotiator` | 4 |
| `event-options.json` | `crates/engine/src/events.rs` | `native_event_options` | 11 |
| `scenario-opening.json` | `crates/engine/src/player.rs` | `opening` | 7 |
| `scenario-opening-session.json` | `crates/engine/src/human.rs` | `a_new_scenario_may_ask` | 2 |
| `native-ai-step-visits.json` | `crates/engine/src/native_ai/step.rs` | `native_ai::tests::` | 44 |
| `native-ai-run-visits.json` | `crates/engine/src/native_ai/run.rs` | `native_ai::tests::` | 2 |
| `native-ai-frame-visits.json` | `crates/engine/src/native_ai/frame.rs` | `native_ai::tests::` | 3 |
| `native-ai-flight-visits.json` | `crates/engine/src/native_ai/run/flight.rs` | `native_staged_visits` | 3 |
| `visit-rules-combat.json` | `crates/engine/src/combat.rs` | `combat::` | 3 |
| `visit-rules-founding.json` | `crates/engine/src/founding.rs` | `founding::` | 3 |
| `visit-rules-capture.json` | `crates/engine/src/capture.rs` | `capture::` | 3 |
| `visit-rules-pathfinder.json` | `crates/engine/src/pathfinder.rs` | `pathfinder::` | 2 |
| `visit-rules-coast-goto.json` | `crates/engine/src/coast_goto.rs` | `coast_goto` | 2 |
| `create-unit.json` | `crates/engine/src/effects.rs` | `native_create_unit` | 20 |
| `negotiation.json` | `crates/engine/src/negotiation.rs` | `native_negotiation` | 15 |
| `negotiation-talks.json` | `crates/engine/src/human/diplomacy.rs` | `a_scenario_may_forbid_peace_talks` | 4 |
| `scenario-objectives.json` | `crates/tot-kit/src/sav.rs` | `native_scenario_objectives` | 14 |
| `barbarian-unit.json` | `crates/engine/src/barbarian_unit.rs` | `native_barbarian_unit` | 45 |
| `barbarian-turn.json` | `crates/engine/src/barbarian_turn.rs` | `barbarians` | 8 |
| `sprite-key.json` | `crates/engine/src/palette.rs` | `palette` | 11 |
| `scenario-deadline.json` | `crates/engine/src/calendar.rs` | `calendar` | 10 |
| `scenario-save.json` | `crates/engine/src/scenario.rs` | `scenario_save` | 23 |
| `scenario-save-events.json` | `crates/engine/src/events.rs` | `scenario_save` | 2 |
| `scenario-save-records.json` | `crates/tot-kit/src/saved_events.rs` | `scenario_save` | 7 |
| `scenario-save-start.json` | `crates/engine/src/human.rs` | `scenario_save` | 2 |
| `civ-talks.json` | `crates/engine/src/native_ai/relations.rs` | `native_talks` | 83 |
| `civ-talks-step.json` | `crates/engine/src/native_ai/step.rs` | `native_talks_step` | 13 |
| `civ-talks-meeting.json` | `crates/engine/src/refresh.rs` | `native_unit_refresh` | 4 |
| `start-balance.json` | `crates/engine/src/start_balance.rs` | `start_balance` | 30 |
| `start-balance-newgame.json` | `crates/engine/src/newgame.rs` | `start_balance` | 6 |
| `start-balance-restart.json` | `crates/engine/src/restart.rs` | `restart::` | 1 |
| `palace-moves.json` | `crates/engine/src/production.rs` | `palace` | 7 |
| `philosophy-grant.json` | `crates/engine/src/ai_research/adapter.rs` | `hilosophy` | 3 |
| `philosophy-research.json` | `crates/engine/src/research.rs` | `hilosophy` | 4 |
| `philosophy-order.json` | `crates/engine/src/player.rs` | `hilosophy` | 2 |
| `philosophy-human.json` | `crates/engine/src/human.rs` | `hilosophy` | 1 |
| `philosophy-news.json` | `crates/totui/src/client/news.rs` (`-p totui --lib`) | `golden_age` | 5 |
| `site-fertility.json` | `crates/engine/src/fertility.rs` | `fertility` | 36 |
| `site-calls-founding.json` | `crates/engine/src/founding.rs` | `fertility` | 1 |
| `site-calls-capture.json` | `crates/engine/src/capture.rs` | `fertility` | 2 |
| `site-calls-city-phase.json` | `crates/engine/src/city_phase.rs` | `fertility` | 1 |
| `site-calls-effects.json` | `crates/engine/src/effects.rs` | `effects::` | 1 |
| `site-calls-newgame.json` | `crates/engine/src/newgame.rs` | `fertility` | 3 |
| `long-move.json` | `crates/engine/src/goto.rs` | `_box` and `long_move` | 11 |
| `boot-maps.json` | `crates/tot-kit/src/coverage.rs` | `boot_maps`, with `-p tot-kit -p totctl --lib --test boot_maps` after the list | 17 |
| `event-words.json` | `crates/engine/src/events.rs` | `native_event_words` | 19 |
| `treasury-limit.json` | `crates/engine/src/treasury.rs` | `treasury` | 12 |
| `treasury-limit-turn.json` | `crates/engine/src/turn.rs` | `treasury` | 4 |
| `civ-pass-city.json` | `crates/engine/src/native_ai/civ_pass.rs` | `native_c` | 37 |
| `civ-pass-close.json` | `crates/engine/src/native_ai/civ_pass.rs` | `native_c` | 45 |
| `civ-pass-government.json` | `crates/engine/src/native_ai/civ_pass.rs` | `native_c` | 13 |
| `civ-pass-research.json` | `crates/engine/src/ai_research/adapter.rs` | `native_c` | 9 |
| `civ-pass-tithes.json` | `crates/engine/src/finance.rs` | `native_c` | 4 |
| `civ-pass-looks.json` | `crates/engine/src/workers.rs` | `native_c` | 4 |
| `civ-pass-tile.json` | `crates/engine/src/yields.rs` | `native_c` | 2 |
| `support-unrest-land.json` | `crates/engine/src/support.rs` | `native_c` | 1 |
| `production-shelter.json` | `crates/engine/src/original_production/state/world.rs` | `native_c` | 2 |
| `civil-war-capture.json` | `crates/engine/src/capital.rs` | `native_civil_war_capture` | 17 |
| `civil-war-capture-loot.json` | `crates/engine/src/capture.rs` | `after_the_war` | 5 |
| `civil-war-palace.json` | `crates/engine/src/civil_war.rs` | `after_the_war` | 4 |
| `event-money.json` | `crates/engine/src/effects.rs` | `native_event_money` | 12 |
| `capital-search.json` | `crates/engine/src/yields.rs` | `yields::` | 14 |
| `capital-connection.json` | `crates/engine/src/connections.rs` | `capital` | 9 |
| `worked-tiles.json` | `crates/engine/src/workers.rs` | `workers::` | 6 |
| `native-ai-strategy.json` | `crates/engine/src/native_ai/strategy.rs` | `native_ai::strategy::tests` | 46 |
| `native-ai-strategy-block.json` | `crates/engine/src/native_ai.rs` | `native_ai::strategy::tests` | 4 |
| `native-ai-strategy-bits.json` | `crates/engine/src/native_ai/frame.rs` | `native_ai::strategy::tests` | 2 |
| `native-ai-strategy-turn.json` | `crates/engine/src/turn.rs` | `native_ai::strategy::tests` | 2 |
| `native-ai-strategy-leader.json` | `crates/engine/src/restart.rs` | `native_ai::strategy::tests` | 3 |
| `pollution-turn.json` | `crates/engine/src/pollution.rs` | `pollution` | 15 |
| `pollution-turn-phase.json` | `crates/engine/src/city_phase.rs` | `pollution` | 10 |
| `pollution-turn-round.json` | `crates/engine/src/turn.rs` | `pollution` | 7 |
| `pollution-turn-nuclear.json` | `crates/engine/src/nuclear.rs` | `nuclear` | 1 |
| `pollution-turn-clean.json` | `crates/engine/src/terrain_work.rs` | `pollution` | 4 |
| `pollution-turn-score.json` | `crates/engine/src/victory.rs` | `pollution` | 3 |
| `pollution-turn-world.json` | `crates/engine/src/lib.rs` | `pollution` | 5 |
| `pollution-notices.json` | `crates/engine/src/human.rs` | `pollution_notices` | 8 |
| `pollution-news.json` | `crates/totui/src/client/news.rs` | `pollut`, with `-p totui` in place of `-p engine` | 12 |
| `lua-machine.json` | `crates/lua-host/src/machine.rs` | `tests` (`-p lua-host --lib`) | 19 |
| `lua-prelude.json` | `crates/lua-host/src/lua/prelude.lua` | `tests` (`-p lua-host --lib`) | 19 |
| `lua-speed.json` | `crates/lua-host/src/lua/prelude.lua` | `tests` (`-p lua-host --lib`) | 8 |
| `lua-eyes.json` | `crates/lua-host/src/lib.rs` | `tests` (`-p lua-host --lib`) | 4 |
| `lua-seasons.json` | `crates/engine/src/file_sets.rs` | `file_sets` | 4 |
| `lua-seasons-told.json` | `crates/engine/src/scripts.rs` | `file_sets` | 3 |
| `as-filed.json` | `crates/engine/src/filed.rs` | `filed` | 9 |
| `as-filed-rules.json` | `crates/tot-kit/src/rules.rs` | `filed` (`-p engine --lib`) | 4 |
| `as-filed-file.json` | `crates/tot-kit/src/sav.rs` | `transport` (`-p tot-kit --lib`) | 4 |
| `all-grounds.json`, `all-grounds-game.json` | `crates/engine/src/terrain_work.rs`, `player.rs` | `grounds` | 4, 2 |
| `lua-in-hand.json`, `lua-in-hand-engine.json` | `crates/totui/src/client/script_box.rs`, `crates/engine/src/human.rs` | `script_box` (`-p totui`) | 1, 2 |
| `lua-turn.json` | `crates/engine/src/player.rs` | `the_opening_comes_once` (`-p lua-host`) | 3 |
| `first-round.json`, `first-round-game.json` | `crates/engine/src/first_round.rs`, `player.rs` | `first_round` | 6, 2 |
| `lua-objects.json` | `crates/lua-host/src/objects.rs` | `tests` (`-p lua-host --lib`) | 12 |
| `lua-scripts.json` | `crates/engine/src/scripts.rs` | `tests` (`-p lua-host --lib`) | 11 |
| `lua-copies.json` | `crates/engine/src/scripts.rs` | `scripts_` | 4 |
| `lua-hooks.json` | `crates/lua-host/src/lib.rs` | `tests` (`-p lua-host --lib`) | 11 |
| `lua-deaths.json` | `crates/engine/src/combat.rs` | `scripts::` | 5 |
| `lua-battles.json` | `crates/engine/src/scripts/fight.rs` | `battles` (`-p lua-host --lib`) | 10 |
| `lua-rounds.json` | `crates/engine/src/scripts/round.rs` | `games` (`-p lua-host --lib`) | 7 |
| `lua-decides.json` | `crates/engine/src/scripts.rs` | `games` (`-p lua-host --lib`) | 3 |
| `lua-cities.json` | `crates/engine/src/scripts.rs` | `cities` (`-p lua-host --lib`) | 9 |
| `lua-pictures.json` | `crates/totui/src/client/script_box.rs` | `script_box` (`-p totui --lib`) | 4 |
| `lua-picture-files.json` | `crates/totui/src/resources.rs` | `script_box` (`-p totui --lib`) | 3 |
| `lua-picks.json` | `crates/engine/src/scripts.rs` | `unit_in_hand` (`-p lua-host --lib`) | 3 |
| `lua-attacks.json` | `crates/engine/src/totpp/attacks.rs` | `attacks_of_a_turn` | 5 |
| `sixteen-grounds.json` | `crates/engine/src/several_maps.rs` | `grounds` | 5 |
| `lua-homes.json` | `crates/engine/src/lib.rs` | `allocation` | 4 |
| `lua-asks.json` | `crates/lua-host/src/lib.rs` | `tests` (`-p lua-host --lib`) | 8 |
| `lua-ends.json` | `crates/engine/src/victory.rs` | `scripts::` | 7 |
| `sound.json` | `crates/totui/src/client/sound.rs` | `sound` (`-p totui --lib`) | 8 |
| `event-end.json` | `crates/totui/src/client/result.rs` | `event` (`-p totui --lib`) | 4 |
| `music.json` | `crates/totui/src/client/music.rs` | `music` (`-p totui --lib`) | 6 |
| `events-by-lot.json` | `crates/totui/src/resources/sets.rs` | `lot` (`-p totui --lib`); needs the League's scenarios in `CIVTOT_HOME` | 6 |
| `worlds.json` | `crates/engine/src/ai/worlds.rs` | `worlds` | 15 |
| `worlds-across.json` | `crates/engine/src/crossing.rs` | `worlds` | 2 |
| `worlds-regions.json` | `crates/engine/src/region.rs` | `each_map_is` | 1 |
| `ai-map-way.json` | `crates/engine/src/ai_map_way.rs` | `ai_map_way` | 19 |
| `ai-map-way-goes.json` | `crates/engine/src/native_ai/run.rs` | `several_maps::tests::original` | 6 |
| `ai-map-way-goal.json` | `crates/engine/src/crossing.rs` | `a_transporter_is_found` | 1 |
| `maps-original-frame.json` | `crates/engine/src/native_ai/frame.rs` | `several_maps::tests::original` | 7 |
| `maps-original-air.json` | `crates/engine/src/ai_ferry/air.rs` | `nobody_near` | 1 |
| `maps-original-cities.json` | `crates/engine/src/several_maps.rs` | `nobody_near` | 1 |
| `maps-original-near.json` | `crates/engine/src/site.rs` | `nobody_near` | 1 |
| `maps-original-turns.json` | `crates/engine/src/turn.rs` | `cities_take_turns` | 1 |
| `maps-original-notes.json` | `crates/engine/src/native_ai/saved.rs` | `a_note_keeps` | 1 |
| `maps-original-blocker.json` | `crates/engine/src/native_ai/saved.rs` | `or_says_why_not` | 2 |
| `maps-original-barred.json` | `crates/engine/src/founding.rs` | `a_city_builds_only` | 2 |
| `maps-original-palace.json` | `crates/engine/src/production.rs` | `palace` | 2 |
| `client-maps-offer.json` | `crates/totui/src/client/scenario.rs` | `maps` (`-p totui --lib`) | 2 |
| `maps-original-offer.json` | `crates/totui/src/client/scenario.rs` | `plays_on_all_maps` (`-p totui --lib`) | 1 |
| `visits-maps.json` | `crates/engine/src/native_ai/run.rs` | `native_visits_on` | 4 |
| `visits-maps-sight.json` | `crates/engine/src/crossing.rs` | `whoever_crosses` | 1 |
| `event-ways.json` | `crates/engine/src/events.rs` | `native_event_ways` | 8 |
| `event-ways-effect.json` | `crates/engine/src/effects.rs` | `an_event_opens` | 1 |
| `event-ways-asked.json` | `crates/engine/src/crossing.rs` | `an_event_opens` | 1 |
| `ship-roles.json` | `crates/engine/src/native_ai.rs` | `a_ship_of_any_role` | 2 |
| `ship-roles-step.json` | `crates/engine/src/native_ai/step.rs` | `ship_role` | 2 |
| `submarine-step.json` | `crates/engine/src/air.rs` | `native_submarine_step` | 3 |
| `submarine-port.json` | `crates/engine/src/combat.rs` | `native_submarine_step` | 1 |
| `starts-by-lot.json` | `crates/totui/src/resources/sets.rs` | `resources::sets` (`-p totui --lib`); needs the League's scenarios in `CIVTOT_HOME` | 3 |
| `start-box.json` | `crates/totui/src/client/brief.rs` | `start_box` (`-p totui --lib`) | 9 |
| `crowded-city.json` | `crates/engine/src/citizens.rs` | `native_crowded_city` | 2 |
| `crowded-city-mood.json` | `crates/engine/src/happiness.rs` | `native_crowded_city` | 2 |
| `small-sounds.json` | `crates/totui/src/client/sound.rs` | `-p totui --lib`, see the fragment | 4 |
| `start-box-words.json` | `crates/totui/src/resources/intro.rs` | `start_box` (`-p totui --lib`) | 5 |
| `builtin-2-road.json` | `crates/engine/src/ai/second/road.rs` | `road` | 12 |
| `grounds.json` | `crates/tot-kit/src/rules.rs` | `grounds` | 3 |
| `grounds-rows.json` | `crates/engine/src/several_maps.rs` | `grounds` | 2 |
| `map-building.json` | `crates/engine/src/map_building.rs` | `native_map_building` | 12 |
| `map-building-world.json` | `crates/engine/src/crossing.rs` | `a_transporter_is_built` | 2 |
| `map-building-job.json` | `crates/engine/src/terrain_work.rs` | `a_transporter_is_built` | 2 |
| `map-building-village.json` | `crates/engine/src/huts.rs` | `closed_ground` | 1 |
| `visits-maps-home.json` | `crates/engine/src/ai_ferry/settler.rs` | `settlers_with_a_home` | 1 |
| `visits-maps-learn.json` | `crates/engine/src/ai/worlds.rs` | `the_players_learn` | 1 |
| `on-the-ground.json` | `crates/totui/src/client/ground.rs` | `on_the_ground` (`-p totui --lib`) | 7 |
| `kyokujitsu.json` | `crates/totui/src/resources/sets.rs` | `kyokujitsu` (`-p totui --lib`); needs the League's scenarios in `CIVTOT_HOME` | 2 |
| `kyokujitsu-pictures.json` | `crates/totui/src/client/maps.rs` | `kyokujitsu` (`-p totui --lib`); needs the League's scenarios in `CIVTOT_HOME` | 1 |
| `readmes.json` | `crates/totui/src/resources/readme.rs` | `readme` (`-p totui --lib`) | 4 |
| `meant-sides.json` | `crates/totui/src/client/scenario.rs` | `side` (`-p totui --lib`) | 1 |
| `own-events-in-place.json` | `crates/totui/src/resources.rs` | `resources::sets` (`-p totui --lib`); needs the League's scenarios in `CIVTOT_HOME` | 1 |
| `journey.json` | `crates/engine/src/journey.rs` | `journey::` | 6 |
| `journey-list.json` | `crates/engine/src/goto_list.rs` | `journey::` | 1 |
| `journey-goto.json` | `crates/engine/src/goto.rs` | `journey::` | 1 |
| `warnings.json` | `crates/engine/src/warnings.rs` | `warnings::` | 11 |
| `join-city.json` | `crates/engine/src/join_city.rs` | `join_city` | 11 |
| `city-transporter.json` | `crates/engine/src/city_transporter.rs` | `city_transporter` | 10 |
| `first-city-turn.json` | `crates/engine/src/scripts/round.rs` | `scripts::round` | 7 |
| `first-city-turn-round.json` | `crates/engine/src/player.rs` | `scripts::round` | 3 |
| `first-city-turn-warnings.json` | `crates/engine/src/human.rs` | `scripts::round` | 1 |
| `ships-on-the-shore.json` | `crates/engine/src/open_water.rs` | `open_water` | 3 |
| `accelerated.json` | `crates/engine/src/accelerated.rs` | `accelerated` | 15 |
| `opponents.json` | `crates/engine/src/tribes.rs` | `opponents_are_chosen` | 5 |
| `barbarian-prowl.json` | `crates/engine/src/barbarian_unit/prowl.rs` | `prowl` | 11 |
| `barbarian-prowl-play.json` | `crates/engine/src/barbarian_turn.rs` | `prowl` | 1 |
| `barbarian-way.json` | `crates/engine/src/barbarian_unit.rs` | `barbarians_go` | 1 |
| `barbarian-way-turn.json` | `crates/engine/src/barbarian_turn.rs` | `barbarians_go` | 1 |
| `barbarian-way-lot.json` | `crates/engine/src/ai_map_way.rs` | `native_ai_map_way` | 1 |
| `city-told.json` | `crates/engine/src/city_phase.rs` | `a_city_says` | 6 |
| `city-told-words.json` | `crates/totui/src/client/news.rs` | `told` (`-p totui --lib`) | 4 |
| `figures.json` | `crates/totui/src/client/figures.rs` | `facts` (`-p totui --lib`) | 7 |
| `pedia-facts.json` | `crates/totui/src/client/facts.rs` | `facts` (`-p totui --lib`) | 4 |
| `minister.json` | `crates/totui/src/client/minister.rs` | `valor` (`-p totui --lib`) | 4 |
| `valor.json` | `crates/totui/src/client/valor.rs` | `valor` (`-p totui --lib`) | 5 |
| `autosave.json` | `crates/totui/src/client/autosave.rs` | `reports_and_saves` (`-p totui --lib`) | 2 |
| `autosave-files.json` | `crates/totui/src/client/storage.rs` | `reports_and_saves` (`-p totui --lib`) | 4 |
| `start-screen.json` | `crates/totui/src/client/gallery.rs` | `tests::gallery` (`-p totui --lib`) | 16 |
| `standard.json` | `crates/totui/src/standard.rs` | `standard` (`-p totui --lib`) | 12 |
| `desktop-still.json` | `crates/totui/src/client/desktop.rs` | `a_picture_is_drawn` (`-p totui --lib --features desktop`) | 3 |
| `partner-better.json` | `crates/totui/src/programs.rs` | `tests::front` (`-p totui --lib`) | 4 |
| `partner-better-page.json` | `crates/totui/src/client/front.rs` | `tests::front` (`-p totui --lib`) | 1 |
| `panel-still.json` | `crates/totui/src/client/teller.rs` | `tests::playing` (`-p totui --lib`) | 5 |
| `panel-list.json` | `crates/totui/src/client/watch/list.rs` | `tests::playing` (`-p totui --lib`) | 2 |
| `inks-battle.json` | `crates/totui/src/client/battles.rs` | `tests::inks` (`-p totui --lib`) | 1 |
| `inks-roles.json` | `crates/totui/src/client/schemes.rs` | `tests::inks` (`-p totui --lib`) | 1 |
| `inks-card.json` | `crates/totui/src/client/teller.rs` | `tests::inks` (`-p totui --lib`) | 1 |
| `world-rates.json` | `crates/engine/src/rates.rs` | `tests::ships` (`-p totui --lib`) | 1 |
| `world-start.json` | `crates/totui/src/client/setup.rs` | `tests::ships` (`-p totui --lib`) | 1 |
| `world-shown.json` | `crates/totui/src/seat.rs` | `tests::ships` (`-p totui --lib`) | 1 |
| `world-kept.json` | `crates/totui/src/seat.rs` | `tests::kept` (`-p totui --lib`) | 1 |
| `world-told.json` | `crates/totui/src/client/together/keeper.rs` | `scenario_game_over` (`-p totui --lib`) | 1 |
| `world-goal.json` | `crates/totui/src/client/together/words.rs` | `tests::ships` (`-p totui --lib`) | 1 |
| `partner-sum.json` | `crates/totui/src/programs.rs` | `programs::` (`-p totui --lib`) | 2 |
| `standard-beside.json` | `crates/totui/src/client/together.rs` | `tests::standard` (`-p totui --lib`) | 2 |
| `standard-beside-panel.json` | `crates/totui/src/client/teller.rs` | `tests::standard` (`-p totui --lib`) | 1 |
| `standard-beside-new.json` | `crates/totui/src/client/mod.rs` | `tests::standard` (`-p totui --lib`) | 1 |
| `standard-adviser.json` | `crates/totui/src/seat/standard.rs` | `seat::standard` (`-p totui --lib`) | 1 |
| `scenario-versions.json` | `crates/totui/src/resources/gallery.rs` | `resources::gallery` (`-p totui --lib`) | 4 |
| `scenario-dates.json` | `crates/totui/src/resources/dates.rs` | `dates` (`-p totui --lib`) | 4 |
| `scenario-page.json` | `crates/totui/src/client/front.rs` | `tests::front` (`-p totui --lib`) | 12 |
| `scenario-partner.json` | `crates/totui/src/programs.rs` | `tests::front` (`-p totui --lib`) | 2 |
| `scenario-mark.json` | `crates/totui/src/programs.rs` | `programs` (`-p totui --lib`) | 4 |
| `replay-starts.json` | `crates/totui/src/resources.rs` | `tests::edition` (`-p totui --lib`) | 4 |
| `production-figures.json` | `crates/totui/src/client/production.rs` | `tests::production` (`-p totui --lib`) | 2 |
| `saves.json` | `crates/totui/src/client/saves.rs` | `tests::gallery` (`-p totui --lib`) | 5 |
| `city-reports.json` | `crates/totui/src/client/city_reports.rs` | `reports_and_saves` (`-p totui --lib`) | 4 |
| `city-fetch.json` | `crates/engine/src/original_production/effects.rs` | `native_city_fetch` | 8 |
| `city-fetch-world.json` | `crates/engine/src/native_ai/production/queries.rs` | `a_computers_city_fetches` | 1 |
| `city-fetch-marks.json` | `crates/engine/src/city_transporter.rs` | `a_computers_city_fetches` | 1 |
| `casualties.json` | `crates/engine/src/combat.rs` | `native_casualties` | 1 |
| `casualties-byte.json` | `crates/engine/src/losses.rs` | `native_casualties` | 1 |
| `casualties-score.json` | `crates/engine/src/victory.rs` | `the_score_counts_the_lost` | 1 |
| `units-gone.json` | `crates/engine/src/human/dispatch.rs` | `nobody_fought` | 3 |
| `spaceship.json` | `crates/engine/src/spaceship.rs` | `spaceship` | 8 |
| `spaceship-game.json` | `crates/engine/src/spaceship.rs` | `ship_tests` | 9 |
| `ship-window.json` | `crates/totui/src/client/ship.rs` | `ship` (`-p totui --lib`) | 5 |
| `ship-picture.json` | `crates/totui/src/resources/ship_picture.rs` | `ship` (`-p totui --lib`) | 4 |
| `ai-space.json` | `crates/engine/src/original_production/space.rs` | `native_ai_space` | 26 |
| `computers-ships.json` | `crates/engine/src/native_ai/space.rs` | `computers_ships` | 12 |
| `computers-ships-part.json` | `crates/engine/src/production.rs` | `computers_ships` | 4 |
| `computers-ships-phase.json` | `crates/engine/src/city_phase.rs` | `computers_ships` | 1 |
| `computers-ships-purchase.json` | `crates/engine/src/native_ai/production/purchases.rs` | `computers_ships` | 3 |
| `computers-ships-freedom.json` | `crates/engine/src/native_ai/civ_pass.rs` | `computers_ships` | 3 |
| `computers-ships-allies.json` | `crates/engine/src/native_ai/relations.rs` | `computers_ships` | 2 |
| `computers-ships-capital.json` | `crates/engine/src/capital.rs` | `computers_ships` | 2 |
| `ship-talks.json` | `crates/engine/src/native_ai/parley.rs` | `native_ship_talks` | 9 |
| `audience.json` | `crates/engine/src/native_ai/parley/audience.rs` | `native_audience` | 34 |
| `audience-scenario.json` | `crates/engine/src/native_ai/parley.rs` | `native_audience` | 13 |
| `audience-forbidden.json` | `crates/engine/src/human/dispatch.rs` | `a_scenario_may_forbid_an` (`--test person_against_ai`) | 1 |
| `troops.json` | `crates/engine/src/native_ai/parley/troops.rs` | `native_troops` | 28 |
| `troops-session.json` | `crates/engine/src/native_ai/parley/troops.rs` | `native_marks` | 2 |
| `troops-game.json` | `crates/engine/src/native_ai/parley/troops.rs` | `troops_tests` | 3 |
| `troops-client.json` | `crates/totui/src/client/emissary.rs` | `a_war_is_not` (`-p totui --lib`) | 2 |
| `expel.json` | `crates/engine/src/expel.rs` | `an_envoy_is_sent` | 2 |
| `troops-seat.json` | `crates/totui/src/seat/voice.rs` | `a_program_without` (`-p totui --lib`) | 1 |
| `audience-talk.json` | `crates/engine/src/native_ai/parley.rs` | `native_audience` | 10 |
| `audience-session.json` | `crates/engine/src/human/dispatch.rs` | `an_audience` (`--test person_against_ai`) | 4 |
| `audience-log.json` | `crates/engine/src/player.rs` | `an_audience` (`--test person_against_ai`) | 1 |
| `together.json` | `crates/totui/src/client/together.rs` | `together` (`-p totui --lib`) | 24 |
| `edition.json` | `crates/totui/src/resources/edition.rs` | `edition` (`-p totui --lib`) | 13 |
| `overview.json` | `crates/totui/src/client/overview.rs` | `overview` (`-p totui --lib`) | 25 |
| `standard-seat.json` | `crates/engine/src/native_ai/lent.rs` | `standard` | 13 |
| `standard-governs.json` | `crates/engine/src/human/standard.rs` | `standard` | 4 |
| `standard-governs-more.json` | `crates/engine/src/human/standard.rs` | `standard` | 5 |
| `ship-for-a-person.json` | `crates/engine/src/spaceship.rs` | `standard` | 2 |
| `player-growth.json` | `tools/player/fixes/` (each row names its file) | `tools/player/test_growth.py` | 22 |
| `unit-numbers.json` | `crates/tot-kit/src/rules.rs` | `rules::` (target `-p tot-kit --lib`) | 5 |
| `kept-water.json` | `crates/engine/src/native_ai/run/naval.rs` | `the_kept_water` | 2 |
| `scenario-pictures.json` | `crates/totui/src/client/scenario.rs` | `a_scenario_is_shown` (target `-p totui --lib`, installation) | 4 |
| `scenario-pictures-packs.json` | `crates/totui/src/resources/packs.rs` | `a_scenario_is_shown` (target `-p totui --lib`, installation) | 2 |
| `further-maps.json` | `crates/engine/src/further_maps.rs` | `native_further_maps` | 25 |
| `kinds.json` | `crates/engine/src/kinds.rs` | `kinds::` (needs the installation) | 7 |
| `standard-events.json` | `crates/engine/src/player.rs` | `a_standard_game` (needs the installation) | 3 |
| `client-new-page.json` | `crates/totui/src/client/setup.rs` | `kinds` (`-p totui --lib new_game`, needs the installation) | 8 |
| `packs.json` | `crates/totui/src/resources/packs.rs` | `packs` (`-p totui --lib`) | 10 |
| `packs-zip.json` | `crates/totui/src/resources/packs/zip.rs` | `resources::packs` (`-p totui --lib`) | 15 |
| `usual-opponents.json` | `crates/totui/src/client/setup.rs` | `opponents` (`-p totui --lib gives_way`) | 5 |
| `together-keeper.json` | `crates/totui/src/client/together/keeper.rs` | `together` (`-p totui --lib`) | 3 |
| `together-record.json` | `crates/totui/src/seat/record.rs` | `record` (`-p totui --lib`) | 8 |
| `together-words.json` | `crates/totui/src/seat/words.rs` | `seat::words` (`-p totui --lib`) | 12 |
| `together-draft.json` | `crates/engine/src/human/draft.rs` | `draft` | 8 |
| `together-plan.json` | `crates/totui/src/client/together/plan.rs` | `together` (`-p totui --lib`) | 10 |
| `teller.json` | `crates/totui/src/client/teller.rs` | `tests::playing` (`-p totui --lib`) | 9 |
| `teller-options.json` | `crates/totui/src/client/teller.rs` | `options` (`-p totui --lib`) | 1 |
| `together-led.json` | `crates/totui/src/client/together.rs` | `tests::led` (`-p totui --lib`) | 3 |
| `together-question.json` | `crates/totui/src/client/teller.rs` | `a_question_can_be_given_back` (`-p totui --lib`) | 3 |
| `partner-level.json` | `crates/totui/src/client/scenario.rs` | `the_page_opens_at_the_partners_level` (`-p totui --lib`) | 3 |
| `together-play.json` | `crates/totui/src/client/together/play.rs` | `tests::playing` (`-p totui --lib`) | 13 |
| `together-strip.json` | `crates/totui/src/client/together/plan_draw.rs` | `tests::playing` (`-p totui --lib`) | 5 |
| `together-given.json` | `crates/engine/src/human/given.rs` | `human::given` | 6 |
| `audience-window.json` | `crates/totui/src/client/audience.rs` | `audience` (`-p totui --lib`) | 8 |
| `audience-proposals.json` | `crates/engine/src/native_ai/parley/audience.rs` | `native_audience` | 25 |
| `audience-exchange.json` | `crates/engine/src/native_ai/parley/whole.rs` | `native_audience` | 2 |
| `audience-words.json` | `crates/totui/src/client/emissary.rs` | `audience` (`-p totui --lib`) | 3 |
| `more-advances.json` | `crates/engine/src/research.rs` | `advance_tests` | 7 |
| `more-advances-save.json` | `crates/tot-kit/src/sav.rs` | `further` (`-p tot-kit --lib`) | 3 |
| `odd-rules.json` | `crates/engine/src/odd_rules.rs` | `odd_rules` | 14 |
| `odd-rules-porter.json` | `crates/engine/src/native_ai/run.rs` | `native_porter` | 3 |
| `odd-rules-kinds.json` | `crates/engine/src/native_ai/production/inputs.rs` | `kinds_past` | 5 |
| `odd-rules-session.json` | `crates/engine/src/player.rs` | `a_road_multiplier` | 2 |
| `odd-rules-movement.json` | `crates/engine/src/movement.rs` | `a_road_multiplier` and `kinds_past` | 2 |
| `odd-rules-parts.json` | `crates/engine/src/file_sets.rs` | `odd_rules_of` | 1 |
| `scenario-difficulty.json` | `crates/engine/src/human.rs` | `difficulty_tests` | 8 |
| `seats-in-play.json` | `crates/engine/src/human.rs` | `seats_tests` | 11 |
| `seats-in-play-checkpoint.json` | `crates/engine/src/human/checkpoint.rs` | `seats_tests` | 3 |
| `seats-in-play-talks.json` | `crates/engine/src/native_ai/relations.rs` | `seats_tests` | 1 |
| `seats-in-play-client.json` | `crates/totui/src/client/seats.rs` | `seats` | 6 |
| `seats-in-play-record.json` | `crates/totui/src/seat.rs` | `a_record` | 3 |
| `seats-in-play-start.json` | `crates/totui/src/client/scenario.rs` | `tests::s` | 4 |
| `scenario-leader.json` | `crates/engine/src/human.rs` | `difficulty_tests` | 6 |
| `new-game-as-original.json` | `crates/engine/src/newgame.rs` | `original` | 5 |
| `new-game-as-original-asked.json` | `crates/engine/src/player.rs` | `a_generated_game_begins` | 2 |
| `review-v0.31.0.json` | `crates/engine/src/recall.rs` | `recall` | 6 |
| `game-options.json` | `crates/totui/src/client/options.rs` (`-p totui --lib`) | `options` | 5 |
| `enemy-moves.json` | `crates/totui/src/client/moves.rs` (`-p totui --lib`) | `client` | 4 |
| `tutorial.json` | `crates/totui/src/client/tutorial.rs` (`-p totui --lib`) | `options` | 4 |
| `new-game-features-combat.json` | `crates/engine/src/combat.rs` | `combat` | 4 |
| `new-game-features-edges.json` | `crates/engine/src/movement.rs` | `the_edges_of_a_flat` | 3 |
| `new-game-features-first-look.json` | `crates/engine/src/player.rs` | `a_person_sees` | 1 |
| `new-game-features-memory.json` | `crates/engine/src/human.rs` | `a_person_sees` | 1 |
| `new-game-features-world.json` | `crates/engine/src/worldgen.rs` | `worldgen` | 3 |
| `new-game-features-words.json` | `crates/engine/src/tribes.rs` | `custom_features` | 3 |
| `far-sight.json` | `crates/engine/src/player.rs` | `sight` | 6 |
| `far-sight-first-look.json` | `crates/engine/src/player.rs` | `a_person_with_far` | 1 |
| `submarines.json` | `crates/engine/src/submarines.rs` | `submarine` | 7 |
| `goto-city.json` | `crates/engine/src/goto.rs` | `goto::tests` (`-p engine --lib`) | 5 |

`plant-nuclear.json` lost one breakage (roll) whose text no longer matches the current source, so it
holds 12 of the original 13 (the evidence prose says 13 of 13). `missile-strike.json` holds 11 of the
12 breakages (an earlier count of 13 included a no-op): the twelfth, ignoring the air range (`non_capturing` treating a helicopter as a
missile), is killed by `native_helicopter_capture_vectors`, not by the missile test.

The four lists of #669 (`steal-tech`, `sabotage`, `poison`, `steal-pick`) were written afresh at the
v0.25.0 sources, since the lists behind the original kill claims were not kept: their counts differ
from the earlier prose (17 of 18, 16 of 16, 16 of 16, 12 of 13) and the prose now points here.
`sabotage-list.json` and `steal-list.json` gained one breakage each (`target-pick`, `list-empty`), so
their counts match the prose's 17 and 19.

`region-survivors.json` (5) and `region-step-finder-survivors.json` (2) are unreachable thresholds, as the evidence README says.
`*-survivors.json` lists breakages the named test does **not** kill, kept apart so the main lists
re-run green: each is either equivalent (no observable difference) or a case the recorded contexts
do not hold, as the evidence README says per slice. `steal-tech-survivors.json` (4) and
`sabotage-survivors.json` (2) run with the same test filters as their lists; `steal-pick-survivors.json`
(4) with `native_steal_pick_vectors`. `ai-missile-survivors.json` (2): the hostile-holder penalty
(any value at or above the greatest possible stack-and-size bonus is unobservable — a candidate that
pays it can never be adopted, and 16 unit slots cap the ring's bonus far below 99) and the stack
walk's `fast` argument (the global `0x5de648` the harness never sets; both paths read the same data).
`ai-rest-gates-survivors.json` (1) runs with `native_rest_gates_vectors`: the stack-walk mode (0x56b64b mode 2, the stack size, read as mode 3, the attack sum) is equivalent on the harness because the test rules give every type attack 1 — the two modes then agree on every stack.
`ai-ferry-city-survivors.json` (2) runs with `native_ferry_city_vectors`: swapping the arguments of `cities_share_water` is equivalent (touching a body of water is symmetric), and `>` versus `>=` in the AI-slot max comparison only differs when the incoming value equals the stored one, where both leave the same answer.

Equivalents of the ring-search lists (not in the files): the composition's holder default `-1` (`-0x74` is written before a tile is accepted), the tail's note civ masked `& 0x07` instead of `& 0x0f` (no
civ above 7), the sign casts of a city's owner, size and route-count bytes (`as u8 as i8`; the probes' bytes never exceed
127), and the dropped initial `-0x40 = -1` write of the stack scan (the final write always replaces it, and only final
frame values are compared).

Equivalents of the picker lists (not in the files): the foreign picker's active-civ shift `& 31` vs `& 7` and the ring
scan's `inside` test of `0x435b65` (an off-map tile is not ocean); the trade picker's initial `-0x40 = -1` write and
its clamp `home <= 0` (assigning 0 over 0); the exploration walk's landable gate `0x57073a` (the probe uses the
engine's ocean-only landing policy, as `engine::coast_goto` needs) and the column draw's `width - 1` vs `width - 2`
(the parity adjustment maps both to the same column).

The type-9 hunt's equivalents: the unit loop bound `>=` for `>` (the extra slot reads a dead record), the loop variable's frame
write (the restore after the loop overwrites it) and the default of an unlisted unit's seen-by byte (every live unit is listed).
The type-9 step's equivalent: the `inside` test of a ring tile (an off-map tile reads the outside record, whose flag byte has no `0x5c` bit).
The settler site look's equivalents: the dead `-0x5c = 8` write (the next loop writes it again) and the four side marks' `!= 1` for `== 0` (a side already at 2 is set to 2 again).

The settler go-to block's equivalents (`ai-settler-job.json`): the stack mode (`0x56b64b` mode 2, the count, read as mode 1, the defence sum: the test
rules give every type defence 1, so the modes agree), the ring tile's `inside` test (an off-map tile reads the outside record, which holds no unit)
and the human civ's go-to `inside` test (the outside record has no flag bits `0x82`). The terrain-work orders' equivalent: the `return` after the
road-without-rail branch (the next test, `flags & 0x10`, returns the same). The work-site block's equivalents: the rotation word's sign cast (the
index is masked with 7), the stack head's fast flag (the harness's tile flags and units agree), and the distance
test `<= 2` for `<= 1` and `<= 3` (every ring tile is at diamond distance 1 of the unit). The head test `>= 0` for `> 0` is killed since the probes put units in slot 0 (track B2). The role-0x15 block's equivalent:
the sign cast of a city's x (at most 127).

The air routine's equivalents (`ai-air-*.json`): the flight budget's start value of the nearest distance (9998 for 9999: a distance never reaches it) and its
city map test (the engine has one map); the strike block's stack head's
fast flag (the tile flags and units agree); the role-3 loop's start score (9998 for 9999); the approach's two start values (the best score and the
city scan's distance, 9998 for 9999); the flight block's dead-slot test in the human-city loop (the dead city slot 0's flags are 0), its start of the best
distance (998 for 999) and its best-city test `>= 0` for `> 0` (the dead city slot 0 never wins). The target search's `inside` test of a candidate unit
(every unit is on the map) has no entry, and its branch for a city tile is unreachable (see the evidence README).
The raid block's survivors (`ai-air-raid.json`): the six gates of the scenario special case at the tile (45, 53) (the harness map is 20x20 and `0x57054f` of an
off-map tile is -1, so no vector reaches them; the port is from the disassembly and the kernel reads the tile through `SiteMap::unit_owner`), the best score's
start value (-9998 for -9999), the stack head's fast flag, the stack mode (3, the attack sum, equals the count when the test rules
give every type attack 1), the neighbour `inside` test (an off-map tile is held by nobody) and the best-city test `< 0` for `<= 0` (the dead city slot 0 never wins).
The whole routine's survivors (`ai-air.json`): the default answer (every path of a live unit sets its own), the answer of a flight that did not end the call (the
flight always ends it when it has a target), the flight's mission byte `0x68` (its "stay" branch cannot be reached from the approach: a target farther than the
budget with an own city within it always finds a city to fly to) and the scenario words passed to the raid (the (45, 53) case is out of the harness's 20x20 map).
The note tables' equivalents (`ai-notes.json`): the sign cast of a note's kind in the plan clear (every kind in the vectors is at most 127), the dead-unit test of the go-to
loop (a dead unit has no moves left, which the next test rejects) and the moves test `== 0` for `<= 0` (the moves left are never negative).

The apply block's equivalent (`ai-apply.json`): the orders a refused step is given before the finishing block (`0xff` or 1: both are end-turn orders that the finishing block overwrites, and the mission byte depends only on orders `0x10`).
The go-to block's equivalents (`ai-goto.json`): the wrap threshold `<` for `<=` in the distance (at a column distance equal to half the width the wrapped distance is the same number) and the stack counter's mode 2 for mode 0 (the replay's rules give every type the cost 1, so the sum of costs equals the count; the original's modes differ).
The direction loop's equivalents (`ai-tile.json`, `ai-score.json`, `ai-dir.json`, `ai-terr.json`, `ai-foe.json`, `ai-hold.json`, `ai-seize.json`, `ai-strike.json`; in the files, run and surviving): the tile gate's head fetch with the fast flag (`unit_head_at(.., true)`: a tile's unit flag always agrees with its units) and the ocean test of the danger skip (an ocean tile is skipped earlier for a unit with `-0x144` clear; the original's own re-test is unreachable); the score block's dropped `head >= 0` test before the own-stack skip (a missing stack sums to 0, which is below 2); the direction penalty's reversed turn and fold at 4 (the absolute value is symmetric and `8 - 4 = 4`); the territory score's owner range (`0..9`: owners are 0..7 or 15, whose treaty read is an unmodelled byte); the pre-checks' stack counter mode 1 for mode 2 (the replay's rules give every type defense 1); the standing block's `<= 1` stack test (the head test before it passed, so the stack counts at least 1); the capture block's frame reset of `-0xc8` before the owner loop (the later write of 1 shadows it) and its draw range `0..6` (only a draw of 0 matters); the attack evaluation's first write of the odds value `-0xc` (the final write follows on every path).
The loop's later equivalents (`ai-empty.json`, `ai-ahead.json`): the empty-tile scoring's local score of 999 (a goody hut needs an unowned tile, so it never follows a seized city tile) and the first loop-index write of the lookahead's neighbour scan (the final write of 8 follows it).
The unit loop's equivalents (`ai-loop.json`): its count bound (the loop index is below the count, and a dispatcher call that lowers the count ends the run before the next test), its alive test (the outer loop already skips dead slots) and the default type bytes (every unit type present has stats). The unit test's slot-0 bound is **not** an equivalent: since review round 1 of v0.27.0 (#741) the loop vectors put a live unit in slot 0 in about a quarter of the cases and the mutation is killed.

The human loop's equivalents (`ai-human-loop.json`; not in the file, each run and survived): the unit test's lower bound (`slot >= 0`: the port reads a negative slot as a dead unit, which the alive test rejects; a live unit in slot 0 is in the vectors and the `> 0`
mutation is killed); the round's `game == 0` test at the turn's end (a game that ended after the loops has already returned, and on the other path into the test the turn flag is 0); and the turn's two writes of the waiting flag (`waiting = 1` before the
loops, which both set it themselves, and `waiting = 0` after them, which both have cleared it). A replay fails after 10,000 recorded calls, so a breakage that never ends is killed quickly instead of filling the memory.

The composed replay's equivalents (`ai-whole.json`; both inside the composed driver): the `strike` block's `-0xa8` read as 0 (the kernel stores `-0xa8` only after setting it to 1 or
2, so the value read is never used); the pick's `-0xc4` read as 0 (in sequence the walk set-up writes `-0xc4 = 8` together with `-0x4c = 0` and every
best-direction update writes a direction below 8 together with `-0x4c`, so `-0xc4 == 8` never meets a set `-0x4c`; the block's own replay kills it).

**Unit slot 0 (v0.27.0 review #741, closed by tracks B0-B6).** The native allocator can hand out unit slot 0 (`docs/evidence/unit-create-vectors.txt`), but the harness allocates units from slot 2, so until 2026-12-22 every equivalent resting on "unit slot 0 is unused" held over the probe worlds only. The probes of the lists below now put a live unit in slot 0 (`slot0_rate` of `ai_ring_common.base_case`, or `move_to_low_slot`; off by default; shares in the evidence README and the report jsons), and no kernel mismatch was found. Former slot-0 equivalents, all killed now: the settler work-site head test (`ai-settler-site2`), the strike's target slot (`ai-air-land`), the raid's head test (`ai-air-raid`), the tile gate's `< 1` link test, the pre-checks' `head < 1` test, the standing block's head test and the landing terms' `head <= 0` (`ai-tile`, `ai-foe`, `ai-hold`, `ai-shore`); each group also gained slot-0 breakages. Lists covered: `ai-ring-*`, `ai-ferry-*` (B1), `ai-settler-*` (B2), `ai-air*`, `ai-notes` (B3), `ai-tail`, `ai-apply`, `ai-goto`, `ai-role1`, `ai-join`, `ai-walk` (B4), `ai-tile` .. `ai-dispatch` (B5), `ai-rest*`, `ai-diplomat`, `ai-caravan`, `ai-missile` (B6), `ai-loop` and `ai-human-loop`. Remaining limits: `finish`, the direction penalty and the dispatcher take no unit list, and the mover-only rest, diplomat and caravan blocks compare no unit slot, so slot 0 is exercised there on the native side only or only as the mover's slot. (Until track B6 `ai-missile.json` also held its two documented survivors, so its "22 killed" was 20.)

The computer purchase's equivalent (`ai-purchase.json`): `space-ship`, the spaceship rule adding to the budget instead of replacing it. The budget is
always 0 there: the rule before it needs a unit, the wonder rule an improvement from 40 on, and this rule improvements 36 to 39.

The transit test's equivalents: the early answer for field F = 0 (no link bit is set then, so no link is tried) and the first side of a link from a map
to itself (the second side gives the same map).

The ten `blast-*` entries of `pollution.json` were also run with the filter `nuclear::`: all ten killed.

The strategy tables' equivalent, in no list: in the clear part, "the wonder's city is the civ's" loosened to any civ (`has_active_wonder` asks again).

The strategy missions' equivalents, in no list, both in the choice of a note: looking at notes of kind -1 (no role is -1), and at notes of value 0 (`cost / base` is never below 0).

Equivalents left out of the `native-ai*` lists: an answer of 1 from the unit AI, and an order without work after an answer of 0 (neither happens for a land fighter); a missing local before the walk and
the rest gates' own exit (what follows comes to the same). "The unit loop goes on after its end" makes a game endless, so it is no list entry; `builtin_1_cannot_order_the_native_units` asserts the rule.
