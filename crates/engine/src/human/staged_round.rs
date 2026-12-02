//! Replayable per-civilization city passes for the staged saved-round recipe.
use super::*;

#[derive(Debug, Default)]
pub(super) struct StagedRound {
    pub(super) pending_city_pass: bool,
    pub(super) food_routes: crate::city_phase::FoodRouteState,
    pub(super) research_due: bool,
}

impl HumanSession {
    pub(super) fn run_staged_city_pass(&mut self, civ: u8) {
        // The witnessed per-civ turn start (import-turn-start-refresh.json):
        // civ 2's turn-50 pass begins with the native turn start clearing the
        // done flag of the pass's own live unit records. Scoped to the naval
        // allocation route's witnessed boundary.
        if self.knowledge_recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV1
            && civ == 2
            && self.game.world.turn == 50
        {
            if let Some(saved) = self.saved_move_state.as_mut() {
                for unit in &mut saved.units {
                    let id = u32::from_le_bytes(unit.raw[30..34].try_into().unwrap());
                    if 0 < id && id < 0x8000_0000 && unit.raw[9] == 2 {
                        unit.raw[6] &= !0x40;
                    }
                }
            }
        }
        if civ == 2 && self.turn51_eastward_replay() {
            if let Some(record) = self
                .saved_move_state
                .as_mut()
                .and_then(crate::scenario::opponent_stack::turn51_eastward_record_mut)
                .filter(|record| record.moves_spent() == 0 && record.raw[16] == 0)
            {
                record.raw[6] &= !0x40;
            }
        }
        let human = civ == self.human;
        let keep_view = self.saved_move_state.is_some()
            && (!human || self.knowledge_recipe.checked_replay())
            && matches!(
                self.knowledge_recipe,
                ScenarioKnowledgeRecipe::SavedCityViewStagedRoundV1
                    | ScenarioKnowledgeRecipe::SavedOpponentStackV1
                    | ScenarioKnowledgeRecipe::SavedOpponentCombatV1
                    | ScenarioKnowledgeRecipe::SavedHumanProductionV1
                    | ScenarioKnowledgeRecipe::SavedOpponentContactV1
                    | ScenarioKnowledgeRecipe::SavedOpponentCityCombatV1
                    | ScenarioKnowledgeRecipe::SavedOpponentHutV1
                    | ScenarioKnowledgeRecipe::SavedOpponentArmedStackV1
                    | ScenarioKnowledgeRecipe::SavedOpponentArmedStackV2
                    | ScenarioKnowledgeRecipe::SavedOpponentZoneV1
                    | ScenarioKnowledgeRecipe::SavedOpponentFoundingV1
                    | ScenarioKnowledgeRecipe::SavedOpponentWestwardV1
                    | ScenarioKnowledgeRecipe::SavedNavalArrivalV1
                    | ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1
                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV1
            );
        let before = keep_view.then(|| self.game.world.clone());
        if !keep_view {
            self.finish_saved_movement();
        }
        let mut food_routes = self.staged_round.as_ref().unwrap().food_routes;
        let mut discovery = false;
        let mut pass = |game: &mut Game| {
            let mut summary = crate::turn::TurnSummary::default();
            game.world
                .run_civ_city_phases(&game.rules, civ, &mut food_routes, &mut summary);
            let world = &mut game.world;
            for slot in 0..world.units.len() {
                let unit = &world.units[slot];
                if unit.id != 0 && unit.owner == civ {
                    world.units[slot].moves_left = world.movement_allowance(
                        &game.rules,
                        usize::from(unit.type_id),
                        civ,
                        unit.damage,
                    );
                }
            }
            discovery = !summary.discoveries.is_empty();
            summary
        };
        let summary = if human {
            let mut saved_summary = None;
            self.record_turn_notices(false, |game| {
                let summary = pass(game);
                if keep_view {
                    saved_summary = Some(summary.clone());
                }
                summary
            });
            saved_summary
        } else {
            Some(pass(&mut self.game))
        };
        if let (Some(before), Some(summary)) = (before, summary) {
            if self.keep_city_pass_view(&before, civ, &summary).is_err() {
                self.finish_saved_movement();
            }
        }
        let staged = self.staged_round.as_mut().unwrap();
        staged.food_routes = food_routes;
        staged.research_due |= civ == self.human && discovery;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign::AiPolicy;
    use std::collections::BTreeSet;

    fn installed_original() -> Option<(Vec<u8>, Rules, crate::events::EventEngine)> {
        let home = std::env::var_os("CIVTOT_HOME")?;
        let folder = std::path::Path::new(&home).join("Original");
        let snapshot = std::fs::read(folder.join("Ph_Auto2.SAV")).unwrap();
        let rules = tot_kit::parse_rules(&tot_kit::latin1(
            &std::fs::read(folder.join("Rules.txt")).unwrap(),
        ));
        let events = crate::events::EventEngine::new(
            tot_kit::parse_events(&tot_kit::latin1(
                &std::fs::read(folder.join("Events.txt")).unwrap(),
            ))
            .unwrap(),
        );
        Some((snapshot, rules, events))
    }

    #[test]
    fn installed_turn_48_with_alternate_naval_slots_keeps_research_and_fog() {
        let Some((snapshot, rules, events)) = installed_original() else {
            return;
        };
        let deps = "totengine-scenario-dependencies 1\nalternate-turn-48-test\n";
        let make = |recipe| {
            HumanSession::scenario_initialized_recipe(
                ScenarioInput {
                    path: "Original/Ph_Auto2.SAV",
                    snapshot: &snapshot,
                    rules: rules.clone(),
                    events: Some(events.clone()),
                },
                4,
                AiPolicy::BuiltIn1,
                7,
                deps,
                recipe,
            )
            .unwrap()
        };
        let submit = |session: &mut HumanSession, command| {
            let revision = session.view().revision;
            session
                .submit(Request {
                    civ: 4,
                    revision,
                    id: revision + 1,
                    command,
                })
                .unwrap()
        };
        for recipe in [
            ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV1,
        ] {
            let mut session = make(recipe);
            let start = session.view();
            for _ in 0..5 {
                submit(&mut session, Command::EndTurn);
                session.advance(1024);
            }
            let view = session.view();
            assert_eq!((view.observation.turn, view.phase), (48, Phase::Human));
            let Some(Decision::Research {
                id, ref available, ..
            }) = view.decision
            else {
                panic!("the alternate route should require a new research project");
            };
            if recipe == ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1 {
                assert!(session.saved_move_state.is_none());
                assert_eq!(view.observation.seen.iter().flatten().count(), 60);
                continue;
            }
            assert_eq!(view.observation.seen, start.observation.seen);
            let saved = session.saved_move_state.as_ref().unwrap();
            assert_eq!(
                (saved.units[38].type_id(), saved.units[38].stack_next()),
                (32, 37)
            );
            assert_eq!(saved.units[37].stack_next(), 2);
            let pending = session.checkpoint(deps);
            let restore = |bytes: &str| {
                HumanSession::restore_with(
                    rules.clone(),
                    deps,
                    bytes,
                    Some((&snapshot, Some(events.clone()))),
                )
                .unwrap()
            };
            assert_eq!(restore(&pending).view(), view);
            let choice = available[0];
            let result = submit(
                &mut session,
                Command::Research {
                    decision: id,
                    advance: choice,
                },
            );
            assert_eq!(result.result, Some(OrderResult::ResearchSet));
            assert_eq!(session.view().observation.seen, start.observation.seen);
            assert!(session.view().decision.is_none());
            let chosen = session.checkpoint(deps);
            assert_eq!(restore(&chosen).checkpoint(deps), chosen);
            assert_eq!(restore(&chosen).view(), session.view());
        }
    }

    #[test]
    fn installed_wait_preserves_movement_and_replays_deferrals() {
        let Some((snapshot, rules, events)) = installed_original() else {
            return;
        };
        let deps = "totengine-scenario-dependencies 1\nwait-test\n";
        let create = |bytes: &[u8]| {
            HumanSession::scenario_initialized_saved_opponent_combat(
                ScenarioInput {
                    path: "Original/Ph_Auto2.SAV",
                    snapshot: bytes,
                    rules: rules.clone(),
                    events: Some(events.clone()),
                },
                4,
                AiPolicy::BuiltIn1,
                7,
                deps,
            )
            .unwrap()
        };
        let mut session = create(&snapshot);
        let initial = session.checkpoint(deps);
        let mut deferred_save = snapshot.clone();
        let units = tot_kit::parse_sav(&snapshot).unwrap().unit_region.0;
        deferred_save[units + 40 * 9 + 7] |= 0x40;
        assert_eq!(
            create(&deferred_save)
                .saved_initial_focus((61, 5))
                .unwrap()
                .slot,
            6
        );
        let before = session.view();
        let world = session.game.world.checksum();
        let log = session.game.log().to_owned();
        let restore = |text: &str| {
            HumanSession::restore_with(
                rules.clone(),
                deps,
                text,
                Some((&snapshot, Some(events.clone()))),
            )
            .unwrap()
        };
        let mut actor = session.saved_initial_focus((61, 5)).unwrap();
        assert_eq!(actor.slot, 9);
        for (next, held) in [
            (6, &[9][..]),
            (26, &[6, 9]),
            (18, &[6, 9, 26]),
            (26, &[18]),
            (9, &[18, 26]),
            (6, &[9, 18, 26]),
        ] {
            let revision = session.view().revision;
            let request = Request {
                civ: 4,
                revision,
                id: revision + 1,
                command: Command::Wait { unit: actor },
            };
            let response = session.submit(request).unwrap();
            assert_eq!(response.result, Some(OrderResult::Waited));
            assert_eq!(session.submit(request).unwrap(), response);
            let saved = session.saved_move_state.as_ref().unwrap();
            let flags: Vec<_> = [6, 9, 18, 26]
                .into_iter()
                .filter(|&slot| saved.units[slot].attr() & 0x4000 != 0)
                .collect();
            assert_eq!(flags, held);
            assert_eq!(session.game.world.checksum(), world);
            assert_eq!(session.game.log(), log);
            assert_eq!(session.view().observation.units, before.observation.units);
            assert_eq!(session.view().observation.seen, before.observation.seen);
            actor = session.saved_order_focus().unwrap();
            assert_eq!(actor.slot, next);
            let checkpoint = session.checkpoint(deps);
            let replay = restore(&checkpoint);
            assert_eq!(replay.saved_order_focus(), Some(actor));
            assert_eq!(replay.checkpoint(deps), checkpoint);
        }
        let mut moving = restore(&initial);
        let waiter = moving.saved_initial_focus((61, 5)).unwrap();
        moving
            .submit(Request {
                civ: 4,
                revision: 0,
                id: 1,
                command: Command::Wait { unit: waiter },
            })
            .unwrap();
        let mover = moving.saved_order_focus().unwrap();
        assert_eq!(mover.slot, 6);
        moving
            .submit(Request {
                civ: 4,
                revision: 1,
                id: 2,
                command: Command::Move {
                    unit: mover,
                    to: (62, 4),
                },
            })
            .unwrap();
        assert_eq!(
            moving.saved_move_state.as_ref().unwrap().units[9].attr() & 0x4000,
            0x4000
        );
        assert_eq!(moving.game.world.units[6].moves_left, 0);
        assert_eq!(moving.saved_order_focus().unwrap().slot, 26);
        let checkpoint = moving.checkpoint(deps);
        assert_eq!(
            restore(&checkpoint).saved_order_focus(),
            moving.saved_order_focus()
        );

        let mut solitary = restore(&initial);
        for slot in [6, 18, 26] {
            let view = solitary.view();
            let unit = *view.units.iter().find(|unit| unit.slot == slot).unwrap();
            solitary
                .submit(Request {
                    civ: 4,
                    revision: view.revision,
                    id: view.revision + 1,
                    command: Command::Skip { unit },
                })
                .unwrap();
        }
        let actor = solitary.saved_initial_focus((61, 5)).unwrap();
        assert_eq!(actor.slot, 9);
        let view = solitary.view();
        solitary
            .submit(Request {
                civ: 4,
                revision: view.revision,
                id: view.revision + 1,
                command: Command::Wait { unit: actor },
            })
            .unwrap();
        assert_eq!(solitary.saved_order_focus(), Some(actor));
        assert_eq!(
            solitary.saved_move_state.as_ref().unwrap().units[9].attr() & 0x4000,
            0
        );
        assert_eq!(solitary.game.world.units[9].moves_left, 3);
    }

    #[test]
    fn installed_original_replays_across_staged_city_and_order_boundaries() {
        let Some((snapshot, rules, events)) = installed_original() else {
            return;
        };
        let input = || ScenarioInput {
            path: "Original/Ph_Auto2.SAV",
            snapshot: &snapshot,
            rules: rules.clone(),
            events: Some(events.clone()),
        };
        let dependencies = "totengine-scenario-dependencies 1
staged-round-test
";
        let policy = AiPolicy::BuiltIn1;
        let mut game =
            HumanSession::scenario_initialized_staged_round(input(), 4, policy, 7, dependencies)
                .unwrap();
        let legacy =
            HumanSession::scenario_initialized_current(input(), 4, policy, 7, dependencies)
                .unwrap();
        assert_eq!(legacy.initializer().unwrap().schema(), 2);
        assert!(matches!(legacy.decision, Some(Decision::Research { .. })));
        assert_eq!(game.initializer().unwrap().schema(), 3);
        assert_eq!(game.phase(), Phase::Human);
        assert!(game.decision.is_none());
        assert_eq!(game.view().observation.seen.iter().flatten().count(), 59);
        let initial_turn = game.game.world.turn;
        let old_human_city = game.game.world.cities[5].clone();
        let old_opponent_city = game.game.world.cities[6].clone();
        let restore = |checkpoint: &str| {
            HumanSession::restore_with(
                rules.clone(),
                dependencies,
                checkpoint,
                Some((&snapshot, Some(events.clone()))),
            )
            .unwrap()
        };

        game.submit(Request {
            civ: 4,
            revision: 0,
            id: 1,
            command: Command::EndTurn,
        })
        .unwrap();
        let before_pass = game.checkpoint(dependencies);
        let mut resumed = restore(&before_pass);
        assert_eq!(resumed.cursor, 5);
        assert!(resumed.staged_round.as_ref().unwrap().pending_city_pass);
        let log_before_pass = game.game.log().to_string();
        assert_eq!(game.advance(1), 1);
        assert_eq!(resumed.advance(1), 1);
        assert_eq!(game.game.log(), log_before_pass);
        assert_eq!(game.cursor, 5);
        assert_eq!(game.actions, 0);
        assert_ne!(game.game.world.cities[6], old_opponent_city);
        assert_eq!(game.game.world.cities[5], old_human_city);
        let after_pass = game.checkpoint(dependencies);
        assert_eq!(resumed.checkpoint(dependencies), after_pass);
        let wrong_schema = after_pass.replacen("initializer 3 ", "initializer 2 ", 1);
        assert!(HumanSession::restore_with(
            rules.clone(),
            dependencies,
            &wrong_schema,
            Some((&snapshot, Some(events.clone())))
        )
        .is_err());
        let mut stepwise = restore(&after_pass);

        let before_order = game.game.log().len();
        let mut resumed = restore(&after_pass);
        assert!(!resumed.staged_round.as_ref().unwrap().pending_city_pass);
        assert_eq!(game.advance(1), 1);
        assert_eq!(resumed.advance(1), 1);
        assert!(game.game.log()[before_order..].starts_with(&format!("T {initial_turn} C 5 ")));
        assert_eq!(
            resumed.checkpoint(dependencies),
            game.checkpoint(dependencies)
        );

        for _ in 0..32 {
            if game.phase() != Phase::Opponents {
                break;
            }
            assert_eq!(resumed.advance(64), game.advance(64));
        }
        assert_eq!(game.phase(), Phase::Human);
        assert_eq!(game.game.world.turn, initial_turn + 1);
        assert_eq!(game.cursor, 4);
        assert_eq!(game.game.world.research[4].target, -1);
        assert_eq!(game.game.world.research[4].progress, 0);
        assert!(game.decision.is_none());
        assert_ne!(game.game.world.cities[5], old_human_city);
        let resumed_checkpoint = resumed.checkpoint(dependencies);
        assert_eq!(game.checkpoint(dependencies), resumed_checkpoint);
        assert_eq!(restore(&resumed_checkpoint).view(), game.view());
        for _ in 0..2048 {
            if stepwise.advance(1) == 0 {
                break;
            }
        }
        assert_eq!(stepwise.view(), game.view());
        assert_eq!(stepwise.game.world.checksum(), game.game.world.checksum());
        assert_eq!(stepwise.game.log(), game.game.log());

        // The measured positive-science control reaches a choice. Check the
        // engine's opportunity separately from the replayed zero-science turn.
        stepwise.game.world.research[4].progress = 1;
        stepwise.require_research();
        assert!(matches!(stepwise.decision, Some(Decision::Research { .. })));
    }

    #[test]
    fn installed_saved_view_moves_replay_without_revealing_the_legacy_tile() {
        let Some((snapshot, rules, events)) = installed_original() else {
            return;
        };
        let deps = "totengine-scenario-dependencies 1\nsaved-movement-test\n";
        let mut game = HumanSession::scenario_initialized_saved_movement(
            ScenarioInput {
                path: "Original/Ph_Auto2.SAV",
                snapshot: &snapshot,
                rules: rules.clone(),
                events: Some(events.clone()),
            },
            4,
            AiPolicy::BuiltIn1,
            7,
            deps,
        )
        .unwrap();
        assert_eq!(game.initializer().unwrap().schema(), 4);
        let restore = |checkpoint: &str| {
            HumanSession::restore_with(
                rules.clone(),
                deps,
                checkpoint,
                Some((&snapshot, Some(events.clone()))),
            )
            .unwrap()
        };
        let order = |game: &HumanSession, slot: usize, to| {
            let view = game.view();
            Request {
                civ: 4,
                revision: view.revision,
                id: view.revision + 1,
                command: Command::Move {
                    unit: *view.units.iter().find(|unit| unit.slot == slot).unwrap(),
                    to,
                },
            }
        };
        let before = game.view();
        let origin = game.checkpoint(deps);
        let blocked = order(&game, 6, (61, 5));
        assert!(game.submit(blocked).is_err());
        assert_eq!(game.checkpoint(deps), origin);
        let movement = order(&game, 6, (62, 4));
        let response = game.submit(movement).unwrap();
        assert_eq!(response.result, Some(OrderResult::Moved));
        let after = game.view();
        let map = &game.game.world.map;
        let revealed: Vec<_> = before
            .observation
            .seen
            .iter()
            .zip(&after.observation.seen)
            .enumerate()
            .filter_map(|(i, (old, new))| (old.is_none() && new.is_some()).then_some(i))
            .collect();
        assert_eq!(revealed, [map.stored_index(62, 2).unwrap()]);
        assert!(after.observation.seen[12 * map.stored_w + 27].is_none());
        let unit = after
            .observation
            .units
            .iter()
            .find(|unit| unit.index == 6)
            .unwrap();
        assert_eq!((unit.x, unit.y, unit.moves_left), (62, 4, 0));
        let checkpoint = game.checkpoint(deps);
        assert_eq!(game.submit(movement).unwrap(), response);
        assert_eq!(game.checkpoint(deps), checkpoint);
        let mut replay = restore(&checkpoint);
        assert_eq!(replay.view(), after);
        assert_eq!(replay.game.world.map, game.game.world.map);
        let occupied = order(&game, 9, (62, 4));
        assert!(game.submit(occupied).is_err());
        assert_eq!(game.checkpoint(deps), checkpoint);
        let follow_up = order(&game, 9, (62, 6));
        assert_eq!(
            game.submit(follow_up).unwrap().result,
            Some(OrderResult::Moved)
        );
        assert_eq!(
            replay.submit(follow_up).unwrap().result,
            Some(OrderResult::Moved)
        );
        assert_eq!(replay.checkpoint(deps), game.checkpoint(deps));
        let mut skips = restore(&origin);
        let initial_view = skips.view();
        let initial_map = skips.game.world.map.clone();
        for slot in [6, 9, 26, 18] {
            let view = skips.view();
            let unit = *view.units.iter().find(|u| u.slot == slot).unwrap();
            let request = Request {
                civ: 4,
                revision: view.revision,
                id: view.revision + 1,
                command: Command::Skip { unit },
            };
            assert_eq!(
                skips.submit(request).unwrap().result,
                Some(OrderResult::Skipped)
            );
        }
        let skipped = skips.view();
        assert_eq!(skipped.observation.seen, initial_view.observation.seen);
        assert_eq!(skips.game.world.map, initial_map);
        assert!(skipped
            .observation
            .units
            .iter()
            .filter(|u| u.owner == 4)
            .all(|u| u.moves_left == 0));
        assert_eq!(restore(&skips.checkpoint(deps)).view(), skipped);
        assert!(skips.saved_move_state.is_some());

        let end_turn = Request {
            civ: 4,
            revision: 2,
            id: 3,
            command: Command::EndTurn,
        };
        let before_handoff = game.view();
        game.submit(end_turn).unwrap();
        assert_eq!(game.phase(), Phase::Opponents);
        assert_eq!(
            game.view().observation.seen,
            before_handoff.observation.seen
        );
        assert!(game.saved_move_state.is_some());
        let mut resumed = restore(&game.checkpoint(deps));
        assert_eq!(resumed.view(), game.view());
        assert_eq!(resumed.advance(1), 1);
        assert_eq!(game.advance(1), 1);
        assert!(game.saved_move_state.is_none());
        assert!(game.saved_initial.is_none());
        assert_eq!(game.checkpoint(deps), resumed.checkpoint(deps));
    }

    #[test]
    fn installed_city_pass_and_production_order_preserve_the_saved_view() {
        let Some((snapshot, rules, events)) = installed_original() else {
            return;
        };
        let deps = "totengine-scenario-dependencies 1\nsaved-city-view-test\n";
        let mut game = HumanSession::scenario_initialized_saved_city_view(
            ScenarioInput {
                path: "Original/Ph_Auto2.SAV",
                snapshot: &snapshot,
                rules: rules.clone(),
                events: Some(events.clone()),
            },
            4,
            AiPolicy::BuiltIn1,
            7,
            deps,
        )
        .unwrap();
        assert_eq!(game.initializer().unwrap().schema(), 5);
        for slot in [6, 9, 26, 18] {
            let view = game.view();
            let unit = *view.units.iter().find(|unit| unit.slot == slot).unwrap();
            assert_eq!(
                game.submit(Request {
                    civ: 4,
                    revision: view.revision,
                    id: view.revision + 1,
                    command: Command::Skip { unit },
                })
                .unwrap()
                .result,
                Some(OrderResult::Skipped)
            );
        }
        let view = game.view();
        game.submit(Request {
            civ: 4,
            revision: view.revision,
            id: view.revision + 1,
            command: Command::EndTurn,
        })
        .unwrap();
        let before = game.view();
        let before_player_cache = game.game.world.map.known_improvements[3].clone();
        assert_eq!(before.observation.seen.iter().flatten().count(), 59);
        assert_eq!(game.game.world.units[34].id, 0);
        let restore = |text: &str| {
            HumanSession::restore_with(
                rules.clone(),
                deps,
                text,
                Some((&snapshot, Some(events.clone()))),
            )
            .unwrap()
        };
        let handoff = game.checkpoint(deps);
        let mut visible_birth = restore(&handoff);
        let tile = visible_birth.game.world.map.stored_index(43, 37).unwrap();
        // Make this destination known in a control. Keeping the old unit
        // projection here would hide a birth at a known tile.
        visible_birth.known_tiles[tile] = before.observation.seen.iter().copied().flatten().next();
        assert_eq!(visible_birth.advance(1), 1);
        assert!(visible_birth.saved_move_state.is_none());
        let mut replay = restore(&handoff);
        assert_eq!(game.advance(1), 1);
        assert_eq!(replay.advance(1), 1);
        assert!(game.saved_move_state.is_some());
        let created = &game.game.world.units[34];
        assert_ne!(created.id, 0);
        assert_eq!((created.owner, created.x, created.y), (5, 43, 37));
        let after = game.view();
        assert_eq!(before.observation.seen, after.observation.seen);
        assert_eq!(before.observation.units, after.observation.units);
        assert_eq!(
            game.game.world.map.known_improvements[3],
            before_player_cache
        );
        let checkpoint = game.checkpoint(deps);
        assert_eq!(replay.checkpoint(deps), checkpoint);
        let mut replay = restore(&checkpoint);
        assert_eq!(replay.view(), after);
        assert_eq!(game.advance(1), 1);
        assert_eq!(replay.advance(1), 1);
        assert!(game
            .game
            .log()
            .lines()
            .last()
            .unwrap()
            .contains(" C 5 prod "));
        assert!(game.saved_move_state.is_some());
        assert_eq!(game.view().observation.seen, after.observation.seen);
        assert_eq!(game.checkpoint(deps), replay.checkpoint(deps));
        for _ in 0..64 {
            if game.saved_move_state.is_none() {
                break;
            }
            assert_eq!(game.advance(1), 1);
            assert_eq!(replay.advance(1), 1);
        }
        assert!(game.saved_move_state.is_none());
        assert_eq!(game.checkpoint(deps), replay.checkpoint(deps));
    }

    #[test]
    fn installed_opponent_stack_order_replays_with_the_saved_view() {
        let Some((snapshot, rules, events)) = installed_original() else {
            return;
        };
        let deps = "totengine-scenario-dependencies 1\nsaved-opponent-stack-test\n";
        let mut game = HumanSession::scenario_initialized_saved_opponent_stack(
            ScenarioInput {
                path: "Original/Ph_Auto2.SAV",
                snapshot: &snapshot,
                rules: rules.clone(),
                events: Some(events.clone()),
            },
            4,
            AiPolicy::BuiltIn1,
            7,
            deps,
        )
        .unwrap();
        assert_eq!(game.initializer().unwrap().schema(), 6);
        for slot in [6, 9, 26, 18] {
            let view = game.view();
            let unit = *view.units.iter().find(|unit| unit.slot == slot).unwrap();
            game.submit(Request {
                civ: 4,
                revision: view.revision,
                id: view.revision + 1,
                command: Command::Skip { unit },
            })
            .unwrap();
        }
        let revision = game.view().revision;
        game.submit(Request {
            civ: 4,
            revision,
            id: revision + 1,
            command: Command::EndTurn,
        })
        .unwrap();
        let original_view = game.view();
        let mut prior = game.checkpoint(deps);
        let mut reached = false;
        for _ in 0..64 {
            assert_eq!(game.advance(1), 1);
            if game
                .game
                .log()
                .lines()
                .last()
                .unwrap()
                .contains(" C 5 move 2 43 37 = moved")
            {
                reached = true;
                break;
            }
            prior = game.checkpoint(deps);
        }
        assert!(reached, "did not reach checked stack move");
        let after = game.view();
        assert!(game.saved_move_state.is_some());
        assert_eq!(original_view.observation.seen, after.observation.seen);
        assert_eq!(original_view.observation.units, after.observation.units);
        assert_eq!(after.observation.seen.iter().flatten().count(), 59);
        let units = &game.game.world.units;
        for (position, slot) in [34, 19, 2].into_iter().enumerate() {
            assert_eq!(
                (units[slot].x, units[slot].y, units[slot].stack_pos),
                (43, 37, position as u16)
            );
        }
        let restore = |text: &str| {
            HumanSession::restore_with(
                rules.clone(),
                deps,
                text,
                Some((&snapshot, Some(events.clone()))),
            )
            .unwrap()
        };
        let saved = game.saved_move_state.as_ref().unwrap();
        assert_eq!(saved.units[34].stack_next(), 19);
        assert_eq!(
            (saved.units[19].stack_prev(), saved.units[19].stack_next()),
            (34, 2)
        );
        assert_eq!(saved.units[2].stack_prev(), 19);
        let mut visible = restore(&prior);
        let dest = visible.game.world.map.stored_index(43, 37).unwrap();
        visible.saved_move_state.as_mut().unwrap().maps[0].tile_fields[6 * dest + 4] |= 1 << 4;
        let world_identity = visible.game.world.checksum();
        let log = visible.game.log().to_owned();
        assert_eq!(
            visible.try_saved_opponent_move(
                5,
                Order::Move {
                    unit: 2,
                    to: (43, 37)
                }
            ),
            None
        );
        assert_eq!(visible.game.world.checksum(), world_identity);
        assert_eq!(visible.game.log(), log);
        let checkpoint = game.checkpoint(deps);
        let mut replay = restore(&prior);
        assert_eq!(replay.advance(1), 1);
        assert_eq!(replay.checkpoint(deps), checkpoint);
        assert_eq!(restore(&checkpoint).view(), after);
        let mut replay = restore(&checkpoint);
        let mut reached = false;
        for _ in 0..32 {
            assert_eq!(game.advance(1), 1);
            assert_eq!(replay.advance(1), 1);
            if game
                .game
                .log()
                .lines()
                .last()
                .unwrap()
                .contains(" C 5 move 10 41 37 = moved")
            {
                reached = true;
                break;
            }
        }
        assert!(reached, "did not reach the checked move to empty land");
        assert!(game.saved_move_state.is_some());
        assert_eq!(game.view().observation.seen, original_view.observation.seen);
        let unit = &game.game.world.units[10];
        assert_eq!((unit.x, unit.y, unit.stack_pos), (41, 37, 0));
        assert_eq!(replay.checkpoint(deps), game.checkpoint(deps));
        assert_eq!(game.advance(1), 1);
        assert_eq!(replay.advance(1), 1);
        assert!(game
            .game
            .log()
            .lines()
            .last()
            .unwrap()
            .contains(" C 5 move 19 42 36 = moved"));
        let observed = game.saved_move_state.as_ref().unwrap();
        assert_eq!(observed.units[34].stack_next(), 2);
        assert_eq!(observed.units[2].stack_prev(), 34);
        assert_eq!(
            (
                observed.units[19].stack_prev(),
                observed.units[19].stack_next()
            ),
            (-1, -1)
        );
        assert_eq!(game.view().observation.seen, original_view.observation.seen);
        assert_eq!(replay.checkpoint(deps), game.checkpoint(deps));
    }

    #[test]
    fn installed_paid_human_unit_keeps_the_saved_map() {
        let Some((snapshot, rules, events)) = installed_original() else {
            return;
        };
        let deps = "totengine-scenario-dependencies 1\nhuman-production-test\n";
        for (recipe, explored, shields) in [
            (ScenarioKnowledgeRecipe::SavedOpponentCombatV1, 60, 2),
            (ScenarioKnowledgeRecipe::SavedHumanProductionV1, 59, 0),
            (ScenarioKnowledgeRecipe::SavedOpponentContactV1, 59, 0),
            (ScenarioKnowledgeRecipe::SavedOpponentCityCombatV1, 59, 0),
            (ScenarioKnowledgeRecipe::SavedOpponentHutV1, 59, 0),
            (ScenarioKnowledgeRecipe::SavedOpponentArmedStackV1, 59, 0),
            (ScenarioKnowledgeRecipe::SavedOpponentArmedStackV2, 59, 0),
            (ScenarioKnowledgeRecipe::SavedOpponentZoneV1, 59, 0),
            (ScenarioKnowledgeRecipe::SavedOpponentFoundingV1, 59, 0),
            (ScenarioKnowledgeRecipe::SavedOpponentWestwardV1, 59, 0),
            (ScenarioKnowledgeRecipe::SavedNavalArrivalV1, 59, 0),
            (ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1, 59, 0),
            (ScenarioKnowledgeRecipe::SavedNavalAllocationV1, 59, 0),
        ] {
            let mut session = HumanSession::scenario_initialized_recipe(
                ScenarioInput {
                    path: "Original/Ph_Auto2.SAV",
                    snapshot: &snapshot,
                    rules: rules.clone(),
                    events: Some(events.clone()),
                },
                4,
                AiPolicy::BuiltIn1,
                7,
                deps,
                recipe,
            )
            .unwrap();
            let initial = session.view();
            let city = *initial.cities.iter().find(|c| c.slot == 5).unwrap();
            let submit = |session: &mut HumanSession, command| {
                let revision = session.view().revision;
                session
                    .submit(Request {
                        civ: 4,
                        revision,
                        id: revision + 1,
                        command,
                    })
                    .unwrap()
            };
            submit(&mut session, Command::Worker { city, tile: 4 });
            let quote = session
                .view()
                .city_production
                .iter()
                .find(|p| p.index == city.slot)
                .unwrap()
                .hurry
                .unwrap();
            submit(&mut session, Command::Buy { city, quote });
            submit(&mut session, Command::EndTurn);
            session.advance(128);
            let after = session.view();
            assert_eq!(after.phase, Phase::Human);
            assert_eq!(after.observation.turn, 44);
            assert_eq!(after.observation.seen.iter().flatten().count(), explored);
            let new_unit = after
                .observation
                .units
                .iter()
                .find(|u| !initial.units.iter().any(|old| old.slot == u.index))
                .unwrap();
            assert_eq!(
                (new_unit.owner, new_unit.type_id, new_unit.x, new_unit.y),
                (4, 3, 53, 9)
            );
            let city_after = after
                .observation
                .cities
                .iter()
                .find(|c| c.index == city.slot)
                .unwrap();
            assert_eq!(city_after.shield_box, Some(shields));
            if recipe != ScenarioKnowledgeRecipe::SavedOpponentCombatV1 {
                assert_eq!(after.observation.seen, initial.observation.seen);
                assert!(session.saved_move_state.is_some());
                for (anchor, expected) in [
                    ((51, 9), 18),
                    ((53, 9), 26),
                    ((54, 8), 26),
                    ((61, 5), 9),
                    ((0, 0), 6),
                ] {
                    assert_eq!(
                        session.saved_initial_focus(anchor).map(|u| u.slot),
                        Some(expected)
                    );
                }
            }
            let checkpoint = session.checkpoint(deps);
            let replay = HumanSession::restore_with(
                rules.clone(),
                deps,
                &checkpoint,
                Some((&snapshot, Some(events.clone()))),
            )
            .unwrap();
            assert_eq!(replay.checkpoint(deps), checkpoint);
            assert_eq!(replay.view(), after);
            if recipe == ScenarioKnowledgeRecipe::SavedOpponentCombatV1 {
                continue;
            }
            let restore = |text: &str| {
                HumanSession::restore_with(
                    rules.clone(),
                    deps,
                    text,
                    Some((&snapshot, Some(events.clone()))),
                )
                .unwrap()
            };
            let unit = |slot| {
                *after
                    .units
                    .iter()
                    .find(|entity| entity.slot == slot)
                    .unwrap()
            };
            let city_stack = [unit(26), unit(new_unit.index)];
            let map = &session.saved_move_state.as_ref().unwrap().maps[0];
            let differences = |before: &[u8], after: &[u8]| {
                before
                    .iter()
                    .zip(after)
                    .enumerate()
                    .filter_map(|(i, (&a, &b))| (a != b).then_some((i, a, b)))
                    .collect::<Vec<_>>()
            };
            for [actor, mate] in [city_stack, [city_stack[1], city_stack[0]]] {
                let mut wait = restore(&checkpoint);
                assert!(wait.can_wait_in_saved_view(actor));
                assert_eq!(
                    submit(&mut wait, Command::Wait { unit: actor }).result,
                    Some(OrderResult::Waited)
                );
                assert_eq!(wait.saved_order_focus(), Some(mate));
                assert_eq!(wait.view().observation.seen, after.observation.seen);
                let saved = wait.saved_move_state.as_ref().unwrap();
                assert_eq!(&saved.maps[0], map);
                assert_eq!(saved.units[actor.slot].attr() & 0x4000, 0x4000);
                assert_eq!(saved.units[actor.slot].moves_spent(), 0);
                let deferred = wait.checkpoint(deps);
                let reloaded = restore(&deferred);
                assert_eq!(reloaded.saved_order_focus(), Some(mate));
                assert_eq!(reloaded.checkpoint(deps), deferred);
                assert_eq!(reloaded.view(), wait.view());

                let mut skip = restore(&checkpoint);
                assert_eq!(
                    submit(&mut skip, Command::Skip { unit: actor }).result,
                    Some(OrderResult::Skipped)
                );
                assert_eq!(skip.saved_order_focus(), Some(mate));
                assert_eq!(skip.view().observation.seen, after.observation.seen);
                let saved = skip.saved_move_state.as_ref().unwrap();
                let original = session.saved_move_state.as_ref().unwrap();
                assert_eq!(&saved.maps[0], map);
                assert_eq!(saved.units[mate.slot], original.units[mate.slot]);
                assert_eq!(
                    differences(
                        &original.units[actor.slot].raw,
                        &saved.units[actor.slot].raw
                    ),
                    [(10, 0, 3), (13, if actor.slot == 26 { 5 } else { 0 }, 255)]
                );
                assert_eq!(skip.game.world.units[actor.slot].moves_left, 0);
                let skipped = skip.checkpoint(deps);
                let reloaded = restore(&skipped);
                assert_eq!(reloaded.saved_order_focus(), Some(mate));
                assert_eq!(reloaded.checkpoint(deps), skipped);
                assert_eq!(reloaded.view(), skip.view());

                let mut moved = restore(&checkpoint);
                assert!(moved
                    .submit(Request {
                        civ: 4,
                        revision: after.revision,
                        id: after.revision + 1,
                        command: Command::Move {
                            unit: actor,
                            to: (54, 8)
                        },
                    })
                    .is_err());
                assert_eq!(moved.checkpoint(deps), checkpoint);
                let result = submit(
                    &mut moved,
                    Command::Move {
                        unit: actor,
                        to: (52, 8),
                    },
                );
                assert_eq!(result.result, Some(OrderResult::Moved));
                let saved = moved.saved_move_state.as_ref().unwrap();
                let record = &saved.units[actor.slot];
                assert_eq!((record.x(), record.y(), record.moves_spent()), (52, 8, 6));
                for entity in [actor, mate] {
                    let record = &saved.units[entity.slot];
                    assert_eq!((record.stack_prev(), record.stack_next()), (-1, -1));
                    assert_eq!(moved.game.world.units[entity.slot].stack_pos, 0);
                }
                assert_eq!(
                    (saved.units[mate.slot].x(), saved.units[mate.slot].y()),
                    (53, 9)
                );
                assert_eq!(
                    differences(&map.tile_fields, &saved.maps[0].tile_fields),
                    [(2077, 0, 1), (2081, 240, 64)]
                );
                let area = saved.map_header.surface();
                assert_eq!(
                    differences(&map.visibility, &saved.maps[0].visibility),
                    [(3 * area + 346, 0, 1)]
                );
                assert_eq!(moved.view().observation.seen.iter().flatten().count(), 59);
                assert_eq!(moved.game.world.combat_rng, session.game.world.combat_rng);
                let destination = moved.checkpoint(deps);
                let reloaded = restore(&destination);
                assert_eq!(reloaded.checkpoint(deps), destination);
                assert_eq!(reloaded.view(), moved.view());
            }
            // Reproduce the actual checked route so first-contact inputs
            // can be compared to the prepared native exchange independently.
            let mut contact = restore(&checkpoint);
            submit(&mut contact, Command::Wait { unit: unit(26) });
            submit(
                &mut contact,
                Command::Move {
                    unit: unit(new_unit.index),
                    to: (52, 8),
                },
            );
            submit(&mut contact, Command::EndTurn);
            assert_eq!(contact.advance(8), 8);
            let mut world = contact.game.world.clone();
            let saved = contact.saved_move_state.as_ref().unwrap();
            assert_eq!((world.turn, contact.cursor), (44, 5));
            assert_eq!((world.diplomacy[5][6], world.diplomacy[6][5]), (0, 0));
            assert_eq!(world.combat_rng.state(), 0xd766ce46);
            let rejected = crate::scenario::opponent_stack::stage(
                saved,
                &rules,
                &mut world,
                5,
                35,
                (46, 28),
                crate::scenario::opponent_stack::StackMovement::Extended,
            )
            .unwrap_err();
            assert_eq!(rejected, "saved opponent stack observation: native contact required: civ 5 with 6 at (48,28) on map 0");

            let mut world = contact.game.world.clone();
            // The native prefix sets these treaty words before valuation.
            world.diplomacy[5][6] = 0x4401;
            world.diplomacy[6][5] = 0x4401;
            let values5 = world.native_research_candidates(&rules, 5).unwrap();
            let values6 = world.native_research_candidates(&rules, 6).unwrap();
            for (civ, advance, native) in [
                (6, 1, 5),
                (6, 12, 4),
                (6, 36, 7),
                (5, 39, 6),
                (6, 46, 8),
                (6, 47, 4),
                (5, 56, 6),
                (5, 86, 5),
                (6, 88, 3),
            ] {
                let values = if civ == 5 { &values5 } else { &values6 };
                assert_eq!(values[advance].value, native);
            }
            if matches!(
                recipe,
                ScenarioKnowledgeRecipe::SavedOpponentContactV1
                    | ScenarioKnowledgeRecipe::SavedOpponentCityCombatV1
                    | ScenarioKnowledgeRecipe::SavedOpponentHutV1
                    | ScenarioKnowledgeRecipe::SavedOpponentArmedStackV1
                    | ScenarioKnowledgeRecipe::SavedOpponentArmedStackV2
                    | ScenarioKnowledgeRecipe::SavedOpponentZoneV1
                    | ScenarioKnowledgeRecipe::SavedOpponentFoundingV1
                    | ScenarioKnowledgeRecipe::SavedOpponentWestwardV1
                    | ScenarioKnowledgeRecipe::SavedNavalArrivalV1
                    | ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1
                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV1
            ) {
                let before = contact.view();
                let draws = contact.game.world.combat_rng.draws();
                assert_eq!(contact.advance(1), 1);
                assert_eq!(contact.game.world.diplomacy[5][6], 0x4405);
                assert_eq!(contact.game.world.diplomacy[6][5], 0x4405);
                assert_eq!(contact.game.world.combat_rng.draws(), draws + 9);
                assert_eq!(contact.game.world.research[5].acquired, 8);
                assert_eq!(contact.game.world.research[6].acquired, 7);
                assert_ne!(contact.game.world.techs[5][39 / 8] & (1 << (39 % 8)), 0);
                assert_ne!(contact.game.world.techs[6][46 / 8] & (1 << (46 % 8)), 0);
                assert_eq!(contact.game.world.combat_rng.state(), 0x87dd2a59);
                assert_eq!(contact.view().observation.seen, before.observation.seen);
                assert!(contact.saved_move_state.is_some());
                let reached = contact.checkpoint(deps);
                let replay = restore(&reached);
                assert_eq!(replay.checkpoint(deps), reached);
                assert_eq!(replay.view(), contact.view());
                if matches!(
                    recipe,
                    ScenarioKnowledgeRecipe::SavedOpponentCityCombatV1
                        | ScenarioKnowledgeRecipe::SavedOpponentHutV1
                        | ScenarioKnowledgeRecipe::SavedOpponentArmedStackV1
                        | ScenarioKnowledgeRecipe::SavedOpponentArmedStackV2
                        | ScenarioKnowledgeRecipe::SavedOpponentZoneV1
                        | ScenarioKnowledgeRecipe::SavedOpponentFoundingV1
                        | ScenarioKnowledgeRecipe::SavedOpponentWestwardV1
                        | ScenarioKnowledgeRecipe::SavedNavalArrivalV1
                        | ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV1
                ) {
                    let prior = contact.saved_move_state.as_ref().unwrap().clone();
                    assert_eq!(contact.advance(1), 1);
                    assert_eq!(contact.game.world.combat_rng.state(), 0x2413ad1c);
                    assert_eq!(contact.game.world.units[35].damage, 8);
                    assert_eq!(contact.game.world.units[36].id, 0);
                    assert!(contact.game.world.city_at(48, 28).is_none());
                    let after = contact.saved_move_state.as_ref().unwrap();
                    let offset = 3 * prior.map_header.surface();
                    let memory = offset..offset + prior.map_header.surface();
                    assert_eq!(
                        differences(
                            &prior.maps[0].visibility[memory.clone()],
                            &after.maps[0].visibility[memory]
                        ),
                        [(1144, 2, 0)]
                    );
                    assert_eq!(contact.view().observation.seen, before.observation.seen);
                    let fought = contact.checkpoint(deps);
                    assert_eq!(restore(&fought).checkpoint(deps), fought);
                    if matches!(
                        recipe,
                        ScenarioKnowledgeRecipe::SavedOpponentHutV1
                            | ScenarioKnowledgeRecipe::SavedOpponentArmedStackV1
                            | ScenarioKnowledgeRecipe::SavedOpponentArmedStackV2
                            | ScenarioKnowledgeRecipe::SavedOpponentZoneV1
                            | ScenarioKnowledgeRecipe::SavedOpponentFoundingV1
                            | ScenarioKnowledgeRecipe::SavedOpponentWestwardV1
                            | ScenarioKnowledgeRecipe::SavedNavalArrivalV1
                            | ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV1
                    ) {
                        assert_eq!(contact.advance(8), 8);
                        let prior = contact.view();
                        assert_eq!(contact.advance(1), 1);
                        assert_eq!(contact.game.world.combat_rng.state(), 0x44bc0476);
                        assert_ne!(contact.game.world.techs[6][0] & 2, 0);
                        let saved = contact.saved_move_state.as_ref().unwrap();
                        assert_eq!(saved.units[37].moves_spent(), 9);
                        assert_eq!(contact.view().observation.seen, prior.observation.seen);
                        let reward = contact.checkpoint(deps);
                        assert_eq!(restore(&reward).checkpoint(deps), reward);
                        if matches!(
                            recipe,
                            ScenarioKnowledgeRecipe::SavedOpponentArmedStackV1
                                | ScenarioKnowledgeRecipe::SavedOpponentArmedStackV2
                                | ScenarioKnowledgeRecipe::SavedOpponentZoneV1
                                | ScenarioKnowledgeRecipe::SavedOpponentFoundingV1
                                | ScenarioKnowledgeRecipe::SavedOpponentWestwardV1
                                | ScenarioKnowledgeRecipe::SavedNavalArrivalV1
                                | ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1
                                | ScenarioKnowledgeRecipe::SavedNavalAllocationV1
                        ) {
                            assert_eq!(contact.advance(4), 4);
                            let prior = contact.view();
                            assert_eq!(contact.advance(1), 1);
                            let saved = contact.saved_move_state.as_ref().unwrap();
                            assert_eq!(
                                (saved.units[24].stack_prev(), saved.units[24].stack_next()),
                                (-1, 4)
                            );
                            assert_eq!(saved.units[4].stack_prev(), 24);
                            assert_eq!(saved.units[24].moves_spent(), 3);
                            assert_eq!(contact.view().observation.seen, prior.observation.seen);
                            let joined = contact.checkpoint(deps);
                            assert_eq!(restore(&joined).checkpoint(deps), joined);
                            contact.advance(128);
                            let fresh = contact.view();
                            assert_eq!((fresh.observation.turn, fresh.phase), (45, Phase::Human));
                            assert!(contact.saved_move_state.is_some());
                            assert_eq!(fresh.observation.seen.iter().flatten().count(), 59);

                            let actor = unit(new_unit.index);
                            let result = submit(
                                &mut contact,
                                Command::Move {
                                    unit: actor,
                                    to: (53, 9),
                                },
                            );
                            assert_eq!(result.result, Some(OrderResult::Moved));
                            let saved = contact.saved_move_state.as_ref().unwrap();
                            assert_eq!(
                                (saved.units[actor.slot].x(), saved.units[actor.slot].y()),
                                (53, 9)
                            );
                            assert_eq!(saved.units[actor.slot].stack_next(), 26);
                            assert_eq!(saved.units[26].stack_prev(), actor.slot as i16);
                            assert_eq!(saved.units[actor.slot].moves_spent(), 6);
                            assert_eq!(contact.view().observation.seen, fresh.observation.seen);
                            let returned = contact.checkpoint(deps);
                            assert_eq!(restore(&returned).checkpoint(deps), returned);
                            if matches!(
                                recipe,
                                ScenarioKnowledgeRecipe::SavedOpponentArmedStackV2
                                    | ScenarioKnowledgeRecipe::SavedOpponentZoneV1
                                    | ScenarioKnowledgeRecipe::SavedOpponentFoundingV1
                                    | ScenarioKnowledgeRecipe::SavedOpponentWestwardV1
                                    | ScenarioKnowledgeRecipe::SavedNavalArrivalV1
                                    | ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV1
                            ) {
                                submit(&mut contact, Command::EndTurn);
                                assert_eq!(contact.advance(22), 22);
                                let prior = contact.view();
                                assert_eq!(contact.advance(1), 1);
                                let saved = contact.saved_move_state.as_ref().unwrap();
                                assert_eq!(saved.units[24].moves_spent(), 6);
                                assert_eq!(saved.units[24].stack_next(), 4);
                                assert_eq!(saved.units[4].stack_prev(), 24);
                                assert_eq!(contact.view().observation.seen, prior.observation.seen);
                                let second = contact.checkpoint(deps);
                                assert_eq!(restore(&second).checkpoint(deps), second);
                                contact.advance(128);
                                let fresh = contact.view();
                                assert_eq!(
                                    (fresh.observation.turn, fresh.phase),
                                    (46, Phase::Human)
                                );
                                assert!(contact.saved_move_state.is_some());
                                assert_eq!(fresh.observation.seen.iter().flatten().count(), 59);

                                let result = submit(
                                    &mut contact,
                                    Command::Move {
                                        unit: actor,
                                        to: (52, 8),
                                    },
                                );
                                assert_eq!(result.result, Some(OrderResult::Moved));
                                let saved = contact.saved_move_state.as_ref().unwrap();
                                assert_eq!(
                                    (saved.units[actor.slot].x(), saved.units[actor.slot].y()),
                                    (52, 8)
                                );
                                assert_eq!(saved.units[actor.slot].moves_spent(), 6);
                                assert_eq!(contact.view().observation.seen, fresh.observation.seen);
                                let departed = contact.checkpoint(deps);
                                let replay = restore(&departed);
                                assert_eq!(replay.checkpoint(deps), departed);
                                assert_eq!(replay.view(), contact.view());
                                if matches!(
                                    recipe,
                                    ScenarioKnowledgeRecipe::SavedOpponentZoneV1
                                        | ScenarioKnowledgeRecipe::SavedOpponentFoundingV1
                                        | ScenarioKnowledgeRecipe::SavedOpponentWestwardV1
                                        | ScenarioKnowledgeRecipe::SavedNavalArrivalV1
                                        | ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1
                                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV1
                                ) {
                                    submit(&mut contact, Command::EndTurn);
                                    assert_eq!(contact.advance(2), 2);
                                    let prior = contact.view();
                                    let crc = contact.game.world.checksum();
                                    assert_eq!(contact.advance(1), 1);
                                    assert_eq!(
                                        contact.last_ai,
                                        Some(OrderResult::Rejected("zone of control"))
                                    );
                                    assert_eq!(contact.game.world.checksum(), crc);
                                    assert_eq!(
                                        contact.saved_move_state.as_ref().unwrap().units[10].raw
                                            [16],
                                        1
                                    );

                                    assert!(contact.saved_move_state.is_some());
                                    assert_eq!(
                                        contact.view().observation.seen,
                                        prior.observation.seen
                                    );
                                    assert_eq!(contact.advance(30), 30);
                                    assert_eq!(contact.advance(1), 1);
                                    assert_eq!(
                                        contact.last_ai,
                                        Some(OrderResult::Rejected("zone of control"))
                                    );
                                    assert_eq!(
                                        contact.saved_move_state.as_ref().unwrap().units[3].raw[16],
                                        1
                                    );
                                    assert_eq!(contact.advance(4), 4);
                                    let crc = contact.game.world.checksum();
                                    assert_eq!(contact.advance(1), 1);
                                    assert_eq!(
                                        contact.last_ai,
                                        Some(OrderResult::Rejected("zone of control"))
                                    );
                                    assert_eq!(contact.game.world.checksum(), crc);
                                    assert_eq!(
                                        contact.saved_move_state.as_ref().unwrap().units[3].raw[16],
                                        2
                                    );

                                    for _ in 40..296 {
                                        if contact.advance(1) == 0 {
                                            break;
                                        }
                                    }
                                    let fresh = contact.view();
                                    assert_eq!(
                                        (fresh.observation.turn, fresh.phase),
                                        (47, Phase::Human)
                                    );
                                    assert!(contact.saved_move_state.is_some());
                                    assert_eq!(fresh.observation.seen.iter().flatten().count(), 59);

                                    let result = submit(
                                        &mut contact,
                                        Command::Move {
                                            unit: actor,
                                            to: (53, 9),
                                        },
                                    );
                                    assert_eq!(result.result, Some(OrderResult::Moved));
                                    let saved = contact.saved_move_state.as_ref().unwrap();
                                    assert_eq!(saved.units[actor.slot].stack_next(), 26);
                                    assert_eq!(saved.units[actor.slot].moves_spent(), 6);
                                    assert_eq!(
                                        contact.view().observation.seen,
                                        fresh.observation.seen
                                    );
                                    let returned = contact.checkpoint(deps);
                                    let replay = restore(&returned);
                                    assert_eq!(replay.checkpoint(deps), returned);
                                    assert_eq!(replay.view(), contact.view());
                                    submit(&mut contact, Command::EndTurn);
                                    assert_eq!(contact.advance(2), 2);
                                    assert_eq!(contact.last_ai, Some(OrderResult::Founded(9)));
                                    if matches!(
                                        recipe,
                                        ScenarioKnowledgeRecipe::SavedOpponentFoundingV1
                                            | ScenarioKnowledgeRecipe::SavedOpponentWestwardV1
                                            | ScenarioKnowledgeRecipe::SavedNavalArrivalV1
                                            | ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1
                                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV1
                                    ) {
                                        let saved = contact.saved_move_state.as_ref().unwrap();
                                        assert_eq!(saved.cities[9].city_id(), 11);
                                        assert_eq!(saved.cities[9].size(), 1);
                                        assert_eq!(saved.units[2].id(), 0);
                                        assert_eq!(saved.units[2].x() as i16, -600);
                                        assert_eq!(saved.maps[0].visibility[1702], 2);
                                        assert_eq!(
                                            contact.view().observation.seen,
                                            fresh.observation.seen
                                        );
                                        let founded = contact.checkpoint(deps);
                                        let replay = restore(&founded);
                                        assert_eq!(replay.checkpoint(deps), founded);
                                        assert_eq!(replay.view(), contact.view());
                                        assert_eq!(contact.advance(16), 16);
                                        assert_eq!(contact.last_ai, Some(OrderResult::Founded(10)));
                                        let saved = contact.saved_move_state.as_ref().unwrap();
                                        assert_eq!(saved.cities[10].city_id(), 12);
                                        assert_eq!(saved.cities[10].size(), 1);
                                        assert_eq!(saved.units[37].id(), 0);
                                        assert_eq!(saved.units[37].x() as i16, -700);
                                        assert_eq!(saved.maps[0].visibility[693], 2);
                                        assert_eq!(
                                            contact.view().observation.seen,
                                            fresh.observation.seen
                                        );
                                        let second = contact.checkpoint(deps);
                                        let replay = restore(&second);
                                        assert_eq!(replay.checkpoint(deps), second);
                                        assert_eq!(replay.view(), contact.view());
                                        if matches!(
                                            recipe,
                                            ScenarioKnowledgeRecipe::SavedOpponentWestwardV1
                                                | ScenarioKnowledgeRecipe::SavedNavalArrivalV1
                                                | ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1
                                                | ScenarioKnowledgeRecipe::SavedNavalAllocationV1
                                        ) {
                                            assert_eq!(contact.advance(5), 5);
                                            let saved = contact.saved_move_state.as_ref().unwrap();
                                            assert_eq!(saved.units[28].moves_spent(), 0);
                                            assert_eq!(contact.advance(1), 1);
                                            assert_eq!(contact.last_ai, Some(OrderResult::Moved));
                                            let saved = contact.saved_move_state.as_ref().unwrap();
                                            assert_eq!(saved.units[28].stack_next(), 7);
                                            assert_eq!(saved.units[7].stack_prev(), 28);
                                            assert_eq!(saved.units[28].moves_spent(), 6);
                                            assert_eq!(saved.units[28].raw[13], 5);
                                            assert_eq!(
                                                contact.view().observation.seen,
                                                fresh.observation.seen
                                            );
                                            let stacked = contact.checkpoint(deps);
                                            let replay = restore(&stacked);
                                            assert_eq!(replay.checkpoint(deps), stacked);
                                            assert_eq!(replay.view(), contact.view());
                                            assert_eq!(contact.advance(3), 3);
                                            if matches!(recipe, ScenarioKnowledgeRecipe::SavedNavalArrivalV1 | ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1 | ScenarioKnowledgeRecipe::SavedNavalAllocationV1) {
                                                let saved =
                                                    contact.saved_move_state.as_ref().unwrap();
                                                assert_eq!(saved.units[37].stack_next(), 36);
                                                assert_eq!(saved.units[36].stack_next(), 2);
                                                assert_eq!(saved.units[37].owner(), 0);
                                                assert_eq!(
                                                    (saved.units[37].x(), saved.units[37].y()),
                                                    (0, 40)
                                                );
                                                assert_eq!(contact.game.world.turn, 48);
                                                assert_eq!(
                                                    contact.view().observation.seen,
                                                    fresh.observation.seen
                                                );
                                                let arrived = contact.checkpoint(deps);
                                                let replay = restore(&arrived);
                                                assert_eq!(replay.checkpoint(deps), arrived);
                                                assert_eq!(replay.view(), contact.view());
                                                assert_eq!(contact.advance(4), 4);
                                                if matches!(recipe, ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1 | ScenarioKnowledgeRecipe::SavedNavalAllocationV1) {
                                                    let saved = contact.saved_move_state.as_ref().unwrap();
                                                    assert_eq!((saved.units[0].x(), saved.units[0].y()), (64, 36));
                                                    assert_eq!(saved.units[0].moves_spent(), 6);
                                                    assert_eq!(saved.units[0].raw[13], 1);
                                                    assert_eq!(saved.units[37].stack_next(), 36);
                                                    assert_eq!(contact.view().observation.seen, fresh.observation.seen);
                                                    let moved = contact.checkpoint(deps);
                                                    let replay = restore(&moved);
                                                    assert_eq!(replay.checkpoint(deps), moved);
                                                    assert_eq!(replay.view(), contact.view());
                                                    contact.advance(128);
                                                    let poll = contact.view();
                                                    assert_eq!(poll.phase, Phase::Human);
                                                    assert_eq!(poll.observation.turn, 48);
                                                    assert_eq!(poll.observation.seen, fresh.observation.seen);
                                                    assert_eq!(submit(&mut contact, Command::Move {
                                                        unit: actor, to: (52, 8),
                                                    }).result, Some(OrderResult::Moved));
                                                    assert!(contact.saved_move_state.is_some());
                                                    assert_eq!(contact.view().observation.seen, poll.observation.seen);
                                                    let departed = contact.checkpoint(deps);
                                                    let replay = restore(&departed);
                                                    assert_eq!(replay.checkpoint(deps), departed);
                                                    assert_eq!(replay.view(), contact.view());
                                                } else {
                                                    assert!(contact.saved_move_state.is_none());
                                                }
                                            } else {
                                                assert!(contact.saved_move_state.is_none());
                                            }
                                        } else {
                                            assert_eq!(contact.advance(6), 6);
                                            assert!(contact.saved_move_state.is_none());
                                        }
                                    } else {
                                        assert!(contact.saved_move_state.is_none());
                                    }
                                } else {
                                    submit(&mut contact, Command::EndTurn);
                                    assert_eq!(contact.advance(3), 3);
                                    assert!(contact.saved_move_state.is_none());
                                    let old = contact.checkpoint(deps);
                                    assert_eq!(restore(&old).checkpoint(deps), old);
                                }
                            } else {
                                submit(&mut contact, Command::EndTurn);
                                assert_eq!(contact.advance(23), 23);
                                assert!(contact.saved_move_state.is_none());
                                let older = contact.checkpoint(deps);
                                assert_eq!(restore(&older).checkpoint(deps), older);
                            }
                        } else {
                            assert_eq!(contact.advance(5), 5);
                            assert!(contact.saved_move_state.is_none());
                            let old = contact.checkpoint(deps);
                            assert_eq!(restore(&old).checkpoint(deps), old);
                        }
                    } else {
                        assert_eq!(contact.advance(9), 9);
                        assert!(contact.saved_move_state.is_none());
                        let old = contact.checkpoint(deps);
                        assert_eq!(restore(&old).checkpoint(deps), old);
                    }
                } else {
                    assert_eq!(contact.advance(1), 1);
                    assert!(contact.saved_move_state.is_none());
                    let old = contact.checkpoint(deps);
                    assert_eq!(restore(&old).checkpoint(deps), old);
                }
            }
        }
    }

    /// The end-turn-only alternate route from the canonical entry replays
    /// civ 2's witnessed turn-49 exchange approach and its zone refusal with
    /// the human's saved view intact, then — after the witnessed movement
    /// refresh at the turn-49 -> 50 boundary — civ 2's whole turn-50 pass:
    /// the founding, the westward hop, and the southward refusal staged from
    /// the refreshed state with its owner-byte claim. Mirrors the recorded
    /// native witnesses: the eastward approach writes spent 3 and direction
    /// 1, the refusal changes only the refusal byte, and the refreshed
    /// turn-50 refusal writes the done flag and the counter while claiming
    /// the origin tile for civ 2.
    fn turn50_civ5_city_approach(
        snapshot: &[u8],
        rules: &Rules,
        events: &crate::events::EventEngine,
        deps: &str,
        recipe: ScenarioKnowledgeRecipe,
    ) -> HumanSession {
        let mut session = HumanSession::scenario_initialized_recipe(
            ScenarioInput {
                path: "Original/Ph_Auto2.SAV",
                snapshot,
                rules: rules.clone(),
                events: Some(events.clone()),
            },
            4,
            AiPolicy::BuiltIn1,
            7,
            deps,
            recipe,
        )
        .unwrap();
        let submit = |session: &mut HumanSession, command| {
            let view = session.view();
            session
                .submit(Request {
                    civ: view.observation.civ,
                    revision: view.revision,
                    id: view.revision + 1,
                    command,
                })
                .unwrap()
        };
        let tiles =
            |session: &HumanSession| session.view().observation.seen.iter().flatten().count();
        assert_eq!(tiles(&session), 59);
        // EndTurn-only to the pending turn-48 research choice.
        let mut choice = None;
        for _ in 0..8 {
            let view = session.view();
            if view.phase != Phase::Human || view.decision.is_some() {
                choice = view.decision;
                break;
            }
            let before = tiles(&session);
            submit(&mut session, Command::EndTurn);
            for _ in 0..16 {
                if session.view().phase == Phase::Human {
                    break;
                }
                session.advance(256);
            }
            let after = session.view();
            assert_eq!(after.phase, Phase::Human);
            assert_eq!(tiles(&session), before);
            choice = after.decision;
        }
        let Some(Decision::Research {
            id, ref available, ..
        }) = choice
        else {
            panic!("the end-turn-only route must reach the turn-48 research choice");
        };
        submit(
            &mut session,
            Command::Research {
                decision: id,
                advance: available[0],
            },
        );
        assert_eq!(tiles(&session), 59);
        assert!(session.saved_move_state.is_some());
        // The turn-48 close replays the opponents' turn-49 passes; civ 2's
        // witnessed exchange approach and its following zone refusal run
        // inside it, so the per-step watch rides that close.
        submit(&mut session, Command::EndTurn);
        let mut approach = false;
        let mut refusal = false;
        for _ in 0..2000 {
            if session.view().phase == Phase::Human {
                break;
            }
            if session.advance(1) == 0 {
                break;
            }
            let Some(saved) = session.saved_move_state.as_ref() else {
                break;
            };
            let mover = &saved.units[3];
            if !approach && (mover.x(), mover.y()) == (41, 35) && mover.moves_spent() == 3 {
                assert_eq!(mover.raw[13], 1);
                assert_eq!(mover.raw[16], 0);
                approach = true;
            }
            if approach && mover.raw[16] == 1 {
                assert_eq!((mover.x(), mover.y()), (41, 35));
                assert_eq!(mover.moves_spent(), 3);
                assert_eq!(mover.raw[13], 1);
                refusal = true;
            }
        }
        assert!(approach && refusal);
        let turn49 = session.view();
        assert_eq!(turn49.phase, Phase::Human);
        assert_eq!(turn49.observation.turn, 49);
        assert_eq!(tiles(&session), 59);
        assert!(session.saved_move_state.is_some());
        let refused = session.checkpoint(deps);
        let replay = HumanSession::restore_with(
            rules.clone(),
            deps,
            &refused,
            Some((snapshot, Some(events.clone()))),
        )
        .unwrap();
        assert_eq!(replay.checkpoint(deps), refused);
        assert_eq!(replay.view(), session.view());
        // The human's turn-49 end replays civs 5-7, the annual (with the
        // witnessed movement refresh), and civ 2's whole turn-50 pass: the
        // witnessed turn-start flag clears, the staged founding (city 11,
        // knowledge retained), the recorded westward hop to (42, 36), and
        // the re-admitted zone case staging unit 3's southward refusal
        // with its owner-byte claim (import-turn-start-refresh.json).
        submit(&mut session, Command::EndTurn);
        let mut founded = false;
        let mut refused50 = false;
        for _ in 0..2000 {
            if session.view().phase == Phase::Human {
                break;
            }
            session.advance(1);
            if session.last_ai == Some(OrderResult::Founded(11)) {
                assert!(session.saved_move_state.is_some());
                assert_eq!(tiles(&session), 59);
                founded = true;
                let founded_cp = session.checkpoint(deps);
                let replay = HumanSession::restore_with(
                    rules.clone(),
                    deps,
                    &founded_cp,
                    Some((snapshot, Some(events.clone()))),
                )
                .unwrap();
                assert_eq!(replay.checkpoint(deps), founded_cp);
                assert_eq!(replay.view(), session.view());
            }
            if founded && !refused50 {
                let Some(saved) = session.saved_move_state.as_ref() else {
                    continue;
                };
                let mover = &saved.units[3];
                if (mover.x(), mover.y()) == (42, 36)
                    && mover.raw[16] == 1
                    && mover.raw[6] & 0x40 != 0
                {
                    // The staged turn-50 refusal: the witnessed writes are the
                    // done flag and the counter bump from the refreshed state
                    // (spent stays 0); the origin tile owner claim changes no
                    // knowledge row, so the saved view keeps all 59 tiles.
                    assert_eq!(mover.moves_spent(), 0);
                    assert_eq!(tiles(&session), 59);
                    // The origin tile (42,36) is record 1461; its +5 byte is
                    // civ 2's claim (owner nibble 2, fertility 6) — a no-op
                    // in this route (the staged turn-49 hop already claimed
                    // it), pinned so it cannot silently move.
                    assert_eq!(session.game.world.map.owner[1461], 2);
                    assert_eq!(saved.maps[0].tile_fields[8771], 38);
                    refused50 = true;
                    let refused_cp = session.checkpoint(deps);
                    let replay = HumanSession::restore_with(
                        rules.clone(),
                        deps,
                        &refused_cp,
                        Some((snapshot, Some(events.clone()))),
                    )
                    .unwrap();
                    assert_eq!(replay.checkpoint(deps), refused_cp);
                    assert_eq!(replay.view(), session.view());
                }
            }
        }
        assert!(founded && refused50);
        let boundary = session.view();
        assert_eq!(boundary.phase, Phase::Human);
        assert_eq!(boundary.observation.turn, 50);
        // The staged refusal keeps the saved view: all 59 tiles and the
        // saved records survive civ 2's whole turn-50 pass.
        assert_eq!(tiles(&session), 59);
        assert!(session.saved_move_state.is_some());

        // Turn-50 continuation: end the turn and step until the saved-view
        // projection falls back. The witnessed native order from the refreshed
        // state moves slot 19 from (44,40) to (44,42) and spends its 3 thirds
        // (import-turn50-civ5.json); pin the same engine outcome and the two
        // recorded orders here.
        session
            .submit(Request {
                civ: 4,
                revision: session.view().revision,
                id: 300,
                command: Command::EndTurn,
            })
            .unwrap();
        let before = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert_eq!(session.advance(1), 1);
        assert!(session.saved_move_state.is_some());
        assert_eq!(tiles(&session), 59);
        assert!(session.game.log()[before..].ends_with("T 50 C 5 move 10 44 38 = moved\n"));
        session
    }

    const TURN50_DEPS: &str = "totengine-scenario-dependencies 1\nturn49-approach-test\n";

    fn write_replay_boundary(
        session: &HumanSession,
        output_env: &str,
        points: &[(u16, u16)],
        slots: &[usize],
    ) {
        let Some(out) = std::env::var_os(output_env) else {
            return;
        };
        let saved = session.saved_move_state.as_ref().unwrap();
        let world = &session.game.world;
        let map = &saved.maps[0];
        let area = saved.map_header.surface();
        let indices: Vec<_> = points
            .iter()
            .map(|&(x, y)| world.map.stored_index(x, y).unwrap())
            .collect();
        let tiles: Vec<_> = indices
            .iter()
            .map(|&i| &map.tile_fields[6 * i..6 * i + 6])
            .collect();
        let memory: Vec<_> = indices
            .iter()
            .map(|&i| std::array::from_fn::<_, 7, _>(|seat| map.visibility[seat * area + i]))
            .collect();
        let records: Vec<_> = slots.iter().map(|&slot| &saved.units[slot].raw).collect();
        std::fs::write(
            out,
            format!(
                "{{\"crt\":{},\"unit_slots\":{},\"records\":{records:?},\"tile_indices\":{indices:?},\"tiles\":{tiles:?},\"memory\":{memory:?}}}\n",
                world.combat_rng.state(),
                saved.units.len(),
            ),
        ).unwrap();
    }

    #[test]
    fn installed_turn49_exchange_approach_writes_the_witnessed_direction() {
        let Some((snapshot, rules, events)) = installed_original() else {
            return;
        };
        let mut session = turn50_civ5_city_approach(
            &snapshot,
            &rules,
            &events,
            TURN50_DEPS,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV1,
        );
        assert_eq!(session.initializer().unwrap().schema(), 19);
        let unit = &session.game.world.units[19];
        assert_eq!((unit.x, unit.y, unit.moves_left), (44, 40, 3));
        let saved = session.saved_move_state.as_ref().unwrap();
        assert_eq!(saved.units[19].stack_prev(), 41);
        assert_eq!(saved.units[41].stack_next(), 19);
        if let Some(out) = std::env::var_os("TOTENGINE_TURN50_PAIR_EVIDENCE") {
            let world = &session.game.world;
            let points = [(44, 40), (44, 42)];
            let area = saved.map_header.surface();
            let indices = points.map(|(x, y)| world.map.stored_index(x, y).unwrap());
            let tile_fields = indices.map(|i| &saved.maps[0].tile_fields[6 * i..6 * i + 6]);
            let memory = indices.map(|i| {
                std::array::from_fn::<_, 7, _>(|seat| saved.maps[0].visibility[seat * area + i])
            });
            std::fs::write(
                out,
                format!(
                    "{{\"crt\":{},\"unit_slots\":{},\"mover\":{:?},\"resident\":{:?},\"city\":{:?},\"tile_indices\":{indices:?},\"tiles\":{tile_fields:?},\"memory\":{memory:?}}}\n",
                    world.combat_rng.state(),
                    saved.units.len(),
                    saved.units[19].raw,
                    saved.units[41].raw,
                    saved.cities[9].raw,
                ),
            )
            .unwrap();
        }

        assert_eq!(session.advance(1), 1);
        assert!(session.saved_move_state.is_none());
        assert_eq!(session.view().observation.seen.iter().flatten().count(), 60);
        assert_eq!(
            session.game.log().lines().last(),
            Some("T 50 C 5 move 19 44 42 = moved")
        );
        let unit = &session.game.world.units[19];
        assert_eq!(
            (unit.type_id, unit.owner, unit.x, unit.y, unit.moves_left),
            (2, 5, 44, 42, 0),
            "civ 5's slot 19 moves into its own city and spends its 3 thirds"
        );
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let replay = HumanSession::restore_with(
            rules,
            TURN50_DEPS,
            &checkpoint,
            Some((&snapshot, Some(events))),
        )
        .unwrap();
        assert!(replay.saved_move_state.is_none());
        assert_eq!(replay.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(replay.view(), session.view());
    }

    fn turn50_civ7_road_approach(
        snapshot: &[u8],
        rules: &Rules,
        events: &crate::events::EventEngine,
        recipe: ScenarioKnowledgeRecipe,
    ) -> HumanSession {
        let mut session = turn50_civ5_city_approach(snapshot, rules, events, TURN50_DEPS, recipe);
        let before = session.view().observation;
        let saved = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.state();
        let city = session.game.world.cities[9].clone();

        let mut unmatched = saved.clone();
        unmatched.maps[0].visibility[4 * saved.map_header.surface() + 1702] = 3;
        assert!(crate::scenario::opponent_stack::stage(
            &unmatched,
            rules,
            &mut session.game.world.clone(),
            5,
            19,
            (44, 42),
            crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn50,
        )
        .is_err());

        assert_eq!(session.advance(1), 1);
        assert_eq!(
            session.game.log().lines().last(),
            Some("T 50 C 5 move 19 44 42 = moved")
        );
        assert_eq!(session.view().observation, before);
        assert_eq!(session.game.world.combat_rng.state(), crt);
        assert_eq!(session.game.world.cities[9], city);
        let observed = session.saved_move_state.as_ref().unwrap();
        let moved = &session.game.world.units[19];
        let resident = &session.game.world.units[41];
        assert_eq!(
            (moved.x, moved.y, moved.moves_left, moved.stack_pos),
            (44, 42, 0, 0)
        );
        assert_eq!((resident.x, resident.y, resident.stack_pos), (44, 40, 0));

        let deltas = |before: &[u8], after: &[u8]| {
            assert_eq!(before.len(), after.len());
            before
                .iter()
                .zip(after)
                .enumerate()
                .filter_map(|(i, (&a, &b))| (a != b).then_some((i, a, b)))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            deltas(&saved.units[19].raw, &observed.units[19].raw),
            [
                (2, 40, 42),
                (7, 1, 0),
                (10, 0, 3),
                (13, 255, 3),
                (26, 41, 255),
                (27, 0, 255)
            ]
        );
        assert_eq!(
            deltas(&saved.units[41].raw, &observed.units[41].raw),
            [(28, 19, 255), (29, 0, 255)]
        );
        assert_eq!(
            deltas(&saved.maps[0].tile_fields, &observed.maps[0].tile_fields),
            [(10213, 2, 3)]
        );
        let area = saved.map_header.surface();
        assert_eq!(
            deltas(&saved.maps[0].visibility, &observed.maps[0].visibility),
            [(4 * area + 1702, 2, 3)]
        );

        let checkpoint = session.checkpoint(TURN50_DEPS);
        let replay = HumanSession::restore_with(
            rules.clone(),
            TURN50_DEPS,
            &checkpoint,
            Some((snapshot, Some(events.clone()))),
        )
        .unwrap();
        assert_eq!(replay.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(replay.view(), session.view());
        let restored = replay.saved_move_state.as_ref().unwrap();
        assert_eq!(restored.units[19].raw, observed.units[19].raw);
        assert_eq!(restored.units[41].raw, observed.units[41].raw);
        assert_eq!(restored.maps[0].tile_fields, observed.maps[0].tile_fields);
        assert_eq!(restored.maps[0].visibility, observed.maps[0].visibility);

        // The continuation keeps the saved view through the rest of civ 5
        // and civ 6, then falls back on the next unverified stack arrival.
        for _ in 0..19 {
            assert_eq!(session.advance(1), 1);
            assert!(session.saved_move_state.is_some());
        }
        session
    }

    #[test]
    fn installed_turn50_linked_city_entry_preserves_view_and_checkpoint() {
        let Some((snapshot, rules, events)) = installed_original() else {
            return;
        };
        let mut session = turn50_civ7_road_approach(
            &snapshot,
            &rules,
            &events,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV2,
        );
        assert_eq!(session.initializer().unwrap().schema(), 20);
        write_replay_boundary(
            &session,
            "TOTENGINE_TURN50_CIV7_EVIDENCE",
            &[(14, 42), (13, 43), (12, 42)],
            &[7, 28, 33],
        );
        assert_eq!(session.advance(1), 1);
        assert!(session.saved_move_state.is_some());
        assert_eq!(
            session.game.log().lines().last(),
            Some("T 50 C 7 move 33 13 43 = moved")
        );
        let unit = &session.game.world.units[33];
        assert_eq!((unit.x, unit.y, unit.moves_left), (13, 43, 2));
        assert_eq!(
            session.saved_move_state.as_ref().unwrap().units[33].moves_spent(),
            0
        );
        assert_eq!(session.advance(1), 1);
        assert!(session.saved_move_state.is_none());
        assert_eq!(
            session.game.log().lines().last(),
            Some("T 50 C 7 move 33 12 42 = moved")
        );
    }

    fn turn50_slot42_approach(
        snapshot: &[u8],
        rules: &Rules,
        events: &crate::events::EventEngine,
        recipe: ScenarioKnowledgeRecipe,
    ) -> HumanSession {
        let mut session = turn50_civ7_road_approach(snapshot, rules, events, recipe);
        let before_road = session.saved_move_state.clone().unwrap();
        let viewer = session.view().observation;
        let crt = session.game.world.combat_rng.state();
        let draws = session.game.world.combat_rng.draws();

        assert_eq!(session.advance(1), 1);
        assert_eq!(
            session.game.log().lines().last(),
            Some("T 50 C 7 move 33 13 43 = moved")
        );
        assert_eq!(session.game.world.combat_rng.state(), crt);
        assert_eq!(session.game.world.combat_rng.draws(), draws);
        let after_road = session.saved_move_state.clone().unwrap();

        let mut units = before_road.units.clone();
        let mover = &mut units[33].raw;
        mover[0] = 13;
        mover[2] = 43;
        mover[10] = 1;
        mover[13] = 4;
        assert_eq!(after_road.units, units);
        let mut tiles = before_road.maps[0].tile_fields.clone();
        tiles[10123] = 20;
        tiles[10357] = 21;
        assert_eq!(after_road.maps[0].tile_fields, tiles);
        let cache = 6 * before_road.map_header.surface();
        let mut memory = before_road.maps[0].visibility.clone();
        memory[cache + 1687] = 20;
        memory[cache + 1726] = 21;
        assert_eq!(after_road.maps[0].visibility, memory);
        assert_eq!(session.view().observation, viewer);

        let mut unmatched = after_road.clone();
        unmatched.units[33].raw[10] = 0;
        assert!(crate::scenario::opponent_stack::stage(
            &unmatched,
            rules,
            &mut session.game.world.clone(),
            7,
            33,
            (12, 42),
            crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn50Road,
        )
        .is_err());

        assert_eq!(session.advance(1), 1);
        assert_eq!(
            session.game.log().lines().last(),
            Some("T 50 C 7 move 33 12 42 = movement exhausted")
        );
        assert_eq!(session.game.world.combat_rng.state(), 0xa2731c3c);
        assert_eq!(session.game.world.combat_rng.draws(), draws + 1);
        let unit = &session.game.world.units[33];
        assert_eq!((unit.x, unit.y, unit.moves_left), (13, 43, 0));
        assert_eq!(session.view().observation, viewer);
        let observed = session.saved_move_state.as_ref().unwrap();
        units[33].raw[10] = 3;
        assert_eq!(observed.units, units);
        assert_eq!(observed.maps[0].tile_fields, tiles);
        assert_eq!(observed.maps[0].visibility, memory);

        let checkpoint = session.checkpoint(TURN50_DEPS);
        let replay = HumanSession::restore_with(
            rules.clone(),
            TURN50_DEPS,
            &checkpoint,
            Some((snapshot, Some(events.clone()))),
        )
        .unwrap();
        assert_eq!(replay.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(replay.view(), session.view());
        let restored = replay.saved_move_state.as_ref().unwrap();
        assert_eq!(restored.units, units);
        assert_eq!(restored.maps[0].tile_fields, tiles);
        assert_eq!(restored.maps[0].visibility, memory);

        assert_eq!(session.advance(1), 1);
        assert_eq!(
            session.game.log().lines().last(),
            Some("T 50 C 7 move 40 11 49 = moved")
        );
        assert!(session.saved_move_state.is_some());
        session
    }

    #[test]
    fn installed_turn50_road_attempt_exhausts_in_place_and_replays() {
        let Some((snapshot, rules, events)) = installed_original() else {
            return;
        };
        let mut session = turn50_slot42_approach(
            &snapshot,
            &rules,
            &events,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV3,
        );
        assert_eq!(session.initializer().unwrap().schema(), 21);
        write_replay_boundary(
            &session,
            "TOTENGINE_TURN50_ARRIVAL_EVIDENCE",
            &[(15, 43), (13, 43)],
            &[33, 42],
        );
        let mover = &session.game.world.units[42];
        assert_eq!((mover.x, mover.y, mover.moves_left), (15, 43, 6));
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            session.game.log().lines().last(),
            Some("T 50 C 7 move 42 13 43 = moved")
        );
        assert!(session.saved_move_state.is_none());
        assert_eq!(session.view().observation.seen.iter().flatten().count(), 60);
        let mover = &session.game.world.units[42];
        assert_eq!((mover.x, mover.y, mover.moves_left), (13, 43, 5));
    }

    fn turn50_after_off_road_arrival(
        snapshot: &[u8],
        rules: &Rules,
        events: &crate::events::EventEngine,
        recipe: ScenarioKnowledgeRecipe,
    ) -> HumanSession {
        let mut session = turn50_slot42_approach(snapshot, rules, events, recipe);
        let before = session.saved_move_state.clone().unwrap();
        let viewer = session.view().observation;
        let rng = session.game.world.combat_rng.clone();
        let mut unmatched = before.clone();
        unmatched.units[33].raw[10] = 2;
        assert!(crate::scenario::opponent_stack::stage(
            &unmatched,
            rules,
            &mut session.game.world.clone(),
            7,
            42,
            (13, 43),
            crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn50Arrival,
        )
        .is_err());

        assert_eq!(session.advance(1), 1);
        assert_eq!(
            session.game.log().lines().last(),
            Some("T 50 C 7 move 42 13 43 = moved")
        );
        assert_eq!(session.view().observation, viewer);
        assert_eq!(session.game.world.combat_rng.state(), rng.state());
        assert_eq!(session.game.world.combat_rng.draws(), rng.draws());
        let mover = &session.game.world.units[42];
        let resident = &session.game.world.units[33];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (13, 43, 3, 0)
        );
        assert_eq!(
            (
                resident.x,
                resident.y,
                resident.moves_left,
                resident.stack_pos
            ),
            (13, 43, 0, 1)
        );
        let observed = session.saved_move_state.as_ref().unwrap();

        let mut units = before.units;
        units[42].raw[0] = 13;
        units[42].raw[10] = 3;
        units[42].raw[13] = 5;
        units[42].raw[28..30].copy_from_slice(&33i16.to_le_bytes());
        units[33].raw[26..28].copy_from_slice(&42i16.to_le_bytes());
        assert_eq!(observed.units, units);
        let mut tiles = before.maps[0].tile_fields.clone();
        tiles[10363] = 0;
        assert_eq!(observed.maps[0].tile_fields, tiles);
        let mut memory = before.maps[0].visibility.clone();
        memory[6 * before.map_header.surface() + 1727] = 0;
        assert_eq!(observed.maps[0].visibility, memory);

        let checkpoint = session.checkpoint(TURN50_DEPS);
        let replay = HumanSession::restore_with(
            rules.clone(),
            TURN50_DEPS,
            &checkpoint,
            Some((snapshot, Some(events.clone()))),
        )
        .unwrap();
        assert_eq!(replay.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(replay.view(), session.view());
        let restored = replay.saved_move_state.as_ref().unwrap();
        assert_eq!(restored.units, units);
        assert_eq!(restored.maps[0].tile_fields, tiles);
        assert_eq!(restored.maps[0].visibility, memory);

        session
    }

    #[test]
    fn installed_turn50_off_road_arrival_links_stack_and_replays() {
        let Some((snapshot, rules, events)) = installed_original() else {
            return;
        };
        let mut session = turn50_after_off_road_arrival(
            &snapshot,
            &rules,
            &events,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV4,
        );
        assert_eq!(session.initializer().unwrap().schema(), 22);
        // The end-of-round rollover preserves the saved view. Civ 2's first
        // turn-51 order reaches the movement budget and fog boundary below.
        for _ in 0..5 {
            assert_eq!(session.advance(1), 1);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!(session.view().observation.turn, 51);
        assert_eq!(session.cursor, 2);
        assert_eq!(session.view().observation.seen.iter().flatten().count(), 59);
        let mover = &session.game.world.units[3];
        assert_eq!((mover.x, mover.y, mover.moves_left), (42, 36, 6));
        assert_eq!(
            session.saved_move_state.as_ref().unwrap().units[3].moves_spent(),
            6
        );
        write_replay_boundary(
            &session,
            "TOTENGINE_TURN51_EAST_EVIDENCE",
            &[(42, 36), (44, 36)],
            &[3, 10, 34, 35, 41],
        );
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            session.game.log().lines().last(),
            Some("T 51 C 2 move 3 44 36 = moved")
        );
        assert!(session.saved_move_state.is_none());
        assert_eq!(session.view().observation.seen.iter().flatten().count(), 60);
    }

    fn turn51_before_eastward_retry(
        snapshot: &[u8],
        rules: &Rules,
        events: &crate::events::EventEngine,
        recipe: ScenarioKnowledgeRecipe,
    ) -> HumanSession {
        let mut session = turn50_after_off_road_arrival(snapshot, rules, events, recipe);
        for _ in 0..2 {
            assert_eq!(session.advance(1), 1);
        }
        let before_annual = session.saved_move_state.clone().unwrap();
        assert_eq!(session.view().observation.turn, 50);
        assert_eq!(before_annual.units[3].moves_spent(), 6);

        assert_eq!(session.advance(1), 1);
        assert_eq!(session.view().observation.turn, 51);
        let mut refreshed = before_annual.units;
        refreshed[3].raw[10] = 0;
        assert_eq!(session.saved_move_state.as_ref().unwrap().units, refreshed);
        for _ in 0..2 {
            assert_eq!(session.advance(1), 1);
        }
        assert_eq!(session.cursor, 2);
        let before = session.saved_move_state.clone().unwrap();
        assert_eq!(
            (
                before.units[3].raw[6],
                before.units[3].moves_spent(),
                before.units[3].raw[16]
            ),
            (0, 0, 0)
        );
        let viewer = session.view().observation;
        assert_eq!(viewer.seen.iter().flatten().count(), 59);
        let world = session.game.world.checksum();
        let crt = session.game.world.combat_rng.clone();

        let mut unmatched = before.clone();
        unmatched.units[3].raw[16] = 1;
        assert!(crate::scenario::opponent_stack::stage(
            &unmatched,
            rules,
            &mut session.game.world.clone(),
            2,
            3,
            (44, 36),
            crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn51East,
        )
        .is_err());

        assert_eq!(session.advance(1), 1);
        assert_eq!(
            session.game.log().lines().last(),
            Some("T 51 C 2 move 3 44 36 = rejected eastward_move_refused")
        );
        assert_eq!(session.view().observation, viewer);
        assert_eq!(session.game.world.checksum(), world);
        assert_eq!(session.game.world.combat_rng.state(), crt.state());
        assert_eq!(session.game.world.combat_rng.draws(), crt.draws());
        let mut units = before.units;
        units[3].raw[6] |= 0x40;
        units[3].raw[16] = 1;
        let observed = session.saved_move_state.as_ref().unwrap();
        assert_eq!(observed.units, units);
        assert_eq!(observed.maps[0].tile_fields, before.maps[0].tile_fields);
        assert_eq!(observed.maps[0].visibility, before.maps[0].visibility);

        let checkpoint = session.checkpoint(TURN50_DEPS);
        let replay = HumanSession::restore_with(
            rules.clone(),
            TURN50_DEPS,
            &checkpoint,
            Some((snapshot, Some(events.clone()))),
        )
        .unwrap();
        assert_eq!(replay.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(replay.view(), session.view());
        let restored = replay.saved_move_state.as_ref().unwrap();
        assert_eq!(restored.units, units);
        assert_eq!(restored.maps[0].tile_fields, before.maps[0].tile_fields);
        assert_eq!(restored.maps[0].visibility, before.maps[0].visibility);

        for order in [
            "T 51 C 2 move 8 58 48 = moved",
            "T 51 C 2 move 23 55 49 = moved",
            "T 51 C 2 move 25 51 49 = moved",
            "T 51 C 2 move 27 61 37 = moved",
            "T 51 C 2 move 39 58 36 = moved",
        ] {
            assert_eq!(session.advance(1), 1);
            assert_eq!(session.game.log().lines().last(), Some(order));
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!(session.view().observation.seen.iter().flatten().count(), 59);
        session
    }

    #[test]
    fn installed_turn51_refresh_and_first_refusal_preserve_saved_view() {
        let Some((snapshot, rules, events)) = installed_original() else {
            return;
        };
        let mut session = turn51_before_eastward_retry(
            &snapshot,
            &rules,
            &events,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV5,
        );
        assert_eq!(session.initializer().unwrap().schema(), 23);
        write_replay_boundary(
            &session,
            "TOTENGINE_TURN51_RETRY_EVIDENCE",
            &[(42, 36), (44, 36)],
            &[3, 10, 34, 35, 41],
        );
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            session.game.log().lines().last(),
            Some("T 51 C 2 move 3 44 36 = moved")
        );
        assert!(session.saved_move_state.is_none());
        assert_eq!(session.view().observation.seen.iter().flatten().count(), 60);
    }

    fn turn51_human_view(
        snapshot: &[u8],
        rules: &Rules,
        events: &crate::events::EventEngine,
        recipe: ScenarioKnowledgeRecipe,
    ) -> HumanSession {
        let mut session = turn51_before_eastward_retry(snapshot, rules, events, recipe);
        let before = session.saved_move_state.clone().unwrap();
        let viewer = session.view().observation;
        let crt = session.game.world.combat_rng.clone();
        let mut units = before.units;
        for attempt in 2..=19 {
            assert_eq!(session.advance(1), 1);
            assert_eq!(
                session.game.log().lines().last(),
                Some("T 51 C 2 move 3 44 36 = rejected eastward_move_refused")
            );
            units[3].raw[16] = attempt;
            assert_eq!(session.saved_move_state.as_ref().unwrap().units, units);
            assert_eq!(session.game.world.units[3].moves_left, 6);
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            session.game.log().lines().last(),
            Some("T 51 C 2 move 3 44 36 = movement exhausted")
        );
        let mover = &session.game.world.units[3];
        assert_eq!((mover.x, mover.y, mover.moves_left), (42, 36, 0));
        units[3].raw[10] = 6;
        units[3].raw[16] = 0;
        let exhausted = session.saved_move_state.as_ref().unwrap();
        assert_eq!(exhausted.units, units);
        assert_eq!(exhausted.maps[0].tile_fields, before.maps[0].tile_fields);
        assert_eq!(exhausted.maps[0].visibility, before.maps[0].visibility);
        assert_eq!(session.view().observation, viewer);
        assert_eq!(session.game.world.combat_rng.state(), crt.state());
        assert_eq!(session.game.world.combat_rng.draws(), crt.draws());

        assert_eq!(session.advance(1), 1);
        assert_eq!(
            session.game.log().lines().last(),
            Some("T 51 C 2 end = ended")
        );
        assert_eq!(session.advance(1), 1);
        let view = session.view();
        assert_eq!((view.phase, view.observation.turn), (Phase::Human, 51));
        assert_eq!(view.observation.seen.iter().flatten().count(), 59);
        assert!(session.saved_move_state.is_some());
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let replay = HumanSession::restore_with(
            rules.clone(),
            TURN50_DEPS,
            &checkpoint,
            Some((snapshot, Some(events.clone()))),
        )
        .unwrap();
        assert_eq!(replay.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(replay.view(), view);
        let projected = session.saved_move_state.as_ref().unwrap();
        let restored = replay.saved_move_state.as_ref().unwrap();
        assert_eq!(restored.units, projected.units);
        assert_eq!(restored.maps[0].tile_fields, projected.maps[0].tile_fields);
        assert_eq!(restored.maps[0].visibility, projected.maps[0].visibility);

        session
    }

    #[test]
    fn installed_turn51_retries_exhaust_and_reach_human_view() {
        let Some((snapshot, rules, events)) = installed_original() else {
            return;
        };
        let session = turn51_human_view(
            &snapshot,
            &rules,
            &events,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV6,
        );
        assert_eq!(session.initializer().unwrap().schema(), 24);
        let view = session.view();
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let projected = session.saved_move_state.as_ref().unwrap();
        assert!(view.decision.is_none());
        assert!(session.saved_order_focus().is_none());
        if let Some(out) = std::env::var_os("TOTENGINE_TURN51_HUMAN_EVIDENCE") {
            let world = &session.game.world;
            let research = world.research[usize::from(session.human)];
            let map = &projected.maps[0];
            let units: Vec<_> = projected.units.iter().map(|unit| &unit.raw).collect();
            let cities: Vec<_> = projected.cities.iter().map(|city| &city.raw).collect();
            let anchors = [(61, 5), (51, 9), (53, 9), (50, 10), (61, 9)];
            let focus = anchors.map(|anchor| {
                session
                    .saved_initial_focus(anchor)
                    .map_or(-1, |unit| unit.slot as i16)
            });
            let mut waits = Vec::new();
            for chosen in focus.into_iter().collect::<BTreeSet<_>>() {
                let mut control = HumanSession::restore_with(
                    rules.clone(),
                    TURN50_DEPS,
                    &checkpoint,
                    Some((&snapshot, Some(events.clone()))),
                )
                .unwrap();
                let unit = view
                    .units
                    .iter()
                    .find(|unit| unit.slot == chosen as usize)
                    .copied()
                    .unwrap();
                let result = control.submit(Request {
                    civ: session.human,
                    revision: view.revision,
                    id: control.next_request_id().unwrap(),
                    command: Command::Wait { unit },
                });
                let receipt = match result {
                    Ok(receipt) => receipt,
                    Err(error) => {
                        let expected = if chosen == 26 {
                            "saved city-stack wait cannot observe the next unit"
                        } else {
                            "saved wait requires a ready own unit in the checked surface context"
                        };
                        assert_eq!(error, expected);
                        assert_eq!(control.checkpoint(TURN50_DEPS), checkpoint);
                        assert_eq!(control.view(), view);
                        waits.push([chosen, -1]);
                        continue;
                    }
                };
                assert_eq!(receipt.result, Some(OrderResult::Waited));
                let observed = control.saved_move_state.as_ref().unwrap();
                let mut expected = projected.units.clone();
                expected[unit.slot].raw[7] |= 64;
                assert_eq!(observed.units, expected);
                assert_eq!(observed.maps[0].tile_fields, map.tile_fields);
                assert_eq!(observed.maps[0].visibility, map.visibility);
                assert_eq!(control.view().observation, view.observation);
                waits.push([chosen, control.saved_order_focus().unwrap().slot as i16]);
            }
            let own: Vec<_> = view
                .observation
                .units
                .iter()
                .filter(|unit| unit.owner == session.human)
                .map(|unit| [unit.index, usize::try_from(unit.moves_left).unwrap()])
                .collect();
            std::fs::write(
                out,
                format!(
                    concat!(
                        "{{\"turn\":{},\"human\":{},\"government\":{},\"research\":{:?},",
                        "\"crt\":{},\"anchors\":{:?},\"focus\":{:?},\"own\":{:?},\"waits\":{:?},",
                        "\"units\":{:?},\"cities\":{:?},\"tiles\":{:?},\"memory\":{:?}}}\n",
                    ),
                    world.turn,
                    session.human,
                    world.governments[usize::from(session.human)],
                    [research.target, research.progress],
                    world.combat_rng.state(),
                    anchors.map(|(x, y)| [x, y]),
                    focus,
                    own,
                    waits,
                    units,
                    cities,
                    map.tile_fields,
                    map.visibility,
                ),
            )
            .unwrap();
        }
    }

    #[test]
    fn installed_turn51_first_wait_matches_prepared_native_selection() {
        let Some((snapshot, rules, events)) = installed_original() else {
            return;
        };
        let session = turn51_human_view(
            &snapshot,
            &rules,
            &events,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV7,
        );
        assert_eq!(session.initializer().unwrap().schema(), 25);
        let view = session.view();
        let initial = session.saved_move_state.as_ref().unwrap();
        let checkpoint = session.checkpoint(TURN50_DEPS);
        for (anchor, actor, next) in [
            ((61, 5), 9, 6),
            ((51, 9), 18, 26),
            ((53, 9), 26, 36),
            ((61, 9), 6, 9),
        ] {
            let mut control = HumanSession::restore_with(
                rules.clone(),
                TURN50_DEPS,
                &checkpoint,
                Some((&snapshot, Some(events.clone()))),
            )
            .unwrap();
            let unit = control.saved_initial_focus(anchor).unwrap();
            assert_eq!(unit.slot, actor);
            assert!(control.can_wait_in_saved_view(unit));
            let crt = control.game.world.combat_rng.clone();
            let result = control
                .submit(Request {
                    civ: view.observation.civ,
                    revision: view.revision,
                    id: control.next_request_id().unwrap(),
                    command: Command::Wait { unit },
                })
                .unwrap();
            assert_eq!(result.result, Some(OrderResult::Waited));
            assert_eq!(control.saved_order_focus().unwrap().slot, next);
            let mut expected = view.observation.clone();
            expected.last_result = Some(OrderResult::Waited);
            assert_eq!(control.view().observation, expected);
            assert_eq!(control.game.world.combat_rng.state(), crt.state());
            assert_eq!(control.game.world.combat_rng.draws(), crt.draws());
            let mut deferred = initial.clone();
            deferred.units[actor].raw[7] |= 64;
            assert_eq!(control.saved_move_state.as_ref().unwrap(), &deferred);
            if actor == 9 {
                let after = control.checkpoint(TURN50_DEPS);
                let mut restored = HumanSession::restore_with(
                    rules.clone(),
                    TURN50_DEPS,
                    &after,
                    Some((&snapshot, Some(events.clone()))),
                )
                .unwrap();
                assert_eq!(restored.checkpoint(TURN50_DEPS), after);
                assert_eq!(restored.view(), control.view());
                assert_eq!(restored.saved_order_focus().unwrap().slot, next);
                assert_eq!(restored.saved_move_state.as_ref(), Some(&deferred));
                let next = restored.saved_order_focus().unwrap();
                assert!(!restored.can_wait_in_saved_view(next));
                assert!(restored
                    .submit(Request {
                        civ: view.observation.civ,
                        revision: restored.view().revision,
                        id: restored.next_request_id().unwrap(),
                        command: Command::Wait { unit: next },
                    })
                    .is_err());
                assert_eq!(restored.checkpoint(TURN50_DEPS), after);
            }
        }
    }

    #[test]
    fn installed_turn51_wait_cycle_repeats_and_restores() {
        let Some((snapshot, rules, events)) = installed_original() else {
            return;
        };
        let mut session = turn51_human_view(
            &snapshot,
            &rules,
            &events,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV8,
        );
        assert_eq!(session.initializer().unwrap().schema(), 26);
        let initial = session.saved_move_state.clone().unwrap();
        let mut view = session.view().observation;
        view.last_result = Some(OrderResult::Waited);
        let crt = session.game.world.combat_rng.clone();
        let mut focus = session.saved_initial_focus((61, 5)).unwrap();
        let mut repeated = None;
        for (i, (actor, next, deferred)) in [
            (9, 6, 0b00010),
            (6, 26, 0b00011),
            (26, 36, 0b01011),
            (36, 18, 0b11011),
            (18, 26, 0b00100),
            (26, 36, 0b01100),
            (36, 9, 0b11100),
            (9, 6, 0b11110),
            (6, 9, 0b00001),
            (9, 26, 0b00011),
            (26, 36, 0b01011),
            (36, 18, 0b11011),
            (18, 26, 0b00100),
            (26, 36, 0b01100),
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(focus.slot, actor);
            assert!(session.can_wait_in_saved_view(focus));
            if i < 2 {
                let before_skip = session.checkpoint(TURN50_DEPS);
                let before_view = session.view();
                let attempt = session.submit(Request {
                    civ: 4,
                    revision: before_view.revision,
                    id: session.next_request_id().unwrap(),
                    command: Command::Skip { unit: focus },
                });
                assert_eq!(
                    attempt.unwrap_err(),
                    "the saved-view movement phase cannot resolve that order"
                );
                assert_eq!(session.checkpoint(TURN50_DEPS), before_skip);
                assert_eq!(session.view(), before_view);
            }
            let result = session
                .submit(Request {
                    civ: 4,
                    revision: session.view().revision,
                    id: session.next_request_id().unwrap(),
                    command: Command::Wait { unit: focus },
                })
                .unwrap();
            assert_eq!(result.result, Some(OrderResult::Waited));
            focus = session.saved_order_focus().unwrap();
            assert_eq!(focus.slot, next);
            let mut expected = initial.clone();
            for (bit, slot) in [6, 9, 18, 26, 36].into_iter().enumerate() {
                if deferred & (1 << bit) != 0 {
                    expected.units[slot].raw[7] |= 64;
                }
            }
            assert_eq!(session.saved_move_state.as_ref().unwrap(), &expected);
            assert_eq!(session.view().observation, view);
            assert_eq!(session.game.world.combat_rng.state(), crt.state());
            assert_eq!(session.game.world.combat_rng.draws(), crt.draws());
            if i == 4 {
                repeated = Some(expected);
                let checkpoint = session.checkpoint(TURN50_DEPS);
                let restored = HumanSession::restore_with(
                    rules.clone(),
                    TURN50_DEPS,
                    &checkpoint,
                    Some((&snapshot, Some(events.clone()))),
                )
                .unwrap();
                assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
                assert_eq!(restored.saved_order_focus(), Some(focus));
                assert_eq!(restored.saved_move_state, session.saved_move_state);
                session = restored;
            } else if i == 12 {
                assert_eq!(session.saved_move_state, repeated);
            }
        }
    }

    fn write_turn51_opponent_boundary(session: &HumanSession, output_env: &str) {
        let Some(out) = std::env::var_os(output_env) else {
            return;
        };
        let saved = session.saved_move_state.as_ref().unwrap();
        if saved.units[6].moves_spent() != 0 {
            std::fs::write(out, turn51_boundary_json(session)).unwrap();
        }
    }

    fn turn51_boundary_json(session: &HumanSession) -> String {
        let saved = session.saved_move_state.as_ref().unwrap();
        let world = &session.game.world;
        let units: Vec<_> = saved.units.iter().map(|unit| &unit.raw).collect();
        let cities: Vec<_> = saved.cities.iter().map(|city| &city.raw).collect();
        let map = &saved.maps[0];
        format!(
            concat!(
                "{{\"turn\":{},\"human\":{},\"active\":{},\"crt\":{},\"crt_draws\":{},",
                "\"units\":{:?},\"cities\":{:?},\"tiles\":{:?},\"memory\":{:?},",
                "\"diplomacy\":{:?},\"city_counts\":{:?},\"techs\":{:?}}}",
            ),
            world.turn,
            session.human,
            session.cursor,
            world.combat_rng.state(),
            world.combat_rng.draws(),
            units,
            cities,
            map.tile_fields,
            map.visibility,
            world.diplomacy,
            world.city_counts,
            world.techs,
        )
    }

    fn check_turn52_civ7_arrival(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        path: Option<&std::ffi::OsStr>,
    ) {
        for order in [
            "T 52 C 6 move 17 46 16 = moved\n",
            "T 52 C 6 move 31 21 11 = moved\n",
            "T 52 C 6 end = ended\n",
            "",
            "T 52 C 7 move 7 11 45 = moved\n",
            "T 52 C 7 move 24 7 49 = moved\n",
            "T 52 C 7 move 28 11 49 = moved\n",
            "T 52 C 7 move 33 12 44 = moved\n",
            "T 52 C 7 move 40 15 49 = moved\n",
        ] {
            let offset = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[offset..], order);
            assert!(session.saved_move_state.is_some());
        }
        let mover = &session.game.world.units[42];
        let resident = &session.game.world.units[33];
        assert_eq!(
            (mover.id, mover.x, mover.y, mover.moves_left),
            (60, 13, 43, 6)
        );
        assert_eq!(
            (resident.id, resident.x, resident.y, resident.moves_left),
            (50, 12, 44, 0)
        );
        let before = path.map(|_| turn51_boundary_json(&session));
        let before_view = session.view().observation;
        let crt = session.game.world.combat_rng.clone();
        let mut expected = session.saved_move_state.clone().unwrap();
        let offset = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[offset..],
            "T 52 C 7 move 42 12 44 = moved\n"
        );
        if let Some((path, before)) = path.zip(before) {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            std::fs::write(path, before).unwrap();
            return;
        }
        let world = &session.game.world;
        assert_eq!(world.combat_rng, crt);
        let mover = &world.units[42];
        let resident = &world.units[33];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (12, 44, 0, 0)
        );
        assert_eq!(
            (
                resident.x,
                resident.y,
                resident.moves_left,
                resident.stack_pos
            ),
            (12, 44, 0, 1)
        );
        expected.units[33].raw[26..28].copy_from_slice(&[42, 0]);
        expected.units[42].raw[0] = 12;
        expected.units[42].raw[2] = 44;
        expected.units[42].raw[10] = 6;
        expected.units[42].raw[13] = 4;
        expected.units[42].raw[28..30].copy_from_slice(&[33, 0]);
        expected.maps[0].tile_fields[10357] = 20;
        let area = expected.map_header.surface();
        expected.maps[0].visibility[6 * area + 1726] = 20;
        assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(session.view().observation, before_view);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.view(), session.view());
        assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
        check_turn53_opening(restored, restore);
    }

    fn check_turn53_opening(mut session: HumanSession, restore: &impl Fn(&str) -> HumanSession) {
        let schema = session.initializer().unwrap().schema();
        let refreshes = matches!(schema, 44..=48 | 50 | 52..=118);
        assert!(refreshes || schema == 43);
        assert_eq!(session.advance(1), 1);
        assert_eq!(session.cursor, 8);
        assert_eq!(
            session.game.log().lines().last(),
            Some("T 52 C 7 end = ended")
        );
        let mut expected = session.saved_move_state.clone().unwrap();
        let before = turn51_boundary_json(&session);
        let mut annual_only = session.game.world.clone();
        let before_draws = annual_only.combat_rng.draws();
        annual_only.finish_round(&session.game.rules, None, Default::default(), false);

        let spent = [
            (6, 3),
            (9, 3),
            (18, 3),
            (26, 3),
            (30, 3),
            (33, 6),
            (36, 3),
            (41, 9),
            (42, 6),
        ];
        for (slot, old) in spent {
            assert_eq!(expected.units[slot].moves_spent(), old);
            if refreshes {
                expected.units[slot].raw[10] = 0;
            }
        }
        assert_eq!(
            (expected.units[3].id(), expected.units[3].moves_spent()),
            (0, 6)
        );
        assert_eq!(session.advance(1), 1);
        assert_eq!((session.game.world.turn, session.cursor), (53, 1));
        assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
        let annual = turn51_boundary_json(&session);
        let annual_only_crt = annual_only.combat_rng.state();
        let annual_only_draws = annual_only.combat_rng.draws() - before_draws;
        assert_eq!((annual_only_crt, annual_only_draws), (0x598968c3, 1));
        let crt = session.game.world.combat_rng.clone();
        assert_eq!((crt.state(), crt.draws() - before_draws), (0xada7307a, 2));

        for _ in 0..=ACTION_CAP + 8 {
            if session.phase() != Phase::Opponents {
                break;
            }
            assert_eq!(session.advance(1), 1);
            assert!(session.saved_move_state.is_some());
        }
        let view = session.view();
        assert_eq!((view.phase, view.observation.turn), (Phase::Human, 53));
        assert!(view.decision.is_none());
        assert_eq!(view.observation.seen.iter().flatten().count(), 60);
        assert_eq!(session.game.world.combat_rng, crt);
        let anchor = (52, 8);
        let focus = if refreshes { Some(26) } else { None };
        assert_eq!(
            session.saved_initial_focus(anchor).map(|unit| unit.slot),
            focus
        );
        if refreshes {
            let actor = session.saved_initial_focus(anchor).unwrap();
            assert_eq!(session.can_wait_in_saved_view(actor), schema >= 45);
            let mut raster = 0xcbf29ce484222325u64;
            for y in 0..50 {
                for x in (y % 2..80).step_by(2) {
                    let slot = session.saved_initial_focus((x, y)).unwrap().slot;
                    raster = (raster ^ slot as u64).wrapping_mul(0x100000001b3);
                }
            }
            assert_eq!(raster, 0xe25712065c3cbbaa);
        }
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.view(), view);
        assert_eq!(restored.saved_move_state, session.saved_move_state);
        assert_eq!(
            restored.saved_initial_focus(anchor),
            session.saved_initial_focus(anchor)
        );
        let evidence = if refreshes {
            "TOTENGINE_TURN53_OPENING_EVIDENCE"
        } else {
            "TOTENGINE_TURN53_SCHEMA43_EVIDENCE"
        };
        if let Some(path) = std::env::var_os(evidence) {
            let human = turn51_boundary_json(&restored);
            std::fs::write(
                path,
                format!(
                    "{{\"before\":{before},\"after\":{annual},\"human\":{human},\"annual_only_crt\":{annual_only_crt},\"annual_only_draws\":{annual_only_draws}}}\n",
                ),
            )
            .unwrap();
        }
        if schema >= 45 {
            check_turn53_field_inputs(restored, restore, schema);
        }
    }

    fn check_turn53_field_inputs(
        session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        schema: u8,
    ) {
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let before = session.view().observation;
        let crt = session.game.world.combat_rng.clone();
        let initial = session.saved_move_state.unwrap();
        let export = match schema {
            45 => std::env::var_os("TOTENGINE_TURN53_SLOT18_EVIDENCE"),
            46 => std::env::var_os("TOTENGINE_TURN53_SLOT9_EVIDENCE"),
            47 => std::env::var_os("TOTENGINE_TURN53_SLOT6_EVIDENCE"),
            _ => None,
        };
        let route = [(26, 36), (36, 18), (18, 9), (9, 6), (6, 6)];
        let order_count = match schema {
            45 => 2,
            46 => 3,
            47 => 4,
            48 | 50 | 52..=118 => 5,
            _ => unreachable!("checked turn-53 input schema"),
        };
        let mut endpoints = Vec::new();
        let first = if matches!(schema, 50 | 52..=118) {
            (1 << order_count) - 1
        } else {
            0
        };
        for skips in first..(1 << order_count) {
            let mut probe = restore(&checkpoint);
            let mut expected = initial.clone();
            let mut view = before.clone();
            let mut focus = probe.saved_initial_focus((52, 8));
            let mut orders = Vec::new();
            for (index, &(slot, next)) in route[..order_count].iter().enumerate() {
                let actor = focus.unwrap();
                assert_eq!(actor.slot, slot);
                assert!(probe.can_wait_in_saved_view(actor));
                let skip = skips & (1 << index) != 0;
                let (command, result) = if skip {
                    orders.push("skip");
                    expected.units[slot].raw[10] = 3;
                    view.units
                        .iter_mut()
                        .find(|unit| unit.index == slot)
                        .unwrap()
                        .moves_left = 0;
                    (Command::Skip { unit: actor }, OrderResult::Skipped)
                } else {
                    orders.push("wait");
                    expected.units[slot].raw[7] |= 0x40;
                    (Command::Wait { unit: actor }, OrderResult::Waited)
                };
                let next = if slot == 6 {
                    let deferred = [(9, 3), (26, 0), (36, 1), (18, 2)]
                        .into_iter()
                        .find(|&(_, bit)| skips & (1 << bit) == 0)
                        .map(|(slot, _)| slot);
                    for previous in [9, 26, 36, 18] {
                        expected.units[previous].raw[7] &= !0x40;
                    }
                    if !skip && deferred.is_none() {
                        expected.units[6].raw[7] &= !0x40;
                    }
                    deferred.or_else(|| (!skip).then_some(6))
                } else {
                    Some(next)
                };
                let response = probe
                    .submit(Request {
                        civ: probe.human,
                        revision: probe.view().revision,
                        id: probe.next_request_id().unwrap(),
                        command,
                    })
                    .unwrap();
                assert_eq!(response.result.as_ref(), Some(&result));
                view.last_result = Some(result);
                assert_eq!(probe.saved_move_state.as_ref(), Some(&expected));
                assert_eq!(probe.view().observation, view);
                assert_eq!(probe.game.world.combat_rng, crt);
                focus = probe.saved_order_focus();
                assert_eq!(focus.map(|unit| unit.slot), next);
            }
            let after = probe.checkpoint(TURN50_DEPS);
            let restored = restore(&after);
            assert_eq!(restored.checkpoint(TURN50_DEPS), after);
            assert_eq!(restored.view(), probe.view());
            assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
            assert_eq!(restored.saved_order_focus(), focus);
            if matches!(schema, 48 | 50 | 52..=118) && skips == (1 << order_count) - 1 {
                check_turn53_civ7_arrival(restored, restore, schema);
                return;
            }
            if schema == 45 {
                assert_eq!(restored.can_wait_in_saved_view(focus.unwrap()), skips == 3);
            }
            if export.is_some() {
                endpoints.push(format!(
                    "\"{}\":{}",
                    orders.join("_"),
                    turn51_boundary_json(&restored)
                ));
            }
        }
        if let Some(path) = export {
            std::fs::write(path, format!("{{{}}}\n", endpoints.join(","))).unwrap();
        }
    }

    fn check_turn53_civ7_arrival(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        schema: u8,
    ) {
        let stages_arrival = schema >= 50;
        session
            .submit(Request {
                civ: session.human,
                revision: session.revision,
                id: session.next_request_id().unwrap(),
                command: Command::EndTurn,
            })
            .unwrap();
        for _ in 0..23 {
            assert_eq!(session.advance(1), 1);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (53, 7));
        let before = session.view().observation;
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let log_start = session.game.log().len();
        if !stages_arrival {
            if let Some(path) = std::env::var_os("TOTENGINE_TURN53_OPPONENT_BOUNDARY") {
                std::fs::write(path, turn51_boundary_json(&session)).unwrap();
            }
        } else {
            crate::scenario::opponent_stack::stage(
                &expected,
                &session.game.rules,
                &mut session.game.world.clone(),
                7,
                42,
                (11, 45),
                crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn53Arrival,
            )
            .unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[log_start..],
            "T 53 C 7 move 42 11 45 = moved\n"
        );
        if !stages_arrival {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        let mover = &session.game.world.units[42];
        let resident = &session.game.world.units[33];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (11, 45, 3, 0)
        );
        assert_eq!(
            (
                resident.x,
                resident.y,
                resident.moves_left,
                resident.stack_pos
            ),
            (11, 45, 0, 1)
        );
        expected.units[33].raw[26..28].copy_from_slice(&[42, 0]);
        expected.units[42].raw[0] = 11;
        expected.units[42].raw[2] = 45;
        expected.units[42].raw[10] = 3;
        expected.units[42].raw[28..30].copy_from_slice(&[33, 0]);
        expected.maps[0].tile_fields[10597] = 0;
        let area = expected.map_header.surface();
        expected.maps[0].visibility[6 * area + 1766] = 0;
        assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(restored.view(), session.view());
        let export = std::env::var_os("TOTENGINE_TURN53_CIV7_WEST_EVIDENCE");
        if schema >= 52 || export.is_some() {
            check_turn53_civ7_west(restored, restore, schema >= 52, export);
        }
    }

    fn check_turn53_civ7_west(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_exhaustion: bool,
        export: Option<std::ffi::OsString>,
    ) {
        let before = session.view().observation;
        let mut expected = session.saved_move_state.clone().unwrap();
        let log_start = session.game.log().len();
        let draws = session.game.world.combat_rng.draws();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        if stages_exhaustion {
            crate::scenario::opponent_stack::stage(
                &expected,
                &session.game.rules,
                &mut session.game.world.clone(),
                7,
                42,
                (9, 45),
                crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn53West,
            )
            .unwrap();
        }
        assert_eq!(session.advance(1), 1);
        let order_log = &session.game.log()[log_start..];
        if !stages_exhaustion {
            assert_eq!(order_log, "T 53 C 7 move 42 9 45 = moved\n");
            assert!(session.saved_move_state.is_none());
            return;
        }
        assert_eq!(order_log, "T 53 C 7 move 42 9 45 = movement exhausted\n");
        let mover = &session.game.world.units[42];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (11, 45, 0, 0)
        );
        expected.units[42].raw[10] = 6;
        assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(session.game.world.combat_rng.state(), 0xf17f7555);
        assert_eq!(session.game.world.combat_rng.draws(), draws + 1);
        assert_eq!(session.view().observation, before);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(restored.view(), session.view());
        let annual = std::env::var_os("TOTENGINE_TURN54_ANNUAL_EVIDENCE");
        let refreshes = restored.initializer().unwrap().schema() >= 53;
        if refreshes || annual.is_some() {
            check_turn54_annual(restored, restore, refreshes, annual);
        }
    }

    fn check_turn54_annual(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        refreshes: bool,
        export: Option<std::ffi::OsString>,
    ) {
        let start = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert_eq!(&session.game.log()[start..], "T 53 C 7 end = ended\n");
        assert_eq!((session.game.world.turn, session.cursor), (53, 8));
        let before = turn51_boundary_json(&session);
        let mut expected = session.saved_move_state.clone().unwrap();
        let mut annual_only = session.game.world.clone();
        let draws = annual_only.combat_rng.draws();
        assert_eq!(annual_only.combat_rng.state(), 0xf17f7555);
        annual_only.finish_round(&session.game.rules, None, Default::default(), false);
        assert_eq!(
            (
                annual_only.combat_rng.state(),
                annual_only.combat_rng.draws() - draws
            ),
            (0x66d1d2c4, 1)
        );
        for (slot, cost) in [
            (6, 3),
            (7, 6),
            (9, 3),
            (18, 3),
            (26, 3),
            (33, 3),
            (36, 3),
            (42, 6),
        ] {
            assert_eq!(expected.units[slot].moves_spent(), cost);
            if refreshes {
                expected.units[slot].raw[10] = 0;
            }
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!((session.game.world.turn, session.cursor), (54, 1));
        assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(session.game.world.combat_rng.state(), 0xfff93677);
        assert_eq!(session.game.world.combat_rng.draws(), draws + 2);
        assert_eq!(session.view().observation.seen.iter().flatten().count(), 60);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(restored.view(), session.view());
        let after = export.as_ref().map(|_| turn51_boundary_json(&session));
        let civ2_before = if refreshes {
            check_turn54_civ2_entry(restored, restore)
        } else {
            "null".to_owned()
        };
        if let Some((path, after)) = export.zip(after) {
            let annual_only_crt = annual_only.combat_rng.state();
            std::fs::write(path, format!(
                "{{\"before\":{before},\"after\":{after},\"annual_only_crt\":{annual_only_crt},\"civ2_before\":{civ2_before}}}\n"
            )).unwrap();
        }
    }

    fn check_turn54_civ2_entry(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
    ) -> String {
        for _ in 0..5 {
            assert_eq!(session.advance(1), 1);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (54, 2));
        let boundary = turn51_boundary_json(&session);
        let before = session.view().observation;
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let offset = session.game.log().len();
        crate::scenario::opponent_stack::stage(
            &expected,
            &session.game.rules,
            &mut session.game.world.clone(),
            2,
            27,
            (66, 36),
            crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn54Entry,
        )
        .unwrap();
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[offset..],
            "T 54 C 2 move 27 66 36 = moved\n"
        );
        let mover = &session.game.world.units[27];
        assert_eq!((mover.x, mover.y, mover.moves_left), (66, 36, 0));
        expected.units[27].raw[0] = 66;
        expected.units[27].raw[6] = 64;
        expected.units[27].raw[7] = 0;
        expected.units[27].raw[10] = 3;
        expected.units[27].raw[13] = 1;
        expected.maps[0].tile_fields[8833] = 0;
        expected.maps[0].tile_fields[8839] = 3;
        let area = expected.map_header.surface();
        expected.maps[0].visibility[area + 1472] = 0;
        expected.maps[0].visibility[area + 1473] = 3;
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(session.view().observation, before);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(restored.view(), session.view());
        let export = std::env::var_os("TOTENGINE_TURN54_CIV2_FOUNDING_EVIDENCE");
        let stages_founding = restored.initializer().unwrap().schema() >= 54;
        if stages_founding || export.is_some() {
            check_turn54_civ2_founding(restored, restore, stages_founding, export);
        }

        boundary
    }

    fn check_turn54_civ2_founding(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_founding: bool,
        export: Option<std::ffi::OsString>,
    ) {
        let before = session.view().observation;
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let offset = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[offset..],
            "T 54 C 2 found 39 = founded 14\n"
        );
        if !stages_founding {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }

        let world = &session.game.world;
        let founder = &world.units[39];
        assert_eq!(
            (founder.id, founder.x as i16, founder.y as i16),
            (0, -300, -300)
        );
        let city = &world.cities[14];
        assert_eq!(
            (city.owner, city.x, city.y, city.size, city.known_to),
            (2, 58, 32, 1, 0)
        );
        assert_eq!(world.city_counts[2], 4);
        expected.units[39].raw[..6].copy_from_slice(&[212, 254, 212, 254, 212, 254]);
        expected.units[39].raw[30..34].fill(0);
        expected.city_counts[2] = 4;
        let observed = session.saved_move_state.as_ref().unwrap();
        let record = &observed.cities[14];
        assert_eq!(
            (
                record.city_id(),
                record.owner(),
                record.x(),
                record.y(),
                record.size()
            ),
            (city.city_id, 2, 58, 32, 1)
        );
        assert_eq!(
            (record.flags(), record.worked(), record.build_item()),
            (city.flags, city.worked, city.building)
        );
        expected.cities.push(record.clone());
        for index in [
            7130, 7136, 7370, 7376, 7604, 7610, 7616, 7850, 7856, 8084, 8090, 8096, 8330, 8336,
            8342, 8570, 8576,
        ] {
            expected.maps[0].tile_fields[index] = 64;
        }
        for index in [8087, 8579] {
            expected.maps[0].tile_fields[index] &= !8;
        }
        expected.maps[0].tile_fields[7855] = 2;
        let area = expected.map_header.surface();
        for memory in expected.maps[0].visibility.chunks_exact_mut(area) {
            memory[1309] = 2;
        }
        assert_eq!(observed, &expected);
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(restored.view(), session.view());
        let export = std::env::var_os("TOTENGINE_TURN54_OPENING_EVIDENCE");
        let stages_input = restored.initializer().unwrap().schema() >= 55;
        if stages_input || export.is_some() {
            check_turn54_opening(restored, restore, stages_input, export);
        }
    }

    fn check_turn54_opening(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_input: bool,
        export: Option<std::ffi::OsString>,
    ) {
        let start = session.game.log().len();
        for _ in 0..2 {
            assert_eq!(session.advance(1), 1);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!(&session.game.log()[start..], "T 54 C 2 end = ended\n");
        let view = session.view();
        assert_eq!((view.phase, view.observation.turn), (Phase::Human, 54));
        assert!(view.decision.is_none());
        assert_eq!(view.observation.seen.iter().flatten().count(), 60);
        let anchor = (52, 8);
        let focus = session.saved_initial_focus(anchor);
        assert_eq!(focus.map(|unit| unit.slot), stages_input.then_some(26));
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.view(), view);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.saved_initial_focus(anchor), focus);
        if !stages_input {
            return;
        }

        let mut raster = 0xcbf29ce484222325u64;
        for y in 0..50 {
            for x in (y % 2..80).step_by(2) {
                let slot = session.saved_initial_focus((x, y)).unwrap().slot;
                raster = (raster ^ slot as u64).wrapping_mul(0x100000001b3);
            }
        }
        assert_eq!(raster, 0xe25712065c3cbbaa);

        let schema = session.initializer().unwrap().schema();
        let follow_on = schema >= 56;
        let route = [(26, 36), (36, 18), (18, 9), (9, 6), (6, 6)];
        let order_count = if follow_on { route.len() } else { 2 };
        let crt = session.game.world.combat_rng.clone();
        let initial = session.saved_move_state.unwrap();
        let followup = std::env::var_os("TOTENGINE_TURN54_END_PROBE").filter(|_| follow_on);
        let founding_export =
            std::env::var_os("TOTENGINE_TURN54_CIV5_FOUNDING_EVIDENCE").filter(|_| schema == 56);
        let stages_founding = schema >= 57;
        let all_skip = (1 << order_count) - 1;
        let first = if followup.is_some() || stages_founding || founding_export.is_some() {
            all_skip
        } else {
            0
        };
        for skips in first..=all_skip {
            let mut probe = restore(&checkpoint);
            let mut expected = initial.clone();
            let mut observation = view.observation.clone();
            let mut focus = probe.saved_initial_focus(anchor);
            for (index, &(slot, next_slot)) in route[..order_count].iter().enumerate() {
                let actor = focus.unwrap();
                assert_eq!(actor.slot, slot);
                assert!(probe.can_wait_in_saved_view(actor));
                let skip = skips & (1 << index) != 0;
                let (command, result) = if !skip {
                    expected.units[slot].raw[7] |= 0x40;
                    (Command::Wait { unit: actor }, OrderResult::Waited)
                } else {
                    expected.units[slot].raw[10] = 3;
                    observation
                        .units
                        .iter_mut()
                        .find(|unit| unit.index == slot)
                        .unwrap()
                        .moves_left = 0;
                    (Command::Skip { unit: actor }, OrderResult::Skipped)
                };
                let next_focus = if slot == 6 {
                    let deferred = [(9, 3), (26, 0), (36, 1), (18, 2)]
                        .into_iter()
                        .find(|&(_, bit)| skips & (1 << bit) == 0)
                        .map(|(slot, _)| slot);
                    for previous in [9, 26, 36, 18] {
                        expected.units[previous].raw[7] &= !0x40;
                    }
                    if !skip && deferred.is_none() {
                        expected.units[6].raw[7] &= !0x40;
                    }
                    deferred.or_else(|| (!skip).then_some(6))
                } else {
                    Some(next_slot)
                };
                let response = probe
                    .submit(Request {
                        civ: probe.human,
                        revision: probe.view().revision,
                        id: probe.next_request_id().unwrap(),
                        command,
                    })
                    .unwrap();
                assert_eq!(response.result.as_ref(), Some(&result));
                observation.last_result = Some(result);
                assert_eq!(probe.saved_move_state.as_ref(), Some(&expected));
                assert_eq!(probe.view().observation, observation);
                assert_eq!(probe.game.world.combat_rng, crt);
                focus = probe.saved_order_focus();
                assert_eq!(focus.map(|unit| unit.slot), next_focus);
                if !follow_on || index + 1 == order_count {
                    let after = probe.checkpoint(TURN50_DEPS);
                    let restored = restore(&after);
                    assert_eq!(restored.checkpoint(TURN50_DEPS), after);
                    assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
                    assert_eq!(restored.view().observation, observation);
                    assert_eq!(restored.saved_order_focus(), focus);
                }
            }
            if stages_founding || founding_export.is_some() {
                check_turn54_civ5_founding(
                    probe,
                    restore,
                    stages_founding,
                    founding_export.as_deref(),
                );
            } else if let Some(path) = &followup {
                probe_turn_end_boundary(probe, path);
            }
        }
    }

    fn check_turn54_civ5_founding(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_founding: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        assert!(session.saved_order_focus().is_none());
        session
            .submit(Request {
                civ: session.human,
                revision: session.revision,
                id: session.next_request_id().unwrap(),
                command: Command::EndTurn,
            })
            .unwrap();
        let start = session.game.log().len();
        for _ in 0..5 {
            assert_eq!(session.advance(1), 1);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!(
            &session.game.log()[start..],
            concat!(
                "T 54 C 5 move 10 45 37 = moved\n",
                "T 54 C 5 move 20 27 49 = moved\n",
                "T 54 C 5 move 30 44 44 = moved\n",
                "T 54 C 5 move 30 44 42 = moved\n",
            )
        );
        assert_eq!((session.game.world.turn, session.cursor), (54, 5));
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let offset = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[offset..],
            "T 54 C 5 found 32 = founded 15\n"
        );
        if !stages_founding {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }

        let world = &session.game.world;
        let founder = &world.units[32];
        assert_eq!(
            (founder.id, founder.x as i16, founder.y as i16),
            (0, -600, -600)
        );
        let city = &world.cities[15];
        assert_eq!(
            (city.owner, city.x, city.y, city.size, city.known_to),
            (5, 33, 47, 1, 0)
        );
        assert_eq!(world.city_counts[5], 4);
        expected.units[32].raw[..6].copy_from_slice(&[168, 253, 168, 253, 168, 253]);
        expected.units[32].raw[30..34].fill(0);
        expected.city_counts[5] = 4;
        let observed = session.saved_move_state.as_ref().unwrap();
        let record = &observed.cities[15];
        assert_eq!(
            (
                record.city_id(),
                record.owner(),
                record.x(),
                record.y(),
                record.size()
            ),
            (city.city_id, 5, 33, 47, 1)
        );
        assert_eq!(
            (record.flags(), record.worked(), record.build_item()),
            (city.flags, city.worked, city.building)
        );
        expected.cities.push(record.clone());
        for index in [
            10658, 10664, 10892, 10898, 10904, 11132, 11138, 11144, 11150, 11372, 11378, 11384,
            11612, 11618, 11624, 11630, 11852, 11858, 11864,
        ] {
            expected.maps[0].tile_fields[index] = 160;
        }
        for index in [11141, 11153, 11381] {
            expected.maps[0].tile_fields[index] &= !8;
        }
        expected.maps[0].tile_fields[11377] = 2;
        let area = expected.map_header.surface();
        for memory in expected.maps[0].visibility.chunks_exact_mut(area) {
            memory[1896] = 2;
        }
        assert_eq!(observed, &expected);
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let export =
            std::env::var_os("TOTENGINE_TURN54_CIV7_ARRIVAL_EVIDENCE").filter(|_| schema == 57);
        if schema >= 58 || export.is_some() {
            check_turn54_civ7_arrival(restored, restore, schema >= 58, export);
        }
    }

    fn check_turn54_civ7_arrival(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_arrival: bool,
        export: Option<std::ffi::OsString>,
    ) {
        for _ in 0..14 {
            assert_eq!(session.advance(1), 1);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (54, 7));
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 54 C 7 move 42 9 45 = moved\n"
        );
        if !stages_arrival {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }

        expected.units[33].raw[26..28].copy_from_slice(&42i16.to_le_bytes());
        expected.units[42].raw[0] = 9;
        expected.units[42].raw[10] = 6;
        expected.units[42].raw[13] = 5;
        expected.units[42].raw[28..30].copy_from_slice(&33i16.to_le_bytes());
        let area = expected.map_header.surface();
        expected.maps[0].tile_fields[10831] = 0;
        expected.maps[0].visibility[6 * area + 1805] = 0;
        assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[42];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (9, 45, 0, 0)
        );
        assert_eq!(session.game.world.units[33].stack_pos, 1);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let export = std::env::var_os("TOTENGINE_TURN55_OPENING_EVIDENCE");
        if schema >= 59 || export.is_some() {
            check_turn55_opening(restored, restore, schema >= 59, export);
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN54_AFTER_ARRIVAL_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn55_opening(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_opening: bool,
        export: Option<std::ffi::OsString>,
    ) {
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            session.game.log().lines().last(),
            Some("T 54 C 7 end = ended")
        );
        assert_eq!((session.game.world.turn, session.cursor), (54, 8));
        let before = export.as_ref().map(|_| turn51_boundary_json(&session));
        let mut expected = session.saved_move_state.clone().unwrap();
        let draws = session.game.world.combat_rng.draws();
        assert_eq!(session.game.world.combat_rng.state(), 0xfff93677);
        let mut annual_only = session.game.world.clone();
        annual_only.finish_round(&session.game.rules, None, Default::default(), false);
        assert_eq!(annual_only.combat_rng.state(), 0xd617975e);
        assert_eq!(annual_only.combat_rng.draws(), draws + 1);
        for (slot, cost) in [
            (6, 3),
            (7, 3),
            (9, 3),
            (18, 3),
            (26, 3),
            (27, 3),
            (33, 6),
            (36, 3),
            (42, 6),
        ] {
            assert_eq!(expected.units[slot].moves_spent(), cost);
            if stages_opening {
                expected.units[slot].raw[10] = 0;
            }
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!((session.game.world.turn, session.cursor), (55, 1));
        assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(session.game.world.combat_rng.state(), 0x882ed0a9);
        assert_eq!(session.game.world.combat_rng.draws(), draws + 2);
        let after = export.as_ref().map(|_| turn51_boundary_json(&session));
        for _ in 0..9 {
            assert_eq!(session.advance(1), 1);
            assert!(session.saved_move_state.is_some());
        }
        let view = session.view();
        assert_eq!((view.phase, view.observation.turn), (Phase::Human, 55));
        assert!(view.decision.is_none());
        assert_eq!(view.observation.seen.iter().flatten().count(), 60);
        let anchor = (52, 8);
        let focus = session.saved_initial_focus(anchor);
        assert_eq!(focus.map(|unit| unit.slot), stages_opening.then_some(26));
        if let (Some(path), Some(before), Some(after)) = (export, before, after) {
            let opening = turn51_boundary_json(&session);
            let annual_only_crt = annual_only.combat_rng.state();
            std::fs::write(path, format!(
                "{{\"before\":{before},\"after\":{after},\"opening\":{opening},\"annual_only_crt\":{annual_only_crt}}}\n"
            )).unwrap();
        }
        if !stages_opening {
            return;
        }

        let schema = session.initializer().unwrap().schema();
        let stages_remaining = schema >= 60;
        let stages_arrival = schema >= 61;
        let arrival_export =
            std::env::var_os("TOTENGINE_TURN55_CIV7_ARRIVAL_EVIDENCE").filter(|_| schema == 60);
        let export_end =
            std::env::var_os("TOTENGINE_TURN55_END_PROBE").filter(|_| stages_remaining);
        let all_skip_only = stages_arrival || arrival_export.is_some() || export_end.is_some();
        check_late_human_orders(
            &session,
            restore,
            stages_remaining,
            all_skip_only,
            |restored| {
                if stages_arrival || arrival_export.is_some() {
                    check_turn55_civ7_arrival(
                        restored,
                        restore,
                        stages_arrival,
                        arrival_export.as_deref(),
                    );
                } else if let Some(path) = &export_end {
                    probe_turn_end_boundary(restored, path);
                }
            },
        );
    }

    fn check_late_human_orders(
        session: &HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_remaining: bool,
        all_skip_only: bool,
        mut after_orders: impl FnMut(HumanSession),
    ) {
        let view = session.view();
        let anchor = (52, 8);
        let focus = session.saved_initial_focus(anchor);
        assert_eq!(focus.map(|unit| unit.slot), Some(26));
        let crt = session.game.world.combat_rng.clone();
        let mut raster = 0xcbf29ce484222325u64;
        for y in 0..50 {
            for x in (y % 2..80).step_by(2) {
                let slot = session.saved_initial_focus((x, y)).unwrap().slot;
                raster = (raster ^ slot as u64).wrapping_mul(0x100000001b3);
            }
        }
        assert_eq!(raster, 0xe25712065c3cbbaa);
        let opening_checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&opening_checkpoint);
        assert_eq!(restored.saved_initial_focus(anchor), focus);
        let initial = session.saved_move_state.as_ref().unwrap();
        let route = [(26, 36), (36, 18), (18, 9), (9, 6), (6, 6)];
        let order_count = if stages_remaining { route.len() } else { 2 };
        let all_skip = (1 << order_count) - 1;
        let first = if all_skip_only { all_skip } else { 0 };
        for skips in first..=all_skip {
            let mut probe = restore(&opening_checkpoint);
            let mut expected = initial.clone();
            let mut observation = view.observation.clone();
            let mut focus = probe.saved_initial_focus(anchor);
            for (index, &(slot, next)) in route[..order_count].iter().enumerate() {
                let actor = focus.unwrap();
                assert_eq!(actor.slot, slot);
                assert!(probe.can_wait_in_saved_view(actor));
                let skip = skips & (1 << index) != 0;
                let (command, result) = if skip {
                    expected.units[slot].raw[10] = 3;
                    observation
                        .units
                        .iter_mut()
                        .find(|unit| unit.index == slot)
                        .unwrap()
                        .moves_left = 0;
                    (Command::Skip { unit: actor }, OrderResult::Skipped)
                } else {
                    expected.units[slot].raw[7] |= 0x40;
                    (Command::Wait { unit: actor }, OrderResult::Waited)
                };
                let next_focus = if slot == 6 {
                    let deferred = [(9, 3), (26, 0), (36, 1), (18, 2)]
                        .into_iter()
                        .find(|&(_, bit)| skips & (1 << bit) == 0)
                        .map(|(slot, _)| slot);
                    for previous in [9, 26, 36, 18] {
                        expected.units[previous].raw[7] &= !0x40;
                    }
                    if !skip && deferred.is_none() {
                        expected.units[6].raw[7] &= !0x40;
                    }
                    deferred.or_else(|| (!skip).then_some(6))
                } else {
                    Some(next)
                };
                let scout = if skip { Some(slot) } else { next_focus };
                if observation.turn == 56 && scout == Some(9) {
                    let area = expected.map_header.surface();
                    expected.maps[0].visibility[3 * area + 270] = 1;
                }
                let response = probe
                    .submit(Request {
                        civ: probe.human,
                        revision: probe.view().revision,
                        id: probe.next_request_id().unwrap(),
                        command,
                    })
                    .unwrap_or_else(|error| {
                        panic!(
                            "turn {}, slot {slot}, prefix {skips}: {error}",
                            observation.turn
                        )
                    });
                assert_eq!(response.result.as_ref(), Some(&result));
                observation.last_result = Some(result);
                assert_eq!(probe.saved_move_state.as_ref(), Some(&expected));
                assert_eq!(probe.view().observation, observation);
                assert_eq!(probe.game.world.combat_rng, crt);
                focus = probe.saved_order_focus();
                assert_eq!(focus.map(|unit| unit.slot), next_focus);
            }
            let checkpoint = probe.checkpoint(TURN50_DEPS);
            let restored = restore(&checkpoint);
            assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
            assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
            assert_eq!(restored.view().observation, observation);
            assert_eq!(restored.saved_order_focus(), focus);
            after_orders(restored);
        }
    }

    fn check_turn55_civ7_arrival(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_arrival: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        end_turn_from_no_focus(&mut session);
        for _ in 0..25 {
            assert_eq!(session.advance(1), 1);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (55, 7));
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 55 C 7 move 42 9 47 = moved\n"
        );
        if !stages_arrival {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }

        expected.units[33].raw[26..28].copy_from_slice(&42i16.to_le_bytes());
        expected.units[42].raw[2] = 47;
        expected.units[42].raw[10] = 3;
        expected.units[42].raw[13] = 3;
        expected.units[42].raw[28..30].copy_from_slice(&33i16.to_le_bytes());
        let area = expected.map_header.surface();
        expected.maps[0].tile_fields[10825] = 16;
        expected.maps[0].visibility[6 * area + 1804] = 16;
        assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[42];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (9, 47, 3, 0)
        );
        assert_eq!(session.game.world.units[33].stack_pos, 1);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let second_export = std::env::var_os("TOTENGINE_TURN55_CIV7_SECOND_SOUTH_EVIDENCE")
            .filter(|_| schema == 61);
        if schema >= 62 || second_export.is_some() {
            check_turn55_civ7_second_south(
                restored,
                restore,
                schema >= 62,
                second_export.as_deref(),
            );
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN55_AFTER_ARRIVAL_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn55_civ7_second_south(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_second_south: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        assert_eq!((session.game.world.turn, session.cursor), (55, 7));
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let draws = session.game.world.combat_rng.draws();
        assert_eq!(session.game.world.combat_rng.state(), 0x882ed0a9);
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 55 C 7 move 42 9 49 = moved\n"
        );
        if !stages_second_south {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }

        expected.units[7].raw[26..28].copy_from_slice(&42i16.to_le_bytes());
        expected.units[33].raw[26..28].fill(255);
        expected.units[42].raw[2] = 49;
        expected.units[42].raw[10] = 9;
        expected.units[42].raw[28..30].copy_from_slice(&7i16.to_le_bytes());
        assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(session.game.world.combat_rng.state(), 0x490210c8);
        assert_eq!(session.game.world.combat_rng.draws(), draws + 1);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[42];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (9, 49, 0, 0)
        );
        assert_eq!(session.game.world.units[33].stack_pos, 0);
        assert_eq!(session.game.world.units[7].stack_pos, 1);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let annual_export =
            std::env::var_os("TOTENGINE_TURN56_ANNUAL_EVIDENCE").filter(|_| schema == 62);
        if schema >= 63 || annual_export.is_some() {
            check_turn56_annual(restored, restore, schema >= 63, annual_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN55_AFTER_SECOND_SOUTH_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn56_annual(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_arrival: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            session.game.log().lines().last(),
            Some("T 55 C 7 end = ended")
        );
        assert_eq!((session.game.world.turn, session.cursor), (55, 8));
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }

        let before = session.view().observation;
        let mut expected = session.saved_move_state.clone().unwrap();
        let mut annual_only = session.game.world.clone();
        let draws = annual_only.combat_rng.draws();
        assert_eq!(annual_only.combat_rng.state(), 0x490210c8);
        let summary =
            annual_only.finish_round(&session.game.rules, None, Default::default(), false);
        assert_eq!(summary.barbarian_arrivals, [4, 14, 15]);
        assert_eq!(annual_only.combat_rng.state(), 0x27a2f00c);
        assert_eq!(annual_only.combat_rng.draws(), draws + 4);

        assert_eq!(session.advance(1), 1);
        assert_eq!((session.game.world.turn, session.cursor), (56, 1));
        assert_eq!(session.game.world.combat_rng.state(), 0xa124fe9f);
        assert_eq!(session.game.world.combat_rng.draws(), draws + 5);
        let view = session.view();
        if !stages_arrival {
            assert!(session.saved_move_state.is_none());
            assert_eq!(view.observation.seen.iter().flatten().count(), 61);
            return;
        }

        for (slot, cost) in [
            (6, 3),
            (9, 3),
            (10, 3),
            (18, 3),
            (26, 3),
            (33, 3),
            (36, 3),
            (42, 9),
        ] {
            assert_eq!(expected.units[slot].raw[10], cost);
            expected.units[slot].raw[10] = 0;
        }
        // The native probe's packed records, with engine IDs in bytes 30–33.
        expected.units[4].raw = [
            60, 0, 6, 0, 0, 0, 0, 0, 46, 0, 0, 16, 0, 255, 88, 0, 0, 3, 255, 255, 255, 255, 255,
            255, 255, 255, 14, 0, 255, 255, 63, 0, 0, 0, 2, 0, 2, 0, 0, 0,
        ];
        expected.units[14].raw = [
            60, 0, 6, 0, 0, 0, 0, 0, 4, 0, 0, 17, 0, 255, 88, 0, 0, 3, 255, 0, 255, 255, 255, 255,
            255, 255, 15, 0, 4, 0, 64, 0, 0, 0, 2, 0, 2, 0, 0, 0,
        ];
        expected.units[15].raw = [
            60, 0, 6, 0, 0, 0, 0, 32, 32, 0, 0, 17, 0, 255, 88, 0, 0, 255, 255, 0, 255, 255, 255,
            255, 255, 255, 255, 255, 14, 0, 65, 0, 0, 0, 2, 0, 2, 0, 0, 0,
        ];
        expected.units[9].raw[11] = 1;
        expected.maps[0].tile_fields[1621] = 1;
        expected.maps[0].tile_fields[1625] = 0;
        for i in [1144, 1378, 1384, 1618, 1624, 1630, 1858, 1864, 2104] {
            expected.maps[0].tile_fields[i] = 17;
        }
        assert!(
            session.saved_move_state.as_ref() == Some(&expected),
            "turn-56 packed state differs"
        );
        assert_eq!(view.observation.seen, before.seen);
        assert_eq!(view.observation.cities, before.cities);
        let mut units = before.units;
        units.extend([(4, 46, false), (14, 4, false), (15, 32, true)].map(
            |(index, type_id, veteran)| crate::player::UnitView {
                index,
                type_id,
                owner: 0,
                x: 60,
                y: 6,
                moves_left: 0,
                veteran,
            },
        ));
        units.sort_unstable_by_key(|unit| unit.index);
        let mut actual = view.observation.units.clone();
        actual.sort_unstable_by_key(|unit| unit.index);
        assert_eq!(actual, units);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), view);
        let schema = restored.initializer().unwrap().schema();
        let opening_export =
            std::env::var_os("TOTENGINE_TURN56_OPENING_EVIDENCE").filter(|_| schema == 63);
        if schema >= 64 || opening_export.is_some() {
            check_turn56_opening(restored, restore, schema >= 64, opening_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN56_AFTER_ANNUAL_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn56_opening(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_opening: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for _ in 0..11 {
            assert_eq!(session.advance(1), 1);
            assert!(session.saved_move_state.is_some());
        }
        let view = session.view();
        assert_eq!((view.phase, view.observation.turn), (Phase::Human, 56));
        assert!(view.decision.is_none());
        assert_eq!(view.observation.seen.iter().flatten().count(), 60);
        let mut naval: Vec<_> = view
            .observation
            .units
            .iter()
            .filter(|unit| (unit.x, unit.y, unit.owner) == (60, 6, 0))
            .map(|unit| unit.index)
            .collect();
        naval.sort_unstable();
        assert_eq!(naval, [4, 14, 15]);
        assert_eq!(session.game.world.combat_rng.state(), 0xec36dee6);
        assert_eq!(
            session.saved_initial_focus((52, 8)).map(|unit| unit.slot),
            stages_opening.then_some(26),
        );
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        if stages_opening {
            let schema = session.initializer().unwrap().schema();
            let city_export = std::env::var_os("TOTENGINE_TURN56_CIV7_CITY_ENTRY_EVIDENCE")
                .filter(|_| schema == 64);
            let end_export = std::env::var_os("TOTENGINE_TURN56_END_PROBE");
            let stages_city_entry = schema >= 65;
            let single_path = stages_city_entry || city_export.is_some() || end_export.is_some();
            check_late_human_orders(&session, restore, true, single_path, |restored| {
                if stages_city_entry || city_export.is_some() {
                    check_turn56_civ7_city_entry(
                        restored,
                        restore,
                        stages_city_entry,
                        city_export.as_deref(),
                    );
                } else if let Some(path) = &end_export {
                    probe_turn_end_boundary(restored, path);
                }
            });
        }
    }

    fn check_turn56_civ7_city_entry(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_entry: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        end_turn_from_no_focus(&mut session);
        for _ in 0..19 {
            assert_eq!(session.advance(1), 1);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (56, 7));
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 56 C 7 move 28 16 46 = moved\n"
        );
        if !stages_entry {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }

        expected.units[28].raw[2] = 46;
        expected.units[28].raw[10] = 3;
        expected.units[28].raw[13] = 7;
        expected.maps[0].tile_fields[11089] = 3;
        expected.maps[0].tile_fields[11569] = 0;
        let area = expected.map_header.surface();
        expected.maps[0].visibility[6 * area + 1848] = 3;
        expected.maps[0].visibility[6 * area + 1928] = 0;
        assert!(
            session.saved_move_state.as_ref() == Some(&expected),
            "turn-56 packed city entry differs"
        );
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[28];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (16, 46, 0, 0)
        );
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let south_export =
            std::env::var_os("TOTENGINE_TURN56_CIV7_SOUTH_EVIDENCE").filter(|_| schema == 65);
        if schema >= 66 || south_export.is_some() {
            check_turn56_civ7_south(restored, restore, schema >= 66, south_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN56_AFTER_CITY_ENTRY_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn56_civ7_south(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_south: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        assert_eq!((session.game.world.turn, session.cursor), (56, 7));
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 56 C 7 move 33 9 49 = moved\n"
        );
        if !stages_south {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }

        expected.units[33].raw[2] = 49;
        expected.units[33].raw[10] = 6;
        expected.units[33].raw[13] = 3;
        expected.units[33].raw[28..30].copy_from_slice(&42i16.to_le_bytes());
        expected.units[42].raw[26..28].copy_from_slice(&33i16.to_le_bytes());
        expected.maps[0].tile_fields[11305] = 0;
        let area = expected.map_header.surface();
        expected.maps[0].visibility[6 * area + 1884] = 0;
        assert!(
            session.saved_move_state.as_ref() == Some(&expected),
            "turn-56 packed field entry differs"
        );
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[33];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (9, 49, 0, 0)
        );
        assert_eq!(session.game.world.units[42].stack_pos, 1);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let east_export =
            std::env::var_os("TOTENGINE_TURN56_CIV7_EAST_EVIDENCE").filter(|_| schema == 66);
        if schema >= 67 || east_export.is_some() {
            check_turn56_civ7_east(restored, restore, schema >= 67, east_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN56_AFTER_SOUTH_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn56_civ7_east(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_east: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        let start = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 56 C 7 move 40 22 48 = moved\n"
        );
        assert_eq!((session.game.world.turn, session.cursor), (56, 7));
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 56 C 7 move 42 11 49 = moved\n"
        );
        if !stages_east {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }

        expected.units[7].raw[26..28].copy_from_slice(&42i16.to_le_bytes());
        expected.units[33].raw[28..30].copy_from_slice(&(-1i16).to_le_bytes());
        expected.units[42].raw[0] = 11;
        expected.units[42].raw[10] = 6;
        expected.units[42].raw[13] = 1;
        expected.units[42].raw[26..28].copy_from_slice(&(-1i16).to_le_bytes());
        expected.units[42].raw[28..30].copy_from_slice(&7i16.to_le_bytes());
        assert!(
            session.saved_move_state.as_ref() == Some(&expected),
            "turn-56 packed field transfer differs"
        );
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[42];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (11, 49, 0, 0)
        );
        assert_eq!(session.game.world.units[33].stack_pos, 0);
        assert_eq!(session.game.world.units[7].stack_pos, 1);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let annual_export =
            std::env::var_os("TOTENGINE_TURN57_ANNUAL_EVIDENCE").filter(|_| schema == 67);
        if schema >= 68 || annual_export.is_some() {
            check_turn57_annual(restored, restore, schema >= 68, annual_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN56_AFTER_EAST_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn57_annual(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_refresh: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            session.game.log().lines().last(),
            Some("T 56 C 7 end = ended")
        );
        assert_eq!((session.game.world.turn, session.cursor), (56, 8));
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        let mut expected = session.saved_move_state.clone().unwrap();
        let mut annual_only = session.game.world.clone();
        let draws = annual_only.combat_rng.draws();
        assert_eq!(annual_only.combat_rng.state(), 0xec36dee6);
        let summary =
            annual_only.finish_round(&session.game.rules, None, Default::default(), false);
        assert!(summary.barbarian_arrivals.is_empty());
        assert_eq!(annual_only.combat_rng.state(), 0x6b691a11);
        assert_eq!(annual_only.combat_rng.draws(), draws + 1);
        for (slot, cost) in [
            (6, 3),
            (7, 6),
            (8, 7),
            (9, 3),
            (18, 3),
            (26, 3),
            (28, 3),
            (33, 6),
            (35, 9),
            (36, 3),
            (42, 6),
        ] {
            assert_eq!(expected.units[slot].raw[10], cost);
            if stages_refresh {
                expected.units[slot].raw[10] = 0;
            }
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!((session.game.world.turn, session.cursor), (57, 1));
        assert!(
            session.saved_move_state.as_ref() == Some(&expected),
            "turn-57 packed annual state differs"
        );
        assert_eq!(session.game.world.combat_rng.state(), 0xf70ad490);
        assert_eq!(session.game.world.combat_rng.draws(), draws + 2);
        let view = session.view();
        assert_eq!(view.observation.seen.iter().flatten().count(), 60);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), view);
        let schema = restored.initializer().unwrap().schema();
        let city_export =
            std::env::var_os("TOTENGINE_TURN57_CITY_EVIDENCE").filter(|_| schema == 68);
        if schema >= 69 || city_export.is_some() {
            check_turn57_city_boundary(restored, restore, schema >= 69, city_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN57_AFTER_ANNUAL_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn turn57_city_inputs_json(session: &HumanSession) -> String {
        let world = &session.game.world;
        let human = usize::from(session.human);
        let city = &world.cities[5];
        let research = &world.research[human];
        let mut raw = session.saved_move_state.as_ref().unwrap().cities[5].raw;
        crate::scenario::snapshot::write_city_economy(&mut raw, city);
        format!(
            concat!(
                "{{\"research\":[{},{},{},{},{}],\"treasury\":{},\"government\":{},",
                "\"science_rate\":{},\"tax_rate\":{},\"city_record\":{:?},\"boundary\":{}}}",
            ),
            research.progress,
            research.target,
            research.acquired,
            research.future,
            research.adjustment,
            world.treasury[human],
            world.governments[human],
            world.science_rates[human],
            world.tax_rates[human],
            raw,
            turn51_boundary_json(session),
        )
    }

    fn check_turn57_city_boundary(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_discovery: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for _ in 0..8 {
            assert_eq!(session.advance(1), 1);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (57, 3));
        assert_eq!(session.game.world.research[4].target, 1);
        assert_eq!(session.game.world.research[4].progress, 9);
        let prepared = export.map(|_| turn57_city_inputs_json(&session));
        let before = session.view().observation;
        let mut expected = session.saved_move_state.clone().unwrap();
        let world_before = session.game.world.clone();
        assert_eq!(session.advance(1), 1);
        assert_eq!((session.game.world.turn, session.cursor), (57, 4));
        let world = &session.game.world;
        assert_eq!(world.research[4].target, -1);
        assert_eq!(world.research[4].progress, 0);
        assert_eq!(world.research[4].acquired, 2);
        assert_eq!(world.techs[4][0] & 2, 2);
        assert_eq!(world.cities[5].food_box, 20);
        assert_eq!(
            world.cities[5].shield_box,
            world_before.cities[5].shield_box
        );
        assert_eq!(world.units.len(), world_before.units.len());
        assert_eq!(world_before.map.owner[467], 15);
        assert_eq!(world.map.owner[467], if stages_discovery { 4 } else { 15 });
        assert_eq!(world.combat_rng, world_before.combat_rng);
        let Some(Decision::Research { available, id, .. }) = &session.decision else {
            panic!("turn-57 discovery did not expose a research choice");
        };
        let view = session.view();
        let seen = view.observation.seen.iter().flatten().count();
        if let (Some(path), Some(prepared)) = (export, prepared) {
            assert!(session.saved_move_state.is_none());
            assert_eq!(seen, 61);
            std::fs::write(path, format!(
                "{{\"prepared_input\":{prepared},\"engine_after\":{{\"choices\":{available:?},\"explored_tiles\":{seen},\"unit_extent\":{},\"crt\":{},\"worked_tile_owner\":{}}}}}\n",
                world.units.len(), world.combat_rng.state(), world.map.owner[467]
            )).unwrap();
            return;
        }
        assert_eq!(available, &[9, 12, 36, 46, 88]);
        assert_eq!(seen, 60);
        assert_eq!(view.observation.seen, before.seen);
        let raw = &mut expected.cities[5].raw;
        crate::scenario::snapshot::write_city_economy(raw, &world_before.cities[5]);
        raw[28..30].copy_from_slice(&20u16.to_le_bytes());
        raw[11] = 3;
        raw[15..23].copy_from_slice(&world.cities[5].known_sizes);
        expected.research[4] = world.research[4];
        expected.techs[4] = world.techs[4];
        expected.maps[0].tile_fields[2807] = 64;
        expected.units[26].raw[7] = 4;
        expected.units[36].raw[7] = 4;
        for (slot, unit) in world.units.iter().enumerate() {
            if unit.owner == 4 && unit.id != 0 {
                expected.units[slot].raw[10] = 0;
            }
        }
        assert!(
            session.saved_move_state.as_ref() == Some(&expected),
            "turn-57 choice packed state differs"
        );
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), view);

        let mut rejected = restored;
        let request = Request {
            civ: rejected.human,
            revision: rejected.view().revision,
            id: rejected.next_request_id().unwrap(),
            command: Command::Research {
                decision: *id,
                advance: 1,
            },
        };
        assert!(rejected.submit(request).is_err());
        assert_eq!(rejected.checkpoint(TURN50_DEPS), checkpoint);
        let draws = world.combat_rng.draws();
        for &advance in available {
            let mut probe = restore(&checkpoint);
            let request = Request {
                civ: probe.human,
                revision: probe.view().revision,
                id: probe.next_request_id().unwrap(),
                command: Command::Research {
                    decision: *id,
                    advance,
                },
            };
            let response = probe.submit(request).unwrap();
            assert_eq!(response.result, Some(OrderResult::ResearchSet));
            assert!(probe.view().decision.is_none());
            assert_eq!(probe.game.world.research[4].target, advance as i16);
            assert_eq!(probe.game.world.combat_rng.state(), 0x792c6113);
            assert_eq!(probe.game.world.combat_rng.draws(), draws + 1);
            let mut selected = expected.clone();
            selected.research[4] = probe.game.world.research[4];
            assert!(probe.saved_move_state.as_ref() == Some(&selected));
            assert_eq!(probe.view().observation.seen, before.seen);
            assert_eq!(probe.view().observation.units, view.observation.units);
            let after_choice = probe.checkpoint(TURN50_DEPS);
            let restored = restore(&after_choice);
            assert_eq!(restored.checkpoint(TURN50_DEPS), after_choice);
            assert!(restored.saved_move_state.as_ref() == Some(&selected));
            assert_eq!(restored.view(), probe.view());
            let schema = restored.initializer().unwrap().schema();
            let stages_opening = schema >= 70 && advance == 9;
            assert_eq!(
                restored.saved_order_focus().map(|unit| unit.slot),
                stages_opening.then_some(26),
            );
            if let Some(path) =
                std::env::var_os("TOTENGINE_TURN57_POST_CHOICE_EVIDENCE").filter(|_| advance == 9)
            {
                std::fs::write(path, turn51_boundary_json(&restored)).unwrap();
                return;
            }
            if stages_opening {
                let end_export = std::env::var_os("TOTENGINE_TURN57_END_PROBE");
                let west_export = std::env::var_os("TOTENGINE_TURN57_CIV7_WEST_EVIDENCE")
                    .filter(|_| schema == 70);
                let stages_west = schema >= 71;
                check_late_human_orders(
                    &restored,
                    restore,
                    true,
                    stages_west || west_export.is_some() || end_export.is_some(),
                    |after_orders| {
                        if stages_west || west_export.is_some() {
                            check_turn57_civ7_west(
                                after_orders,
                                restore,
                                stages_west,
                                west_export.as_deref(),
                            );
                        } else if let Some(path) = &end_export {
                            probe_turn_end_boundary(after_orders, path);
                        }
                    },
                );
            }
        }
    }

    fn check_turn57_civ7_west(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_west: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        end_turn_from_no_focus(&mut session);
        for order in [
            "",
            "T 57 C 5 prod 9 0 = prod-set\n",
            "T 57 C 5 move 0 47 35 = moved\n",
            "T 57 C 5 move 10 45 43 = moved\n",
            "T 57 C 5 move 20 32 48 = moved\n",
            "T 57 C 5 move 30 38 44 = moved\n",
            "T 57 C 5 move 30 37 45 = moved\n",
            "T 57 C 5 move 35 47 41 = moved\n",
            "T 57 C 5 move 41 35 47 = moved\n",
            "T 57 C 5 move 43 40 44 = moved\n",
            "T 57 C 5 end = ended\n",
            "",
            "T 57 C 6 move 3 20 10 = moved\n",
            "T 57 C 6 move 5 29 15 = moved\n",
            "T 57 C 6 move 17 36 16 = moved\n",
            "T 57 C 6 move 31 26 16 = moved\n",
            "T 57 C 6 end = ended\n",
            "",
            "T 57 C 7 prod 12 15 = prod-set\n",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (57, 7));
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 57 C 7 move 7 9 49 = moved\n"
        );
        if !stages_west {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        expected.units[7].raw[0] = 9;
        expected.units[7].raw[10] = 6;
        expected.units[7].raw[13] = 5;
        expected.units[7].raw[26..28].copy_from_slice(&(-1i16).to_le_bytes());
        expected.units[7].raw[28..30].copy_from_slice(&33i16.to_le_bytes());
        expected.units[33].raw[26..28].copy_from_slice(&7i16.to_le_bytes());
        expected.units[42].raw[28..30].copy_from_slice(&(-1i16).to_le_bytes());
        assert!(
            session.saved_move_state.as_ref() == Some(&expected),
            "turn-57 packed field transfer differs"
        );
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[7];
        assert_eq!(
            (
                mover.x,
                mover.y,
                mover.moves_left,
                mover.stack_pos,
                mover.orders
            ),
            (9, 49, 0, 0, 28)
        );
        assert_eq!(session.game.world.units[33].stack_pos, 1);
        assert_eq!(session.game.world.units[42].stack_pos, 0);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let founding_export =
            std::env::var_os("TOTENGINE_TURN57_CIV7_FOUNDING_EVIDENCE").filter(|_| schema == 71);
        if schema >= 72 || founding_export.is_some() {
            check_turn57_civ7_founding(restored, restore, schema >= 72, founding_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN57_AFTER_WEST_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn57_civ7_founding(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_founding: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for order in [
            "T 57 C 7 move 24 17 49 = moved\n",
            "T 57 C 7 move 33 7 49 = moved\n",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 57 C 7 found 40 = founded 16\n"
        );
        if !stages_founding {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }

        let world = &session.game.world;
        let founder = &world.units[40];
        assert_eq!(
            (founder.id, founder.x as i16, founder.y as i16),
            (0, -800, -800)
        );
        let city = &world.cities[16];
        assert_eq!(
            (city.owner, city.x, city.y, city.size, city.known_to),
            (7, 22, 48, 1, 0)
        );
        assert_eq!(world.city_counts[7], 4);
        expected.units[40].raw[..6].copy_from_slice(&[224, 252, 224, 252, 224, 252]);
        expected.units[40].raw[30..34].fill(0);
        expected.city_counts[7] = 4;
        let observed = session.saved_move_state.as_ref().unwrap();
        let record = &observed.cities[16];
        assert_eq!(
            (
                record.city_id(),
                record.owner(),
                record.x(),
                record.y(),
                record.size()
            ),
            (city.city_id, 7, 22, 48, 1)
        );
        assert_eq!(
            (record.flags(), record.worked(), record.build_item()),
            (city.flags, city.worked, city.building)
        );
        expected.cities.push(record.clone());
        for index in [
            10862, 10868, 11102, 11108, 11114, 11342, 11348, 11354, 11582, 11588, 11594, 11816,
            11822, 11828, 11834,
        ] {
            expected.maps[0].tile_fields[index] = 224;
        }
        for index in [10391, 11111, 11591] {
            expected.maps[0].tile_fields[index] &= !8;
        }
        expected.maps[0].tile_fields[11587] = 2;
        let area = expected.map_header.surface();
        for memory in expected.maps[0].visibility.chunks_exact_mut(area) {
            memory[1931] = 2;
        }
        assert_eq!(observed, &expected);
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let reinforcement_export =
            std::env::var_os("TOTENGINE_TURN57_REINFORCEMENT_APPROACH_EVIDENCE")
                .filter(|_| schema == 72);
        if schema >= 73 || reinforcement_export.is_some() {
            check_turn57_reinforcement(
                restored,
                restore,
                schema >= 73,
                reinforcement_export.as_deref(),
            );
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN57_AFTER_FOUNDING_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn57_reinforcement(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_reinforcement: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        let start = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 57 C 7 move 42 13 49 = moved\n"
        );
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let original = &session.game.world.units[44];
        assert_eq!((original.x, original.y, original.moves_left), (8, 46, 6));
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        let start = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 57 C 7 move 44 9 47 = moved\n"
        );
        let mover = &session.game.world.units[44];
        assert_eq!((mover.x, mover.y, mover.moves_left), (9, 47, 3));
        if stages_reinforcement {
            expected.units[29].raw[26..28].copy_from_slice(&(-1i16).to_le_bytes());
            let record = &mut expected.units[44].raw;
            record[0] = 9;
            record[2] = 47;
            record[6] = 64;
            record[10] = 3;
            record[13] = 2;
            record[28..30].copy_from_slice(&(-1i16).to_le_bytes());
            expected.maps[0].tile_fields[11305] = 1;
            expected.maps[0].visibility[13884] = 1;
            assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
            assert_eq!(session.game.world.combat_rng, crt);
            assert_eq!(session.view().observation, before);
        }
        let start = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        if !stages_reinforcement {
            assert_eq!(
                &session.game.log()[start..],
                "T 57 C 7 move 44 9 49 = moved\n"
            );
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        assert_eq!(
            &session.game.log()[start..],
            "T 57 C 7 move 44 9 49 = movement exhausted\n"
        );
        expected.units[44].raw[10] = 6;
        assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(session.game.world.combat_rng.state(), 0x81a3878a);
        assert_eq!(session.game.world.combat_rng.draws(), crt.draws() + 1);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[44];
        assert_eq!((mover.x, mover.y, mover.moves_left), (9, 47, 0));
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let annual_export =
            std::env::var_os("TOTENGINE_TURN58_ANNUAL_EVIDENCE").filter(|_| schema == 73);
        if schema >= 74 || annual_export.is_some() {
            check_turn58_annual(restored, restore, schema >= 74, annual_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN57_AFTER_REINFORCEMENT_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn58_annual(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_refresh: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        let start = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert_eq!(&session.game.log()[start..], "T 57 C 7 end = ended\n");
        assert_eq!((session.game.world.turn, session.cursor), (57, 8));
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        let mut expected = session.saved_move_state.clone().unwrap();
        let mut annual_only = session.game.world.clone();
        let draws = annual_only.combat_rng.draws();
        assert_eq!(annual_only.combat_rng.state(), 0x81a3878a);
        let summary =
            annual_only.finish_round(&session.game.rules, None, Default::default(), false);
        assert!(summary.barbarian_arrivals.is_empty());
        assert_eq!(annual_only.combat_rng.state(), 0x81dab025);
        assert_eq!(annual_only.combat_rng.draws(), draws + 1);
        let mut changes = Vec::new();
        for (slot, unit) in expected.units.iter_mut().enumerate() {
            if 0 < unit.id() && unit.id() < 0x8000_0000 {
                for offset in [10, 16] {
                    if unit.raw[offset] != 0 {
                        changes.push((slot, offset, unit.raw[offset]));
                        if stages_refresh {
                            unit.raw[offset] = 0;
                        }
                    }
                }
            }
        }
        assert_eq!(
            changes,
            [
                (6, 10, 3),
                (7, 10, 6),
                (9, 10, 3),
                (18, 10, 3),
                (26, 10, 3),
                (33, 10, 6),
                (36, 10, 3),
                (44, 10, 6),
            ]
        );
        assert_eq!(session.advance(1), 1);
        assert_eq!((session.game.world.turn, session.cursor), (58, 1));
        assert!(
            session.saved_move_state.as_ref() == Some(&expected),
            "turn-58 packed annual state differs"
        );
        assert_eq!(session.game.world.combat_rng.state(), 0xa1cf6254);
        assert_eq!(session.game.world.combat_rng.draws(), draws + 2);
        let view = session.view();
        assert_eq!(view.observation.seen.iter().flatten().count(), 60);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), view);
        let schema = restored.initializer().unwrap().schema();
        let arrival_export =
            std::env::var_os("TOTENGINE_TURN58_CIV2_ARRIVAL_EVIDENCE").filter(|_| schema == 74);
        if schema >= 75 || arrival_export.is_some() {
            check_turn58_civ2_arrival(restored, restore, schema >= 75, arrival_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN58_AFTER_ANNUAL_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn58_civ2_arrival(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_arrival: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for order in [
            "",
            "",
            "T 58 C 2 move 8 58 36 = moved\n",
            "T 58 C 2 move 23 59 41 = moved\n",
            "T 58 C 2 move 23 59 39 = moved\n",
            "T 58 C 2 move 25 60 44 = moved\n",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 58 C 2 move 32 62 34 = moved\n"
        );
        if !stages_arrival {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        let moved = &mut expected.units[32].raw;
        moved[2] = 34;
        moved[6] = 64;
        moved[10] = 6;
        moved[13] = 7;
        moved[28..30].copy_from_slice(&39i16.to_le_bytes());
        expected.units[39].raw[26..28].copy_from_slice(&32i16.to_le_bytes());
        expected.maps[0].tile_fields[8827] = 0;
        expected.maps[0].visibility[3471] = 0;
        assert!(
            session.saved_move_state.as_ref() == Some(&expected),
            "turn-58 packed field arrival differs"
        );
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[32];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (62, 34, 0, 0)
        );
        assert_eq!(session.game.world.units[39].stack_pos, 1);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let opening_export =
            std::env::var_os("TOTENGINE_TURN58_OPENING_EVIDENCE").filter(|_| schema == 75);
        if schema >= 76 || opening_export.is_some() {
            check_turn58_opening(restored, restore, schema >= 76, opening_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN58_AFTER_CIV2_ARRIVAL_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn58_opening(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_opening: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for order in [
            "T 58 C 2 move 39 62 36 = moved\n",
            "T 58 C 2 end = ended\n",
            "",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        let view = session.view();
        assert_eq!((view.phase, view.observation.turn), (Phase::Human, 58));
        assert!(view.decision.is_none());
        assert_eq!(view.observation.seen.iter().flatten().count(), 60);
        assert_eq!(session.game.world.combat_rng.state(), 0x57d2c7c7);
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        if stages_opening {
            let schema = session.initializer().unwrap().schema();
            let city_export = std::env::var_os("TOTENGINE_TURN58_CIV5_CITY_ENTRY_EVIDENCE")
                .filter(|_| schema == 76);
            let stages_city_entry = schema >= 77;
            let end_export = std::env::var_os("TOTENGINE_TURN58_END_PROBE");
            check_late_human_orders(
                &session,
                restore,
                true,
                stages_city_entry || city_export.is_some() || end_export.is_some(),
                |after_orders| {
                    if stages_city_entry || city_export.is_some() {
                        check_turn58_civ5_city_entry(
                            after_orders,
                            restore,
                            stages_city_entry,
                            city_export.as_deref(),
                        );
                    } else if let Some(path) = &end_export {
                        probe_turn_end_boundary(after_orders, path);
                    }
                },
            );
        }
    }

    fn check_turn58_civ5_city_entry(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_entry: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        end_turn_from_no_focus(&mut session);
        for order in [
            "",
            "T 58 C 5 move 0 46 34 = moved\n",
            "T 58 C 5 move 10 44 44 = moved\n",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 58 C 5 move 20 33 47 = moved\n"
        );
        if !stages_entry {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        let moved = &mut expected.units[20].raw;
        moved[0] = 33;
        moved[2] = 47;
        moved[10] = 3;
        moved[13] = 0;
        expected.maps[0].tile_fields[11377] = 3;
        expected.maps[0].tile_fields[11617] = 0;
        let area = expected.map_header.surface();
        expected.maps[0].visibility[4 * area + 1896] = 3;
        expected.maps[0].visibility[4 * area + 1936] = 0;
        assert!(
            session.saved_move_state.as_ref() == Some(&expected),
            "turn-58 packed city entry differs"
        );
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[20];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (33, 47, 3, 0)
        );
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let arrival_export =
            std::env::var_os("TOTENGINE_TURN58_CIV7_ARRIVAL_EVIDENCE").filter(|_| schema == 77);
        if schema >= 78 || arrival_export.is_some() {
            check_turn58_civ7_arrival(restored, restore, schema >= 78, arrival_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN58_AFTER_CIV5_ENTRY_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn58_civ7_arrival(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_arrival: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for _ in 0..20 {
            assert_eq!(session.advance(1), 1);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (58, 7));
        assert_eq!(
            session.game.log().lines().last(),
            Some("T 58 C 7 move 42 15 49 = moved"),
        );
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 58 C 7 move 44 9 49 = moved\n"
        );
        if !stages_arrival {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        let moved = &mut expected.units[44].raw;
        moved[2] = 49;
        moved[10] = 6;
        moved[13] = 3;
        moved[28..30].copy_from_slice(&33i16.to_le_bytes());
        expected.units[33].raw[26..28].copy_from_slice(&44i16.to_le_bytes());
        expected.maps[0].tile_fields[11305] = 0;
        let area = expected.map_header.surface();
        expected.maps[0].visibility[6 * area + 1884] = 0;
        assert!(
            session.saved_move_state.as_ref() == Some(&expected),
            "turn-58 packed civ-7 arrival differs"
        );
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[44];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (9, 49, 0, 0)
        );
        assert_eq!(session.game.world.units[33].stack_pos, 1);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let annual_export =
            std::env::var_os("TOTENGINE_TURN59_ANNUAL_EVIDENCE").filter(|_| schema == 78);
        if schema >= 79 || annual_export.is_some() {
            check_turn59_annual(restored, restore, schema >= 79, annual_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN58_AFTER_CIV7_ARRIVAL_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn59_annual(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_refresh: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        let start = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert_eq!(&session.game.log()[start..], "T 58 C 7 end = ended\n");
        assert_eq!((session.game.world.turn, session.cursor), (58, 8));
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        let mut expected = session.saved_move_state.clone().unwrap();
        let mut annual_only = session.game.world.clone();
        let draws = annual_only.combat_rng.draws();
        assert_eq!(annual_only.combat_rng.state(), 0x57d2c7c7);
        let summary =
            annual_only.finish_round(&session.game.rules, None, Default::default(), false);
        assert!(summary.barbarian_arrivals.is_empty());
        assert_eq!(annual_only.combat_rng.state(), 0x4d14236e);
        assert_eq!(annual_only.combat_rng.draws(), draws + 1);
        let mut changes = Vec::new();
        for (slot, unit) in expected.units.iter_mut().enumerate() {
            if 0 < unit.id() && unit.id() < 0x8000_0000 {
                for offset in [10, 16] {
                    if unit.raw[offset] != 0 {
                        changes.push((slot, offset, unit.raw[offset]));
                        if stages_refresh {
                            unit.raw[offset] = 0;
                        }
                    }
                }
            }
        }
        assert_eq!(
            changes,
            [
                (6, 10, 3),
                (9, 10, 3),
                (18, 10, 3),
                (20, 10, 3),
                (23, 10, 7),
                (26, 10, 3),
                (32, 10, 6),
                (36, 10, 3),
                (39, 10, 6),
                (44, 10, 6),
            ]
        );
        assert_eq!(session.advance(1), 1);
        assert_eq!((session.game.world.turn, session.cursor), (59, 1));
        assert!(
            session.saved_move_state.as_ref() == Some(&expected),
            "turn-59 packed annual state differs"
        );
        assert_eq!(session.game.world.combat_rng.state(), 0xdc9d6c79);
        assert_eq!(session.game.world.combat_rng.draws(), draws + 2);
        let view = session.view();
        assert_eq!(view.observation.seen.iter().flatten().count(), 60);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), view);
        let schema = restored.initializer().unwrap().schema();
        let founding_export =
            std::env::var_os("TOTENGINE_TURN59_CIV2_FOUNDING_EVIDENCE").filter(|_| schema == 79);
        if schema >= 80 || founding_export.is_some() {
            check_turn59_civ2_founding(restored, restore, schema >= 80, founding_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN59_AFTER_ANNUAL_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn59_civ2_founding(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_founding: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for order in [
            "",
            "",
            "T 59 C 2 move 8 58 34 = moved\n",
            "T 59 C 2 move 23 58 38 = moved\n",
            "T 59 C 2 move 25 60 42 = moved\n",
            "T 59 C 2 move 32 60 34 = moved\n",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        assert_eq!(expected.units[39].raw[10], 0);
        let crt = session.game.world.combat_rng.clone();
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 59 C 2 found 39 = founded 17\n"
        );
        if !stages_founding {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }

        let world = &session.game.world;
        let founder = &world.units[39];
        assert_eq!(
            (founder.id, founder.x as i16, founder.y as i16),
            (0, -300, -300)
        );
        let city = &world.cities[17];
        assert_eq!(
            (city.owner, city.x, city.y, city.size, city.known_to),
            (2, 62, 36, 1, 0)
        );
        assert_eq!(world.city_counts[2], 5);
        expected.units[39].raw[..6].copy_from_slice(&[212, 254, 212, 254, 212, 254]);
        expected.units[39].raw[30..34].fill(0);
        expected.city_counts[2] = 5;
        let observed = session.saved_move_state.as_ref().unwrap();
        let record = &observed.cities[17];
        assert_eq!(
            (
                record.city_id(),
                record.owner(),
                record.x(),
                record.y(),
                record.size()
            ),
            (city.city_id, 2, 62, 36, 1)
        );
        assert_eq!(
            (record.flags(), record.worked(), record.build_item()),
            (city.flags, city.worked, city.building)
        );
        expected.cities.push(record.clone());
        for index in [8582, 8822, 8828, 9056, 9062, 9302, 9308, 9548] {
            expected.maps[0].tile_fields[index] = 64;
        }
        expected.maps[0].tile_fields[8827] = 2;
        let area = expected.map_header.surface();
        for memory in expected.maps[0].visibility.chunks_exact_mut(area) {
            memory[1471] = 2;
        }
        assert_eq!(observed, &expected);
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let opening_export =
            std::env::var_os("TOTENGINE_TURN59_OPENING_EVIDENCE").filter(|_| schema == 80);
        if schema >= 81 || opening_export.is_some() {
            check_turn59_opening(restored, restore, schema >= 81, opening_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN59_AFTER_CIV2_FOUNDING_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn59_opening(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_opening: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for order in ["T 59 C 2 end = ended\n", ""] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        let view = session.view();
        assert_eq!((view.phase, view.observation.turn), (Phase::Human, 59));
        assert!(view.decision.is_none());
        assert_eq!(view.observation.seen.iter().flatten().count(), 60);
        assert_eq!(session.game.world.combat_rng.state(), 0xdc9d6c79);
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        if stages_opening {
            let schema = session.initializer().unwrap().schema();
            let end_export = std::env::var_os("TOTENGINE_TURN59_END_PROBE");
            let move_export = std::env::var_os("TOTENGINE_TURN59_CIV5_APPROACH_EVIDENCE")
                .filter(|_| schema == 81);
            let stages_movement = schema >= 82;
            check_late_human_orders(
                &session,
                restore,
                true,
                stages_movement || end_export.is_some() || move_export.is_some(),
                |after_orders| {
                    if stages_movement || move_export.is_some() {
                        check_turn59_civ5_movement(
                            after_orders,
                            restore,
                            stages_movement,
                            move_export.as_deref(),
                        );
                    } else if let Some(path) = &end_export {
                        probe_turn_end_boundary(after_orders, path);
                    }
                },
            );
        }
    }

    fn check_turn59_civ5_movement(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_movement: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        end_turn_from_no_focus(&mut session);
        for order in [
            "",
            "T 59 C 5 research 43 = research-set\n",
            "T 59 C 5 prod 15 15 = prod-set\n",
            "T 59 C 5 move 0 45 33 = moved\n",
            "T 59 C 5 move 10 44 46 = moved\n",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (59, 5));
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let original = &session.game.world.units[30];
        assert_eq!((original.x, original.y, original.moves_left), (37, 47, 6));
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        let start = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 59 C 5 move 30 37 49 = moved\n"
        );
        let mover = &session.game.world.units[30];
        assert_eq!((mover.x, mover.y, mover.moves_left), (37, 49, 3));
        if stages_movement {
            expected.units[30].raw[2] = 49;
            expected.units[30].raw[10] = 3;
            expected.units[30].raw[13] = 3;
            expected.maps[0].tile_fields[11389] = 0;
            expected.maps[0].tile_fields[11869] = 1;
            let area = expected.map_header.surface();
            expected.maps[0].visibility[4 * area + 1898] = 0;
            expected.maps[0].visibility[4 * area + 1978] = 1;
            assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
            assert_eq!(session.game.world.combat_rng, crt);
            assert_eq!(session.view().observation, before);
        }
        let start = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        if !stages_movement {
            assert_eq!(
                &session.game.log()[start..],
                "T 59 C 5 move 30 35 49 = moved\n"
            );
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        assert_eq!(
            &session.game.log()[start..],
            "T 59 C 5 move 30 35 49 = movement exhausted\n"
        );
        expected.units[30].raw[10] = 6;
        assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(session.game.world.combat_rng.state(), 0x80897d58);
        assert_eq!(session.game.world.combat_rng.draws(), crt.draws() + 1);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[30];
        assert_eq!((mover.x, mover.y, mover.moves_left), (37, 49, 0));
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let founding_export =
            std::env::var_os("TOTENGINE_TURN59_CIV6_FOUNDING_EVIDENCE").filter(|_| schema == 82);
        if schema >= 83 || founding_export.is_some() {
            check_turn59_civ6_founding(restored, restore, schema >= 83, founding_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN59_AFTER_CIV5_MOVEMENT_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn59_civ6_founding(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_founding: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for order in [
            "T 59 C 5 move 35 45 43 = moved\n",
            "T 59 C 5 move 41 33 49 = moved\n",
            "T 59 C 5 move 43 37 47 = moved\n",
            "T 59 C 5 end = ended\n",
            "",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 59 C 6 found 3 = founded 18\n"
        );
        if !stages_founding {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        let world = &session.game.world;
        let founder = &world.units[3];
        assert_eq!(
            (founder.id, founder.x as i16, founder.y as i16),
            (0, -700, -700)
        );
        let city = &world.cities[18];
        assert_eq!(
            (city.owner, city.x, city.y, city.size, city.known_to),
            (6, 21, 11, 1, 0)
        );
        assert_eq!(world.city_counts[6], 5);
        expected.units[3].raw[..6].copy_from_slice(&[68, 253, 68, 253, 68, 253]);
        expected.units[3].raw[30..34].fill(0);
        expected.city_counts[6] = 5;
        let observed = session.saved_move_state.as_ref().unwrap();
        let record = &observed.cities[18];
        assert_eq!(
            (
                record.city_id(),
                record.owner(),
                record.x(),
                record.y(),
                record.size()
            ),
            (city.city_id, 6, 21, 11, 1)
        );
        assert_eq!(
            (record.flags(), record.worked(), record.build_item()),
            (city.flags, city.worked, city.building)
        );
        expected.cities.push(record.clone());
        for index in [
            1988, 2228, 2468, 2474, 2702, 2708, 2936, 2942, 2948, 2954, 3176, 3182, 3188, 3422,
            3428,
        ] {
            expected.maps[0].tile_fields[index] = 192;
        }
        expected.maps[0].tile_fields[2701] = 2;
        let area = expected.map_header.surface();
        for memory in expected.maps[0].visibility.chunks_exact_mut(area) {
            memory[450] = 2;
        }
        assert_eq!(observed, &expected);
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let arrival_export =
            std::env::var_os("TOTENGINE_TURN59_CIV7_ARRIVAL_EVIDENCE").filter(|_| schema == 83);
        if schema >= 84 || arrival_export.is_some() {
            check_turn59_civ7_arrival(restored, restore, schema >= 84, arrival_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN59_AFTER_CIV6_FOUNDING_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn59_civ7_arrival(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_arrival: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for _ in 0..11 {
            assert_eq!(session.advance(1), 1);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (59, 7));
        assert_eq!(
            session.game.log().lines().last(),
            Some("T 59 C 7 move 42 18 48 = moved"),
        );
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 59 C 7 move 44 11 49 = moved\n"
        );
        if !stages_arrival {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        let moved = &mut expected.units[44].raw;
        moved[0] = 11;
        moved[10] = 6;
        moved[13] = 1;
        moved[28..30].copy_from_slice(&33i16.to_le_bytes());
        expected.units[33].raw[26..28].copy_from_slice(&44i16.to_le_bytes());
        expected.maps[0].tile_fields[11785] = 0;
        let area = expected.map_header.surface();
        expected.maps[0].visibility[6 * area + 1964] = 0;
        assert!(
            session.saved_move_state.as_ref() == Some(&expected),
            "turn-59 packed civ-7 arrival differs"
        );
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[44];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (11, 49, 0, 0)
        );
        assert_eq!(session.game.world.units[33].stack_pos, 1);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let annual_export =
            std::env::var_os("TOTENGINE_TURN60_ANNUAL_EVIDENCE").filter(|_| schema == 84);
        if schema >= 85 || annual_export.is_some() {
            check_turn60_annual(restored, restore, schema >= 85, annual_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN59_AFTER_CIV7_ARRIVAL_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn60_annual(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_refresh: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        let start = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert_eq!(&session.game.log()[start..], "T 59 C 7 end = ended\n");
        assert_eq!((session.game.world.turn, session.cursor), (59, 8));
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        let mut expected = session.saved_move_state.clone().unwrap();
        let mut annual_only = session.game.world.clone();
        let draws = annual_only.combat_rng.draws();
        assert_eq!(annual_only.combat_rng.state(), 0x80897d58);
        let summary =
            annual_only.finish_round(&session.game.rules, None, Default::default(), false);
        assert!(summary.barbarian_arrivals.is_empty());
        assert_eq!(annual_only.combat_rng.state(), 0x7bdd86bb);
        assert_eq!(annual_only.combat_rng.draws(), draws + 1);
        let mut changes = Vec::new();
        for (slot, unit) in expected.units.iter_mut().enumerate() {
            if 0 < unit.id() && unit.id() < 0x8000_0000 {
                for offset in [10, 16] {
                    if unit.raw[offset] != 0 {
                        changes.push((slot, offset, unit.raw[offset]));
                        if stages_refresh {
                            unit.raw[offset] = 0;
                        }
                    }
                }
            }
        }
        assert_eq!(
            changes,
            [
                (6, 10, 3),
                (9, 10, 3),
                (18, 10, 3),
                (26, 10, 3),
                (30, 10, 6),
                (33, 10, 6),
                (36, 10, 3),
                (44, 10, 6),
            ]
        );
        assert_eq!(session.advance(1), 1);
        assert_eq!((session.game.world.turn, session.cursor), (60, 1));
        assert!(
            session.saved_move_state.as_ref() == Some(&expected),
            "turn-60 packed annual state differs"
        );
        assert_eq!(session.game.world.combat_rng.state(), 0xf888b692);
        assert_eq!(session.game.world.combat_rng.draws(), draws + 2);
        let view = session.view();
        assert_eq!(view.observation.seen.iter().flatten().count(), 60);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), view);
        let schema = restored.initializer().unwrap().schema();
        let entry_export =
            std::env::var_os("TOTENGINE_TURN60_CIV2_CITY_ENTRY_EVIDENCE").filter(|_| schema == 85);
        if schema >= 86 || entry_export.is_some() {
            check_turn60_civ2_city_entry(restored, restore, schema >= 86, entry_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN60_AFTER_ANNUAL_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn60_civ2_city_entry(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_entry: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for order in [
            "",
            "",
            "T 60 C 2 prod 8 0 = prod-set\n",
            "T 60 C 2 prod 11 0 = prod-set\n",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (60, 2));
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 60 C 2 move 8 58 32 = moved\n"
        );
        if !stages_entry {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        let moved = &mut expected.units[8].raw;
        moved[2] = 32;
        moved[6] = 64;
        moved[10] = 3;
        moved[13] = 7;
        expected.maps[0].tile_fields[7855] = 3;
        expected.maps[0].tile_fields[8335] = 0;
        let area = expected.map_header.surface();
        expected.maps[0].visibility[area + 1309] = 3;
        expected.maps[0].visibility[area + 1389] = 0;
        assert!(
            session.saved_move_state.as_ref() == Some(&expected),
            "turn-60 packed civ-2 city entry differs"
        );
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[8];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (58, 32, 0, 0)
        );
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let opening_export =
            std::env::var_os("TOTENGINE_TURN60_OPENING_EVIDENCE").filter(|_| schema == 86);
        if schema >= 87 || opening_export.is_some() {
            check_turn60_opening(restored, restore, schema >= 87, opening_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN60_AFTER_CIV2_ENTRY_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn60_opening(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_opening: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for order in [
            "T 60 C 2 move 23 59 37 = moved\n",
            "T 60 C 2 move 25 60 40 = moved\n",
            "T 60 C 2 move 25 60 38 = movement exhausted\n",
            "T 60 C 2 move 32 62 34 = moved\n",
            "T 60 C 2 end = ended\n",
            "",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        let view = session.view();
        assert_eq!((view.phase, view.observation.turn), (Phase::Human, 60));
        assert!(view.decision.is_none());
        assert_eq!(view.observation.seen.iter().flatten().count(), 60);
        assert_eq!(session.game.world.combat_rng.state(), 0x8ac1430d);
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        if stages_opening {
            let schema = session.initializer().unwrap().schema();
            let end_export = std::env::var_os("TOTENGINE_TURN60_END_PROBE");
            let move_export = std::env::var_os("TOTENGINE_TURN60_CIV5_APPROACH_EVIDENCE")
                .filter(|_| schema == 87);
            let stages_movement = schema >= 88;
            check_late_human_orders(
                &session,
                restore,
                true,
                stages_movement || end_export.is_some() || move_export.is_some(),
                |after_orders| {
                    if stages_movement || move_export.is_some() {
                        check_turn60_civ5_movement(
                            after_orders,
                            restore,
                            stages_movement,
                            move_export.as_deref(),
                        );
                    } else if let Some(path) = &end_export {
                        probe_turn_end_boundary(after_orders, path);
                    }
                },
            );
        }
    }

    fn check_turn60_civ5_movement(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_movement: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        end_turn_from_no_focus(&mut session);
        for order in [
            "",
            "T 60 C 5 move 0 44 32 = moved\n",
            "T 60 C 5 move 10 44 48 = moved\n",
            "T 60 C 5 move 20 33 49 = moved\n",
            "T 60 C 5 move 30 35 49 = moved\n",
            "T 60 C 5 move 35 44 44 = moved\n",
            "T 60 C 5 move 41 31 49 = moved\n",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (60, 5));
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let original = &session.game.world.units[43];
        assert_eq!((original.x, original.y, original.moves_left), (37, 47, 6));
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        let start = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 60 C 5 move 43 37 49 = moved\n"
        );
        let mover = &session.game.world.units[43];
        assert_eq!((mover.x, mover.y, mover.moves_left), (37, 49, 3));
        let area = expected.map_header.surface();
        if stages_movement {
            expected.units[43].raw[2] = 49;
            expected.units[43].raw[6] = 64;
            expected.units[43].raw[10] = 3;
            expected.units[43].raw[13] = 3;
            expected.maps[0].tile_fields[11389] = 0;
            expected.maps[0].tile_fields[11869] = 1;
            expected.maps[0].visibility[4 * area + 1898] = 0;
            expected.maps[0].visibility[4 * area + 1978] = 1;
            assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
            assert_eq!(session.game.world.combat_rng, crt);
            assert_eq!(session.view().observation, before);
        }
        let start = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 60 C 5 move 43 35 49 = moved\n"
        );
        if !stages_movement {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        expected.units[43].raw[0] = 35;
        expected.units[43].raw[10] = 9;
        expected.units[43].raw[13] = 5;
        expected.units[43].raw[28..30].copy_from_slice(&30i16.to_le_bytes());
        expected.units[30].raw[26..28].copy_from_slice(&43i16.to_le_bytes());
        expected.maps[0].tile_fields[11869] = 0;
        expected.maps[0].visibility[4 * area + 1978] = 0;
        assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(session.game.world.combat_rng.state(), 0x7ed9499c);
        assert_eq!(session.game.world.combat_rng.draws(), crt.draws() + 1);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[43];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (35, 49, 0, 0)
        );
        assert_eq!(session.game.world.units[30].stack_pos, 1);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let entry_export =
            std::env::var_os("TOTENGINE_TURN60_CIV6_CITY_ENTRY_EVIDENCE").filter(|_| schema == 88);
        if schema >= 89 || entry_export.is_some() {
            check_turn60_civ6_city_entry(restored, restore, schema >= 89, entry_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN60_AFTER_CIV5_MOVEMENT_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn60_civ6_city_entry(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_entry: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for order in [
            "T 60 C 5 end = ended\n",
            "",
            "T 60 C 6 prod 1 0 = prod-set\n",
            "T 60 C 6 move 5 23 15 = moved\n",
            "T 60 C 6 move 17 31 15 = moved\n",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (60, 6));
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 60 C 6 move 31 26 22 = moved\n"
        );
        if !stages_entry {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        let moved = &mut expected.units[31].raw;
        moved[2] = 22;
        moved[6] = 64;
        moved[7] = 12;
        moved[10] = 3;
        moved[13] = 3;
        expected.maps[0].tile_fields[4879] = 0;
        expected.maps[0].tile_fields[5359] = 3;
        let area = expected.map_header.surface();
        expected.maps[0].visibility[5 * area + 813] = 0;
        expected.maps[0].visibility[5 * area + 893] = 3;
        assert!(
            session.saved_move_state.as_ref() == Some(&expected),
            "turn-60 packed civ-6 city entry differs"
        );
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[31];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (26, 22, 0, 0)
        );
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let entry_export =
            std::env::var_os("TOTENGINE_TURN60_CIV7_CITY_ENTRY_EVIDENCE").filter(|_| schema == 89);
        if schema >= 90 || entry_export.is_some() {
            check_turn60_civ7_city_entry(restored, restore, schema >= 90, entry_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN60_AFTER_CIV6_ENTRY_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn60_civ7_city_entry(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_entry: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for order in [
            "T 60 C 6 move 40 37 9 = moved\n",
            "T 60 C 6 end = ended\n",
            "",
            "T 60 C 7 move 7 15 49 = moved\n",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (60, 7));
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 60 C 7 move 24 22 48 = moved\n"
        );
        if !stages_entry {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        let moved = &mut expected.units[24].raw;
        moved[0] = 22;
        moved[7] = 0;
        moved[10] = 3;
        moved[13] = 1;
        expected.maps[0].tile_fields[11581] = 0;
        expected.maps[0].tile_fields[11587] = 3;
        let area = expected.map_header.surface();
        expected.maps[0].visibility[6 * area + 1930] = 0;
        expected.maps[0].visibility[6 * area + 1931] = 3;
        assert!(
            session.saved_move_state.as_ref() == Some(&expected),
            "turn-60 packed civ-7 city entry differs"
        );
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[24];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (22, 48, 0, 0)
        );
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let arrival_export =
            std::env::var_os("TOTENGINE_TURN60_CIV7_ARRIVAL_EVIDENCE").filter(|_| schema == 90);
        if schema >= 91 || arrival_export.is_some() {
            check_turn60_civ7_arrival(restored, restore, schema >= 91, arrival_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN60_AFTER_CIV7_ENTRY_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn60_civ7_arrival(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_arrival: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for order in [
            "T 60 C 7 move 33 13 49 = moved\n",
            "T 60 C 7 move 42 17 49 = moved\n",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (60, 7));
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 60 C 7 move 44 13 49 = moved\n"
        );
        if !stages_arrival {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        let moved = &mut expected.units[44].raw;
        moved[0] = 13;
        moved[10] = 6;
        moved[28..30].copy_from_slice(&33i16.to_le_bytes());
        expected.units[33].raw[26..28].copy_from_slice(&44i16.to_le_bytes());
        expected.maps[0].tile_fields[11791] = 0;
        let area = expected.map_header.surface();
        expected.maps[0].visibility[6 * area + 1965] = 0;
        assert!(
            session.saved_move_state.as_ref() == Some(&expected),
            "turn-60 packed civ-7 arrival differs"
        );
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[44];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (13, 49, 0, 0)
        );
        assert_eq!(session.game.world.units[33].stack_pos, 1);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let annual_export =
            std::env::var_os("TOTENGINE_TURN61_ANNUAL_EVIDENCE").filter(|_| schema == 91);
        if schema >= 92 || annual_export.is_some() {
            check_turn61_annual(restored, restore, schema >= 92, annual_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN60_AFTER_CIV7_ARRIVAL_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn61_annual(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_refresh: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        let start = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert_eq!(&session.game.log()[start..], "T 60 C 7 end = ended\n");
        assert_eq!((session.game.world.turn, session.cursor), (60, 8));
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        let mut expected = session.saved_move_state.clone().unwrap();
        let mut annual_only = session.game.world.clone();
        let draws = annual_only.combat_rng.draws();
        assert_eq!(annual_only.combat_rng.state(), 0x7ed9499c);
        let summary =
            annual_only.finish_round(&session.game.rules, None, Default::default(), false);
        assert!(summary.barbarian_arrivals.is_empty());
        assert_eq!(annual_only.combat_rng.state(), 0x17fc31ef);
        assert_eq!(annual_only.combat_rng.draws(), draws + 1);
        let mut changes = Vec::new();
        for (slot, unit) in expected.units.iter_mut().enumerate() {
            if 0 < unit.id() && unit.id() < 0x8000_0000 {
                for offset in [10, 16] {
                    if unit.raw[offset] != 0 {
                        changes.push((slot, offset, unit.raw[offset]));
                        if stages_refresh {
                            unit.raw[offset] = 0;
                        }
                    }
                }
            }
        }
        assert_eq!(
            changes,
            [
                (6, 10, 3),
                (8, 10, 3),
                (9, 10, 3),
                (18, 10, 3),
                (24, 10, 3),
                (25, 10, 3),
                (26, 10, 3),
                (31, 10, 3),
                (33, 10, 6),
                (36, 10, 3),
                (41, 10, 6),
                (43, 10, 9),
                (44, 10, 6),
            ]
        );
        assert_eq!(session.advance(1), 1);
        assert_eq!((session.game.world.turn, session.cursor), (61, 1));
        assert!(
            session.saved_move_state.as_ref() == Some(&expected),
            "turn-61 packed annual state differs"
        );
        assert_eq!(session.game.world.combat_rng.state(), 0x4b4284f6);
        assert_eq!(session.game.world.combat_rng.draws(), draws + 2);
        let view = session.view();
        assert_eq!(view.observation.seen.iter().flatten().count(), 60);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), view);
        let schema = restored.initializer().unwrap().schema();
        let entry_export =
            std::env::var_os("TOTENGINE_TURN61_CIV2_CITY_ENTRY_EVIDENCE").filter(|_| schema == 92);
        if schema >= 93 || entry_export.is_some() {
            check_turn61_civ2_city_entry(restored, restore, schema >= 93, entry_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN61_AFTER_ANNUAL_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn61_civ2_city_entry(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_entry: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for order in [
            "",
            "",
            "T 61 C 2 prod 14 0 = prod-set\n",
            "T 61 C 2 move 23 61 37 = moved\n",
            "T 61 C 2 move 25 60 38 = moved\n",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (61, 2));
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 61 C 2 move 32 62 36 = moved\n"
        );
        if !stages_entry {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        let moved = &mut expected.units[32].raw;
        moved[2] = 36;
        moved[10] = 6;
        moved[13] = 3;
        expected.maps[0].tile_fields[8347] = 0;
        expected.maps[0].tile_fields[8827] = 3;
        let area = expected.map_header.surface();
        expected.maps[0].visibility[area + 1391] = 0;
        expected.maps[0].visibility[area + 1471] = 3;
        assert!(
            session.saved_move_state.as_ref() == Some(&expected),
            "turn-61 packed civ-2 city entry differs"
        );
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[32];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (62, 36, 0, 0)
        );
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let opening_export =
            std::env::var_os("TOTENGINE_TURN61_OPENING_EVIDENCE").filter(|_| schema == 93);
        if schema >= 94 || opening_export.is_some() {
            check_turn61_opening(restored, restore, schema >= 94, opening_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN61_AFTER_CIV2_ENTRY_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn61_opening(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_opening: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for order in ["T 61 C 2 end = ended\n", ""] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        let view = session.view();
        assert_eq!((view.phase, view.observation.turn), (Phase::Human, 61));
        assert!(view.decision.is_none());
        assert_eq!(view.observation.seen.iter().flatten().count(), 60);
        assert_eq!(session.game.world.combat_rng.state(), 0x4b4284f6);
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        if stages_opening {
            let schema = session.initializer().unwrap().schema();
            let end_export = std::env::var_os("TOTENGINE_TURN61_END_PROBE");
            let founding_export = std::env::var_os("TOTENGINE_TURN61_CIV5_FOUNDING_EVIDENCE")
                .filter(|_| schema == 94);
            let stages_founding = schema >= 95;
            let continues = stages_founding || end_export.is_some() || founding_export.is_some();
            check_late_human_orders(&session, restore, true, continues, |after_orders| {
                if stages_founding || founding_export.is_some() {
                    check_turn61_civ5_founding(
                        after_orders,
                        restore,
                        stages_founding,
                        founding_export.as_deref(),
                    );
                } else if let Some(path) = &end_export {
                    probe_turn_end_boundary(after_orders, path);
                }
            });
        }
    }

    fn check_turn61_civ5_founding(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_founding: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        end_turn_from_no_focus(&mut session);
        let start = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert!(session.game.log()[start..].is_empty());
        assert_eq!((session.game.world.turn, session.cursor), (61, 5));
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 61 C 5 found 0 = founded 19\n"
        );
        if !stages_founding {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        let world = &session.game.world;
        let founder = &world.units[0];
        assert_eq!(
            (founder.id, founder.x as i16, founder.y as i16),
            (0, -600, -600)
        );
        let city = &world.cities[19];
        assert_eq!(
            (city.owner, city.x, city.y, city.size, city.known_to),
            (5, 44, 32, 1, 0)
        );
        assert_eq!(world.city_counts[5], 5);
        expected.units[0].raw[..6].copy_from_slice(&[168, 253, 168, 253, 168, 253]);
        expected.units[0].raw[30..34].fill(0);
        expected.city_counts[5] = 5;
        let observed = session.saved_move_state.as_ref().unwrap();
        let record = &observed.cities[19];
        assert_eq!(
            (
                record.city_id(),
                record.owner(),
                record.x(),
                record.y(),
                record.size()
            ),
            (city.city_id, 5, 44, 32, 1)
        );
        assert_eq!(
            (record.flags(), record.worked(), record.build_item()),
            (city.flags, city.worked, city.building)
        );
        expected.cities.push(record.clone());
        for index in [
            7088, 7094, 7328, 7334, 7340, 7562, 7568, 7574, 7580, 7808, 7814, 7820, 8042, 8048,
            8054, 8060, 8300,
        ] {
            expected.maps[0].tile_fields[index] = 160;
        }
        for index in [
            6611, 6617, 6857, 6863, 7091, 7097, 7103, 7343, 7349, 7559, 7583, 7589, 7823, 8063,
        ] {
            expected.maps[0].tile_fields[index] &= !8;
        }
        expected.maps[0].tile_fields[7813] = 2;
        let area = expected.map_header.surface();
        for memory in expected.maps[0].visibility.chunks_exact_mut(area) {
            memory[1302] = 2;
        }
        assert_eq!(observed, &expected);
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let approach_export =
            std::env::var_os("TOTENGINE_TURN61_CIV5_APPROACH_EVIDENCE").filter(|_| schema == 95);
        if schema >= 96 || approach_export.is_some() {
            check_turn61_civ5_movement(restored, restore, schema >= 96, approach_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN61_AFTER_CIV5_FOUNDING_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn61_civ5_movement(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_arrival: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for order in [
            "T 61 C 5 move 10 44 46 = moved\n",
            "T 61 C 5 move 20 34 48 = moved\n",
            "T 61 C 5 move 20 35 47 = moved\n",
            "T 61 C 5 move 30 37 49 = moved\n",
            "T 61 C 5 move 30 39 49 = moved\n",
            "T 61 C 5 move 35 45 43 = moved\n",
            "T 61 C 5 move 41 32 48 = moved\n",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (61, 5));
        assert_eq!(session.view().observation.seen.iter().flatten().count(), 60);
        let before = session.view().observation;
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let mover = &session.game.world.units[43];
        assert_eq!((mover.x, mover.y, mover.moves_left), (35, 49, 6));
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        let start = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 61 C 5 move 43 37 49 = moved\n"
        );
        let area = expected.map_header.surface();
        if stages_arrival {
            expected.units[43].raw[0] = 37;
            expected.units[43].raw[10] = 3;
            expected.units[43].raw[13] = 1;
            expected.maps[0].tile_fields[11863] = 0;
            expected.maps[0].tile_fields[11869] = 1;
            expected.maps[0].visibility[4 * area + 1977] = 0;
            expected.maps[0].visibility[4 * area + 1978] = 1;
            assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
            assert_eq!(session.game.world.combat_rng, crt);
            assert_eq!(session.view().observation, before);
            assert_eq!(session.game.world.units[43].moves_left, 3);
        } else {
            assert_eq!(
                session.saved_move_state.as_ref().unwrap().units[43].raw[10],
                0
            );
        }
        let start = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 61 C 5 move 43 39 49 = moved\n"
        );
        if !stages_arrival {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        expected.units[43].raw[0] = 39;
        expected.units[43].raw[10] = 9;
        expected.units[43].raw[28..30].copy_from_slice(&30i16.to_le_bytes());
        expected.units[30].raw[26..28].copy_from_slice(&43i16.to_le_bytes());
        expected.maps[0].tile_fields[11869] = 0;
        expected.maps[0].visibility[4 * area + 1978] = 0;
        assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(session.game.world.combat_rng.state(), 0x589267e1);
        assert_eq!(session.game.world.combat_rng.draws(), crt.draws() + 1);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[43];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (39, 49, 0, 0)
        );
        assert_eq!(session.game.world.units[30].stack_pos, 1);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let west_export =
            std::env::var_os("TOTENGINE_TURN61_CIV7_WEST_EVIDENCE").filter(|_| schema == 96);
        if schema >= 97 || west_export.is_some() {
            check_turn61_civ7_west(restored, restore, schema >= 97, west_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN61_AFTER_CIV5_ARRIVAL_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn61_civ7_west(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_west: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for order in [
            "T 61 C 5 end = ended\n",
            "",
            "T 61 C 6 research 49 = research-set\n",
            "T 61 C 6 prod 13 5 = prod-set\n",
            "T 61 C 6 move 5 21 15 = moved\n",
            "T 61 C 6 move 17 29 15 = moved\n",
            "T 61 C 6 move 31 26 20 = moved\n",
            "T 61 C 6 move 40 38 10 = moved\n",
            "T 61 C 6 end = ended\n",
            "",
            "T 61 C 7 prod 16 15 = prod-set\n",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (61, 7));
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        assert_eq!(crt.state(), 0x589267e1);
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        if !stages_west {
            assert_eq!(
                &session.game.log()[start..],
                "T 61 C 7 move 7 13 49 = moved\n"
            );
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        assert_eq!(
            &session.game.log()[start..],
            "T 61 C 7 move 7 13 49 = rejected westward_move_refused\n"
        );
        expected.units[7].raw[10] = 3;
        expected.units[7].raw[16] = 1;
        expected.units[7].raw[17] = 255;
        assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[7];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.orders),
            (15, 49, 0, 255)
        );
        assert_eq!(session.game.world.units[44].stack_pos, 0);
        assert_eq!(session.game.world.units[33].stack_pos, 1);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let east_export =
            std::env::var_os("TOTENGINE_TURN61_CIV7_EAST_EVIDENCE").filter(|_| schema == 97);
        if schema >= 98 || east_export.is_some() {
            check_turn61_civ7_east(restored, restore, schema >= 98, east_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN61_AFTER_CIV7_WEST_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn61_civ7_east(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_east: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        assert_eq!((session.game.world.turn, session.cursor), (61, 7));
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        assert_eq!(crt.state(), 0x589267e1);
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 61 C 7 move 33 15 49 = moved\n"
        );
        if !stages_east {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        expected.units[33].raw[0] = 15;
        expected.units[33].raw[10] = 6;
        expected.units[33].raw[13] = 1;
        expected.units[33].raw[26..28].fill(255);
        expected.units[33].raw[28..30].copy_from_slice(&7i16.to_le_bytes());
        expected.units[44].raw[28..30].fill(255);
        expected.units[7].raw[26..28].copy_from_slice(&33i16.to_le_bytes());
        assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[33];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (15, 49, 0, 0)
        );
        assert_eq!(session.game.world.units[44].stack_pos, 0);
        assert_eq!(session.game.world.units[7].stack_pos, 1);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let followon_export =
            std::env::var_os("TOTENGINE_TURN61_CIV7_FOLLOWON_EVIDENCE").filter(|_| schema == 98);
        if schema >= 99 || followon_export.is_some() {
            check_turn61_civ7_followon(restored, restore, schema >= 99, followon_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN61_AFTER_CIV7_EAST_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn61_civ7_followon(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_followon: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        let start = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 61 C 7 move 42 19 49 = moved\n"
        );
        assert!(session.saved_move_state.is_some());
        assert_eq!((session.game.world.turn, session.cursor), (61, 7));
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        assert_eq!(crt.state(), 0x589267e1);
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        if !stages_followon {
            assert_eq!(
                &session.game.log()[start..],
                "T 61 C 7 move 44 15 49 = moved\n"
            );
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        assert_eq!(
            &session.game.log()[start..],
            "T 61 C 7 move 44 15 49 = rejected eastward_move_refused\n"
        );
        expected.units[44].raw[10] = 6;
        expected.units[44].raw[16] = 1;
        assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[44];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.orders),
            (13, 49, 0, 255)
        );
        assert_eq!(session.game.world.units[33].stack_pos, 0);
        assert_eq!(session.game.world.units[7].stack_pos, 1);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let annual_export =
            std::env::var_os("TOTENGINE_TURN62_ANNUAL_EVIDENCE").filter(|_| schema == 99);
        if schema >= 100 || annual_export.is_some() {
            check_turn62_annual(restored, restore, schema >= 100, annual_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN61_AFTER_CIV7_FOLLOWON_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn62_annual(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_refresh: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        let start = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert_eq!(&session.game.log()[start..], "T 61 C 7 end = ended\n");
        assert_eq!((session.game.world.turn, session.cursor), (61, 8));
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        let mut expected = session.saved_move_state.clone().unwrap();
        let mut annual_only = session.game.world.clone();
        let draws = annual_only.combat_rng.draws();
        assert_eq!(annual_only.combat_rng.state(), 0x589267e1);
        let summary =
            annual_only.finish_round(&session.game.rules, None, Default::default(), false);
        assert!(summary.barbarian_arrivals.is_empty());
        assert_eq!(annual_only.combat_rng.state(), 0x11aa2b20);
        assert_eq!(annual_only.combat_rng.draws(), draws + 1);
        let mut changes = Vec::new();
        for (slot, unit) in expected.units.iter_mut().enumerate() {
            if 0 < unit.id() && unit.id() < 0x8000_0000 {
                for offset in [10, 16] {
                    if unit.raw[offset] != 0 {
                        changes.push((slot, offset, unit.raw[offset]));
                        if stages_refresh {
                            unit.raw[offset] = 0;
                        }
                    }
                }
            }
        }
        assert_eq!(
            changes,
            [
                (6, 10, 3),
                (7, 10, 3),
                (7, 16, 1),
                (9, 10, 3),
                (18, 10, 3),
                (25, 10, 9),
                (26, 10, 3),
                (30, 10, 3),
                (32, 10, 6),
                (33, 10, 6),
                (36, 10, 3),
                (43, 10, 9),
                (44, 10, 6),
                (44, 16, 1),
            ]
        );
        assert_eq!(session.advance(1), 1);
        assert_eq!((session.game.world.turn, session.cursor), (62, 1));
        assert!(
            session.saved_move_state.as_ref() == Some(&expected),
            "turn-62 packed annual state differs"
        );
        assert_eq!(session.game.world.combat_rng.state(), 0x7ffc9d63);
        assert_eq!(session.game.world.combat_rng.draws(), draws + 2);
        let view = session.view();
        assert_eq!(view.observation.seen.iter().flatten().count(), 60);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), view);
        let schema = restored.initializer().unwrap().schema();
        let arrival_export =
            std::env::var_os("TOTENGINE_TURN62_CIV2_ARRIVAL_EVIDENCE").filter(|_| schema == 100);
        if schema >= 101 || arrival_export.is_some() {
            check_turn62_civ2_arrival(restored, restore, schema >= 101, arrival_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN62_AFTER_ANNUAL_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn62_civ2_arrival(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_arrival: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for order in [
            "",
            "",
            "T 62 C 2 research 43 = research-set\n",
            "T 62 C 2 prod 17 15 = prod-set\n",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (62, 2));
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        assert_eq!(crt.state(), 0x7ffc9d63);
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 62 C 2 move 23 60 38 = moved\n"
        );
        if !stages_arrival {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        expected.units[23].raw[0] = 60;
        expected.units[23].raw[2] = 38;
        expected.units[23].raw[6] = 64;
        expected.units[23].raw[10] = 9;
        expected.units[23].raw[13] = 4;
        expected.units[23].raw[28..30].copy_from_slice(&25i16.to_le_bytes());
        expected.units[25].raw[26..28].copy_from_slice(&23i16.to_le_bytes());
        expected.maps[0].tile_fields[9061] = 0;
        let area = expected.map_header.surface();
        expected.maps[0].visibility[area + 1510] = 0;
        assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[23];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (60, 38, 0, 0)
        );
        assert_eq!(session.game.world.units[25].stack_pos, 1);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let opening_export =
            std::env::var_os("TOTENGINE_TURN62_OPENING_EVIDENCE").filter(|_| schema == 101);
        if schema >= 102 || opening_export.is_some() {
            check_turn62_opening(restored, restore, schema >= 102, opening_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN62_AFTER_CIV2_ARRIVAL_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn62_opening(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_opening: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for order in [
            "T 62 C 2 move 25 60 40 = moved\n",
            "T 62 C 2 end = ended\n",
            "",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        let view = session.view();
        assert_eq!((view.phase, view.observation.turn), (Phase::Human, 62));
        assert!(view.decision.is_none());
        assert_eq!(view.observation.seen.iter().flatten().count(), 60);
        assert_eq!(session.game.world.combat_rng.state(), 0x7ffc9d63);
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        if stages_opening {
            let schema = session.initializer().unwrap().schema();
            let end_export = std::env::var_os("TOTENGINE_TURN62_END_PROBE");
            let move_export = std::env::var_os("TOTENGINE_TURN62_CIV5_APPROACH_EVIDENCE")
                .filter(|_| schema == 102);
            let stages_arrival = schema >= 103;
            let continues = stages_arrival || end_export.is_some() || move_export.is_some();
            check_late_human_orders(&session, restore, true, continues, |after_orders| {
                if stages_arrival || move_export.is_some() {
                    check_turn62_civ5_movement(
                        after_orders,
                        restore,
                        stages_arrival,
                        move_export.as_deref(),
                    );
                } else if let Some(path) = &end_export {
                    probe_turn_end_boundary(after_orders, path);
                }
            });
        }
    }

    fn check_turn62_civ5_movement(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_arrival: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        end_turn_from_no_focus(&mut session);
        for order in [
            "",
            "T 62 C 5 prod 6 0 = prod-set\n",
            "T 62 C 5 move 10 44 44 = moved\n",
            "T 62 C 5 move 20 36 46 = moved\n",
            "T 62 C 5 move 20 37 45 = moved\n",
            "T 62 C 5 move 30 41 49 = moved\n",
            "T 62 C 5 move 30 42 48 = moved\n",
            "T 62 C 5 move 35 46 42 = moved\n",
            "T 62 C 5 move 41 33 47 = moved\n",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (62, 5));
        assert_eq!(session.view().observation.seen.iter().flatten().count(), 60);
        let before = session.view().observation;
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let mover = &session.game.world.units[43];
        assert_eq!((mover.x, mover.y, mover.moves_left), (39, 49, 6));
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        let start = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 62 C 5 move 43 41 49 = moved\n"
        );
        let area = expected.map_header.surface();
        if stages_arrival {
            expected.units[43].raw[0] = 41;
            expected.units[43].raw[10] = 3;
            expected.maps[0].tile_fields[11875] = 0;
            expected.maps[0].tile_fields[11881] = 1;
            expected.maps[0].visibility[4 * area + 1979] = 0;
            expected.maps[0].visibility[4 * area + 1980] = 1;
            assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
            assert_eq!(session.game.world.combat_rng, crt);
            assert_eq!(session.view().observation, before);
            assert_eq!(session.game.world.units[43].moves_left, 3);
        } else {
            assert_eq!(
                session.saved_move_state.as_ref().unwrap().units[43].raw[10],
                0
            );
        }
        let start = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 62 C 5 move 43 42 48 = moved\n"
        );
        if !stages_arrival {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        expected.units[43].raw[0] = 42;
        expected.units[43].raw[2] = 48;
        expected.units[43].raw[10] = 6;
        expected.units[43].raw[13] = 0;
        expected.units[43].raw[28..30].copy_from_slice(&30i16.to_le_bytes());
        expected.units[30].raw[26..28].copy_from_slice(&43i16.to_le_bytes());
        expected.maps[0].tile_fields[11881] = 0;
        expected.maps[0].visibility[4 * area + 1980] = 0;
        assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[43];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (42, 48, 0, 0)
        );
        assert_eq!(session.game.world.units[30].stack_pos, 1);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let west_export =
            std::env::var_os("TOTENGINE_TURN62_CIV7_WEST_EVIDENCE").filter(|_| schema == 103);
        if schema >= 104 || west_export.is_some() {
            check_turn62_civ7_west(restored, restore, schema >= 104, west_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN62_AFTER_CIV5_ARRIVAL_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn62_civ7_west(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_west: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for order in [
            "T 62 C 5 end = ended\n",
            "",
            "T 62 C 6 move 5 21 13 = moved\n",
            "T 62 C 6 move 17 27 15 = moved\n",
            "T 62 C 6 move 31 25 19 = moved\n",
            "T 62 C 6 move 40 38 12 = moved\n",
            "T 62 C 6 end = ended\n",
            "",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (62, 7));
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        assert_eq!(crt.state(), 0x7ffc9d63);
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 62 C 7 move 7 13 49 = moved\n"
        );
        if !stages_west {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        expected.units[7].raw[0] = 13;
        expected.units[7].raw[10] = 6;
        expected.units[7].raw[26..28].fill(255);
        expected.units[7].raw[28..30].copy_from_slice(&44i16.to_le_bytes());
        expected.units[33].raw[28..30].fill(255);
        expected.units[44].raw[26..28].copy_from_slice(&7i16.to_le_bytes());
        assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[7];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (13, 49, 0, 0)
        );
        assert_eq!(session.game.world.units[33].stack_pos, 0);
        assert_eq!(session.game.world.units[44].stack_pos, 1);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let followon_export =
            std::env::var_os("TOTENGINE_TURN62_CIV7_FOLLOWON_EVIDENCE").filter(|_| schema == 104);
        if schema >= 105 || followon_export.is_some() {
            check_turn62_civ7_followon(
                restored,
                restore,
                schema >= 105,
                followon_export.as_deref(),
            );
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN62_AFTER_CIV7_WEST_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn62_civ7_followon(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_followon: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        assert_eq!((session.game.world.turn, session.cursor), (62, 7));
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        assert_eq!(crt.state(), 0x7ffc9d63);
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        if !stages_followon {
            assert_eq!(
                &session.game.log()[start..],
                "T 62 C 7 move 33 13 49 = moved\n"
            );
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        assert_eq!(
            &session.game.log()[start..],
            "T 62 C 7 move 33 13 49 = rejected westward_move_refused\n"
        );
        expected.units[33].raw[10] = 3;
        expected.units[33].raw[16] = 1;
        assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[33];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.orders),
            (15, 49, 0, 255)
        );
        assert_eq!(session.game.world.units[7].stack_pos, 0);
        assert_eq!(session.game.world.units[44].stack_pos, 1);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let east_export =
            std::env::var_os("TOTENGINE_TURN62_CIV7_EAST_EVIDENCE").filter(|_| schema == 105);
        if schema >= 106 || east_export.is_some() {
            check_turn62_civ7_east(restored, restore, schema >= 106, east_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN62_AFTER_CIV7_FOLLOWON_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn62_civ7_east(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_east: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        let start = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 62 C 7 move 42 17 49 = moved\n"
        );
        assert!(session.saved_move_state.is_some());
        assert_eq!((session.game.world.turn, session.cursor), (62, 7));
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        assert_eq!(crt.state(), 0x7ffc9d63);
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 62 C 7 move 44 15 49 = moved\n"
        );
        if !stages_east {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        expected.units[44].raw[0] = 15;
        expected.units[44].raw[10] = 6;
        expected.units[44].raw[26..28].fill(255);
        expected.units[44].raw[28..30].copy_from_slice(&33i16.to_le_bytes());
        expected.units[7].raw[28..30].fill(255);
        expected.units[33].raw[26..28].copy_from_slice(&44i16.to_le_bytes());
        assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[44];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (15, 49, 0, 0)
        );
        assert_eq!(session.game.world.units[7].stack_pos, 0);
        assert_eq!(session.game.world.units[33].stack_pos, 1);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let annual_export =
            std::env::var_os("TOTENGINE_TURN63_ANNUAL_EVIDENCE").filter(|_| schema == 106);
        if schema >= 107 || annual_export.is_some() {
            check_turn63_annual(restored, restore, schema >= 107, annual_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN62_AFTER_CIV7_EAST_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn63_annual(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_refresh: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        let start = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert_eq!(&session.game.log()[start..], "T 62 C 7 end = ended\n");
        assert_eq!((session.game.world.turn, session.cursor), (62, 8));
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        let mut expected = session.saved_move_state.clone().unwrap();
        let mut annual_only = session.game.world.clone();
        let draws = annual_only.combat_rng.draws();
        assert_eq!(annual_only.combat_rng.state(), 0x7ffc9d63);
        let summary =
            annual_only.finish_round(&session.game.rules, None, Default::default(), false);
        assert!(summary.barbarian_arrivals.is_empty());
        assert_eq!(annual_only.combat_rng.state(), 0x866d4ef5);
        assert_eq!(annual_only.combat_rng.draws(), draws + 2);
        let mut changes = Vec::new();
        for (slot, unit) in expected.units.iter_mut().enumerate() {
            if 0 < unit.id() && unit.id() < 0x8000_0000 {
                for offset in [10, 16] {
                    if unit.raw[offset] != 0 {
                        changes.push((slot, offset, unit.raw[offset]));
                        if stages_refresh {
                            unit.raw[offset] = 0;
                        }
                    }
                }
            }
        }
        assert_eq!(
            changes,
            [
                (6, 10, 3),
                (7, 10, 6),
                (9, 10, 3),
                (18, 10, 3),
                (23, 10, 9),
                (25, 10, 6),
                (26, 10, 3),
                (30, 10, 3),
                (33, 10, 3),
                (33, 16, 1),
                (36, 10, 3),
                (43, 10, 6),
                (44, 10, 6),
            ]
        );
        assert_eq!(session.advance(1), 1);
        assert_eq!((session.game.world.turn, session.cursor), (63, 1));
        assert!(
            session.saved_move_state.as_ref() == Some(&expected),
            "turn-63 packed annual state differs"
        );
        assert_eq!(session.game.world.combat_rng.state(), 0x62b6c5e4);
        assert_eq!(session.game.world.combat_rng.draws(), draws + 3);
        let view = session.view();
        assert_eq!(view.observation.seen.iter().flatten().count(), 60);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), view);
        let schema = restored.initializer().unwrap().schema();
        let arrival_export =
            std::env::var_os("TOTENGINE_TURN63_CIV2_ARRIVAL_EVIDENCE").filter(|_| schema == 107);
        if schema >= 108 || arrival_export.is_some() {
            check_turn63_civ2_arrival(restored, restore, schema >= 108, arrival_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN63_AFTER_ANNUAL_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn63_civ2_arrival(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_arrival: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for order in ["", ""] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (63, 2));
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        assert_eq!(crt.state(), 0x62b6c5e4);
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 63 C 2 move 23 60 40 = moved\n"
        );
        if !stages_arrival {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        expected.units[23].raw[2] = 40;
        expected.units[23].raw[10] = 6;
        expected.units[23].raw[13] = 3;
        expected.units[23].raw[28..30].copy_from_slice(&25i16.to_le_bytes());
        expected.units[25].raw[26..28].copy_from_slice(&23i16.to_le_bytes());
        expected.maps[0].tile_fields[9301] = 0;
        let area = expected.map_header.surface();
        expected.maps[0].visibility[area + 1550] = 0;
        assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[23];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (60, 40, 0, 0)
        );
        assert_eq!(session.game.world.units[25].stack_pos, 1);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let opening_export =
            std::env::var_os("TOTENGINE_TURN63_OPENING_EVIDENCE").filter(|_| schema == 108);
        if schema >= 109 || opening_export.is_some() {
            check_turn63_opening(restored, restore, schema >= 109, opening_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN63_AFTER_CIV2_ARRIVAL_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn63_opening(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_opening: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for order in [
            "T 63 C 2 move 25 60 42 = moved\n",
            "T 63 C 2 move 25 60 44 = moved\n",
            "T 63 C 2 end = ended\n",
            "",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        let view = session.view();
        assert_eq!((view.phase, view.observation.turn), (Phase::Human, 63));
        assert!(view.decision.is_none());
        assert_eq!(view.observation.seen.iter().flatten().count(), 60);
        assert_eq!(session.game.world.combat_rng.state(), 0x62b6c5e4);
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        if stages_opening {
            let schema = session.initializer().unwrap().schema();
            let end_export = std::env::var_os("TOTENGINE_TURN63_END_PROBE");
            let move_export = std::env::var_os("TOTENGINE_TURN63_CIV5_APPROACH_EVIDENCE")
                .filter(|_| schema == 109);
            let stages_arrival = schema >= 110;
            let continues = stages_arrival || end_export.is_some() || move_export.is_some();
            check_late_human_orders(&session, restore, true, continues, |after_orders| {
                if stages_arrival || move_export.is_some() {
                    check_turn63_civ5_movement(
                        after_orders,
                        restore,
                        stages_arrival,
                        move_export.as_deref(),
                    );
                } else if let Some(path) = &end_export {
                    probe_turn_end_boundary(after_orders, path);
                }
            });
        }
    }

    fn check_turn63_civ5_movement(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_arrival: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        end_turn_from_no_focus(&mut session);
        for order in [
            "",
            "T 63 C 5 move 10 45 43 = moved\n",
            "T 63 C 5 move 20 38 44 = moved\n",
            "T 63 C 5 move 20 39 43 = moved\n",
            "T 63 C 5 move 30 44 48 = moved\n",
            "T 63 C 5 move 30 44 46 = moved\n",
            "T 63 C 5 move 35 47 41 = moved\n",
            "T 63 C 5 move 41 34 46 = moved\n",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (63, 5));
        assert_eq!(session.view().observation.seen.iter().flatten().count(), 60);
        let before = session.view().observation;
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let mover = &session.game.world.units[43];
        assert_eq!((mover.x, mover.y, mover.moves_left), (42, 48, 6));
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        let start = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 63 C 5 move 43 44 48 = moved\n"
        );
        let area = expected.map_header.surface();
        if stages_arrival {
            expected.units[43].raw[0] = 44;
            expected.units[43].raw[10] = 3;
            expected.units[43].raw[13] = 1;
            expected.maps[0].tile_fields[11647] = 0;
            expected.maps[0].tile_fields[11653] = 1;
            expected.maps[0].visibility[4 * area + 1941] = 0;
            expected.maps[0].visibility[4 * area + 1942] = 1;
            assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
            assert_eq!(session.game.world.combat_rng, crt);
            assert_eq!(session.view().observation, before);
            assert_eq!(session.game.world.units[43].moves_left, 3);
        } else {
            assert_eq!(
                session.saved_move_state.as_ref().unwrap().units[43].raw[10],
                0
            );
        }
        let start = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 63 C 5 move 43 44 46 = moved\n"
        );
        if !stages_arrival {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        expected.units[43].raw[2] = 46;
        expected.units[43].raw[10] = 6;
        expected.units[43].raw[13] = 7;
        expected.units[43].raw[28..30].copy_from_slice(&30i16.to_le_bytes());
        expected.units[30].raw[26..28].copy_from_slice(&43i16.to_le_bytes());
        expected.maps[0].tile_fields[11653] = 0;
        expected.maps[0].visibility[4 * area + 1942] = 0;
        assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[43];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (44, 46, 0, 0)
        );
        assert_eq!(session.game.world.units[30].stack_pos, 1);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let entry_export =
            std::env::var_os("TOTENGINE_TURN63_CIV6_ENTRY_EVIDENCE").filter(|_| schema == 110);
        if schema >= 111 || entry_export.is_some() {
            check_turn63_civ6_entry(restored, restore, schema >= 111, entry_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN63_AFTER_CIV5_ARRIVAL_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn63_civ6_entry(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_entry: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for order in ["T 63 C 5 end = ended\n", ""] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (63, 6));
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        assert_eq!(crt.state(), 0x62b6c5e4);
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 63 C 6 move 5 21 11 = moved\n"
        );
        if !stages_entry {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        expected.units[5].raw[2] = 11;
        expected.units[5].raw[6] = 64;
        expected.units[5].raw[7] = 0;
        expected.units[5].raw[10] = 3;
        expected.units[5].raw[13] = 7;
        expected.maps[0].tile_fields[2701] = 3;
        expected.maps[0].tile_fields[3181] = 0;
        let area = expected.map_header.surface();
        expected.maps[0].visibility[5 * area + 450] = 3;
        expected.maps[0].visibility[5 * area + 530] = 0;
        assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[5];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (21, 11, 0, 0)
        );
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let founding_export =
            std::env::var_os("TOTENGINE_TURN63_CIV6_FOUNDING_EVIDENCE").filter(|_| schema == 111);
        if schema >= 112 || founding_export.is_some() {
            check_turn63_civ6_founding(
                restored,
                restore,
                schema >= 112,
                founding_export.as_deref(),
            );
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN63_AFTER_CIV6_ENTRY_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn63_civ6_founding(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_founding: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for order in [
            "T 63 C 6 move 17 29 15 = moved\n",
            "T 63 C 6 move 31 26 18 = moved\n",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (63, 6));
        let before = session.view().observation;
        assert_eq!(before.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let start = session.game.log().len();
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 63 C 6 found 40 = founded 20\n"
        );
        if !stages_founding {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        let world = &session.game.world;
        let founder = &world.units[40];
        assert_eq!(
            (founder.id, founder.x as i16, founder.y as i16),
            (0, -700, -700)
        );
        let city = &world.cities[20];
        assert_eq!(
            (city.owner, city.x, city.y, city.size, city.known_to),
            (6, 38, 12, 1, 0)
        );
        assert_eq!(world.city_counts[6], 6);
        expected.units[40].raw[..6].copy_from_slice(&[68, 253, 68, 253, 68, 253]);
        expected.units[40].raw[30..34].fill(0);
        expected.city_counts[6] = 6;
        let observed = session.saved_move_state.as_ref().unwrap();
        let record = &observed.cities[20];
        assert_eq!(
            (
                record.city_id(),
                record.owner(),
                record.x(),
                record.y(),
                record.size()
            ),
            (city.city_id, 6, 38, 12, 1)
        );
        assert_eq!(
            (record.flags(), record.worked(), record.build_item()),
            (city.flags, city.worked, city.building)
        );
        expected.cities.push(record.clone());
        for (index, value) in [
            (2270, 192),
            (2276, 192),
            (2510, 192),
            (2516, 192),
            (2519, 102),
            (2522, 192),
            (2531, 102),
            (2744, 192),
            (2750, 192),
            (2756, 192),
            (2762, 192),
            (2990, 192),
            (2995, 2),
            (2996, 192),
            (2999, 102),
            (3002, 192),
            (3005, 101),
            (3224, 192),
            (3227, 100),
            (3230, 192),
            (3236, 192),
            (3242, 192),
            (3470, 192),
            (3473, 245),
            (3476, 192),
            (3482, 192),
            (3485, 246),
            (3707, 244),
            (3710, 192),
            (3713, 246),
            (3716, 192),
            (3719, 247),
            (3725, 246),
            (3953, 101),
            (3959, 103),
            (4193, 246),
            (4199, 103),
        ] {
            expected.maps[0].tile_fields[index] = value;
        }
        let area = expected.map_header.surface();
        for memory in expected.maps[0].visibility.chunks_exact_mut(area) {
            memory[499] = 2;
        }
        assert_eq!(observed, &expected);
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let annual_export =
            std::env::var_os("TOTENGINE_TURN64_ANNUAL_EVIDENCE").filter(|_| schema == 112);
        if schema >= 113 || annual_export.is_some() {
            check_turn64_annual_boundary(
                restored,
                restore,
                schema >= 113,
                annual_export.as_deref(),
            );
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN63_AFTER_CIV6_FOUNDING_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn64_annual_boundary(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_landing: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for order in [
            "T 63 C 6 end = ended\n",
            "",
            "T 63 C 7 prod 2 15 = prod-set\n",
            "T 63 C 7 move 7 11 49 = moved\n",
            "T 63 C 7 move 33 13 49 = moved\n",
            "T 63 C 7 move 39 14 42 = moved\n",
            "T 63 C 7 move 39 14 44 = movement exhausted\n",
            "T 63 C 7 move 42 19 49 = moved\n",
            "T 63 C 7 move 44 17 49 = moved\n",
            "T 63 C 7 end = ended\n",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (63, 8));
        assert_eq!(session.view().observation.seen.iter().flatten().count(), 60);
        let mut expected = session.saved_move_state.clone().unwrap();
        let before = export.map(|_| turn51_boundary_json(&session));
        let mut annual_only = session.game.world.clone();
        let draws = annual_only.combat_rng.draws();
        let summary =
            annual_only.finish_round(&session.game.rules, None, Default::default(), false);
        let arrivals: Vec<_> = summary
            .barbarian_arrivals
            .iter()
            .map(|&slot| {
                let unit = &annual_only.units[slot];
                [
                    slot as u32,
                    unit.id,
                    u32::from(unit.type_id),
                    u32::from(unit.x),
                    u32::from(unit.y),
                    u32::from(unit.orders),
                    u32::from(unit.home),
                    u32::from(unit.owner),
                    u32::from(unit.veteran),
                    u32::from(unit.stack_pos),
                ]
            })
            .collect();
        assert_eq!(session.advance(1), 1);
        assert_eq!((session.game.world.turn, session.cursor), (64, 1));
        let world = &session.game.world;
        if let Some((path, before)) = export.zip(before) {
            std::fs::write(
                path,
                format!(
                    concat!(
                        "{{\"before\":{},\"engine\":{{\"annual_draws\":{},\"annual_crt\":{},",
                        "\"arrivals\":{:?},\"unit_extent\":{},\"full_draws\":{},\"full_crt\":{},",
                        "\"saved_projection\":{},\"explored_tiles\":{}}}}}"
                    ),
                    before,
                    annual_only.combat_rng.draws() - draws,
                    annual_only.combat_rng.state(),
                    arrivals,
                    annual_only.units.len(),
                    world.combat_rng.draws() - draws,
                    world.combat_rng.state(),
                    session.saved_move_state.is_some(),
                    session.view().observation.seen.iter().flatten().count(),
                ),
            )
            .unwrap();
        }
        assert_eq!(annual_only.combat_rng.draws() - draws, 4);
        assert_eq!(annual_only.combat_rng.state(), 0x6d69450b);
        assert_eq!(world.combat_rng.draws() - draws, 5);
        assert_eq!(world.combat_rng.state(), 0x7d62bba2);
        assert_eq!(summary.barbarian_arrivals, [40, 45, 46]);
        if !stages_landing {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }

        for unit in &mut expected.units {
            if 0 < unit.id() && unit.id() < 0x8000_0000 {
                unit.raw[10] = 0;
                unit.raw[16] = 0;
            }
        }
        expected.units[40].raw = [
            9, 0, 9, 0, 0, 0, 0, 0, 46, 0, 0, 0, 0, 255, 88, 0, 0, 3, 255, 0, 255, 255, 255, 255,
            255, 255, 45, 0, 255, 255, 74, 0, 0, 0, 2, 0, 2, 0, 0, 0,
        ];
        expected.units.push(tot_kit::UnitRecord {
            raw: [
                9, 0, 9, 0, 0, 0, 0, 0, 4, 0, 0, 1, 0, 255, 88, 0, 0, 3, 255, 0, 255, 255, 255,
                255, 255, 255, 46, 0, 40, 0, 75, 0, 0, 0, 2, 0, 2, 0, 0, 0,
            ],
        });
        expected.units.push(tot_kit::UnitRecord {
            raw: [
                9, 0, 9, 0, 0, 0, 0, 32, 32, 0, 0, 1, 0, 255, 88, 0, 0, 255, 255, 0, 255, 255, 255,
                255, 255, 255, 255, 255, 45, 0, 76, 0, 0, 0, 2, 0, 2, 0, 0, 0,
            ],
        });
        for (index, value) in [
            (1708, 1),
            (1948, 1),
            (1954, 1),
            (2182, 1),
            (2185, 1),
            (2188, 1),
            (2189, 0),
            (2194, 1),
            (2428, 1),
            (2434, 1),
            (2668, 1),
        ] {
            expected.maps[0].tile_fields[index] = value;
        }
        assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(session.view().observation.seen.iter().flatten().count(), 60);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let opening_export =
            std::env::var_os("TOTENGINE_TURN64_OPENING_EVIDENCE").filter(|_| schema == 113);
        if schema >= 114 || opening_export.is_some() {
            check_turn64_opening(restored, restore, schema >= 114, opening_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN64_AFTER_ANNUAL_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn64_opening(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_opening: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for order in [
            "",
            "",
            "T 64 C 2 move 23 60 42 = moved\n",
            "T 64 C 2 move 25 60 46 = moved\n",
            "T 64 C 2 end = ended\n",
            "",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        let view = session.view();
        assert_eq!((view.phase, view.observation.turn), (Phase::Human, 64));
        assert!(view.decision.is_none());
        assert_eq!(view.observation.seen.iter().flatten().count(), 60);
        assert_eq!(session.game.world.combat_rng.state(), 0x7d62bba2);
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        if stages_opening {
            let schema = session.initializer().unwrap().schema();
            let end_export = std::env::var_os("TOTENGINE_TURN64_END_PROBE");
            let move_export = std::env::var_os("TOTENGINE_TURN64_CIV5_APPROACH_EVIDENCE")
                .filter(|_| schema == 114);
            let stages_exhaustion = schema >= 115;
            let continues = stages_exhaustion || end_export.is_some() || move_export.is_some();
            check_late_human_orders(&session, restore, true, continues, |after_orders| {
                if stages_exhaustion || move_export.is_some() {
                    check_turn64_civ5_movement(
                        after_orders,
                        restore,
                        stages_exhaustion,
                        move_export.as_deref(),
                    );
                } else if let Some(path) = &end_export {
                    probe_turn_end_boundary(after_orders, path);
                }
            });
        }
    }

    fn check_turn64_civ5_movement(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_exhaustion: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        end_turn_from_no_focus(&mut session);
        for order in [
            "",
            "T 64 C 5 move 10 46 42 = moved\n",
            "T 64 C 5 move 20 40 42 = moved\n",
            "T 64 C 5 move 30 44 44 = moved\n",
            "T 64 C 5 move 30 45 43 = moved\n",
            "T 64 C 5 move 35 47 39 = moved\n",
            "T 64 C 5 move 41 35 45 = moved\n",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (64, 5));
        assert_eq!(session.view().observation.seen.iter().flatten().count(), 60);
        let before = session.view().observation;
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let mover = &session.game.world.units[43];
        assert_eq!((mover.x, mover.y, mover.moves_left), (44, 46, 6));
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        let start = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 64 C 5 move 43 44 44 = moved\n"
        );
        let area = expected.map_header.surface();
        if stages_exhaustion {
            expected.units[43].raw[2] = 44;
            expected.units[43].raw[10] = 3;
            expected.maps[0].tile_fields[11173] = 0;
            expected.maps[0].tile_fields[10693] = 1;
            expected.maps[0].visibility[4 * area + 1862] = 0;
            expected.maps[0].visibility[4 * area + 1782] = 1;
            assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
            assert_eq!(session.game.world.combat_rng, crt);
            assert_eq!(session.view().observation, before);
            assert_eq!(session.game.world.units[43].moves_left, 3);
        } else {
            assert_eq!(
                session.saved_move_state.as_ref().unwrap().units[43].raw[10],
                0
            );
        }
        let start = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        if !stages_exhaustion {
            assert_eq!(
                &session.game.log()[start..],
                "T 64 C 5 move 43 45 43 = moved\n"
            );
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        assert_eq!(
            &session.game.log()[start..],
            "T 64 C 5 move 43 45 43 = movement exhausted\n"
        );
        expected.units[43].raw[10] = 6;
        assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(session.game.world.combat_rng.state(), 0xf4bb73dd);
        assert_eq!(session.game.world.combat_rng.draws(), crt.draws() + 1);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[43];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (44, 44, 0, 0)
        );
        assert_eq!(session.game.world.units[30].stack_pos, 0);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(restored.view(), session.view());
        let schema = restored.initializer().unwrap().schema();
        let annual_export =
            std::env::var_os("TOTENGINE_TURN65_ANNUAL_EVIDENCE").filter(|_| schema == 115);
        if schema >= 116 || annual_export.is_some() {
            check_turn65_annual(restored, restore, schema >= 116, annual_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN64_AFTER_CIV5_MOVEMENT_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn65_annual(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_refresh: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for order in [
            "T 64 C 5 end = ended\n",
            "",
            "T 64 C 6 prod 4 0 = prod-set\n",
            "T 64 C 6 prod 18 5 = prod-set\n",
            "T 64 C 6 move 17 30 14 = moved\n",
            "T 64 C 6 move 31 27 17 = moved\n",
            "T 64 C 6 move 1 27 15 = moved\n",
            "T 64 C 6 end = ended\n",
            "",
            "T 64 C 7 move 7 9 49 = moved\n",
            "T 64 C 7 move 33 11 49 = moved\n",
            "T 64 C 7 move 39 14 44 = moved\n",
            "T 64 C 7 move 42 21 49 = moved\n",
            "T 64 C 7 move 44 19 49 = moved\n",
            "T 64 C 7 end = ended\n",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (64, 8));
        assert_eq!(session.view().observation.seen.iter().flatten().count(), 60);
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        let mut expected = session.saved_move_state.clone().unwrap();
        let mut annual_only = session.game.world.clone();
        let draws = annual_only.combat_rng.draws();
        assert_eq!(annual_only.combat_rng.state(), 0xf4bb73dd);
        let summary =
            annual_only.finish_round(&session.game.rules, None, Default::default(), false);
        assert!(summary.barbarian_arrivals.is_empty());
        assert_eq!(annual_only.combat_rng.state(), 0x4851f72c);
        assert_eq!(annual_only.combat_rng.draws(), draws + 1);
        let mut changes = Vec::new();
        for (slot, unit) in expected.units.iter_mut().enumerate() {
            if 0 < unit.id() && unit.id() < 0x8000_0000 {
                for offset in [10, 16] {
                    if unit.raw[offset] != 0 {
                        changes.push((slot, offset, unit.raw[offset]));
                        if stages_refresh {
                            unit.raw[offset] = 0;
                        }
                    }
                }
            }
        }
        assert_eq!(
            changes,
            [
                (6, 10, 3),
                (9, 10, 3),
                (18, 10, 3),
                (26, 10, 3),
                (30, 10, 3),
                (36, 10, 3),
                (39, 10, 6),
                (43, 10, 6),
            ]
        );
        assert_eq!(session.advance(1), 1);
        assert_eq!((session.game.world.turn, session.cursor), (65, 1));
        assert!(
            session.saved_move_state.as_ref() == Some(&expected),
            "turn-65 packed annual state differs"
        );
        assert_eq!(session.game.world.combat_rng.state(), 0xd25c693f);
        assert_eq!(session.game.world.combat_rng.draws(), draws + 2);
        let view = session.view();
        assert_eq!(view.observation.seen.iter().flatten().count(), 60);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert!(restored.saved_move_state.as_ref() == Some(&expected));
        assert_eq!(restored.view(), view);
        let schema = restored.initializer().unwrap().schema();
        let opening_export =
            std::env::var_os("TOTENGINE_TURN65_OPENING_EVIDENCE").filter(|_| schema == 116);
        if schema >= 117 || opening_export.is_some() {
            check_turn65_opening(restored, restore, schema >= 117, opening_export.as_deref());
        } else if let Some(path) = std::env::var_os("TOTENGINE_TURN65_AFTER_ANNUAL_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn check_turn65_opening(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_opening: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        for order in [
            "",
            "",
            "T 65 C 2 prod 3 15 = prod-set\n",
            "T 65 C 2 move 23 60 44 = moved\n",
            "T 65 C 2 move 25 59 47 = moved\n",
            "T 65 C 2 move 47 62 38 = moved\n",
            "T 65 C 2 move 48 60 40 = moved\n",
            "T 65 C 2 move 48 59 39 = movement exhausted\n",
            "T 65 C 2 end = ended\n",
            "",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        let view = session.view();
        assert_eq!((view.phase, view.observation.turn), (Phase::Human, 65));
        assert!(view.decision.is_none());
        assert_eq!(view.observation.seen.iter().flatten().count(), 60);
        assert_eq!(session.game.world.combat_rng.state(), 0x50c31f06);
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        if stages_opening {
            let schema = session.initializer().unwrap().schema();
            let end_export = std::env::var_os("TOTENGINE_TURN65_END_PROBE");
            let move_export = std::env::var_os("TOTENGINE_TURN65_CIV5_APPROACH_EVIDENCE")
                .filter(|_| schema == 117);
            let stages_arrival = schema >= 118;
            let continues = stages_arrival || end_export.is_some() || move_export.is_some();
            check_late_human_orders(&session, restore, true, continues, |after_orders| {
                if stages_arrival || move_export.is_some() {
                    check_turn65_civ5_movement(
                        after_orders,
                        restore,
                        stages_arrival,
                        move_export.as_deref(),
                    );
                } else if let Some(path) = &end_export {
                    probe_turn_end_boundary(after_orders, path);
                }
            });
        }
    }

    fn check_turn65_civ5_movement(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        stages_arrival: bool,
        export: Option<&std::ffi::OsStr>,
    ) {
        end_turn_from_no_focus(&mut session);
        for order in [
            "",
            "T 65 C 5 move 10 47 41 = moved\n",
            "T 65 C 5 move 20 41 41 = moved\n",
        ] {
            let start = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[start..], order);
            assert!(session.saved_move_state.is_some());
        }
        assert_eq!((session.game.world.turn, session.cursor), (65, 5));
        assert_eq!(session.view().observation.seen.iter().flatten().count(), 60);
        let before = session.view().observation;
        let mut expected = session.saved_move_state.clone().unwrap();
        let crt = session.game.world.combat_rng.clone();
        let mover = &session.game.world.units[30];
        assert_eq!((mover.x, mover.y, mover.moves_left), (45, 43, 6));
        if let Some(path) = export {
            std::fs::write(path, turn51_boundary_json(&session)).unwrap();
        }
        let start = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 65 C 5 move 30 46 42 = moved\n"
        );
        let area = expected.map_header.surface();
        if stages_arrival {
            expected.units[30].raw[0] = 46;
            expected.units[30].raw[2] = 42;
            expected.units[30].raw[10] = 3;
            expected.units[30].raw[13] = 0;
            expected.maps[0].tile_fields[10453] = 0;
            expected.maps[0].tile_fields[10219] = 1;
            expected.maps[0].visibility[4 * area + 1742] = 0;
            expected.maps[0].visibility[4 * area + 1703] = 1;
            assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
            assert_eq!(session.game.world.combat_rng, crt);
            assert_eq!(session.view().observation, before);
            assert_eq!(session.game.world.units[30].moves_left, 3);
        } else {
            assert_eq!(
                session.saved_move_state.as_ref().unwrap().units[30].raw[10],
                0
            );
        }
        let start = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[start..],
            "T 65 C 5 move 30 47 41 = moved\n"
        );
        if !stages_arrival {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            return;
        }
        expected.units[30].raw[0] = 47;
        expected.units[30].raw[2] = 41;
        expected.units[30].raw[10] = 6;
        expected.units[30].raw[28..30].copy_from_slice(&10i16.to_le_bytes());
        expected.units[10].raw[26..28].copy_from_slice(&30i16.to_le_bytes());
        expected.maps[0].tile_fields[10219] = 0;
        expected.maps[0].visibility[4 * area + 1703] = 0;
        assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(session.game.world.combat_rng, crt);
        assert_eq!(session.view().observation, before);
        let mover = &session.game.world.units[30];
        assert_eq!(
            (mover.x, mover.y, mover.moves_left, mover.stack_pos),
            (47, 41, 0, 0)
        );
        assert_eq!(session.game.world.units[10].stack_pos, 1);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
        assert_eq!(restored.view(), session.view());
        if let Some(path) = std::env::var_os("TOTENGINE_TURN65_AFTER_CIV5_ARRIVAL_PROBE") {
            scan_checked_round_boundary(restored, std::path::Path::new(&path));
        }
    }

    fn probe_turn_end_boundary(mut session: HumanSession, path: &std::ffi::OsStr) {
        end_turn_from_no_focus(&mut session);
        scan_checked_round_boundary(session, std::path::Path::new(path));
    }

    fn end_turn_from_no_focus(session: &mut HumanSession) {
        assert!(session.saved_order_focus().is_none());
        session
            .submit(Request {
                civ: session.human,
                revision: session.revision,
                id: session.next_request_id().unwrap(),
                command: Command::EndTurn,
            })
            .unwrap();
    }

    fn scan_checked_round_boundary(mut session: HumanSession, path: &std::path::Path) {
        for step in 0..(7 * ACTION_CAP + 8) {
            let prior = turn51_boundary_json(&session);
            let log_start = session.game.log().len();
            let cursor = session.cursor;
            let turn = session.game.world.turn;
            assert_eq!(session.advance(1), 1);
            let retained = session.saved_move_state.is_some();
            let seen = session.view().observation.seen.iter().flatten().count();
            eprintln!(
                "{step:03} turn {turn} civ {cursor} retained={retained} explored={seen} {:?}",
                &session.game.log()[log_start..]
            );
            if !retained {
                std::fs::write(path.join("first-fallback-before.json"), prior).unwrap();
                return;
            }
            if session.phase() == Phase::Human {
                std::fs::write(
                    path.join("human-opening.json"),
                    turn51_boundary_json(&session),
                )
                .unwrap();
                return;
            }
        }
        panic!("no checked round boundary reached");
    }

    fn check_turn52_civ6_founding(
        mut session: HumanSession,
        restore: &impl Fn(&str) -> HumanSession,
        path: Option<&std::ffi::OsStr>,
        arrival_export: Option<&std::ffi::OsStr>,
    ) {
        for order in [
            "T 52 C 5 move 32 35 47 = moved\n",
            "T 52 C 5 move 35 49 37 = moved\n",
            "T 52 C 5 move 41 41 39 = moved\n",
            "T 52 C 5 end = ended\n",
            "",
            "T 52 C 6 move 5 36 12 = moved\n",
        ] {
            let offset = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[offset..], order);
            assert!(session.saved_move_state.is_some());
        }
        let founder = &session.game.world.units[14];
        assert_eq!(
            (
                founder.id,
                founder.x,
                founder.y,
                founder.moves_left,
                founder.orders
            ),
            (20, 26, 22, 3, 255)
        );
        let before = path.map(|_| turn51_boundary_json(&session));
        let before_view = session.view().observation;
        let crt = session.game.world.combat_rng.clone();
        let mut expected = session.saved_move_state.clone().unwrap();
        let offset = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[offset..],
            "T 52 C 6 found 14 = founded 13\n"
        );
        if let Some((path, before)) = path.zip(before) {
            assert!(session.saved_move_state.is_none());
            assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
            std::fs::write(path, before).unwrap();
            return;
        }
        let world = &session.game.world;
        assert_eq!(world.combat_rng, crt);
        let founder = &world.units[14];
        assert_eq!(
            (founder.id, founder.x as i16, founder.y as i16),
            (0, -700, -700)
        );
        let city = &world.cities[13];
        assert_eq!(
            (city.owner, city.x, city.y, city.size, city.known_to),
            (6, 26, 22, 1, 0)
        );
        assert_eq!(world.city_counts[6], 4);
        expected.units[14].raw[..6].copy_from_slice(&[68, 253, 68, 253, 68, 253]);
        expected.units[14].raw[30..34].fill(0);
        expected.city_counts[6] = 4;
        let observed = session.saved_move_state.as_ref().unwrap();
        let record = &observed.cities[13];
        assert_eq!(
            (
                record.city_id(),
                record.owner(),
                record.x(),
                record.y(),
                record.size()
            ),
            (city.city_id, 6, 26, 22, 1)
        );
        assert_eq!(record.flags(), city.flags);
        assert_eq!(record.worked(), city.worked);
        assert_eq!(record.build_item(), city.building);
        expected.cities.push(record.clone());
        for index in [
            4874, 5108, 5114, 5120, 5126, 5354, 5360, 5366, 5588, 5594, 5600, 5606, 5834, 5840,
            5846, 6074, 6080,
        ] {
            expected.maps[0].tile_fields[index] = 192;
        }
        for index in [5351, 5609, 5849, 6563] {
            expected.maps[0].tile_fields[index] &= !8;
        }
        expected.maps[0].tile_fields[5359] = 2;
        let area = expected.map_header.surface();
        for memory in expected.maps[0].visibility.chunks_exact_mut(area) {
            memory[893] = 2;
        }
        assert_eq!(observed, &expected);
        assert_eq!(session.view().observation, before_view);
        let checkpoint = session.checkpoint(TURN50_DEPS);
        let restored = restore(&checkpoint);
        assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
        assert_eq!(restored.view(), session.view());
        assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
        if arrival_export.is_some()
            || restored.initializer().is_some_and(|initializer| {
                matches!(
                    initializer.knowledge_recipe,
                    ScenarioKnowledgeRecipe::SavedNavalAllocationV25
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV26
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV27
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV28
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV29
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV30
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV31
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV32
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV33
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV34
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV35
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV36
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV37
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV38
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV39
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV40
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV41
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV42
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV43
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV44
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV45
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV46
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV47
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV48
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV49
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV50
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV51
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV52
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV53
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV54
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV55
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV56
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV57
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV58
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV59
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV60
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV61
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV62
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV63
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV64
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV65
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV66
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV67
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV68
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV69
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV70
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV71
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV72
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV73
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV74
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV75
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV76
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV77
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV78
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV79
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV80
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV81
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV82
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV83
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV84
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV85
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV86
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV87
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV88
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV89
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV90
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV91
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV92
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV93
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV94
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV95
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV96
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV97
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV98
                )
            })
        {
            check_turn52_civ7_arrival(restored, restore, arrival_export);
        }
    }

    fn check_turn52_civ5_attack(
        mut session: HumanSession,
        send: &impl Fn(&mut HumanSession, Command) -> Response,
        restore: &impl Fn(&str) -> HumanSession,
        path: Option<&std::ffi::OsStr>,
        founding_export: Option<&std::ffi::OsStr>,
        arrival_export: Option<&std::ffi::OsStr>,
    ) {
        send(&mut session, Command::EndTurn);
        for order in [
            "",
            "T 52 C 5 move 10 46 38 = moved\n",
            "T 52 C 5 move 20 31 49 = moved\n",
            "T 52 C 5 move 30 44 40 = moved\n",
        ] {
            let offset = session.game.log().len();
            assert_eq!(session.advance(1), 1);
            assert_eq!(&session.game.log()[offset..], order);
            assert!(session.saved_move_state.is_some());
        }
        let world_units = |session: &HumanSession| {
            [30, 15].map(|slot| {
                let unit = &session.game.world.units[slot];
                (
                    unit.id,
                    unit.x,
                    unit.y,
                    unit.moves_left,
                    unit.damage,
                    unit.veteran,
                )
            })
        };
        let before = path.map(|_| turn51_boundary_json(&session));
        let before_view = session.view().observation;
        let mut expected = session.saved_move_state.clone().unwrap();
        let units_before = world_units(&session);
        let draws = session.game.world.combat_rng.draws();
        let offset = session.game.log().len();
        assert_eq!(session.advance(1), 1);
        assert_eq!(
            &session.game.log()[offset..],
            "T 52 C 5 move 30 45 41 = attack won\n"
        );
        assert_eq!(session.game.world.combat_rng.state(), 0xd4771200);
        assert_eq!(session.game.world.combat_rng.draws(), draws + 27);
        let Some((path, before)) = path.zip(before) else {
            expected.units[15].raw[..6].copy_from_slice(&[68, 253, 68, 253, 68, 253]);
            expected.units[15].raw[12] = 10;
            expected.units[15].raw[30..34].fill(0);
            expected.units[15].raw[34] = 1;
            expected.units[30].raw[10] = 3;
            expected.units[30].raw[12] = 3;
            expected.units[30].raw[13] = 2;
            expected.diplomacy[5][6] = 0x207601;
            expected.diplomacy[6][5] = 0x206601;
            expected.maps[0].tile_fields[9973] = 0;
            let area = expected.map_header.surface();
            expected.maps[0].visibility[4 * area + 1662] = 0;
            assert_eq!(session.saved_move_state.as_ref(), Some(&expected));
            assert_eq!(session.view().observation, before_view);
            assert_eq!(session.game.world.diplomacy, expected.diplomacy);
            assert_eq!(
                world_units(&session),
                [(40, 44, 40, 0, 3, false), (0, 64836, 64836, 0, 10, false)]
            );
            let checkpoint = session.checkpoint(TURN50_DEPS);
            let restored = restore(&checkpoint);
            assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
            assert_eq!(restored.view(), session.view());
            assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
            if founding_export.is_some()
                || restored.initializer().is_some_and(|initializer| {
                    matches!(
                        initializer.knowledge_recipe,
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV24
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV25
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV26
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV27
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV28
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV29
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV30
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV31
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV32
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV33
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV34
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV35
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV36
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV37
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV38
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV39
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV40
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV41
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV42
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV43
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV44
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV45
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV46
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV47
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV48
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV49
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV50
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV51
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV52
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV53
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV54
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV55
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV56
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV57
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV58
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV59
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV60
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV61
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV62
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV63
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV64
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV65
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV66
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV67
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV68
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV69
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV70
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV71
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV72
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV73
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV74
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV75
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV76
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV77
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV78
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV79
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV80
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV81
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV82
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV83
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV84
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV85
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV86
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV87
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV88
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV89
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV90
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV91
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV92
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV93
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV94
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV95
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV96
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV97
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV98
                    )
                })
            {
                check_turn52_civ6_founding(restored, restore, founding_export, arrival_export);
            }
            return;
        };
        assert!(session.saved_move_state.is_none());
        assert_eq!(session.view().observation.seen.iter().flatten().count(), 61);
        // Keep the engine's full-state outcome beside the saved pre-order
        // projection. Prior ordinary remote moves can leave stale spent
        // bytes in the projection.
        let units_after = world_units(&session);
        let format_units = |units: [(u32, u16, u16, u32, u8, bool); 2]| {
            units
                .map(|(id, x, y, moves, damage, veteran)| {
                    format!("[{id},{x},{y},{moves},{damage},{veteran}]")
                })
                .join(",")
        };
        std::fs::write(
            path,
            format!(
                concat!(
                "{{\"before\":{},\"world_units_before\":[{}],\"world_units_after\":[{}],",
                "\"engine_crt_after\":{},\"engine_draws\":{},\"engine_viewer_tiles_after\":61}}\n",
            ),
                before,
                format_units(units_before),
                format_units(units_after),
                session.game.world.combat_rng.state(),
                session.game.world.combat_rng.draws() - draws,
            ),
        )
        .unwrap();
    }

    fn check_turn51_skip_and_moves(recipe: ScenarioKnowledgeRecipe) {
        // The long fixture retains packed snapshots across nested turns.
        // Unoptimized builds can exceed the default test-thread stack.
        let replay = std::thread::Builder::new()
            .stack_size(8 * 1024 * 1024)
            .spawn(move || run_turn51_skip_and_moves(recipe))
            .expect("start checked replay test");
        if let Err(panic) = replay.join() {
            std::panic::resume_unwind(panic);
        }
    }

    fn run_turn51_skip_and_moves(recipe: ScenarioKnowledgeRecipe) {
        let Some((snapshot, rules, events)) = installed_original() else {
            return;
        };
        let initial = turn51_human_view(&snapshot, &rules, &events, recipe);
        let combat_export = std::env::var_os("TOTENGINE_TURN52_CIV5_COMBAT_EVIDENCE");
        let stages_arrival52 = matches!(
            recipe,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV25
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV26
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV27
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV28
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV29
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV30
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV31
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV32
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV33
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV34
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV35
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV36
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV37
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV38
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV39
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV40
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV41
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV42
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV43
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV44
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV45
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV46
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV47
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV48
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV49
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV50
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV51
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV52
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV53
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV54
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV55
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV56
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV57
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV58
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV59
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV60
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV61
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV62
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV63
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV64
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV65
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV66
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV67
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV68
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV69
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV70
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV71
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV72
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV73
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV74
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV75
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV76
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV77
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV78
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV79
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV80
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV81
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV82
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV83
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV84
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV85
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV86
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV87
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV88
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV89
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV90
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV91
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV92
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV93
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV94
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV95
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV96
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV97
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV98
        );
        let stages_founding52 =
            stages_arrival52 || recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV24;
        let stages_combat52 =
            stages_founding52 || recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV23;
        let founding_export = std::env::var_os("TOTENGINE_TURN52_CIV6_FOUNDING_EVIDENCE");
        let arrival_export = std::env::var_os("TOTENGINE_TURN52_CIV7_ARRIVAL_EVIDENCE");
        let checks_late_combat = stages_combat52
            || combat_export.is_some()
            || founding_export.is_some()
            || arrival_export.is_some();
        let stages_slot6 =
            stages_combat52 || recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV22;
        let stages_slot9 =
            stages_slot6 || recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV21;
        let stages_slot18 =
            stages_slot9 || recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV20;
        let stages_stack_follow_up =
            stages_slot18 || recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV19;
        let stages_field_input =
            stages_stack_follow_up || recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV18;
        let refreshes_annual =
            stages_field_input || recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV17;
        let stages_retries =
            refreshes_annual || recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV16;
        let stages_follow_up =
            stages_retries || recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV15;
        let stages_stack_refusal =
            stages_follow_up || recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV14;
        let stages_founding =
            stages_stack_refusal || recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV13;
        let stages_combat =
            stages_founding || recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV12;
        let stages_civ5 =
            stages_combat || recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV11;
        let admits_arrival =
            stages_civ5 || recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV10;
        let schema = if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV98 {
            118
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV97 {
            117
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV96 {
            116
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV95 {
            115
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV94 {
            114
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV93 {
            113
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV92 {
            112
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV91 {
            111
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV90 {
            110
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV89 {
            109
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV88 {
            108
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV87 {
            107
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV86 {
            106
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV85 {
            105
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV84 {
            104
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV83 {
            103
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV82 {
            102
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV81 {
            101
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV80 {
            100
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV79 {
            99
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV78 {
            98
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV77 {
            97
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV76 {
            96
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV75 {
            95
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV74 {
            94
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV73 {
            93
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV72 {
            92
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV71 {
            91
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV70 {
            90
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV69 {
            89
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV68 {
            88
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV67 {
            87
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV66 {
            86
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV65 {
            85
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV64 {
            84
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV63 {
            83
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV62 {
            82
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV61 {
            81
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV60 {
            80
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV59 {
            79
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV58 {
            78
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV57 {
            77
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV56 {
            76
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV55 {
            75
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV54 {
            74
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV53 {
            73
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV52 {
            72
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV51 {
            71
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV50 {
            70
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV49 {
            69
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV48 {
            68
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV47 {
            67
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV46 {
            66
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV45 {
            65
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV44 {
            64
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV43 {
            63
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV42 {
            62
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV41 {
            61
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV40 {
            60
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV39 {
            59
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV38 {
            58
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV37 {
            57
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV36 {
            56
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV35 {
            55
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV34 {
            54
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV33 {
            53
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV32 {
            52
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV31 {
            50
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV30 {
            48
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV29 {
            47
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV28 {
            46
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV27 {
            45
        } else if recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV26 {
            44
        } else if stages_arrival52 {
            43
        } else if stages_founding52 {
            42
        } else if stages_combat52 {
            41
        } else if stages_slot6 {
            40
        } else if stages_slot9 {
            39
        } else if stages_slot18 {
            38
        } else if stages_stack_follow_up {
            37
        } else if stages_field_input {
            36
        } else if refreshes_annual {
            35
        } else if stages_retries {
            34
        } else if stages_follow_up {
            33
        } else if stages_stack_refusal {
            32
        } else if stages_founding {
            31
        } else if stages_combat {
            30
        } else if stages_civ5 {
            29
        } else if admits_arrival {
            28
        } else {
            27
        };
        assert_eq!(initial.initializer().unwrap().schema(), schema);
        let base = initial.checkpoint(TURN50_DEPS);
        let restore = |text: &str| {
            HumanSession::restore_with(
                rules.clone(),
                TURN50_DEPS,
                text,
                Some((&snapshot, Some(events.clone()))),
            )
            .unwrap()
        };
        let send = |session: &mut HumanSession, command| {
            session
                .submit(Request {
                    civ: 4,
                    revision: session.view().revision,
                    id: session.next_request_id().unwrap(),
                    command,
                })
                .unwrap()
        };
        let check_departure = |mut control: HumanSession, unit: Entity| {
            assert_eq!(unit.slot, 26);
            let before = control.saved_move_state.clone().unwrap();
            let crt = control.game.world.combat_rng.clone();
            let view = control.view().observation;
            let result = send(&mut control, Command::Move { unit, to: (52, 8) });
            assert_eq!(result.result, Some(OrderResult::Moved));
            assert_eq!(control.saved_order_focus().unwrap().slot, 18);
            let mover = &control.game.world.units[26];
            let resident = &control.game.world.units[36];
            assert_eq!((mover.x, mover.y, mover.moves_left), (52, 8, 0));
            assert_eq!((resident.x, resident.y, resident.moves_left), (53, 9, 3));

            let mut expected = before;
            let mover = &mut expected.units[26].raw;
            mover[0] = 52;
            mover[2] = 8;
            mover[6] |= 64;
            mover[10] = 6;
            mover[13] = 6;
            mover[26..28].fill(255);
            expected.units[36].raw[28..30].fill(255);
            expected.maps[0].tile_fields[2077] = 1;
            expected.maps[0].tile_fields[2081] = 64;
            let area = expected.map_header.surface();
            expected.maps[0].visibility[3 * area + 346] = 1;
            assert_eq!(control.saved_move_state.as_ref(), Some(&expected));
            let after = control.view().observation;
            assert_eq!(after.seen, view.seen);
            assert_eq!(after.research, view.research);
            assert_eq!(after.seen.iter().flatten().count(), 59);
            assert_eq!(control.game.world.combat_rng.state(), crt.state());
            assert_eq!(control.game.world.combat_rng.draws(), crt.draws());
            let checkpoint = control.checkpoint(TURN50_DEPS);
            let restored = restore(&checkpoint);
            assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
            assert_eq!(restored.view(), control.view());
            assert_eq!(restored.saved_order_focus(), control.saved_order_focus());
            assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));

            let mut control = restored;
            let unit = control.saved_order_focus().unwrap();
            assert_eq!(unit.slot, 18);
            let before = control.view().observation;
            let result = send(&mut control, Command::Move { unit, to: (50, 8) });
            assert_eq!(result.result, Some(OrderResult::Moved));
            assert_eq!(control.saved_order_focus().unwrap().slot, 36);
            let mover = &control.game.world.units[18];
            assert_eq!((mover.x, mover.y, mover.moves_left), (50, 8, 0));

            let raw = &mut expected.units[18].raw;
            raw[0] = 50;
            raw[2] = 8;
            raw[6] |= 64;
            raw[10] = 6;
            raw[13] = 6;
            for (offset, value) in [(2068, 16), (2071, 1), (2075, 64), (2311, 0)] {
                expected.maps[0].tile_fields[offset] = value;
            }
            expected.maps[0].visibility[3 * area + 345] = 1;
            expected.maps[0].visibility[3 * area + 385] = 0;
            assert_eq!(control.saved_move_state.as_ref(), Some(&expected));
            let after = control.view().observation;
            let newly_seen: Vec<_> = before
                .seen
                .iter()
                .zip(&after.seen)
                .enumerate()
                .filter_map(|(index, (old, new))| (old != new).then_some(index))
                .collect();
            assert_eq!(
                newly_seen,
                [control.game.world.map.stored_index(48, 8).unwrap()],
            );
            assert_eq!(after.seen.iter().flatten().count(), 60);
            assert_eq!(after.research, before.research);
            assert_eq!(control.game.world.combat_rng.state(), crt.state());
            assert_eq!(control.game.world.combat_rng.draws(), crt.draws());
            let checkpoint = control.checkpoint(TURN50_DEPS);
            let mut restored = restore(&checkpoint);
            assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
            assert_eq!(restored.view(), control.view());
            assert_eq!(restored.saved_order_focus(), control.saved_order_focus());
            assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));

            let resident = restored.saved_order_focus().unwrap();
            assert_eq!(resident.slot, 36);
            let request = Request {
                civ: 4,
                revision: restored.view().revision,
                id: restored.next_request_id().unwrap(),
                command: Command::Move {
                    unit: resident,
                    to: (52, 8),
                },
            };
            if !admits_arrival {
                assert_eq!(
                    restored.submit(request).unwrap_err(),
                    "the saved-view movement phase cannot resolve that order",
                );
                assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
                assert_eq!(restored.view(), control.view());
                assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
                return;
            }

            let result = restored.submit(request).unwrap();
            assert_eq!(result.result, Some(OrderResult::Moved));
            assert_eq!(restored.saved_order_focus().unwrap().slot, 9);
            let mover = &restored.game.world.units[36];
            let resident = &restored.game.world.units[26];
            assert_eq!(
                (mover.x, mover.y, mover.moves_left, mover.stack_pos),
                (52, 8, 0, 0)
            );
            assert_eq!(
                (
                    resident.x,
                    resident.y,
                    resident.moves_left,
                    resident.stack_pos
                ),
                (52, 8, 0, 1)
            );
            let mover = &mut expected.units[36].raw;
            mover[0] = 52;
            mover[2] = 8;
            mover[6] |= 64;
            mover[10] = 6;
            mover[13] = 6;
            mover[28..30].copy_from_slice(&26i16.to_le_bytes());
            expected.units[26].raw[26..28].copy_from_slice(&36i16.to_le_bytes());
            expected.units[9].raw[7] &= !64;
            expected.maps[0].tile_fields[2317] = 2;
            expected.maps[0].visibility[3 * area + 386] = 2;
            assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
            assert_eq!(restored.view().observation.seen, after.seen);
            assert_eq!(restored.view().observation.research, after.research);
            assert_eq!(restored.game.world.combat_rng.state(), crt.state());
            assert_eq!(restored.game.world.combat_rng.draws(), crt.draws());
            let checkpoint = restored.checkpoint(TURN50_DEPS);
            let reloaded = restore(&checkpoint);
            assert_eq!(reloaded.checkpoint(TURN50_DEPS), checkpoint);
            assert_eq!(reloaded.view(), restored.view());
            assert_eq!(reloaded.saved_order_focus(), restored.saved_order_focus());
            assert_eq!(reloaded.saved_move_state.as_ref(), Some(&expected));
            let mut continuation = reloaded;
            send(&mut continuation, Command::EndTurn);
            for order in [
                None,
                Some("T 51 C 5 prod 9 15 = prod-set"),
                Some("T 51 C 5 move 10 45 37 = moved"),
                Some("T 51 C 5 move 20 29 49 = moved"),
            ] {
                let offset = continuation.game.log().len();
                assert_eq!(continuation.advance(1), 1);
                assert_eq!(continuation.game.log()[offset..].lines().last(), order);
                assert!(continuation.saved_move_state.is_some());
            }
            assert_eq!(
                continuation
                    .view()
                    .observation
                    .seen
                    .iter()
                    .flatten()
                    .count(),
                60
            );
            let saved = continuation.saved_move_state.as_ref().unwrap();
            write_turn51_opponent_boundary(&continuation, "TOTENGINE_TURN51_CIV5_EVIDENCE");
            let mut after_approach = saved.clone();
            let before_orders = continuation.view().observation;
            let crt = continuation.game.world.combat_rng.clone();
            assert_eq!(continuation.advance(1), 1);
            assert_eq!(
                continuation.game.log().lines().last(),
                Some("T 51 C 5 move 30 42 40 = moved")
            );
            let mover = &continuation.game.world.units[30];
            assert_eq!((mover.x, mover.y, mover.moves_left), (42, 40, 3));
            if !stages_civ5 {
                assert_eq!(
                    continuation.saved_move_state.as_ref().unwrap().units[30].moves_spent(),
                    0,
                );
                assert_eq!(continuation.advance(1), 1);
                assert_eq!(
                    continuation.game.log().lines().last(),
                    Some("T 51 C 5 move 30 42 38 = moved"),
                );
                assert!(continuation.saved_move_state.is_none());
                assert_eq!(
                    continuation
                        .view()
                        .observation
                        .seen
                        .iter()
                        .flatten()
                        .count(),
                    61
                );
                return;
            }

            let raw = &mut after_approach.units[30].raw;
            raw[0] = 42;
            raw[2] = 40;
            raw[10] = 3;
            raw[13] = 0;
            after_approach.maps[0].tile_fields[9727] = 1;
            after_approach.maps[0].tile_fields[9961] = 0;
            let area = after_approach.map_header.surface();
            after_approach.maps[0].visibility[4 * area + 1621] = 1;
            after_approach.maps[0].visibility[4 * area + 1660] = 0;
            assert_eq!(
                continuation.saved_move_state.as_ref(),
                Some(&after_approach)
            );
            assert_eq!(continuation.view().observation, before_orders);
            assert_eq!(continuation.game.world.combat_rng.state(), crt.state());
            assert_eq!(continuation.game.world.combat_rng.draws(), crt.draws());
            let approach_checkpoint = continuation.checkpoint(TURN50_DEPS);
            let mut continuation = restore(&approach_checkpoint);
            assert_eq!(continuation.checkpoint(TURN50_DEPS), approach_checkpoint);
            assert_eq!(
                continuation.saved_move_state.as_ref(),
                Some(&after_approach)
            );
            let mut unmatched = after_approach.clone();
            unmatched.units[30].raw[10] = 0;
            assert!(crate::scenario::opponent_stack::stage(
                &unmatched,
                &rules,
                &mut continuation.game.world.clone(),
                5,
                30,
                (42, 38),
                crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn51Civ5,
            )
            .is_err());
            assert_eq!(continuation.advance(1), 1);
            assert_eq!(
                continuation.game.log().lines().last(),
                Some("T 51 C 5 move 30 42 38 = movement exhausted"),
            );
            let mover = &continuation.game.world.units[30];
            assert_eq!((mover.x, mover.y, mover.moves_left), (42, 40, 0));
            assert_eq!(continuation.game.world.combat_rng.state(), 0x5487cfc0);
            assert_eq!(continuation.game.world.combat_rng.draws(), crt.draws() + 1);
            assert_eq!(continuation.view().observation, before_orders);
            let mut expected = after_approach;
            expected.units[30].raw[10] = 6;
            assert_eq!(continuation.saved_move_state.as_ref(), Some(&expected));
            let exhausted = continuation.checkpoint(TURN50_DEPS);
            let reloaded = restore(&exhausted);
            assert_eq!(reloaded.checkpoint(TURN50_DEPS), exhausted);
            assert_eq!(reloaded.view(), continuation.view());
            assert_eq!(reloaded.saved_move_state.as_ref(), Some(&expected));

            let mut continuation = reloaded;
            for order in [
                "T 51 C 5 move 32 37 47 = moved",
                "T 51 C 5 move 35 47 37 = moved",
            ] {
                assert_eq!(continuation.advance(1), 1);
                assert_eq!(continuation.game.log().lines().last(), Some(order));
                assert!(continuation.saved_move_state.is_some());
            }
            assert_eq!(
                continuation
                    .view()
                    .observation
                    .seen
                    .iter()
                    .flatten()
                    .count(),
                60
            );
            write_turn51_opponent_boundary(&continuation, "TOTENGINE_TURN51_COMBAT_EVIDENCE");
            let mut expected = continuation.saved_move_state.clone().unwrap();
            let before = continuation.view().observation;
            let draws = continuation.game.world.combat_rng.draws();
            assert_eq!(continuation.advance(1), 1);
            assert_eq!(
                continuation.game.log().lines().last(),
                Some("T 51 C 5 move 41 42 36 = attack won"),
            );
            if !stages_combat {
                assert!(continuation.saved_move_state.is_none());
                assert_eq!(
                    continuation
                        .view()
                        .observation
                        .seen
                        .iter()
                        .flatten()
                        .count(),
                    61
                );
                return;
            }

            let attacker = &continuation.game.world.units[41];
            assert_eq!(
                (
                    attacker.x,
                    attacker.y,
                    attacker.moves_left,
                    attacker.damage,
                    attacker.veteran
                ),
                (42, 38, 0, 7, true),
            );
            assert_eq!(continuation.game.world.units[3].id, 0);
            assert_eq!(continuation.game.world.combat_rng.state(), 0x075b2bb5);
            assert_eq!(continuation.game.world.combat_rng.draws(), draws + 35);
            assert_eq!(continuation.view().observation, before);
            let mover = &mut expected.units[41].raw;
            mover[7] = 32;
            mover[10] = 3;
            mover[12] = 7;
            mover[13] = 7;
            let defender = &mut expected.units[3].raw;
            defender[..6].copy_from_slice(&[212, 254, 212, 254, 212, 254]);
            defender[12] = 10;
            defender[30..34].fill(0);
            defender[34] = 1;
            expected.diplomacy[2][5] = 0x202601;
            expected.diplomacy[5][2] = 0x203601;
            assert_eq!(continuation.game.world.diplomacy, expected.diplomacy);
            expected.maps[0].tile_fields[8767] = 0;
            expected.maps[0].visibility[4 * area + 1461] = 0;
            assert_eq!(continuation.saved_move_state.as_ref(), Some(&expected));
            let checkpoint = continuation.checkpoint(TURN50_DEPS);
            let restored = restore(&checkpoint);
            assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
            assert_eq!(restored.view(), continuation.view());
            assert_eq!(restored.game.world.diplomacy, expected.diplomacy);
            assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));

            let mut continuation = restored;
            for order in [
                Some("T 51 C 5 end = ended"),
                None,
                Some("T 51 C 6 move 5 34 12 = moved"),
                Some("T 51 C 6 move 14 26 22 = moved"),
                Some("T 51 C 6 move 15 45 41 = moved"),
                Some("T 51 C 6 move 17 48 16 = moved"),
                Some("T 51 C 6 move 31 19 11 = moved"),
                Some("T 51 C 6 end = ended"),
                None,
            ] {
                let offset = continuation.game.log().len();
                assert_eq!(continuation.advance(1), 1);
                assert_eq!(continuation.game.log()[offset..].lines().last(), order);
                assert!(continuation.saved_move_state.is_some());
            }
            assert_eq!(continuation.cursor, 7);
            assert_eq!(
                continuation
                    .view()
                    .observation
                    .seen
                    .iter()
                    .flatten()
                    .count(),
                60
            );
            write_turn51_opponent_boundary(
                &continuation,
                "TOTENGINE_TURN51_CIV7_FOUNDING_EVIDENCE",
            );
            let mut expected = continuation.saved_move_state.clone().unwrap();
            let before_founding = continuation.view().observation;
            let crt = continuation.game.world.combat_rng.clone();
            assert_eq!(continuation.advance(1), 1);
            assert_eq!(
                continuation.game.log().lines().last(),
                Some("T 51 C 7 found 4 = founded 12")
            );
            if !stages_founding {
                assert!(continuation.saved_move_state.is_none());
                assert_eq!(
                    continuation
                        .view()
                        .observation
                        .seen
                        .iter()
                        .flatten()
                        .count(),
                    61
                );
                return;
            }

            assert_eq!(continuation.view().observation, before_founding);
            assert_eq!(continuation.game.world.combat_rng.state(), crt.state());
            assert_eq!(continuation.game.world.combat_rng.draws(), crt.draws());
            let founder = &continuation.game.world.units[4];
            assert_eq!(
                (founder.id, founder.x as i16, founder.y as i16),
                (0, -800, -800)
            );
            let city = &continuation.game.world.cities[12];
            assert_eq!(
                (city.x, city.y, city.owner, city.size, city.known_to),
                (16, 46, 7, 1, 0)
            );
            assert_eq!(continuation.game.world.city_counts[7], 3);
            let observed = continuation.saved_move_state.as_ref().unwrap();
            let record = &observed.cities[12];
            assert_eq!(
                (
                    record.city_id(),
                    record.x(),
                    record.y(),
                    record.owner(),
                    record.size()
                ),
                (city.city_id, 16, 46, 7, 1)
            );
            assert_eq!(
                u32::from_le_bytes(record.raw[6..10].try_into().unwrap()),
                city.flags
            );
            assert_eq!(
                u32::from_le_bytes(record.raw[50..54].try_into().unwrap()),
                city.worked
            );
            assert_eq!(record.raw[59] as i8, city.building);

            expected.units[4].raw[..6].copy_from_slice(&[224, 252, 224, 252, 224, 252]);
            expected.units[4].raw[30..34].fill(0);
            expected.cities.push(record.clone());
            expected.city_counts[7] = 3;
            for index in [
                10370, 10610, 10616, 10838, 10844, 10850, 10856, 11084, 11090, 11096, 11318, 11324,
                11330, 11336, 11564, 11570, 11576, 11804, 11810,
            ] {
                expected.maps[0].tile_fields[index] = 224;
            }
            for index in [10865, 11093, 11099, 11105, 11339, 11579] {
                expected.maps[0].tile_fields[index] &= !8;
            }
            expected.maps[0].tile_fields[11089] = 2;
            for memory in expected.maps[0].visibility.chunks_exact_mut(area) {
                memory[1848] = 2;
            }
            assert_eq!(observed, &expected);
            let checkpoint = continuation.checkpoint(TURN50_DEPS);
            let mut reloaded = restore(&checkpoint);
            assert_eq!(reloaded.checkpoint(TURN50_DEPS), checkpoint);
            assert_eq!(reloaded.view(), continuation.view());
            assert_eq!(reloaded.saved_move_state.as_ref(), Some(&expected));
            let stack_export = "TOTENGINE_TURN51_CIV7_STACK_EVIDENCE";
            for order in [
                "T 51 C 7 move 7 12 44 = moved",
                "T 51 C 7 move 24 5 49 = moved",
                "T 51 C 7 move 28 9 49 = moved",
            ] {
                assert_eq!(reloaded.advance(1), 1);
                assert_eq!(reloaded.game.log().lines().last(), Some(order));
                assert!(reloaded.saved_move_state.is_some());
            }
            if !stages_stack_refusal {
                write_turn51_opponent_boundary(&reloaded, stack_export);
                assert_eq!(reloaded.advance(1), 1);
                assert_eq!(
                    reloaded.game.log().lines().last(),
                    Some("T 51 C 7 move 33 12 44 = moved")
                );
                assert!(reloaded.saved_move_state.is_none());
                assert_eq!(
                    reloaded.view().observation.seen.iter().flatten().count(),
                    61
                );
                return;
            }
            let mut expected = reloaded.saved_move_state.clone().unwrap();
            let before = reloaded.view().observation;
            let draws = reloaded.game.world.combat_rng.draws();
            let moves_left = reloaded.game.world.units[33].moves_left;
            assert_eq!(reloaded.advance(1), 1);
            assert_eq!(
                reloaded.game.log().lines().last(),
                Some("T 51 C 7 move 33 12 44 = rejected friendly_stack_move_refused")
            );
            let mover = &reloaded.game.world.units[33];
            assert_eq!(
                (mover.x, mover.y, mover.orders, mover.moves_left),
                (13, 43, 255, moves_left)
            );
            assert_eq!(reloaded.game.world.combat_rng.state(), 0x075b2bb5);
            assert_eq!(reloaded.game.world.combat_rng.draws(), draws);
            assert_eq!(reloaded.view().observation, before);
            expected.units[33].raw[16..18].copy_from_slice(&[1, 255]);
            assert_eq!(reloaded.saved_move_state.as_ref(), Some(&expected));
            let checkpoint = reloaded.checkpoint(TURN50_DEPS);
            let mut restored = restore(&checkpoint);
            assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
            assert_eq!(restored.view(), reloaded.view());
            assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
            let follow_up_export = "TOTENGINE_TURN51_CIV7_SLOT42_EVIDENCE";
            assert_eq!(restored.advance(1), 1);
            assert_eq!(
                restored.game.log().lines().last(),
                Some("T 51 C 7 move 40 13 49 = moved")
            );
            assert!(restored.saved_move_state.is_some());
            if !stages_follow_up {
                write_turn51_opponent_boundary(&restored, follow_up_export);
                assert_eq!(restored.advance(1), 1);
                assert_eq!(
                    restored.game.log().lines().last(),
                    Some("T 51 C 7 move 42 12 44 = moved")
                );
                assert!(restored.saved_move_state.is_none());
                assert_eq!(
                    restored.view().observation.seen.iter().flatten().count(),
                    61
                );
                return;
            }

            let mut expected = restored.saved_move_state.clone().unwrap();
            let before = restored.view().observation;
            assert_eq!(before.seen.iter().flatten().count(), 60);
            let draws = restored.game.world.combat_rng.draws();
            let moves_left = restored.game.world.units[42].moves_left;
            assert_eq!(restored.advance(1), 1);
            assert_eq!(
                restored.game.log().lines().last(),
                Some("T 51 C 7 move 42 12 44 = rejected friendly_stack_move_refused")
            );
            let mover = &restored.game.world.units[42];
            assert_eq!(
                (mover.x, mover.y, mover.orders, mover.moves_left),
                (13, 43, 255, moves_left)
            );
            assert_eq!(restored.game.world.combat_rng.state(), 0x075b2bb5);
            assert_eq!(restored.game.world.combat_rng.draws(), draws);
            assert_eq!(restored.view().observation, before);
            expected.units[42].raw[16] = 1;
            assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
            let checkpoint = restored.checkpoint(TURN50_DEPS);
            let reloaded = restore(&checkpoint);
            assert_eq!(reloaded.checkpoint(TURN50_DEPS), checkpoint);
            assert_eq!(reloaded.view(), restored.view());
            assert_eq!(reloaded.saved_move_state.as_ref(), Some(&expected));
            let retry_export = "TOTENGINE_TURN51_CIV7_RETRIES_EVIDENCE";
            let mut reloaded = reloaded;
            if !stages_retries {
                write_turn51_opponent_boundary(&reloaded, retry_export);
                assert_eq!(reloaded.advance(1), 1);
                assert_eq!(
                    reloaded.game.log().lines().last(),
                    Some("T 51 C 7 move 33 12 44 = moved")
                );
                assert!(reloaded.saved_move_state.is_none());
                assert_eq!(
                    reloaded.view().observation.seen.iter().flatten().count(),
                    61
                );
                return;
            }
            let remaining = ACTION_CAP - reloaded.actions;
            assert_eq!(remaining, 193);
            let before = reloaded.view().observation;
            let draws = reloaded.game.world.combat_rng.draws();
            let moves_left = reloaded.game.world.units[33].moves_left;
            for retry in 1..=remaining {
                assert_eq!(reloaded.cursor, 7);
                assert_eq!(reloaded.advance(1), 1);
                assert_eq!(
                    reloaded.game.log().lines().last(),
                    Some("T 51 C 7 move 33 12 44 = rejected friendly_stack_move_refused")
                );
                expected.units[33].raw[16] = ((1 + retry) % 20) as u8;
                assert_eq!(reloaded.saved_move_state.as_ref(), Some(&expected));
                assert_eq!(reloaded.view().observation, before);
                let mover = &reloaded.game.world.units[33];
                assert_eq!(
                    (mover.x, mover.y, mover.orders, mover.moves_left),
                    (13, 43, 255, moves_left)
                );
                assert_eq!(reloaded.game.world.combat_rng.state(), 0x075b2bb5);
                assert_eq!(reloaded.game.world.combat_rng.draws(), draws);
                if retry == 19 {
                    let checkpoint = reloaded.checkpoint(TURN50_DEPS);
                    reloaded = restore(&checkpoint);
                    assert_eq!(reloaded.checkpoint(TURN50_DEPS), checkpoint);
                    assert_eq!(reloaded.saved_move_state.as_ref(), Some(&expected));
                }
            }
            assert_eq!(reloaded.cursor, 8);
            assert_eq!(expected.units[33].raw[16], 14);

            let capture_civ2_prefix = refreshes_annual && expected.units[6].moves_spent() != 0;
            let civ2_export = std::env::var_os("TOTENGINE_TURN52_CIV2_PASS_EVIDENCE")
                .filter(|_| capture_civ2_prefix);
            let annual_export = std::env::var_os("TOTENGINE_TURN52_ROUND_CLOSE_EVIDENCE")
                .filter(|_| !refreshes_annual && expected.units[6].moves_spent() != 0)
                .map(|out| {
                    let before = turn51_boundary_json(&reloaded);
                    let mut annual_only = reloaded.game.world.clone();
                    let mut complete = annual_only.clone();
                    let mut events = reloaded.game.events.clone();
                    let summary = crate::turn::TurnSummary::default();
                    let rules = &reloaded.game.rules;
                    annual_only.finish_round(rules, None, summary.clone(), false);
                    complete.finish_round(rules, events.as_mut(), summary, false);
                    (
                        out,
                        before,
                        annual_only.combat_rng.state(),
                        annual_only.combat_rng.draws(),
                        complete.combat_rng.state(),
                        complete.combat_rng.draws(),
                    )
                });
            assert_eq!(reloaded.advance(1), 1);
            if let Some((out, before, annual_crt, annual_draws, complete_crt, complete_draws)) =
                annual_export
            {
                std::fs::write(
                    out,
                    format!(
                        concat!(
                            "{{\"before\":{},\"after\":{},\"annual_only_crt\":{},",
                            "\"annual_only_draws\":{},\"with_events_crt\":{},\"with_events_draws\":{}}}\n",
                        ),
                        before,
                        turn51_boundary_json(&reloaded),
                        annual_crt,
                        annual_draws,
                        complete_crt,
                        complete_draws,
                    ),
                )
                .unwrap();
            }
            assert!(reloaded.saved_move_state.is_some());
            assert_eq!(
                reloaded.view().observation.seen.iter().flatten().count(),
                60
            );
            assert_eq!(reloaded.game.world.combat_rng.state(), 0xed499fd7);
            assert_eq!(reloaded.game.world.combat_rng.draws(), draws + 2);
            if refreshes_annual {
                assert_eq!(expected.units[33].raw[16], 14);
                assert_eq!(expected.units[42].raw[16], 1);
                for unit in &mut expected.units {
                    if (1..0x8000_0000).contains(&unit.id()) {
                        unit.raw[10] = 0;
                        unit.raw[16] = 0;
                    }
                }
                let checkpoint = reloaded.checkpoint(TURN50_DEPS);
                let restored = restore(&checkpoint);
                assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
                assert_eq!(restored.view(), reloaded.view());
                assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
            }
            assert_eq!(reloaded.saved_move_state.as_ref(), Some(&expected));
            let city_boxes = |session: &HumanSession| {
                session
                    .game
                    .world
                    .cities
                    .iter()
                    .enumerate()
                    .filter(|(_, city)| city.city_id != 0 && city.owner == 2)
                    .map(|(slot, city)| {
                        [
                            slot as i32,
                            i32::from(city.food_box),
                            i32::from(city.shield_box),
                            i32::from(city.building),
                        ]
                    })
                    .collect::<Vec<_>>()
            };
            for step in 0..9 {
                let capture = civ2_export.as_ref().filter(|_| step == 1).map(|path| {
                    assert_eq!(reloaded.cursor, 2);
                    assert!(reloaded.staged_round.as_ref().unwrap().pending_city_pass);
                    (path, turn51_boundary_json(&reloaded), city_boxes(&reloaded))
                });
                assert_eq!(reloaded.advance(1), 1);
                if let Some((path, before, city_boxes_before)) = capture {
                    assert!(!reloaded.staged_round.as_ref().unwrap().pending_city_pass);
                    std::fs::write(
                        path,
                        format!(
                            concat!(
                            "{{\"before\":{},\"after\":{},",
                            "\"world_city_boxes_before\":{:?},\"world_city_boxes_after\":{:?}}}\n",
                        ),
                            before,
                            turn51_boundary_json(&reloaded),
                            city_boxes_before,
                            city_boxes(&reloaded)
                        ),
                    )
                    .unwrap();
                }
                assert!(reloaded.saved_move_state.is_some());
                assert_eq!(
                    reloaded.view().observation.seen.iter().flatten().count(),
                    60
                );
            }
            assert_eq!(reloaded.phase(), Phase::Human);
            assert_eq!(reloaded.game.world.turn, 52);
            let checkpoint = reloaded.checkpoint(TURN50_DEPS);
            let restored = restore(&checkpoint);
            assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
            assert_eq!(restored.view(), reloaded.view());
            assert_eq!(restored.saved_move_state, reloaded.saved_move_state);
            if !refreshes_annual {
                return;
            }
            if !stages_field_input {
                assert!(restored.saved_initial_focus((53, 9)).is_none());
                if capture_civ2_prefix {
                    if let Some(path) = std::env::var_os("TOTENGINE_TURN52_HUMAN_EVIDENCE") {
                        std::fs::write(path, turn51_boundary_json(&restored)).unwrap();
                    }
                }
                return;
            }

            let actor = restored.saved_initial_focus((53, 9)).unwrap();
            assert_eq!(actor.slot, 26);
            let mut raster = 0xcbf2_9ce4_8422_2325u64;
            for y in 0..50 {
                for x in (y % 2..80).step_by(2) {
                    let slot = restored.saved_initial_focus((x, y)).unwrap().slot;
                    raster = (raster ^ slot as u64).wrapping_mul(0x100_0000_01b3);
                }
            }
            assert_eq!(raster, 0xe257_1206_5c3c_bbaa);
            let slot18_export = (capture_civ2_prefix && !stages_slot18)
                .then(|| std::env::var_os("TOTENGINE_TURN52_SLOT18_EVIDENCE"))
                .flatten();
            let slot9_export = (capture_civ2_prefix && !stages_slot9)
                .then(|| std::env::var_os("TOTENGINE_TURN52_SLOT9_EVIDENCE"))
                .flatten();
            let slot6_export = (capture_civ2_prefix && stages_slot9 && !stages_slot6)
                .then(|| std::env::var_os("TOTENGINE_TURN52_SLOT6_EVIDENCE"))
                .flatten();
            let mut slot6_boundaries = Vec::new();
            let mut slot9_boundaries = Vec::new();
            let mut slot18_boundaries = Vec::new();
            let mut field_stack_export = None;
            for (command, skipped) in [
                (Command::Wait { unit: actor }, false),
                (Command::Skip { unit: actor }, true),
            ] {
                if checks_late_combat && !skipped {
                    continue;
                }
                let mut probe = restore(&checkpoint);
                let before = probe.view().observation;
                let crt = probe.game.world.combat_rng.clone();
                let mut expected = probe.saved_move_state.clone().unwrap();
                assert!(probe.can_wait_in_saved_view(actor));
                let response = send(&mut probe, command);
                if skipped {
                    assert_eq!(response.result, Some(OrderResult::Skipped));
                    expected.units[26].raw[10] = 3;
                    expected.units[26].raw[13] = 255;
                } else {
                    expected.units[26].raw[7] |= 0x40;
                }
                assert_eq!(probe.saved_order_focus().unwrap().slot, 36);
                assert_eq!(probe.saved_move_state.as_ref(), Some(&expected));
                assert_eq!(probe.view().observation.seen, before.seen);
                assert_eq!(probe.game.world.combat_rng, crt);
                let checkpoint = probe.checkpoint(TURN50_DEPS);
                let reloaded = restore(&checkpoint);
                assert_eq!(reloaded.checkpoint(TURN50_DEPS), checkpoint);
                assert_eq!(reloaded.saved_order_focus().unwrap().slot, 36);
                assert_eq!(reloaded.saved_move_state.as_ref(), Some(&expected));
                if capture_civ2_prefix && !stages_stack_follow_up {
                    if !skipped {
                        if let Some(path) = std::env::var_os("TOTENGINE_TURN52_SLOT36_EVIDENCE") {
                            field_stack_export = Some((path, turn51_boundary_json(&reloaded)));
                        }
                    } else if let Some((path, wait)) = field_stack_export.take() {
                        std::fs::write(
                            path,
                            format!(
                                "{{\"after_wait\":{},\"after_skip\":{}}}\n",
                                wait,
                                turn51_boundary_json(&reloaded)
                            ),
                        )
                        .unwrap();
                    }
                }
                let slot26_skipped = skipped;
                let next_actor = reloaded.saved_order_focus().unwrap();
                for (command, skipped) in [
                    (Command::Wait { unit: next_actor }, false),
                    (Command::Skip { unit: next_actor }, true),
                ] {
                    if checks_late_combat && !skipped {
                        continue;
                    }
                    let mut probe = restore(&checkpoint);
                    if !stages_stack_follow_up {
                        let revision = probe.view().revision;
                        assert!(probe
                            .submit(Request {
                                civ: probe.human,
                                revision,
                                id: revision + 1,
                                command,
                            })
                            .is_err());
                        assert_eq!(probe.checkpoint(TURN50_DEPS), checkpoint);
                        continue;
                    }
                    assert!(probe.can_wait_in_saved_view(next_actor));
                    let mut expected = expected.clone();
                    let response = send(&mut probe, command);
                    if skipped {
                        assert_eq!(response.result, Some(OrderResult::Skipped));
                        expected.units[36].raw[10] = 3;
                        expected.units[36].raw[13] = 255;
                    } else {
                        expected.units[36].raw[7] |= 0x40;
                    }
                    assert_eq!(probe.saved_order_focus().unwrap().slot, 18);
                    assert_eq!(probe.view().observation.seen, before.seen);
                    assert_eq!(probe.game.world.combat_rng, crt);
                    let checkpoint = probe.checkpoint(TURN50_DEPS);
                    let reloaded = restore(&checkpoint);
                    assert_eq!(reloaded.checkpoint(TURN50_DEPS), checkpoint);
                    assert_eq!(reloaded.saved_order_focus().unwrap().slot, 18);
                    assert_eq!(reloaded.saved_move_state.as_ref(), Some(&expected));
                    if slot18_export.is_some() {
                        let outcome = |skip| if skip { "skip" } else { "wait" };
                        slot18_boundaries.push(format!(
                            "\"{}_{}\":{}",
                            outcome(slot26_skipped),
                            outcome(skipped),
                            turn51_boundary_json(&reloaded),
                        ));
                    }
                    let slot36_skipped = skipped;
                    let actor = reloaded.saved_order_focus().unwrap();
                    if !stages_slot18 {
                        let mut probe = reloaded;
                        let revision = probe.view().revision;
                        let command = if skipped {
                            Command::Skip { unit: actor }
                        } else {
                            Command::Wait { unit: actor }
                        };
                        assert!(probe
                            .submit(Request {
                                civ: probe.human,
                                revision,
                                id: revision + 1,
                                command,
                            })
                            .is_err());
                        assert_eq!(probe.checkpoint(TURN50_DEPS), checkpoint);
                        continue;
                    }
                    for (command, skipped) in [
                        (Command::Wait { unit: actor }, false),
                        (Command::Skip { unit: actor }, true),
                    ] {
                        if checks_late_combat && !skipped {
                            continue;
                        }
                        if stages_slot9
                            && !capture_civ2_prefix
                            && (slot26_skipped != slot36_skipped || slot36_skipped != skipped)
                        {
                            continue;
                        }
                        let mut probe = restore(&checkpoint);
                        let mut expected = expected.clone();
                        assert!(probe.can_wait_in_saved_view(actor));
                        let response = send(&mut probe, command);
                        if skipped {
                            assert_eq!(response.result, Some(OrderResult::Skipped));
                            expected.units[18].raw[10] = 3;
                            expected.units[18].raw[13] = 255;
                        } else {
                            expected.units[18].raw[7] |= 0x40;
                        }
                        assert_eq!(probe.saved_order_focus().unwrap().slot, 9);
                        assert_eq!(probe.saved_move_state.as_ref(), Some(&expected));
                        assert_eq!(probe.view().observation.seen, before.seen);
                        assert_eq!(probe.game.world.combat_rng, crt);
                        let checkpoint = probe.checkpoint(TURN50_DEPS);
                        let reloaded = restore(&checkpoint);
                        assert_eq!(reloaded.checkpoint(TURN50_DEPS), checkpoint);
                        assert_eq!(reloaded.saved_order_focus().unwrap().slot, 9);
                        assert_eq!(reloaded.saved_move_state.as_ref(), Some(&expected));
                        if slot9_export.is_some() {
                            let outcome = |skip| if skip { "skip" } else { "wait" };
                            slot9_boundaries.push(format!(
                                "\"{}_{}_{}\":{}",
                                outcome(slot26_skipped),
                                outcome(slot36_skipped),
                                outcome(skipped),
                                turn51_boundary_json(&reloaded),
                            ));
                        }
                        let actor = reloaded.saved_order_focus().unwrap();
                        if !stages_slot9 {
                            let mut probe = reloaded;
                            let revision = probe.view().revision;
                            for (command, accepts) in [
                                (Command::Skip { unit: actor }, false),
                                (
                                    Command::Wait { unit: actor },
                                    slot26_skipped && slot36_skipped,
                                ),
                            ] {
                                let result = probe.submit(Request {
                                    civ: probe.human,
                                    revision,
                                    id: revision + 1,
                                    command,
                                });
                                if accepts {
                                    // The older generic Wait can select from
                                    // singleton units once the stack is spent.
                                    assert_eq!(result.unwrap().result, Some(OrderResult::Waited));
                                    expected.units[9].raw[7] |= 0x40;
                                    assert_eq!(probe.saved_move_state.as_ref(), Some(&expected));
                                    assert_eq!(probe.saved_order_focus().unwrap().slot, 6);
                                    let checkpoint = probe.checkpoint(TURN50_DEPS);
                                    let restored = restore(&checkpoint);
                                    assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
                                    assert_eq!(restored.view(), probe.view());
                                    assert_eq!(restored.saved_order_focus().unwrap().slot, 6);
                                } else {
                                    assert!(result.is_err(), "{command:?} accepted after skips {slot26_skipped}/{slot36_skipped}/{skipped}");
                                    assert_eq!(probe.checkpoint(TURN50_DEPS), checkpoint);
                                }
                            }
                            continue;
                        }
                        let slot18_skipped = skipped;
                        for (command, skipped) in [
                            (Command::Wait { unit: actor }, false),
                            (Command::Skip { unit: actor }, true),
                        ] {
                            if checks_late_combat && !skipped {
                                continue;
                            }
                            let prior_skips =
                                [slot26_skipped, slot36_skipped, slot18_skipped, skipped];
                            let uniform = prior_skips.iter().all(|skip| *skip == skipped);
                            if stages_slot6 && !capture_civ2_prefix && !uniform {
                                continue;
                            }
                            let mut probe = restore(&checkpoint);
                            let mut expected = expected.clone();
                            assert!(probe.can_wait_in_saved_view(actor));
                            let response = send(&mut probe, command);
                            if skipped {
                                assert_eq!(response.result, Some(OrderResult::Skipped));
                                expected.units[9].raw[10] = 3;
                                expected.units[9].raw[13] = 255;
                            } else {
                                expected.units[9].raw[7] |= 0x40;
                            }
                            assert_eq!(probe.saved_order_focus().unwrap().slot, 6);
                            assert_eq!(probe.saved_move_state.as_ref(), Some(&expected));
                            assert_eq!(probe.view().observation.seen, before.seen);
                            assert_eq!(probe.game.world.combat_rng, crt);
                            if slot6_export.is_some() {
                                let outcome = |skip| if skip { "skip" } else { "wait" };
                                slot6_boundaries.push(format!(
                                    "\"{}_{}_{}_{}\":{}",
                                    outcome(slot26_skipped),
                                    outcome(slot36_skipped),
                                    outcome(slot18_skipped),
                                    outcome(skipped),
                                    turn51_boundary_json(&probe),
                                ));
                                continue;
                            }
                            let checkpoint = probe.checkpoint(TURN50_DEPS);
                            if stages_slot6 {
                                let actor = probe.saved_order_focus().unwrap();
                                let nearest = [9, 26, 36, 18]
                                    .into_iter()
                                    .find(|&slot| expected.units[slot].raw[7] & 0x40 != 0);
                                for (mut endpoint, command) in [
                                    (restore(&checkpoint), Command::Wait { unit: actor }),
                                    (probe, Command::Skip { unit: actor }),
                                ] {
                                    let mut expected = expected.clone();
                                    let response = send(&mut endpoint, command);
                                    let next = match command {
                                        Command::Wait { .. } => {
                                            assert_eq!(response.result, Some(OrderResult::Waited));
                                            if nearest.is_some() {
                                                expected.units[6].raw[7] |= 0x40;
                                            }
                                            nearest.or(Some(6))
                                        }
                                        Command::Skip { .. } => {
                                            assert_eq!(response.result, Some(OrderResult::Skipped));
                                            expected.units[6].raw[10] = 3;
                                            expected.units[6].raw[13] = 255;
                                            nearest
                                        }
                                        _ => unreachable!(),
                                    };
                                    for slot in [9, 18, 26, 36] {
                                        expected.units[slot].raw[7] &= !0x40;
                                    }
                                    assert_eq!(
                                        endpoint.saved_order_focus().map(|unit| unit.slot),
                                        next
                                    );
                                    assert_eq!(endpoint.saved_move_state.as_ref(), Some(&expected));
                                    assert_eq!(endpoint.view().observation.seen, before.seen);
                                    assert_eq!(endpoint.game.world.combat_rng, crt);
                                    if next.is_none() {
                                        assert!(endpoint
                                            .view()
                                            .observation
                                            .units
                                            .iter()
                                            .filter(|unit| unit.owner == endpoint.human)
                                            .all(|unit| unit.moves_left == 0));
                                    }
                                    if checks_late_combat {
                                        if next.is_none() {
                                            check_turn52_civ5_attack(
                                                endpoint,
                                                &send,
                                                &restore,
                                                combat_export.as_deref(),
                                                founding_export.as_deref(),
                                                arrival_export.as_deref(),
                                            );
                                            return;
                                        }
                                        continue;
                                    }
                                    // Restore representatives of deferral reset,
                                    // sole-unit Wait, and complete exhaustion.
                                    if uniform || prior_skips == [false, true, true, true] {
                                        let checkpoint = endpoint.checkpoint(TURN50_DEPS);
                                        let reloaded = restore(&checkpoint);
                                        assert_eq!(reloaded.checkpoint(TURN50_DEPS), checkpoint);
                                        assert_eq!(reloaded.view(), endpoint.view());
                                        assert_eq!(
                                            reloaded.saved_order_focus(),
                                            endpoint.saved_order_focus()
                                        );
                                        assert_eq!(
                                            reloaded.saved_move_state.as_ref(),
                                            Some(&expected)
                                        );
                                    }
                                }
                                continue;
                            }
                            let reloaded = restore(&checkpoint);
                            assert_eq!(reloaded.checkpoint(TURN50_DEPS), checkpoint);
                            assert_eq!(reloaded.saved_order_focus().unwrap().slot, 6);
                            assert_eq!(reloaded.saved_move_state.as_ref(), Some(&expected));
                        }
                    }
                }
            }
            if let Some(path) = slot18_export {
                std::fs::write(path, format!("{{{}}}\n", slot18_boundaries.join(","))).unwrap();
            }
            if let Some(path) = slot9_export {
                std::fs::write(path, format!("{{{}}}\n", slot9_boundaries.join(","))).unwrap();
            }
            if let Some(path) = slot6_export {
                std::fs::write(path, format!("{{{}}}\n", slot6_boundaries.join(","))).unwrap();
            }
        };
        let direct = restore(&base);
        let selected = direct.saved_initial_focus((53, 9)).unwrap();
        check_departure(direct, selected);
        if combat_export.is_some() || founding_export.is_some() || arrival_export.is_some() {
            return;
        }
        for (prior_wait, actor, next) in [(false, 9, 6), (true, 6, 26)] {
            let mut session = restore(&base);
            let initial_focus = session.saved_initial_focus((61, 5)).unwrap();
            assert_eq!(initial_focus.slot, 9);
            let unit = if prior_wait {
                send(
                    &mut session,
                    Command::Wait {
                        unit: initial_focus,
                    },
                );
                session.saved_order_focus().unwrap()
            } else {
                initial_focus
            };
            assert_eq!(unit.slot, actor);
            let mut expected = session.saved_move_state.clone().unwrap();
            let mut view = session.view().observation;
            let crt = session.game.world.combat_rng.clone();

            let result = send(&mut session, Command::Skip { unit });
            assert_eq!(result.result, Some(OrderResult::Skipped));
            assert_eq!(session.saved_order_focus().unwrap().slot, next);
            expected.units[actor].raw[10] = 3;
            expected.units[actor].raw[13] = 255;
            assert_eq!(session.saved_move_state.as_ref().unwrap(), &expected);
            assert_eq!(expected.units[9].raw[7] & 64 != 0, prior_wait);
            view.last_result = Some(OrderResult::Skipped);
            view.units
                .iter_mut()
                .find(|unit| unit.index == actor)
                .unwrap()
                .moves_left = 0;
            assert_eq!(session.view().observation, view);
            assert_eq!(session.game.world.combat_rng.state(), crt.state());
            assert_eq!(session.game.world.combat_rng.draws(), crt.draws());

            let checkpoint = session.checkpoint(TURN50_DEPS);
            let restored = restore(&checkpoint);
            assert_eq!(restored.checkpoint(TURN50_DEPS), checkpoint);
            assert_eq!(restored.view(), session.view());
            assert_eq!(restored.saved_order_focus(), session.saved_order_focus());
            assert_eq!(restored.saved_move_state.as_ref(), Some(&expected));
            if prior_wait {
                let selected = restored.saved_order_focus().unwrap();
                check_departure(restored, selected);
            }
        }
    }

    #[test]
    fn installed_turn51_skip_before_and_after_wait_replays() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV9);
    }

    #[test]
    fn installed_turn51_city_to_field_stack_replays() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV10);
    }

    #[test]
    fn installed_turn51_civ5_exhaustion_preserves_60_tiles() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV11);
    }

    #[test]
    fn installed_turn51_civ5_combat_retains_60_tiles_and_replays() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV12);
    }

    #[test]
    fn installed_turn51_civ7_founding_remains_hidden_and_replays() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV13);
    }

    #[test]
    fn installed_turn51_civ7_stack_refusal_preserves_saved_view() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV14);
    }

    #[test]
    fn installed_turn51_civ7_slot42_refusal_preserves_saved_view() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV15);
    }

    #[test]
    fn installed_turn51_civ7_retries_reach_human_turn52() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV16);
    }

    #[test]
    fn installed_turn52_round_close_refreshes_saved_movement() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV17);
    }

    #[test]
    fn installed_turn52_field_stack_focus_wait_and_skip() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV18);
    }

    #[test]
    fn installed_turn52_slot36_wait_and_skip() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV19);
    }

    #[test]
    fn installed_turn52_slot18_wait_and_skip() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV20);
    }

    #[test]
    fn installed_turn52_slot9_wait_and_skip() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV21);
    }

    #[test]
    fn installed_turn52_slot6_wait_skip_and_selector_reset() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV22);
    }

    #[test]
    fn installed_turn52_civ5_combat_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV23);
    }

    #[test]
    fn installed_turn52_civ6_founding_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV24);
    }

    #[test]
    fn installed_turn52_civ7_arrival_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV25);
    }

    #[test]
    fn installed_turn53_annual_refresh_and_opening_focus() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV26);
    }

    #[test]
    fn installed_turn53_field_stack_wait_and_skip() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV27);
    }

    #[test]
    fn installed_turn53_slot18_wait_and_skip() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV28);
    }

    #[test]
    fn installed_turn53_slot9_wait_and_skip() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV29);
    }

    #[test]
    fn installed_turn53_slot6_wait_skip_and_selector_reset() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV30);
    }

    #[test]
    fn installed_turn53_civ7_arrival_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV31);
    }

    #[test]
    fn installed_turn53_civ7_west_exhaustion_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV32);
    }

    #[test]
    fn installed_turn54_annual_refresh_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV33);
    }

    #[test]
    fn installed_turn54_civ2_founding_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV34);
    }

    #[test]
    fn installed_turn54_opening_and_stack_input_keep_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV35);
    }

    #[test]
    fn installed_turn54_remaining_inputs_keep_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV36);
    }

    #[test]
    fn installed_turn54_civ5_founding_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV37);
    }

    #[test]
    fn installed_turn54_civ7_arrival_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV38);
    }

    #[test]
    fn installed_turn55_annual_and_opening_orders_keep_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV39);
    }

    #[test]
    fn installed_turn55_remaining_orders_keep_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV40);
    }

    #[test]
    fn installed_turn55_civ7_arrival_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV41);
    }

    #[test]
    fn installed_turn55_civ7_second_south_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV42);
    }

    #[test]
    fn installed_turn56_annual_naval_arrival_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV43);
    }

    #[test]
    fn installed_turn56_human_inputs_keep_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV44);
    }

    #[test]
    fn installed_turn56_civ7_city_entry_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV45);
    }

    #[test]
    fn installed_turn56_civ7_south_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV46);
    }

    #[test]
    fn installed_turn56_civ7_east_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV47);
    }

    #[test]
    fn installed_turn57_annual_refresh_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV48);
    }

    #[test]
    fn installed_turn57_human_discovery_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV49);
    }

    #[test]
    fn installed_turn57_post_research_opening_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV50);
    }

    #[test]
    fn installed_turn57_civ7_west_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV51);
    }

    #[test]
    fn installed_turn57_civ7_founding_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV52);
    }

    #[test]
    fn installed_turn57_civ7_reinforcement_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV53);
    }

    #[test]
    fn installed_turn58_annual_refresh_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV54);
    }

    #[test]
    fn installed_turn58_civ2_arrival_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV55);
    }

    #[test]
    fn installed_turn58_opening_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV56);
    }

    #[test]
    fn installed_turn58_civ5_city_entry_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV57);
    }

    #[test]
    fn installed_turn58_civ7_arrival_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV58);
    }

    #[test]
    fn installed_turn59_annual_refresh_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV59);
    }

    #[test]
    fn installed_turn59_civ2_founding_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV60);
    }

    #[test]
    fn installed_turn59_opening_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV61);
    }

    #[test]
    fn installed_turn59_civ5_movement_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV62);
    }

    #[test]
    fn installed_turn59_civ6_founding_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV63);
    }

    #[test]
    fn installed_turn59_civ7_arrival_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV64);
    }

    #[test]
    fn installed_turn60_annual_refresh_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV65);
    }

    #[test]
    fn installed_turn60_civ2_city_entry_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV66);
    }

    #[test]
    fn installed_turn60_opening_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV67);
    }

    #[test]
    fn installed_turn60_civ5_movement_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV68);
    }

    #[test]
    fn installed_turn60_civ6_city_entry_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV69);
    }

    #[test]
    fn installed_turn60_civ7_city_entry_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV70);
    }

    #[test]
    fn installed_turn60_civ7_arrival_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV71);
    }

    #[test]
    fn installed_turn61_annual_refresh_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV72);
    }

    #[test]
    fn installed_turn61_civ2_city_entry_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV73);
    }

    #[test]
    fn installed_turn61_opening_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV74);
    }

    #[test]
    fn installed_turn61_civ5_founding_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV75);
    }

    #[test]
    fn installed_turn61_civ5_arrival_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV76);
    }

    #[test]
    fn installed_turn61_civ7_west_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV77);
    }

    #[test]
    fn installed_turn61_civ7_east_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV78);
    }

    #[test]
    fn installed_turn61_civ7_followon_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV79);
    }

    #[test]
    fn installed_turn62_annual_refresh_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV80);
    }

    #[test]
    fn installed_turn62_civ2_arrival_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV81);
    }

    #[test]
    fn installed_turn62_opening_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV82);
    }

    #[test]
    fn installed_turn62_civ5_arrival_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV83);
    }

    #[test]
    fn installed_turn62_civ7_west_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV84);
    }

    #[test]
    fn installed_turn62_civ7_followon_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV85);
    }

    #[test]
    fn installed_turn62_civ7_east_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV86);
    }

    #[test]
    fn installed_turn63_annual_refresh_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV87);
    }

    #[test]
    fn installed_turn63_civ2_arrival_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV88);
    }

    #[test]
    fn installed_turn63_opening_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV89);
    }

    #[test]
    fn installed_turn63_civ5_arrival_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV90);
    }

    #[test]
    fn installed_turn63_civ6_entry_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV91);
    }

    #[test]
    fn installed_turn63_civ6_founding_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV92);
    }

    #[test]
    fn installed_turn64_annual_landing_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV93);
    }

    #[test]
    fn installed_turn64_opening_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV94);
    }

    #[test]
    fn installed_turn64_civ5_movement_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV95);
    }

    #[test]
    fn installed_turn65_annual_refresh_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV96);
    }

    #[test]
    fn installed_turn65_opening_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV97);
    }

    #[test]
    fn installed_turn65_civ5_arrival_keeps_saved_observation() {
        check_turn51_skip_and_moves(ScenarioKnowledgeRecipe::SavedNavalAllocationV98);
    }

    #[test]
    fn installed_opponent_combat_replays_without_revealing_a_tile() {
        let Some((snapshot, rules, events)) = installed_original() else {
            return;
        };
        let deps = "totengine-scenario-dependencies 1\nsaved-opponent-combat-test\n";
        let mut game = HumanSession::scenario_initialized_saved_opponent_combat(
            ScenarioInput {
                path: "Original/Ph_Auto2.SAV",
                snapshot: &snapshot,
                rules: rules.clone(),
                events: Some(events.clone()),
            },
            4,
            AiPolicy::BuiltIn1,
            7,
            deps,
        )
        .unwrap();
        assert_eq!(game.initializer().unwrap().schema(), 7);
        for slot in [6, 9, 26, 18] {
            let view = game.view();
            let unit = *view.units.iter().find(|unit| unit.slot == slot).unwrap();
            game.submit(Request {
                civ: 4,
                revision: view.revision,
                id: view.revision + 1,
                command: Command::Skip { unit },
            })
            .unwrap();
        }
        let revision = game.view().revision;
        game.submit(Request {
            civ: 4,
            revision,
            id: revision + 1,
            command: Command::EndTurn,
        })
        .unwrap();
        let initial = game.view();
        let mut prior = game.checkpoint(deps);
        let mut reached = false;
        for _ in 0..64 {
            assert_eq!(game.advance(1), 1);
            if game
                .game
                .log()
                .lines()
                .last()
                .unwrap()
                .contains(" C 5 move 20 22 46 = attack won")
            {
                reached = true;
                break;
            }
            prior = game.checkpoint(deps);
        }
        assert!(reached, "did not reach measured opponent battle");
        let after = game.view();
        let saved = game
            .saved_move_state
            .as_ref()
            .expect("battle keeps the saved projection");
        assert_eq!(initial.observation.seen, after.observation.seen);
        assert_eq!(initial.observation.units, after.observation.units);
        assert_eq!(after.observation.seen.iter().flatten().count(), 59);
        assert_eq!(saved.units[22].id(), 0);
        assert_eq!(
            (
                saved.units[20].x(),
                saved.units[20].y(),
                saved.units[20].damage()
            ),
            (23, 45, 0)
        );
        let index = game.game.world.map.stored_index(22, 46).unwrap();
        assert_eq!(saved.maps[0].tile_fields[6 * index + 1] & 1, 0);
        let restore = |text: &str| {
            HumanSession::restore_with(
                rules.clone(),
                deps,
                text,
                Some((&snapshot, Some(events.clone()))),
            )
            .unwrap()
        };
        // Vary only the combat CRT in a direct control. The observed
        // native seed-1 battle wounds the survivor without changing fog.
        let mut wounded = restore(&prior);
        wounded.game.world.combat_rng = crate::combat::CrtRand::new(1);
        assert_eq!(
            wounded.try_saved_opponent_move(
                5,
                Order::Move {
                    unit: 20,
                    to: (22, 46)
                }
            ),
            Some(OrderResult::Attacked { won: true })
        );
        assert_eq!(wounded.game.world.combat_rng.state(), 0x95475fb6);
        assert_eq!(wounded.game.world.units[20].damage, 5);
        assert_eq!(
            wounded.saved_move_state.as_ref().unwrap().units[20].damage(),
            5
        );
        assert_eq!(wounded.known_tiles, after.observation.seen);

        let mut eventful = restore(&prior);
        let unit = &eventful.game.world.units[22];
        let name = rules.unit_names()[usize::from(unit.type_id)];
        let script = format!("@IF\nUNITKILLED\nunit={name}\nattacker=ANYBODY\ndefender=ANYBODY\n@THEN\nTEXT\nObserved battle\nENDTEXT\n@ENDIF");
        eventful.game.events = Some(crate::events::EventEngine::new(
            tot_kit::parse_events(&script).unwrap(),
        ));
        let order = Order::Move {
            unit: 20,
            to: (22, 46),
        };
        let before = eventful.game.world.checksum();
        assert_eq!(eventful.try_saved_opponent_move(5, order), None);
        assert_eq!(eventful.game.world.checksum(), before);
        assert_eq!(eventful.game.world.combat_rng.state(), 7);
        assert!(eventful.game.events.as_ref().unwrap().log.is_empty());
        assert_eq!(
            eventful.game.submit(5, order),
            OrderResult::Attacked { won: true }
        );
        assert_eq!(eventful.game.events.as_ref().unwrap().log.len(), 1);

        let checkpoint = game.checkpoint(deps);
        let mut replay = restore(&prior);
        assert_eq!(replay.game.world.combat_rng.state(), 7);
        assert_eq!(replay.advance(1), 1);
        assert_eq!(game.game.world.combat_rng.state(), 0x0a14e6e2);
        assert_eq!(replay.checkpoint(deps), checkpoint);
        assert_eq!(restore(&checkpoint).view(), after);

        let mut reached_stack = false;
        for _ in 0..32 {
            assert_eq!(game.advance(1), 1);
            assert_eq!(replay.advance(1), 1);
            if game
                .game
                .log()
                .lines()
                .last()
                .unwrap()
                .contains(" C 7 move 4 9 45 = moved")
            {
                reached_stack = true;
                break;
            }
        }
        assert!(reached_stack, "did not reach measured field stack");
        let saved = game.saved_move_state.as_ref().unwrap();
        assert_eq!(game.game.world.units[4].moves_left, 0);
        assert_eq!(saved.units[4].stack_prev(), 7);
        assert_eq!(saved.units[7].stack_next(), 4);
        assert_eq!(game.view().observation.seen, initial.observation.seen);
        assert_eq!(game.checkpoint(deps), replay.checkpoint(deps));

        assert_eq!(game.advance(1), 1);
        assert_eq!(replay.advance(1), 1);
        assert!(game
            .game
            .log()
            .lines()
            .last()
            .unwrap()
            .contains(" C 7 move 7 8 46 = moved"));
        let saved = game
            .saved_move_state
            .as_ref()
            .expect("city arrival keeps the saved view");
        assert_eq!(saved.units[7].stack_next(), 24);
        assert_eq!(saved.units[24].stack_prev(), 7);
        assert_eq!(saved.units[4].stack_prev(), -1);
        assert_eq!(game.game.world.units[7].moves_left, 2);
        assert_eq!(game.view().observation.seen, initial.observation.seen);
        assert_eq!(game.checkpoint(deps), replay.checkpoint(deps));
        assert_eq!(game.advance(1), 1);
        assert_eq!(replay.advance(1), 1);
        assert!(game
            .game
            .log()
            .lines()
            .last()
            .unwrap()
            .contains(" C 7 move 24 9 45 = moved"));
        let saved = game
            .saved_move_state
            .as_ref()
            .expect("city departure keeps the saved view");
        assert_eq!(saved.units[24].stack_next(), 4);
        assert_eq!(saved.units[4].stack_prev(), 24);
        assert_eq!(saved.units[7].stack_next(), -1);
        assert_eq!(game.game.world.units[24].moves_left, 2);
        assert_eq!(game.view().observation.seen, initial.observation.seen);
        assert_eq!(game.checkpoint(deps), replay.checkpoint(deps));
        let before_partial_move = game.checkpoint(deps);
        let order = Order::Move {
            unit: 24,
            to: (10, 44),
        };
        for (seed, crt_after, outcome, position, spent) in [
            (0, 0x00269ec3, OrderResult::MovementExhausted, (9, 45), 3),
            (1, 0x0029e2c0, OrderResult::MovementExhausted, (9, 45), 3),
            (3, 0x00306aba, OrderResult::Moved, (10, 44), 7),
            (7, 0x003d7aae, OrderResult::Moved, (10, 44), 7),
        ] {
            let mut control = restore(&before_partial_move);
            control.game.world.combat_rng = crate::combat::CrtRand::new(seed);
            assert_eq!(control.try_saved_opponent_move(7, order), Some(outcome));
            assert_eq!(control.game.world.combat_rng.state(), crt_after);
            assert_eq!(control.game.world.combat_rng.draws(), 1);
            let unit = &control.game.world.units[24];
            assert_eq!((unit.x, unit.y), position);
            assert_eq!(unit.moves_left, 0);
            let saved = control.saved_move_state.as_ref().unwrap();
            assert_eq!(saved.units[24].raw[10], spent);
            assert_eq!(
                saved.units[24].stack_next(),
                if position == (9, 45) { 4 } else { -1 }
            );
            assert_eq!(control.view().observation.seen, initial.observation.seen);
        }

        let draws = game.game.world.combat_rng.draws();
        assert_eq!(game.advance(1), 1);
        assert!(game
            .game
            .log()
            .lines()
            .last()
            .unwrap()
            .contains(" C 7 move 24 10 44 = movement exhausted"));
        assert_eq!(game.game.world.combat_rng.state(), 0x23e1f21d);
        assert_eq!(game.game.world.combat_rng.draws(), draws + 1);
        assert_eq!(game.game.world.units[24].moves_left, 0);
        let saved = game.saved_move_state.as_ref().unwrap();
        assert_eq!((saved.units[24].x(), saved.units[24].y()), (9, 45));
        assert_eq!(saved.units[24].stack_next(), 4);
        assert_eq!(saved.units[24].raw[10], 3);
        assert_eq!(game.view().observation.seen, initial.observation.seen);
        let after_partial_move = game.checkpoint(deps);
        assert_eq!(replay.advance(1), 1);
        assert_eq!(replay.checkpoint(deps), after_partial_move);
        assert_eq!(restore(&after_partial_move).view(), game.view());
        assert_eq!(game.advance(1), 1);
        assert!(game
            .game
            .log()
            .lines()
            .last()
            .unwrap()
            .contains(" C 7 move 28 13 43 = moved"));
        let before_mountain = game.checkpoint(deps);
        let order = Order::Move {
            unit: 28,
            to: (15, 43),
        };
        for (seed, crt, outcome, position, spent) in [
            (0, 0x00269ec3, OrderResult::MovementExhausted, (13, 43), 3),
            (5, 0x36f2b4, OrderResult::Moved, (15, 43), 10),
        ] {
            let mut control = restore(&before_mountain);
            control.game.world.combat_rng = crate::combat::CrtRand::new(seed);
            assert_eq!(control.try_saved_opponent_move(7, order), Some(outcome));
            assert_eq!(control.game.world.combat_rng.state(), crt);
            assert_eq!(control.game.world.combat_rng.draws(), 1);
            let unit = &control.game.world.units[28];
            assert_eq!(
                (unit.x, unit.y, unit.moves_left),
                (position.0, position.1, 0)
            );
            assert_eq!(
                control.saved_move_state.as_ref().unwrap().units[28].raw[10],
                spent
            );
            assert_eq!(control.view().observation.seen, initial.observation.seen);
        }
        assert_eq!(replay.advance(1), 1);
        assert_eq!(replay.checkpoint(deps), before_mountain);
        assert_eq!(game.advance(1), 1);
        assert!(game
            .game
            .log()
            .lines()
            .last()
            .unwrap()
            .contains(" C 7 move 28 15 43 = movement exhausted"));
        assert_eq!(game.game.world.combat_rng.state(), 0x6f277c6c);
        let saved = game.saved_move_state.as_ref().unwrap();
        assert_eq!(
            (
                saved.units[28].x(),
                saved.units[28].y(),
                saved.units[28].raw[10]
            ),
            (13, 43, 3)
        );
        assert_eq!(game.view().observation.seen, initial.observation.seen);
        assert_eq!(replay.advance(1), 1);
        assert_eq!(replay.checkpoint(deps), game.checkpoint(deps));
        let mountain_crt = game.game.world.combat_rng.state();
        assert_eq!(game.advance(1), 1);
        assert!(game
            .game
            .log()
            .lines()
            .last()
            .unwrap()
            .contains(" C 7 move 29 9 43 = moved"));
        assert_eq!(game.game.world.combat_rng.state(), mountain_crt);
        let saved = game.saved_move_state.as_ref().unwrap();
        assert_eq!(
            (
                saved.units[29].x(),
                saved.units[29].y(),
                saved.units[29].raw[10]
            ),
            (9, 43, 3)
        );
        assert_eq!(game.game.world.units[29].moves_left, 0);
        assert_eq!(game.view().observation.seen, initial.observation.seen);
        assert_eq!(replay.advance(1), 1);
        assert_eq!(replay.checkpoint(deps), game.checkpoint(deps));
        for expected in [" C 7 move 33 10 42 = moved", " C 7 end = ended"] {
            assert_eq!(game.advance(1), 1);
            assert!(game.game.log().lines().last().unwrap().contains(expected));
            assert!(game.saved_move_state.is_some());
            assert_eq!(game.view().observation.seen, initial.observation.seen);
            assert_eq!(replay.advance(1), 1);
            assert_eq!(replay.checkpoint(deps), game.checkpoint(deps));
        }
        assert_eq!(game.cursor, 8);
        let before_round = game.checkpoint(deps);
        assert_eq!(game.game.world.turn, 43);
        let draws = game.game.world.combat_rng.draws();
        assert_eq!(game.advance(1), 1);
        assert_eq!(game.game.world.turn, 44);
        assert_eq!(game.game.world.combat_rng.state(), 0xd766ce46);
        assert_eq!(game.game.world.combat_rng.draws(), draws + 2);
        assert!(game.saved_move_state.is_some());
        assert_eq!(game.view().observation.seen, initial.observation.seen);
        assert_eq!(replay.advance(1), 1);
        let closed = game.checkpoint(deps);
        assert_eq!(replay.checkpoint(deps), closed);
        let mut restored = restore(&before_round);
        assert_eq!(restored.advance(1), 1);
        assert_eq!(restored.checkpoint(deps), closed);
        let mut deferred = restore(&before_round);
        deferred.saved_move_state.as_mut().unwrap().units[9].raw[7] |= 0x40;
        assert_eq!(deferred.advance(1), 1);
        assert_eq!(
            deferred.saved_move_state.as_ref().unwrap().units[9].attr() & 0x4000,
            0
        );
        assert_eq!(deferred.checkpoint(deps), closed);
        let mut eventful = restore(&before_round);
        eventful.game.events = Some(crate::events::EventEngine::new(
            tot_kit::parse_events(
                "@IF\nTURN\nturn=44\n@THEN\nTEXT\nRound starts.\nENDTEXT\n@ENDIF",
            )
            .unwrap(),
        ));
        assert_eq!(eventful.advance(1), 1);
        assert!(eventful.saved_move_state.is_none());
        assert_eq!(eventful.game.events.as_ref().unwrap().log.len(), 1);
        assert_eq!(eventful.game.world.turn, 44);

        for _ in 0..32 {
            if game.phase() == Phase::Human {
                break;
            }
            assert!(game.saved_move_state.is_some());
            assert_eq!(game.view().observation.seen, initial.observation.seen);
            assert_eq!(game.advance(1), 1);
            assert_eq!(replay.advance(1), 1);
            assert_eq!(replay.checkpoint(deps), game.checkpoint(deps));
        }
        assert_eq!(game.phase(), Phase::Human);
        assert_eq!(game.game.world.turn, 44);
        let saved = game.saved_move_state.as_ref().unwrap();
        assert_eq!(game.view().observation.seen, initial.observation.seen);
        assert!(game.decision.is_none());
        for slot in [6, 9, 18, 26] {
            assert_eq!(saved.units[slot].raw[10], 0);
            assert_eq!(game.game.world.units[slot].moves_left, 3);
        }
        let checkpoint = game.checkpoint(deps);
        assert_eq!(restore(&checkpoint).view(), game.view());
        let mut moving = restore(&checkpoint);
        let actor = *moving
            .view()
            .units
            .iter()
            .find(|unit| unit.slot == 18)
            .unwrap();
        let before = moving.saved_move_state.as_ref().unwrap().clone();
        let request = Request {
            civ: 4,
            id: 201,
            revision: moving.view().revision,
            command: Command::Move {
                unit: actor,
                to: (50, 8),
            },
        };
        assert_eq!(
            moving.submit(request).unwrap().result,
            Some(OrderResult::Moved)
        );
        let after = moving.saved_move_state.as_ref().unwrap();
        let raw = &after.units[18].raw;
        assert_eq!(
            (
                after.units[18].x(),
                after.units[18].y(),
                raw[6],
                raw[10],
                raw[13]
            ),
            (50, 8, 64, 6, 6)
        );
        assert_eq!(moving.game.world.units[18].moves_left, 0);
        let changes = |before: &[u8], after: &[u8]| -> Vec<(usize, u8, u8)> {
            before
                .iter()
                .zip(after)
                .enumerate()
                .filter_map(|(index, (&a, &b))| (a != b).then_some((index, a, b)))
                .collect()
        };
        assert_eq!(
            changes(&before.units[18].raw, &after.units[18].raw),
            [(0, 51, 50), (2, 9, 8), (6, 0, 64), (10, 0, 6), (13, 255, 6)]
        );
        assert_eq!(
            changes(&before.maps[0].tile_fields, &after.maps[0].tile_fields),
            [(2068, 0, 16), (2071, 0, 1), (2075, 240, 64), (2311, 1, 0)]
        );
        let area = before.map_header.surface();
        assert_eq!(
            changes(&before.maps[0].visibility, &after.maps[0].visibility),
            [(3 * area + 345, 0, 1), (3 * area + 385, 1, 0)]
        );
        assert_eq!(moving.view().observation.seen.iter().flatten().count(), 60);
        assert_eq!(restore(&moving.checkpoint(deps)).view(), moving.view());

        let unit = *game
            .view()
            .units
            .iter()
            .find(|unit| unit.slot == 18)
            .unwrap();
        assert_eq!(
            game.submit(Request {
                civ: 4,
                id: 200,
                revision: game.view().revision,
                command: Command::Skip { unit },
            })
            .unwrap()
            .result,
            Some(OrderResult::Skipped)
        );
        let stopped = game.saved_move_state.as_ref().unwrap();
        assert_eq!(
            (stopped.units[18].moves_spent(), stopped.units[18].raw[13]),
            (3, 255)
        );
        assert_eq!(game.view().observation.seen.iter().flatten().count(), 59);
        assert_eq!(restore(&game.checkpoint(deps)).view(), game.view());
    }
}
