.PHONY: test rust fmt clippy evidence-regen evidence-check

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
	python3 -m py_compile tools/scenario_inventory.py
	python3 -m py_compile tools/diplomacy_peace_check.py
	python3 -m py_compile tools/original_victory_check.py tools/check_victory_route.py tools/prepare_victory_input.py
	python3 -m py_compile tools/import_event_tail_check.py tools/import_event_state_check.py tools/import_unit_setup_check.py tools/import_input_handoff_check.py tools/import_first_order_check.py tools/import_city_science_entry_check.py tools/import_round_handoff_check.py tools/import_round_close_check.py tools/import_pending_choice_check.py tools/import_saved_rates_check.py tools/import_saved_production_check.py tools/import_saved_citizens_check.py tools/import_saved_purchase_check.py tools/import_human_city_birth_check.py tools/import_saved_viewport_check.py tools/import_wait_check.py tools/import_city_view_check.py tools/import_opponent_combat_view_check.py tools/import_opponent_city_combat_check.py tools/import_opponent_hut_check.py tools/import_opponent_armed_stack_check.py tools/import_opponent_zone_check.py tools/import_opponent_founding_check.py tools/import_naval_arrival_check.py tools/import_history_check.py tools/import_loader_exit_check.py
	python3 -m py_compile tools/import_knowledge_check.py tools/import_visibility_check.py tools/import_contact_check.py tools/import_opponent_contact_check.py tools/import_submarine_check.py tools/import_city_memory_check.py tools/import_saved_view_check.py tools/import_dependencies_check.py tools/import_phase_check.py tools/import_snapshot_check.py tools/import_pinned_observation_check.py tools/import_turn_start_refresh_check.py tools/import_turn50_civ5_check.py tools/import_turn50_civ5_pair_check.py tools/import_turn50_civ7_road_check.py tools/import_turn50_civ7_arrival_check.py tools/import_turn51_east_check.py tools/import_turn51_retries_check.py tools/import_turn51_human_check.py tools/import_turn51_wait_cycle_check.py tools/import_turn51_skip_check.py tools/import_turn51_city_departure_check.py tools/import_turn51_followon_check.py tools/import_turn51_civ5_exhaustion_check.py tools/import_turn51_civ5_combat_check.py tools/import_turn51_civ7_founding_check.py tools/import_turn51_civ7_stack_check.py
	python3 -m py_compile tools/import_turn52_round_close_check.py tools/import_turn52_civ2_pass_check.py tools/import_turn52_human_check.py tools/import_turn52_slot6_check.py tools/import_turn52_civ5_combat_check.py tools/import_turn52_civ6_founding_check.py tools/import_turn52_civ7_arrival_check.py tools/import_turn53_opening_check.py tools/import_turn53_field_input_check.py tools/import_turn53_slot18_check.py tools/import_turn53_slot6_check.py tools/import_turn53_civ7_arrival_check.py tools/import_turn53_civ7_west_check.py tools/import_turn54_round_close_check.py tools/import_turn54_civ2_founding_check.py tools/import_turn54_opening_check.py tools/import_turn54_remaining_inputs_check.py tools/import_turn54_civ5_founding_check.py tools/import_turn54_civ7_arrival_check.py tools/import_turn55_opening_check.py tools/import_turn55_remaining_inputs_check.py tools/import_turn55_civ7_arrival_check.py tools/import_turn55_civ7_second_south_check.py tools/import_turn56_annual_check.py tools/import_turn56_human_inputs_check.py tools/import_turn56_civ7_city_entry_check.py tools/import_turn56_civ7_south_check.py tools/import_turn56_civ7_east_check.py tools/import_turn57_annual_check.py tools/import_turn57_human_discovery_check.py tools/import_turn57_opening_check.py tools/import_turn57_civ7_west_check.py tools/import_turn57_civ7_founding_check.py tools/import_turn57_civ7_reinforcement_check.py tools/import_turn58_annual_check.py tools/import_turn58_civ2_arrival_check.py tools/import_turn58_opening_check.py tools/import_turn58_civ5_city_entry_check.py tools/import_turn58_civ7_arrival_check.py tools/import_turn59_annual_check.py tools/import_turn59_civ2_founding_check.py tools/import_turn59_opening_check.py tools/import_turn59_civ5_movement_check.py tools/import_turn59_civ6_founding_check.py tools/import_turn59_civ7_arrival_check.py tools/import_turn60_annual_check.py tools/import_turn60_civ2_city_entry_check.py tools/import_turn60_opening_check.py tools/import_turn60_civ5_movement_check.py tools/import_turn60_civ6_city_entry_check.py tools/import_turn60_civ7_city_entry_check.py tools/import_turn60_civ7_arrival_check.py tools/import_turn61_annual_check.py tools/import_turn61_civ2_city_entry_check.py tools/import_turn61_opening_check.py tools/import_turn61_civ5_founding_check.py tools/import_turn61_civ5_arrival_check.py tools/import_turn61_civ7_west_check.py tools/import_turn61_civ7_east_check.py tools/import_turn61_civ7_followon_check.py tools/import_turn62_annual_check.py tools/import_turn62_civ2_arrival_check.py tools/import_turn62_opening_check.py tools/import_turn62_civ5_arrival_check.py tools/import_turn62_civ7_west_check.py tools/import_turn62_civ7_followon_check.py tools/import_turn62_civ7_east_check.py tools/import_turn63_annual_check.py tools/import_turn63_civ2_arrival_check.py tools/import_turn63_opening_check.py tools/import_turn63_civ5_arrival_check.py tools/import_turn63_civ6_entry_check.py
	python3 -m py_compile tools/preview_client.py
	python3 -m py_compile tools/worldgen_compare.py tools/worldgen_capture_manifest.py tools/oracle/dialog_guard.py tools/ai_research_choice_check.py tools/ai_research_value_check.py tools/ai_research_adapter_check.py tools/ai_production_compare.py tools/ai_campaign_audit.py tools/capture_check.py
	python3 -m py_compile tools/check_client_linux.py tools/check_client_selection.py tools/package_clients.py tools/citizens_check.py
	python3 -m py_compile tools/city_production_check.py tools/happiness_stages_check.py tools/check_city_panels.py tools/check_city_open.py tools/check_government_route.py tools/pedia_inventory.py
	python3 -m py_compile tools/totctl.py tools/growth_series.py tools/finance_check.py tools/research_check.py tools/connections_check.py tools/trade_routes_check.py tools/production_check.py tools/wonders_check.py tools/happiness_check.py tools/maintenance_check.py tools/huts_check.py tools/calendar_check.py tools/tech_groups_check.py tools/allocation_check.py tools/hut_fixture.py tools/barbarians_check.py tools/power_check.py tools/statistics_check.py tools/leonardo_check.py tools/diplomatic_wonders_check.py tools/apollo_check.py tools/growth_check.py tools/workers_check.py tools/availability_check.py tools/yields_check.py tools/city_totals_check.py tools/starvation_check.py tools/city_phase_check.py tools/city_destruction_check.py tools/mood_transition_check.py tools/support_disband_check.py tools/anarchy_check.py tools/rates_government_check.py tools/research_choice_check.py tools/government_fixture.py tools/city_route_totals_check.py tools/library_check.py tools/veteran_check.py tools/wonder_yield_check.py tools/movement_allowance_check.py tools/landmass_flags_check.py tools/combat_defense_check.py tools/combat_land_check.py tools/oracle/city_series.py tools/oracle/barbarian_series.py
	bash tools/golden.sh check

evidence-regen:
	bash tools/golden.sh regen

evidence-check:
	bash tools/golden.sh check
