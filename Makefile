.PHONY: test rust fmt clippy evidence-regen evidence-check check-browser

# prefer cargo on PATH, fall back to the rustup default location
CARGO := $(shell command -v cargo 2>/dev/null || echo $$HOME/.cargo/bin/cargo)

rust:
	$(CARGO) test --workspace

fmt:
	$(CARGO) fmt --all -- --check

clippy:
	$(CARGO) clippy --workspace --all-targets -- -D warnings

# Full local test suite: Rust + Python probe compile + golden corpus.
# The golden part self-skips when CIVTOT_HOME is unset (e.g. CI).
test: rust
	python3 -m unittest discover -s tools -p 'test_worldgen_compare.py'
	python3 -m unittest discover -s tools -p 'test_preview_client.py'
	python3 -m unittest discover -s tools -p 'test_prepare_isotrident.py'
	python3 -m unittest discover -s tools -p 'test_scenario_inventory.py'
	python3 -m unittest discover -s tools -p 'test_evidence_metadata.py'
	python3 -m unittest discover -s tools -p 'test_coverage_matrix.py'
	python3 -m unittest discover -s tools -p 'test_install_inventory.py'
	python3 -m unittest discover -s tools -p 'test_openciv2_reference.py'
	python3 -m unittest discover -s tools -p 'test_restore_fixtures.py'
	python3 -m unittest discover -s tools -p 'test_edition_workspace.py'
	python3 -m unittest discover -s tools -p 'test_arena.py'
	python3 -m unittest discover -s tools -p 'test_bot_judge.py'
	python3 -m unittest discover -s tools -p 'test_player.py'
	python3 -m unittest discover -s tools -p 'test_scenario_guide.py'
	python3 -m unittest discover -s tools -p 'test_scenario_reference.py'
	python3 -m unittest discover -s tools -p 'test_openciv2_crosswalk.py'
	python3 tools/openciv2_crosswalk_check.py
	python3 tools/edition_case_check.py
	python3 tools/edition_matrix_check.py
	python3 tools/coverage_matrix_check.py
	python3 -m py_compile tools/unit_orders_check.py tools/terrain_work_check.py tools/goto_check.py tools/sea_transport_check.py tools/unit_loss_check.py tools/air_units_check.py tools/unit_upkeep_check.py tools/helicopter_capture_check.py tools/airlift_paradrop_check.py tools/unit_fuel_panel_check.py tools/go_home_check.py tools/ai_paradrop_check.py tools/incident_check.py tools/reinforce_check.py tools/pathfinder_check.py tools/gotostep_check.py tools/region_check.py tools/automate_check.py tools/unit_ai_prologue_check.py tools/unit_ai_prologue_b_check.py tools/unit_ai_prologue_c_check.py tools/unit_ai_prologue_d_check.py tools/unit_ai_prologue_e_check.py tools/unit_ai_prologue_f_check.py tools/explore_dir_check.py tools/coast_goto_check.py tools/ferry_helpers_check.py tools/ferry_search_check.py tools/stack_walk_check.py tools/ai_pillage2_check.py tools/ai_missile_check.py tools/ai_diplomat_check.py tools/ai_caravan_check.py tools/ai_rest_check.py tools/ai_rest_site_check.py tools/ai_rest_founder_check.py tools/ai_rest_drop_check.py tools/ai_rest_partisan_check.py tools/ai_rest_claim_check.py tools/ai_rest_gates_check.py tools/ai_rest_heal_check.py tools/ai_ferry_stack_check.py tools/ai_ferry_role4_check.py tools/ai_ferry_role4b_check.py tools/ai_ferry_entry_check.py tools/ai_ferry_city_check.py tools/ai_ferry_war_city_check.py tools/ai_ring_common.py tools/ai_ring_gate_check.py tools/ai_ring_scan_check.py tools/ai_ring_flag_check.py tools/ai_ring_act_check.py tools/ai_ring_tail_check.py tools/ai_ring_check.py tools/ai_ferry_foreign_check.py tools/ai_ferry_trade_check.py tools/ai_ferry_own_check.py tools/ai_ferry_explore_check.py tools/ai_ferry_partisan_check.py tools/ai_ferry_hunt_check.py tools/ai_settler_site_check.py tools/ai_settler_found_check.py tools/ai_settler_maps_check.py tools/ai_settler_maps2_check.py tools/ai_settler_job_check.py tools/ai_settler_work_check.py tools/ai_settler_dest_check.py tools/ai_settler_site2_check.py tools/ai_settler_city_check.py tools/ai_air_common.py tools/ai_air_budget_check.py tools/ai_air_target_check.py tools/ai_air_land_check.py tools/ai_air_bomb_check.py tools/ai_air_approach_check.py tools/ai_air_fly_check.py tools/ai_air_raid_check.py tools/ai_air_check.py tools/ai_notes_check.py tools/ai_tail_check.py tools/ai_apply_check.py tools/ai_goto_check.py tools/ai_role1_check.py tools/ai_join_check.py tools/ai_walk_check.py tools/ai_tile_check.py tools/ai_score_check.py tools/ai_dir_check.py tools/ai_terr_check.py tools/ai_foe_check.py tools/ai_hold_check.py tools/ai_seize_check.py tools/ai_strike_check.py tools/ai_empty_check.py tools/ai_shore_check.py tools/ai_ahead_check.py tools/ai_dispatch_check.py tools/ai_loop_check.py tools/ai_human_loop_check.py tools/ai_human_turn_check.py tools/ai_whole_check.py tools/ai_pick_check.py tools/pillage_check.py tools/treaty_move_check.py tools/ai_pillage_check.py tools/caravan_check.py tools/trade_route_check.py tools/supply_demand_check.py tools/diplomat_check.py tools/steal_tech_check.py tools/sabotage_check.py tools/poison_check.py tools/incite_check.py tools/nuclear_check.py tools/plant_nuclear_check.py tools/loss_incident_check.py tools/treaty_break_check.py tools/steal_list_check.py tools/sabotage_list_check.py tools/capital_check.py tools/steal_pick_check.py tools/missile_strike_check.py tools/war_cascade_check.py tools/alliance_cascade_check.py tools/central_city_check.py tools/new_civ_check.py tools/start_position_check.py tools/site_helpers_check.py tools/new_civ_end_check.py tools/unit_create_check.py tools/unit_place_check.py tools/refresh_check.py tools/stack_check_check.py tools/palette_selector_check.py tools/civil_war_check.py tools/capture_effects_check.py tools/capture_notices_check.py tools/capture_units_check.py tools/capture_production_check.py tools/capture_partisans_check.py tools/disasm.py tools/mutation_check.py
	python3 -m py_compile tools/scenario_inventory.py tools/ai_ship_support_check.py tools/ai_ship_prelude_check.py tools/ai_ship_cargo_check.py tools/ai_flight_dispatch_check.py
	python3 -m py_compile tools/diplomacy_peace_check.py
	python3 -m py_compile tools/original_victory_check.py tools/check_victory_route.py tools/prepare_victory_input.py
	python3 -m py_compile tools/import_event_tail_check.py tools/import_event_state_check.py tools/import_unit_setup_check.py tools/import_input_handoff_check.py tools/import_first_order_check.py tools/import_city_science_entry_check.py tools/import_round_handoff_check.py tools/import_round_close_check.py tools/import_pending_choice_check.py tools/import_saved_rates_check.py tools/import_saved_production_check.py tools/import_saved_citizens_check.py tools/import_saved_purchase_check.py tools/import_human_city_birth_check.py tools/import_saved_viewport_check.py tools/import_wait_check.py tools/import_city_view_check.py tools/import_opponent_combat_view_check.py tools/import_opponent_city_combat_check.py tools/import_opponent_hut_check.py tools/import_opponent_armed_stack_check.py tools/import_opponent_zone_check.py tools/import_opponent_founding_check.py tools/import_naval_arrival_check.py tools/import_history_check.py tools/import_loader_exit_check.py
	python3 -m py_compile tools/import_knowledge_check.py tools/import_visibility_check.py tools/import_contact_check.py tools/import_opponent_contact_check.py tools/import_submarine_check.py tools/import_city_memory_check.py tools/import_saved_view_check.py tools/import_dependencies_check.py tools/import_phase_check.py tools/import_snapshot_check.py tools/import_pinned_observation_check.py tools/import_turn_start_refresh_check.py tools/import_turn50_civ5_check.py tools/import_turn50_civ5_pair_check.py tools/import_turn50_civ7_road_check.py tools/import_turn50_civ7_arrival_check.py tools/import_turn51_east_check.py tools/import_turn51_retries_check.py tools/import_turn51_human_check.py tools/import_turn51_wait_cycle_check.py tools/import_turn51_skip_check.py tools/import_turn51_city_departure_check.py tools/import_turn51_followon_check.py tools/import_turn51_civ5_exhaustion_check.py tools/import_turn51_civ5_combat_check.py tools/import_turn51_civ7_founding_check.py tools/import_turn51_civ7_stack_check.py
	python3 -m py_compile tools/import_turn52_round_close_check.py tools/import_turn52_civ2_pass_check.py tools/import_turn52_human_check.py
	python3 -m py_compile tools/preview_client.py
	python3 -m py_compile tools/event_misspelt_check.py tools/event_rules_check.py tools/told_check.py tools/filed_groups_check.py tools/totpp_library.py tools/totpp_battle_check.py tools/totpp_movement_check.py tools/totpp_production_check.py tools/totpp_limits_check.py tools/totpp_work_check.py tools/ship_disband_check.py tools/totpp_unasked_check.py tools/airbase_yield_check.py tools/file_change_check.py tools/event_slips_check.py tools/sounds_check.py tools/ai_map_way_check.py tools/ai_visit_maps_check.py tools/event_ways_check.py tools/submarine_step_check.py tools/crowded_city_check.py tools/map_building_check.py tools/join_city_check.py tools/city_transporter_check.py tools/barbarian_way_check.py tools/simple_combat_check.py tools/sight_check.py tools/new_game_size_check.py tools/odd_rules_check.py tools/ai_porter_whole_check.py tools/totpp_research_check.py tools/totpp_techs_check.py tools/audience_check.py tools/ai_space_check.py tools/spaceship_check.py tools/casualties_check.py tools/city_fetch_check.py tools/stored_values.py tools/lua_census.py
	python3 -m py_compile tools/player/seat.py tools/player/why_lost.py tools/player/skills.py tools/player/falklands.py tools/player/judge.py tools/player/beside.py tools/player/together.py tools/player/disturbed.py tools/player/rome.py tools/player/city_care.py tools/player/city_trials.py tools/player/try_fixes.py tools/player/fixes/*.py tools/player/tweaks/*.py tools/player/check_partners.py tools/player/holding.py tools/player/try_fixes.py tools/player/wonder_points.py
	python3 -m unittest discover -s tools/player -p 'test_beside.py'
	python3 -m unittest discover -s tools/player -p 'test_together.py'
	python3 -m unittest discover -s tools/player -p 'test_ways.py'
	python3 -m unittest discover -s tools/player -p 'test_why_lost.py'
	python3 -m unittest discover -s tools/player -p 'test_city_care.py'
	python3 -m unittest discover -s tools/player -p 'test_fixes.py'
	python3 -m unittest discover -s tools/player -p 'test_tactics.py'
	python3 -m unittest discover -s tools/player -p 'test_standard.py'
	python3 -m py_compile tools/further_maps_check.py tools/worldgen_compare.py tools/worldgen_capture_manifest.py tools/oracle/dialog_guard.py tools/ai_research_choice_check.py tools/ai_research_value_check.py tools/ai_research_adapter_check.py tools/ai_production_compare.py tools/ai_campaign_audit.py tools/capture_check.py
	python3 -m py_compile tools/check_client_linux.py tools/check_client_selection.py tools/package_clients.py tools/citizens_check.py
	python3 -m py_compile tools/city_production_check.py tools/happiness_stages_check.py tools/check_city_panels.py tools/check_city_open.py tools/check_government_route.py tools/pedia_inventory.py
	python3 -m py_compile tools/totctl.py tools/growth_series.py tools/finance_check.py tools/research_check.py tools/connections_check.py tools/trade_routes_check.py tools/production_check.py tools/wonders_check.py tools/happiness_check.py tools/maintenance_check.py tools/huts_check.py tools/calendar_check.py tools/tech_groups_check.py tools/allocation_check.py tools/hut_fixture.py tools/barbarians_check.py tools/power_check.py tools/statistics_check.py tools/leonardo_check.py tools/diplomatic_wonders_check.py tools/apollo_check.py tools/growth_check.py tools/workers_check.py tools/availability_check.py tools/yields_check.py tools/city_totals_check.py tools/starvation_check.py tools/city_phase_check.py tools/city_destruction_check.py tools/mood_transition_check.py tools/support_disband_check.py tools/anarchy_check.py tools/rates_government_check.py tools/research_choice_check.py tools/government_fixture.py tools/city_route_totals_check.py tools/library_check.py tools/veteran_check.py tools/wonder_yield_check.py tools/movement_allowance_check.py tools/landmass_flags_check.py tools/combat_defense_check.py tools/combat_land_check.py tools/oracle/city_series.py tools/oracle/barbarian_series.py
	python3 -m py_compile tools/report_windows_check.py
	python3 -m py_compile tools/population_text_check.py tools/check_scenario_recovery.py
	python3 -m py_compile tools/install_inventory.py tools/openciv2_reference.py tools/restore_fixtures.py tools/edition_workspace.py tools/edition_switch_check.py tools/edition_case_check.py tools/edition_pair_check.py tools/edition_world_check.py tools/edition_event_once_check.py tools/edition_ai_build_check.py tools/goto_loop_check.py tools/battle_city_loss_check.py tools/battle_missile_check.py tools/battle_modifiers_check.py tools/capital_search_check.py tools/worked_tiles_check.py tools/original_production_check.py tools/refresh_scenario_baseline.py tools/civil_war_capture_check.py tools/event_money_check.py tools/civ_pass_check.py tools/site_fertility_check.py tools/ai_settler_live_check.py tools/event_words_check.py tools/treasury_limit_check.py tools/civ_talks_check.py tools/civ_talks_step_check.py tools/start_balance_check.py tools/palace_philosophy_check.py tools/scenario_deadline_check.py tools/scenario_resume_check.py tools/scenario_objectives_check.py tools/create_unit_check.py tools/negotiation_check.py tools/event_inventory.py tools/negotiator_check.py tools/event_options_check.py tools/scenario_opening_check.py tools/event_cities_check.py tools/event_gifts_check.py tools/bribe_check.py tools/scenario_deadline_order_check.py tools/goto_units_check.py tools/person_talks_check.py tools/ai_visit_scenario_check.py tools/closed_terrain_check.py tools/city_names_check.py tools/spent_attacker_check.py tools/road_steps_check.py tools/late_first_city_check.py tools/caravan_ashore_check.py tools/hungry_city_tile_check.py tools/production_live_check.py tools/ground_edges_check.py tools/old_save_check.py tools/staged_talks_check.py tools/city_look_check.py tools/scenario_guide.py tools/scenario_reference.py tools/move_unit_check.py tools/whole_talks_check.py tools/destroy_civ_check.py tools/barred_ground_check.py tools/scenario_survey.py tools/arena.py tools/original_ai_wide.py tools/automate_visit_check.py tools/ai_visit_live_check.py tools/ai_visit_staged_check.py tools/barbarian_unit_check.py tools/barbarian_ransom_pairs_check.py tools/sprite_key_check.py tools/edition_growth_check.py tools/edition_corruption_check.py tools/edition_mood_check.py tools/edition_combat_check.py tools/edition_move_check.py tools/edition_turn_order_check.py tools/edition_static_check.py tools/edition_items_check.py tools/edition_matrix_check.py tools/openciv2_crosswalk_check.py tools/movement_step_check.py tools/strategy_tables_check.py tools/strategy_missions_check.py tools/ai_odds_check.py tools/nuclear_impassable_check.py tools/palace_waste_check.py tools/map_transit_check.py tools/map_choice_check.py tools/map_crossing_check.py tools/map_transporter_check.py tools/no_schism_check.py tools/no_schism_capture_check.py tools/pollution_check.py tools/pollution_turn_check.py tools/pollution_editions_check.py tools/ai_purchase_check.py tools/ai_purchase_editions_check.py
	bash -n tools/cloud_setup.sh tools/restore-private-fixtures.sh
	python3 -m py_compile tools/original_production_eligibility_check.py tools/original_production_effects_check.py tools/original_production_home_check.py tools/original_production_war_coast_check.py tools/original_production_wonders_check.py tools/original_production_envoys_check.py tools/original_production_units_check.py tools/original_production_state_check.py
	python3 -m py_compile tools/original_production_composed_check.py tools/original_production_wrapper_check.py tools/original_production_chooser_wrapper_check.py
	python3 -m py_compile tools/ai_land_whole_check.py tools/ai_settler_whole_check.py tools/ai_settler_dispatch_check.py tools/ai_settler_founding_check.py
	python3 -m py_compile tools/ai_caravan_whole_check.py
	python3 -m py_compile tools/ai_diplomat_whole_check.py
	python3 -m py_compile tools/barbarian_prowl_check.py tools/troops_check.py tools/accelerated_start_check.py
	python3 -m py_compile tools/ai_work_notes_check.py tools/ai_work_site_check.py tools/ai_work_scratch_check.py tools/ai_purchase_gate_check.py
	bash tools/golden.sh check

# Browser input and artwork reliability (#498, #499): needs Node, Playwright and Chromium, so not part of `test`.
check-browser:
	node tools/check_browser_paint.cjs
	node tools/check_browser_order.cjs
	node tools/check_play_input.js

evidence-regen:
	bash tools/golden.sh regen

evidence-check:
	bash tools/golden.sh check
