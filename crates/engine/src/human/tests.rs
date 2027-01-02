use super::*;
use crate::rng::GameRng;

fn rules() -> Rules {
    tot_kit::parse_rules(&format!(
        "{}\n{}",
        include_str!("../../tests/fixtures/campaign-rules.txt"),
        include_str!("../../tests/fixtures/builtin-settings.txt")
    ))
}
fn config() -> NewGameConfig {
    NewGameConfig {
        gameplay_seed: 7,
        world: crate::worldgen::WorldConfig {
            seed: 7,
            ..Default::default()
        },
        ..Default::default()
    }
}
fn session(human: u8) -> HumanSession {
    HumanSession::generated(config(), rules(), human).unwrap()
}

#[test]
fn human_view_discloses_only_outgoing_known_contacts() {
    let mut cfg = config();
    cfg.civilizations = 6;
    let mut session = HumanSession::generated(cfg, rules(), 1).unwrap();
    let world = &mut session.game.world;
    world.diplomacy = [[0; 8]; 8];
    world.diplomacy[1][0] = 1;
    world.diplomacy[1][1] = 1;
    world.diplomacy[2][1] = 1 | 4;
    world.diplomacy[1][3] = 1 | 4 | 8;
    world.diplomacy[1][4] = 1 | 0x2000;
    world.diplomacy[1][5] = 1 | 4 | 0x2000;
    world.diplomacy[1][6] = 1 | 4 | 0x1000;
    world.diplomacy[1][7] = 1 | 4;
    let checkpoint = session.checkpoint("assets");
    let contacts = session.view().contacts;
    assert_eq!(
        contacts
            .iter()
            .map(|c| (c.civilization, c.relationship))
            .collect::<Vec<_>>(),
        [
            (3, ContactRelationship::Alliance),
            (4, ContactRelationship::War),
            (5, ContactRelationship::Unspecified),
            (6, ContactRelationship::Peace),
        ]
    );
    for contact in contacts {
        assert_eq!(
            contact.name,
            session.game.world.civ_name(contact.civilization)
        );
    }
    assert_eq!(session.checkpoint("assets"), checkpoint);
}

/// NEGOTIATION (#870): a clause for the person and the contact, in this direction, takes the talks
/// away; any other leaves them. A checkpoint with talks from before that rule replays.
#[test]
fn a_scenario_may_forbid_peace_talks() {
    let bytes = crate::tests_support::synthetic_peace_save(50);
    let names = {
        let world = crate::boot(&tot_kit::parse_sav(&bytes).unwrap(), 0);
        [world.civ_name(1), world.civ_name(2)]
    };
    assert!(names.iter().all(|n| !n.is_empty()));
    let events = |talker: &str, listener: &str| {
        let text = format!(
            "@IF\nNEGOTIATION\ntalker={talker}\ntalkertype=HumanOrComputer\n\
             listener={listener}\nlistenertype=HumanOrComputer\n@THEN\n@ENDIF\n"
        );
        crate::events::EventEngine::new(tot_kit::parse_events(&text).unwrap())
    };
    let start = |events| {
        let policy = crate::campaign::AiPolicy::BuiltIn1;
        HumanSession::scenario("peace.sav", &bytes, rules(), events, 1, policy, 7).unwrap()
    };
    let send = |session: &mut HumanSession, command| {
        session.submit(Request {
            civ: 1,
            id: session.next_request_id().unwrap(),
            revision: session.view().revision,
            command,
        })
    };
    let research = |session: &mut HumanSession| {
        if let Some(Decision::Research { id, available, .. }) = session.view().decision {
            let advance = available[0];
            let decision = id;
            send(session, Command::Research { decision, advance }).unwrap();
        }
    };
    let [ours, theirs] = &names;
    for (clause, open) in [
        (None, true),
        (Some(events(ours, theirs)), false),
        (Some(events("ANYBODY", "anybody")), false),
        (Some(events(theirs, ours)), true),
        (Some(events(ours, "Nobody Here")), true),
    ] {
        let mut session = start(clause);
        research(&mut session);
        let contact = session.view().contacts[0].clone();
        assert_eq!(
            (contact.civilization, contact.peace_talks_available),
            (2, open)
        );
        assert_eq!(contact.relationship, ContactRelationship::War);
        let before = session.checkpoint("assets");
        let answer = send(&mut session, Command::BeginTalks { other: 2 });
        assert_eq!(answer.is_ok(), open, "{answer:?}");
        assert_eq!(session.checkpoint("assets") != before, open);
    }
    // As an older build let it happen.
    let mut session = start(Some(events(ours, theirs)));
    research(&mut session);
    session.replaying = true;
    send(&mut session, Command::BeginTalks { other: 2 }).unwrap();
    session.replaying = false;
    let old = session.checkpoint("assets");
    let mut back = HumanSession::restore_with(
        rules(),
        "assets",
        &old,
        Some((&bytes, Some(events(ours, theirs)))),
    )
    .unwrap();
    assert_eq!(back.checkpoint("assets"), old);
    // The talks go on to their end; new ones are refused.
    for reply in [
        TalksReply::PreviewPeace,
        TalksReply::Back,
        TalksReply::Leave,
    ] {
        let Some(Decision::Talks { id: decision, .. }) = back.view().decision else {
            panic!("talks are open");
        };
        send(&mut back, Command::ReplyToTalks { decision, reply }).unwrap();
    }
    assert!(send(&mut back, Command::BeginTalks { other: 2 }).is_err());
}

#[test]
fn peace_talks_replay_pending_and_resolved_stages() {
    let send = |session: &mut HumanSession, command| {
        session.submit(Request {
            civ: 1,
            id: session.next_request_id().unwrap(),
            revision: session.view().revision,
            command,
        })
    };
    for (attitude, expected) in [(50, TalksStage::Accepted), (51, TalksStage::Refused)] {
        let bytes = crate::tests_support::synthetic_peace_save(attitude);
        let mut session = HumanSession::scenario(
            "peace.sav",
            &bytes,
            rules(),
            None,
            1,
            crate::campaign::AiPolicy::BuiltIn1,
            7,
        )
        .unwrap();
        if let Some(Decision::Research { id, available, .. }) = session.view().decision {
            send(
                &mut session,
                Command::Research {
                    decision: id,
                    advance: available[0],
                },
            )
            .unwrap();
        }
        let world = session.game.world.checksum();
        assert!(send(&mut session, Command::BeginTalks { other: 3 }).is_err());
        let response = send(&mut session, Command::BeginTalks { other: 2 }).unwrap();
        let Some(Decision::Talks {
            id,
            stage: TalksStage::Topics,
            ..
        }) = response.decision
        else {
            panic!("expected topics");
        };
        assert!(send(
            &mut session,
            Command::ReplyToTalks {
                decision: id,
                reply: TalksReply::OfferPeace
            }
        )
        .is_err());
        let response = send(
            &mut session,
            Command::ReplyToTalks {
                decision: id,
                reply: TalksReply::PreviewPeace,
            },
        )
        .unwrap();
        let Some(Decision::Talks {
            id: proposal,
            stage: TalksStage::Proposal,
            ..
        }) = response.decision
        else {
            panic!("expected proposal");
        };
        assert!(send(
            &mut session,
            Command::ReplyToTalks {
                decision: id,
                reply: TalksReply::OfferPeace
            }
        )
        .is_err());
        let request = Request {
            civ: 2,
            id: session.next_request_id().unwrap(),
            revision: session.view().revision,
            command: Command::ReplyToTalks {
                decision: proposal,
                reply: TalksReply::OfferPeace,
            },
        };
        assert!(session.submit(request).is_err());
        assert!(session
            .submit(Request {
                civ: 1,
                revision: request.revision - 1,
                ..request
            })
            .is_err());
        assert_eq!(session.game.world.checksum(), world);

        let saved = session.checkpoint("assets");
        let mut restored =
            HumanSession::restore_with(rules(), "assets", &saved, Some((&bytes, None))).unwrap();
        assert_eq!(restored.view(), session.view());
        let offer = Request { civ: 1, ..request };
        let response = session.submit(offer).unwrap();
        assert_eq!(restored.submit(offer).unwrap(), response);
        assert_eq!(restored.submit(offer).unwrap(), response);
        let settled = session.checkpoint("assets");
        assert_eq!(restored.checkpoint("assets"), settled);
        assert_eq!(
            HumanSession::restore_with(rules(), "assets", &settled, Some((&bytes, None)))
                .unwrap()
                .view(),
            session.view()
        );
        assert!(
            matches!(response.decision, Some(Decision::Talks { stage, .. }) if stage == expected)
        );
        if expected == TalksStage::Accepted {
            assert_eq!(session.game.world.diplomacy[1][2], 0x4005);
            assert_eq!(session.game.world.diplomacy[2][1], 0x4005);
        } else {
            assert_eq!(session.game.world.checksum(), world);
        }
    }
}

#[test]
fn opponent_policy_is_recorded_and_round_trips_through_checkpoints() {
    // The default policy's checkpoints stay byte-identical to pre-#261 ones.
    let mut a = session(1);
    choose(&mut a);
    let text = a.checkpoint("assets");
    assert!(text.contains("\npolicy builtin-1\n"), "{text}");
    assert_eq!(
        HumanSession::restore(rules(), "assets", &text)
            .unwrap()
            .checkpoint("assets"),
        text
    );
    // An ai-v1 line-up records its policy and replays identically.
    let mut b =
        HumanSession::generated_with_policy(config(), rules(), 1, crate::campaign::AiPolicy::AiV1)
            .unwrap();
    choose(&mut b);
    let text = b.checkpoint("assets");
    assert!(text.contains("\npolicy ai-v1\n"), "{text}");
    assert_eq!(
        HumanSession::restore(rules(), "assets", &text)
            .unwrap()
            .checkpoint("assets"),
        text
    );
}
fn send(s: &mut HumanSession, command: Command) -> Request {
    let r = Request {
        civ: s.human,
        revision: s.revision,
        id: s.receipts.len() as u64 + 1,
        command,
    };
    s.submit(r).unwrap();
    r
}
fn choose(s: &mut HumanSession) {
    while let Some(Decision::Research { id, available, .. }) = s.decision.clone() {
        send(
            s,
            Command::Research {
                decision: id,
                advance: available[0],
            },
        );
    }
}
fn ready(s: &mut HumanSession, budget: usize) {
    for _ in 0..2000 {
        if s.phase() != Phase::Opponents {
            return;
        }
        assert!(s.advance(budget) > 0);
    }
    panic!("opponents never returned control");
}
fn round_trip(s: &HumanSession) -> HumanSession {
    let checkpoint = s.checkpoint("authored-test-resources-v1");
    let restored =
        HumanSession::restore(rules(), "authored-test-resources-v1", &checkpoint).unwrap();
    assert_eq!(restored.view(), s.view());
    assert_eq!(
        restored.checkpoint("authored-test-resources-v1"),
        checkpoint
    );
    assert_eq!(restored.game.log(), s.game.log());
    restored
}

#[test]
fn thinking_polling_rejections_and_retries_are_inert() {
    let mut s = session(1);
    let before = s.checkpoint("assets");
    let view = s.view();
    for _ in 0..300 {
        assert_eq!(s.view(), view);
        assert_eq!(s.advance(256), 0);
    }
    let base = Request {
        civ: 1,
        revision: 0,
        id: 1,
        command: Command::EndTurn,
    };
    for r in [
        base,
        Request { civ: 2, ..base },
        Request {
            revision: 99,
            ..base
        },
        Request {
            command: Command::Research {
                decision: 999,
                advance: 0,
            },
            ..base
        },
    ] {
        assert!(s.submit(r).is_err());
        assert_eq!(s.checkpoint("assets"), before);
    }
    let Some(Decision::Research { id, available, .. }) = s.decision.clone() else {
        panic!()
    };
    let r = Request {
        command: Command::Research {
            decision: id,
            advance: available[0],
        },
        ..base
    };
    let response = s.submit(r).unwrap();
    let after = s.checkpoint("assets");
    assert_eq!(s.submit(r).unwrap(), response);
    assert!(s
        .submit(Request {
            command: Command::EndTurn,
            ..r
        })
        .is_err());
    assert_eq!(s.checkpoint("assets"), after);
    let restored = round_trip(&s);
    let mut restored = restored;
    assert_eq!(
        restored.submit(r).unwrap(),
        response,
        "receipt survives load"
    );
}

#[test]
fn named_founding_is_explicit_atomic_and_replayable() {
    let mut s = session(1);
    choose(&mut s);
    let unit = s.view().units[0];
    let before = s.checkpoint("assets");
    for bad in [
        Entity {
            id: unit.id + 100,
            ..unit
        },
        s.game
            .world
            .units
            .iter()
            .enumerate()
            .find(|(_, u)| u.owner == 2)
            .map(|(slot, u)| Entity { slot, id: u.id })
            .unwrap(),
    ] {
        assert!(s
            .submit(Request {
                civ: 1,
                revision: s.revision,
                id: 2,
                command: Command::BeginFound { unit: bad }
            })
            .is_err());
        assert_eq!(s.checkpoint("assets"), before);
    }
    send(&mut s, Command::BeginFound { unit });
    let Some(Decision::Founding { id, .. }) = s.decision else {
        panic!()
    };
    assert_eq!(
        s.game.world.cities.len(),
        0,
        "no city before name acceptance"
    );
    let mut restored = round_trip(&s);
    let name = CityName::new("New Áthens = Τ 1").unwrap();
    let r = send(&mut s, Command::NameCity { decision: id, name });
    assert_eq!(restored.submit(r).unwrap(), s.receipts[&r.id].1);
    assert_eq!(s.game.world.cities[0].name, name.as_str());
    assert_eq!(s.game.world.units[unit.slot].id, 0);
    assert_eq!(s.game.world.checksum(), restored.game.world.checksum());
    let replay = Game::replay_human(config(), rules(), 1, s.game.log()).unwrap();
    assert_eq!(replay.world.checksum(), s.game.world.checksum());
    assert!(Game::replay_generated(config(), rules(), s.game.log()).is_err());
    assert!(Game::replay_human(config(), rules(), 2, s.game.log()).is_err());
    for name in ["", " padded", "line\nbreak", "zero\0byte", &"a".repeat(64)] {
        assert!(CityName::new(name).is_err());
    }
    assert!(CityName::from_hex("aaα").is_none());
}

#[test]
fn cancelling_founding_and_invalid_moves_do_not_spend_units_or_rng() {
    let mut s = session(1);
    choose(&mut s);
    let unit = s.view().units[0];
    let world = s.game.world.checksum();
    send(&mut s, Command::BeginFound { unit });
    let Some(Decision::Founding { id, .. }) = s.decision else {
        panic!()
    };
    send(&mut s, Command::CancelFound { decision: id });
    assert_eq!(s.game.world.checksum(), world);
    let before = s.checkpoint("assets");
    let r = Request {
        civ: 1,
        revision: s.revision,
        id: 4,
        command: Command::Move {
            unit,
            to: (u16::MAX, u16::MAX),
        },
    };
    assert!(s.submit(r).is_err());
    assert_eq!(s.checkpoint("assets"), before);
}

#[test]
fn ten_rounds_match_across_budgets_and_partial_opponent_checkpoints() {
    for human in [1, 3, 5] {
        let mut small = session(human);
        let mut large = session(human);
        ready(&mut small, 1);
        ready(&mut large, 256);
        assert_eq!(small.view(), large.view());
        assert_eq!(small.game.world.human_mask, 1 << human);
        choose(&mut small);
        choose(&mut large);
        let unit = small.view().units[0];
        send(&mut small, Command::BeginFound { unit });
        send(&mut large, Command::BeginFound { unit });
        let Some(Decision::Founding { id, .. }) = small.decision else {
            panic!()
        };
        let command = Command::NameCity {
            decision: id,
            name: CityName::new("Human capital").unwrap(),
        };
        send(&mut small, command);
        send(&mut large, command);
        let city = small.view().cities[0];
        // More human actions than the AI guard permits never end a human turn.
        let item = small
            .view()
            .observation
            .cities
            .iter()
            .find(|c| c.index == city.slot)
            .unwrap()
            .building
            .unwrap();
        for _ in 0..ACTION_CAP + 1 {
            send(&mut small, Command::Production { city, item });
            send(&mut large, Command::Production { city, item });
        }
        assert_eq!(small.phase(), Phase::Human);
        for _ in 0..10 {
            choose(&mut small);
            choose(&mut large);
            let old_request = send(&mut small, Command::EndTurn);
            send(&mut large, Command::EndTurn);
            assert!(small.advance(1) <= 1);
            small = round_trip(&small);
            let after = small.game.world.checksum();
            small.submit(old_request).unwrap();
            assert_eq!(
                small.game.world.checksum(),
                after,
                "late retry cannot end another turn"
            );
            ready(&mut small, 1);
            ready(&mut large, 256);
            assert_eq!(small.view(), large.view());
            assert_eq!(small.game.log(), large.game.log());
            assert_eq!(small.game.world.checksum(), large.game.world.checksum());
        }
        let replay = Game::replay_human(config(), rules(), human, small.game.log()).unwrap();
        assert_eq!(replay.world.checksum(), small.game.world.checksum());
        round_trip(&small);
    }
}

#[test]
fn invalid_checkpoint_replacement_is_atomic_and_binds_resources_rules_and_version() {
    let s = session(1);
    let before = s.checkpoint("assets");
    let changed_rules =
        tot_kit::parse_rules(&(tot_kit::emit_rules(&rules()) + "\n@EXTRA\nchanged\n"));
    assert!(HumanSession::restore(changed_rules, "assets", &before).is_err());
    assert!(HumanSession::restore(rules(), "different assets", &before).is_err());
    for bad in [
        before.replace("totengine-human 2", "totengine-human 999"),
        before.replace(
            &format!("engine {}", env!("CARGO_PKG_VERSION")),
            "engine 0.0.0",
        ),
        before.replace("end\n", ""),
        before.replace("world ", "world 0"),
        before.clone() + "junk\n",
    ] {
        assert!(HumanSession::restore(rules(), "assets", &bad).is_err());
        assert_eq!(s.checkpoint("assets"), before);
    }
}

#[test]
fn discovery_in_first_processed_city_banks_later_city_science_until_human_choice() {
    let mut s = session(1);
    choose(&mut s);
    // Authored controlled city-phase fixture, not native round timing parity.
    s.game.world.map.terrain.fill(2);
    for (civ, x, y) in [(1, 10, 10), (1, 30, 10), (2, 50, 10)] {
        let k = s.game.world.create_city(&s.game.rules, civ, x, y).unwrap();
        let c = &mut s.game.world.cities[k];
        c.size = 3;
        c.specialists = 3; // one scientist
        c.worked = 1 << 20;
    }
    for civ in [1, 2] {
        s.game.world.research[civ].target = 0;
        s.game.world.research[civ].progress = (s
            .game
            .world
            .research_cost(&s.game.rules, civ as u8)
            .unwrap()
            - 1) as i16;
    }
    s.cursor = 8; // Exercise actual atomic run_turn city processing.
    assert_eq!(s.advance(1), 1);
    assert_eq!(s.game.world.research[1].target, -1);
    assert!(s.game.world.cities[0].net_science > 0);
    assert_eq!(
        s.game.world.research[1].progress,
        s.game.world.cities[0].net_science as i16
    );
    assert_eq!(
        s.notices
            .iter()
            .filter(|n| matches!(n, Notice::Discovery(_)))
            .count(),
        1,
        "foreign discovery is absent"
    );
    assert!(s.notices.contains(&Notice::Discovery(0)));
    assert!(matches!(s.decision, Some(Decision::Research { .. })));
    let banked = s.game.world.research[1].progress;
    assert_eq!(s.advance(100), 0);
    choose(&mut s);
    assert_eq!(s.game.world.research[1].progress, banked);
}

#[test]
fn accepted_movement_replays_and_hidden_changes_do_not_enter_human_view() {
    let mut s = session(1);
    choose(&mut s);
    let unit = s.view().units[0];
    let u = &s.game.world.units[unit.slot];
    let to = [
        (1, -1),
        (2, 0),
        (1, 1),
        (0, 2),
        (-1, 1),
        (-2, 0),
        (-1, -1),
        (0, -2),
    ]
    .into_iter()
    .filter_map(|(dx, dy)| {
        let x = i32::from(u.x) + dx;
        let y = i32::from(u.y) + dy;
        (x >= 0 && y >= 0).then_some((x as u16, y as u16))
    })
    .find(|&to| {
        let mut world = s.game.world.clone();
        world.apply_order(
            &s.game.rules,
            None,
            1,
            Order::Move {
                unit: unit.slot,
                to,
            },
        ) == OrderResult::Moved
    })
    .unwrap();
    send(&mut s, Command::Move { unit, to });
    assert_eq!(
        (
            s.game.world.units[unit.slot].x,
            s.game.world.units[unit.slot].y
        ),
        to
    );
    round_trip(&s);
    let view = s.view();
    s.game.world.treasury[2] += 1000;
    for u in s.game.world.units.iter_mut().filter(|u| u.owner == 2) {
        u.moves_left = 999;
    }
    let hidden = view
        .observation
        .seen
        .iter()
        .position(Option::is_none)
        .unwrap();
    s.game.world.map.terrain[hidden] = (s.game.world.map.terrain[hidden] + 1) % 11;
    assert_eq!(s.build_view(true), view);
    // Simulate slot reuse while retaining the old client entity reference.
    s.game.world.units[unit.slot].id += 1;
    let before = s.checkpoint("assets");
    assert!(s
        .submit(Request {
            civ: 1,
            revision: s.revision,
            id: 99,
            command: Command::Move { unit, to }
        })
        .is_err());
    assert_eq!(s.checkpoint("assets"), before);
}

#[test]
fn elimination_stops_with_a_readable_phase() {
    let mut s = session(1);
    choose(&mut s);
    for u in s.game.world.units.iter_mut().filter(|u| u.owner == 1) {
        u.id = 0;
    }
    assert_eq!(s.phase(), Phase::Eliminated);
    assert_eq!(s.advance(1), 0);
}

#[test]
fn citizen_edits_are_immediate_atomic_and_replayable() {
    let mut s = session(1);
    choose(&mut s);
    let unit = s.view().units[0];
    send(&mut s, Command::BeginFound { unit });
    let Some(Decision::Founding { id, .. }) = s.decision else {
        panic!()
    };
    send(
        &mut s,
        Command::NameCity {
            decision: id,
            name: CityName::new("Citizens").unwrap(),
        },
    );
    let city = s.view().cities[0];
    // Human named founding allocates citizens without mutating on inspection.
    // An explicit centre command requests another automatic allocation.
    send(&mut s, Command::Worker { city, tile: 20 });
    let before = s.view();
    let tile = before.city_citizens[0]
        .radius
        .iter()
        .take(20)
        .position(|t| t.worked)
        .unwrap() as u8;
    let turn = before.observation.turn;
    let treasury = before.observation.treasury;
    let random = (
        s.game.world.rng.state(),
        s.game.world.combat_rng.state(),
        s.game.world.combat_rng.draws(),
    );
    let checkpoint = s.checkpoint("authored-test-resources-v1");
    let mut restored = round_trip(&s);
    let r = send(&mut s, Command::Worker { city, tile });
    restored.submit(r).unwrap();
    assert_eq!(restored.view(), s.view());
    let v = s.view();
    assert_eq!(v.city_citizens[0].specialists, vec![1]);
    assert!(!v.city_citizens[0].radius[tile as usize].worked);
    assert_eq!(v.observation.turn, turn);
    assert_eq!(v.observation.treasury, treasury);
    assert_eq!(
        random,
        (
            s.game.world.rng.state(),
            s.game.world.combat_rng.state(),
            s.game.world.combat_rng.draws()
        )
    );
    assert!(
        v.observation.city_economy[0].food_surplus
            < before.observation.city_economy[0].food_surplus
    );
    let after = s.checkpoint("authored-test-resources-v1");
    assert_eq!(s.submit(r).unwrap().revision, s.revision);
    assert_eq!(after, s.checkpoint("authored-test-resources-v1"));
    for command in [
        Command::Specialist { city, slot: 0 },
        Command::Worker { city, tile: 21 },
        Command::Worker {
            city: Entity {
                id: city.id + 1,
                ..city
            },
            tile,
        },
    ] {
        let bad = Request {
            civ: 1,
            revision: s.revision,
            id: 99,
            command,
        };
        assert!(s.submit(bad).is_err());
        assert_eq!(s.checkpoint("authored-test-resources-v1"), after);
    }
    send(&mut s, Command::Worker { city, tile });
    assert!(s.view().city_citizens[0].specialists.is_empty());
    assert!(s.view().city_citizens[0].radius[tile as usize].worked);
    round_trip(&s);
    let replay = Game::replay_human(config(), rules(), 1, s.game.log()).unwrap();
    assert_eq!(replay.world.checksum(), s.game.world.checksum());
    assert_ne!(checkpoint, after);
    send(&mut s, Command::EndTurn);
    assert_eq!(s.advance(1), 1);
    let mut partial = round_trip(&s);
    ready(&mut s, 1);
    ready(&mut partial, 256);
    assert_eq!(s.view(), partial.view());
    assert_eq!(s.game.world.checksum(), partial.game.world.checksum());
    let own = s.view().city_citizens;
    assert!(s
        .game
        .world
        .city_citizens(&s.game.rules, 2, city.slot)
        .is_none());
    s.game.world.treasury[2] += 999;
    assert_eq!(s.build_view(true).city_citizens, own);
}

#[test]
fn authored_city_roles_blocked_tiles_and_food_debt_refresh_without_a_round() {
    let mut s = session(1);
    choose(&mut s);
    let unit = s.view().units[0];
    send(&mut s, Command::BeginFound { unit });
    let Some(Decision::Founding { id, .. }) = s.decision else {
        panic!()
    };
    send(
        &mut s,
        Command::NameCity {
            decision: id,
            name: CityName::new("Role fixture").unwrap(),
        },
    );
    // Authored size-five fixture for the new command boundary. Native arithmetic
    // is independently covered by the retained worker/finance/mood vectors.
    let w = &mut s.game.world;
    w.cities[0].size = 5;
    w.cities[0].worked = 0;
    w.refresh_city_totals(&s.game.rules, 0, false).unwrap();
    let tile = w
        .city_citizens(&s.game.rules, 1, 0)
        .unwrap()
        .radius
        .iter()
        .take(20)
        .position(|t| t.worked)
        .unwrap() as u8;
    w.edit_citizen(&s.game.rules, 1, 0, tile, false).unwrap();
    let entertainer = w.city_finance(&s.game.rules, 0);
    w.edit_citizen(&s.game.rules, 1, 0, 0, true).unwrap();
    let tax = w.city_finance(&s.game.rules, 0);
    assert_eq!(tax.taxes, entertainer.taxes + 3);
    assert_eq!(tax.luxuries, entertainer.luxuries - 2);
    w.edit_citizen(&s.game.rules, 1, 0, 0, true).unwrap();
    let science = w.city_finance(&s.game.rules, 0);
    assert_eq!(science.science, tax.science + 3);
    assert_eq!(science.taxes, tax.taxes - 3);
    w.edit_citizen(&s.game.rules, 1, 0, 0, true).unwrap();
    assert_eq!(w.city_finance(&s.game.rules, 0), entertainer);
    let before = w.checksum();
    assert!(w.edit_citizen(&s.game.rules, 2, 0, tile, false).is_err());
    assert!(w.edit_citizen(&s.game.rules, 1, 0, 16, true).is_err());
    assert_eq!(w.checksum(), before);
    // Foreign overlap blocks assignment without exposing that city's worker mask.
    let mut neighbour = w.cities[0].clone();
    neighbour.city_id += 100;
    neighbour.owner = 2;
    neighbour.worked = 1 << tile;
    w.cities.push(neighbour);
    let before = w.checksum();
    assert!(!w.city_citizens(&s.game.rules, 1, 0).unwrap().radius[tile as usize].available);
    assert!(w.edit_citizen(&s.game.rules, 1, 0, tile, false).is_err());
    assert_eq!(w.checksum(), before);
    w.cities.pop();
    // Taking every worker off the land creates food debt; restoring workers
    // clears it. No turn, growth or treasury collection is performed here.
    loop {
        let detail = w.city_citizens(&s.game.rules, 1, 0).unwrap();
        let Some(k) = detail.radius.iter().take(20).position(|t| t.worked) else {
            break;
        };
        w.edit_citizen(&s.game.rules, 1, 0, k as u8, false).unwrap();
    }
    assert!((w.cities[0].food_box as i16) < 0);
    assert_eq!(w.cities[0].size, 5);
    w.edit_citizen(&s.game.rules, 1, 0, 20, false).unwrap();
    assert_eq!(w.cities[0].food_box as i16, 0);
}

#[test]
fn excess_entertainers_count_in_immediate_finance_and_mood() {
    let mut s = session(1);
    choose(&mut s);
    let unit = s.view().units[0];
    send(&mut s, Command::BeginFound { unit });
    let Some(Decision::Founding { id, .. }) = s.decision else {
        panic!()
    };
    send(
        &mut s,
        Command::NameCity {
            decision: id,
            name: CityName::new("Large city").unwrap(),
        },
    );
    // Authored large-city boundary, not a claimed naturally grown campaign.
    let w = &mut s.game.world;
    let rules = &s.game.rules;
    for count in [16, 17, 20, 30, 63] {
        w.cities[0].size = count;
        w.cities[0].worked = u32::from(count) << 26;
        w.cities[0].specialists = 0x55555555;
        let totals = w.refresh_city_totals(rules, 0, false).unwrap();
        assert_eq!(
            w.city_citizens(rules, 1, 0).unwrap().specialists,
            vec![1; count as usize]
        );
        assert_eq!(
            w.split_city_trade(rules, 0, 0, 0).luxuries,
            2 * i32::from(count)
        );
        assert_eq!(
            totals.mood,
            crate::happiness::Happiness::default(),
            "all citizens are specialists"
        );
        let at = w
            .city_citizens(rules, 1, 0)
            .unwrap()
            .radius
            .iter()
            .take(20)
            .position(|t| t.available)
            .unwrap() as u8;
        let turn = w.turn;
        let rng = (w.rng.state(), w.combat_rng.state());
        let treasury = w.treasury;
        let storage = (w.cities[0].shield_box, w.cities[0].building);
        // Cross the excess boundary in both directions through real edits.
        w.edit_citizen(rules, 1, 0, at, false).unwrap();
        assert_eq!(
            w.city_citizens(rules, 1, 0).unwrap().specialists.len(),
            count as usize - 1
        );
        assert_eq!(
            w.split_city_trade(rules, 0, 0, 0).luxuries,
            2 * (i32::from(count) - 1)
        );
        w.edit_citizen(rules, 1, 0, at, false).unwrap();
        assert_eq!(
            w.city_citizens(rules, 1, 0).unwrap().specialists.len(),
            count as usize
        );
        assert_eq!(w.city_finance(rules, 0).luxuries, totals.finance.luxuries);
        assert_eq!(
            w.city_happiness_with_luxuries(rules, 0, totals.finance.luxuries),
            crate::happiness::Happiness::default()
        );
        // Packed roles can change, excess citizens remain entertainers.
        w.edit_citizen(rules, 1, 0, 0, true).unwrap();
        assert_eq!(
            w.split_city_trade(rules, 0, 0, 0).luxuries,
            2 * (i32::from(count) - 1)
        );
        assert_eq!(w.split_city_trade(rules, 0, 0, 0).taxes, 3);
        assert_eq!(
            (
                w.turn,
                w.treasury,
                w.rng.state(),
                w.combat_rng.state(),
                w.cities[0].shield_box,
                w.cities[0].building
            ),
            (turn, treasury, rng.0, rng.1, storage.0, storage.1)
        );
    }
}

#[test]
fn quoted_production_budget_survives_reload_and_resets_on_close() {
    let mut custom = rules();
    let cosmic = custom.sections.get_mut("COSMIC").unwrap();
    cosmic.rows[18] = vec!["50".into()];
    cosmic.raw_lines[18] = "50 ; authored switching penalty".into();
    let mut cfg = config();
    cfg.difficulty = 2;
    let mut s = HumanSession::generated(cfg, custom, 1).unwrap();
    choose(&mut s);
    let unit = s.view().units[0];
    send(&mut s, Command::BeginFound { unit });
    let Some(Decision::Founding { id, .. }) = s.decision else {
        panic!()
    };
    send(
        &mut s,
        Command::NameCity {
            decision: id,
            name: CityName::new("Budget").unwrap(),
        },
    );
    let city = s.view().cities[0];
    for _ in 0..40 {
        if s.view().city_production[0].stored >= 10 {
            break;
        }
        send(&mut s, Command::EndTurn);
        ready(&mut s, 256);
        choose(&mut s);
    }
    let initial = s.view().city_production[0].stored;
    assert!(initial >= 10);
    let quote = s.preview_production(city, -4).unwrap();
    assert_eq!(quote.retained, initial - initial / 2);
    let before = s.checkpoint("budget-resources");
    assert!(s
        .submit(Request {
            civ: 1,
            revision: s.revision,
            id: 999,
            command: Command::QuotedProduction {
                city,
                quote: crate::city_production::ProductionChangeQuote {
                    initial_shields: quote.initial_shields + 1,
                    ..quote
                }
            }
        })
        .is_err());
    assert_eq!(before, s.checkpoint("budget-resources"));
    send(&mut s, Command::QuotedProduction { city, quote });
    assert_eq!(s.view().production_context_city, Some(city));
    let checkpoint = s.checkpoint("budget-resources");
    let mut kept =
        HumanSession::restore(s.game.rules.clone(), "budget-resources", &checkpoint).unwrap();
    assert_eq!(checkpoint, kept.checkpoint("budget-resources"));
    let restored = kept.preview_production(city, 0).unwrap();
    assert_eq!(restored.retained, initial);
    send(
        &mut kept,
        Command::QuotedProduction {
            city,
            quote: restored,
        },
    );
    assert_eq!(kept.view().city_production[0].stored, initial);
    let turn = s.view().observation.turn;
    let gold = s.view().observation.treasury;
    let stored = s.view().city_production[0].stored;
    send(&mut s, Command::CloseProduction { city });
    assert_eq!(s.view().production_context_city, None);
    assert_eq!(s.view().city_production[0].stored, stored);
    assert_eq!(
        (s.view().observation.turn, s.view().observation.treasury),
        (turn, gold)
    );
    let reopened = s.preview_production(city, 0).unwrap();
    assert_eq!(reopened.retained, stored - stored / 2);
    let checkpoint = s.checkpoint("budget-resources");
    let resumed =
        HumanSession::restore(s.game.rules.clone(), "budget-resources", &checkpoint).unwrap();
    assert_eq!(resumed.preview_production(city, 0).unwrap(), reopened);
}

#[test]
fn quoted_buy_and_sale_continue_through_recorded_play_and_checkpoints() {
    let mut s = session(1);
    let bogus = crate::city_production::HurryQuote {
        city_id: 1,
        item: 0,
        stored: 0,
        required: 20,
        price: 1,
        treasury: 0,
    };
    let before = s.checkpoint("authored-test-resources-v1");
    assert!(s
        .submit(Request {
            civ: 1,
            revision: s.revision,
            id: 999,
            command: Command::Buy {
                city: Entity { slot: 0, id: 1 },
                quote: bogus
            }
        })
        .is_err());
    assert_eq!(before, s.checkpoint("authored-test-resources-v1"));
    choose(&mut s);
    let unit = s.view().units[0];
    send(&mut s, Command::BeginFound { unit });
    let Some(Decision::Founding { id, .. }) = s.decision else {
        panic!()
    };
    send(
        &mut s,
        Command::NameCity {
            decision: id,
            name: CityName::new("Production").unwrap(),
        },
    );
    let city = s.view().cities[0];
    send(&mut s, Command::Production { city, item: -4 });
    let quote = s.view().city_production[0].hurry.unwrap();
    assert!(quote.price > quote.treasury);
    let before = s.checkpoint("authored-test-resources-v1");
    assert!(s
        .submit(Request {
            civ: 1,
            revision: s.revision,
            id: 1000,
            command: Command::Buy { city, quote }
        })
        .is_err());
    assert_eq!(before, s.checkpoint("authored-test-resources-v1"));
    let mut affordable = None;
    for _ in 0..80 {
        let view = s.view();
        assert!(
            view.observation
                .city_economy
                .iter()
                .all(|e| e.buildings[0] & (1 << 4) == 0),
            "must buy before ordinary completion"
        );
        if let Ok(q) = view.city_production[0].hurry {
            if q.price <= q.treasury {
                affordable = Some(q);
                break;
            }
        }
        send(&mut s, Command::EndTurn);
        ready(&mut s, 256);
        choose(&mut s);
    }
    let quote = affordable.expect("normal tax income funds a remaining production quote");
    let mut resumed = round_trip(&s);
    let before = s.checkpoint("authored-test-resources-v1");
    for command in [
        Command::Buy {
            city: Entity {
                id: city.id + 1,
                ..city
            },
            quote,
        },
        Command::Buy {
            city,
            quote: crate::city_production::HurryQuote {
                price: quote.price - 1,
                ..quote
            },
        },
    ] {
        assert!(s
            .submit(Request {
                civ: 1,
                revision: s.revision,
                id: 1001,
                command
            })
            .is_err());
        assert_eq!(before, s.checkpoint("authored-test-resources-v1"));
    }
    let turn = s.view().observation.turn;
    let random = (s.game.world.rng.state(), s.game.world.combat_rng.state());
    let request = send(&mut s, Command::Buy { city, quote });
    resumed.submit(request).unwrap();
    assert_eq!(s.view(), resumed.view());
    assert_eq!(s.view().observation.turn, turn);
    assert_eq!(
        random,
        (s.game.world.rng.state(), s.game.world.combat_rng.state())
    );
    assert!(!s.game.world.cities[city.slot].has_building(4));
    assert_eq!(s.game.world.cities[city.slot].shield_box, quote.required);
    assert_eq!(s.view().city_production[0].turns, Some(0));
    let after = s.checkpoint("authored-test-resources-v1");
    s.submit(request).unwrap();
    assert_eq!(after, s.checkpoint("authored-test-resources-v1"));
    round_trip(&s);
    send(&mut s, Command::EndTurn);
    ready(&mut s, 256);
    choose(&mut s);
    assert!(
        s.game.world.cities[city.slot].has_building(4),
        "purchase completes in the following city phase"
    );
    let sale = s.view().city_production[0]
        .improvements
        .iter()
        .find(|(id, _)| *id == 4)
        .unwrap()
        .1
        .unwrap();
    let mut resumed = round_trip(&s);
    let request = send(&mut s, Command::Sell { city, quote: sale });
    resumed.submit(request).unwrap();
    assert_eq!(s.view(), resumed.view());
    assert!(!s.game.world.cities[city.slot].has_building(4));
    assert_eq!(s.view().observation.treasury, sale.treasury + sale.income);
    let after = s.checkpoint("authored-test-resources-v1");
    s.submit(request).unwrap();
    assert_eq!(after, s.checkpoint("authored-test-resources-v1"));
    assert!(s
        .submit(Request {
            civ: 1,
            revision: s.revision,
            id: 1002,
            command: Command::Sell { city, quote: sale }
        })
        .is_err());
    assert_eq!(after, s.checkpoint("authored-test-resources-v1"));
    let mut resumed = round_trip(&s);
    let request = send(&mut s, Command::EndTurn);
    resumed.submit(request).unwrap();
    ready(&mut s, 256);
    ready(&mut resumed, 1);
    assert_eq!(s.view(), resumed.view());
}

#[test]
fn explored_tiles_and_foreign_cities_remember_last_sight_without_hidden_updates() {
    let mut s = session(1);
    choose(&mut s);
    let unit = s.view().units[0];
    send(&mut s, Command::BeginFound { unit });
    let Some(Decision::Founding { id, .. }) = s.decision else {
        panic!()
    };
    send(
        &mut s,
        Command::NameCity {
            decision: id,
            name: CityName::new("Seen city").unwrap(),
        },
    );
    // An authored visibility fixture: first observe a foreign city and its tile.
    let mut foreign = s.game.world.cities[0].clone();
    foreign.city_id += 100;
    foreign.owner = 2;
    foreign.known_to = 0;
    foreign.name = "Last seen".into();
    s.game.world.cities[0].city_id = 0;
    s.game.world.units[unit.slot].owner = 1;
    s.game.world.units[unit.slot].x = foreign.x;
    s.game.world.units[unit.slot].y = foreign.y;
    s.game.world.cities.push(foreign);
    s.game.world.units[unit.slot].id = unit.id;
    s.remember();
    let old = s.build_view(true);
    assert_eq!(old.observation.cities[0].name, "Last seen");
    let (x, y) = (s.game.world.cities[1].x, s.game.world.cities[1].y);
    let tile = s.game.world.map.stored_index(x, y).unwrap();
    // Remove own sight while preserving explored-map bits.
    for u in &mut s.game.world.units {
        if u.owner == 1 {
            u.id = 0;
        }
    }
    let hidden = &mut s.game.world.cities[1];
    hidden.size += 3;
    hidden.name = "Secret renamed city".into();
    hidden.owner = 3;
    s.game.world.map.road[tile] = !s.game.world.map.road[tile];
    s.remember();
    let now = s.build_view(true);
    assert_eq!(now.observation.cities, old.observation.cities);
    assert_eq!(now.observation.seen, old.observation.seen);
    assert_eq!(now.known_cities, old.known_cities);
    // A reused slot outside sight must not change the remembered identity.
    s.game.world.cities[1].city_id += 1;
    s.remember();
    assert_eq!(s.build_view(true).known_cities, old.known_cities);
    s.known_cities.clear();
    s.remember();
    assert!(
        s.build_view(true).observation.cities.is_empty(),
        "new city on an explored tile stays hidden"
    );
    // Re-establish actual sight and refresh both city and terrain memory.
    s.game.world.units[unit.slot].id = unit.id;
    s.remember();
    let seen = s.build_view(true);
    assert_eq!(seen.observation.cities[0].name, "Secret renamed city");
    assert_ne!(seen.observation.seen[tile], old.observation.seen[tile]);
    // Replacing a destroyed city at the same visible position removes its old slot.
    let mut replacement = s.game.world.cities[1].clone();
    replacement.city_id += 1;
    s.game.world.cities[1].city_id = 0;
    s.game.world.cities.push(replacement);
    s.remember();
    let replaced = s.build_view(true);
    assert_eq!(replaced.observation.cities.len(), 1);
    assert_eq!(replaced.observation.cities[0].index, 2);
}

#[test]
fn rate_commands_validate_commit_retry_and_survive_checkpoints() {
    use crate::rates::RatesView;
    let mut s = session(1);
    choose(&mut s);
    let start = s.view().rates.expect("human rates");
    assert_eq!(
        start,
        RatesView {
            government: 1,
            cap: 6,
            tax: 4,
            luxury: 0,
            science: 6
        }
    );
    let before = s.checkpoint("assets");
    // Illegal splits are rejected atomically: no revision, log or receipt change.
    for (science, tax) in [(7, 3), (6, 5), (1, 2), (0, 11)] {
        let r = Request {
            civ: 1,
            revision: s.revision,
            id: s.receipts.len() as u64 + 1,
            command: Command::Rates { science, tax },
        };
        assert!(s.submit(r).is_err(), "{science}/{tax}");
        assert_eq!(s.checkpoint("assets"), before);
        assert_eq!(s.view().rates, Some(start));
    }
    // A legal change commits, bumps the revision and shows the remainder as luxury.
    let legal = send(&mut s, Command::Rates { science: 3, tax: 4 });
    let view = s.view();
    assert_eq!(
        view.rates,
        Some(RatesView {
            tax: 4,
            luxury: 3,
            science: 3,
            ..start
        })
    );
    assert!(s.game.log().contains("rates 3 4 = rates-set"));
    // Retrying the same request returns the receipt; a changed payload is refused.
    let revision = s.revision;
    assert!(s.submit(legal).is_ok());
    assert_eq!(s.revision, revision);
    assert!(s
        .submit(Request {
            command: Command::Rates { science: 2, tax: 4 },
            ..legal
        })
        .is_err());
    // A no-op split is accepted without changing the shares.
    send(&mut s, Command::Rates { science: 3, tax: 4 });
    assert_eq!(s.view().rates.map(|r| r.luxury), Some(3));
    // Replaying the journal reproduces the same session.
    let restored = round_trip(&s);
    assert_eq!(restored.view().rates, s.view().rates);
}

#[test]
fn rate_quotes_are_immutable_and_match_the_committed_refresh() {
    let mut s = session(1);
    choose(&mut s);
    let unit = s.view().units[0];
    send(&mut s, Command::BeginFound { unit });
    let Some(Decision::Founding { id, .. }) = s.decision else {
        panic!()
    };
    send(
        &mut s,
        Command::NameCity {
            decision: id,
            name: CityName::new("Quoted").unwrap(),
        },
    );
    // Give the city trade so shares matter (authored input, no round trips).
    s.game.world.cities[0].size = 8;
    s.game.world.cities[0].worked = 8u32 << 26 | 0x3ff;
    let before = s.checkpoint("assets");
    let revision = s.revision;
    let a = s.preview_rates(6, 4).unwrap();
    let b = s.preview_rates(2, 4).unwrap();
    assert_eq!(s.checkpoint("assets"), before, "a quote changes nothing");
    assert_eq!(s.revision, revision);
    assert_eq!((a.tax, a.luxury, a.science), (4, 0, 6));
    assert_eq!((b.tax, b.luxury, b.science), (4, 4, 2));
    assert!(b.science_output <= a.science_output);
    assert!(b.luxuries >= a.luxuries);
    assert_eq!(a.treasury, s.view().observation.treasury);
    assert!(s.preview_rates(7, 3).is_err());
    assert!(s.preview_rates(6, 5).is_err());
    // The committed split refreshes the same city totals the quote predicted.
    for (science, tax) in [(5, 4), (2, 4), (3, 6)] {
        let quote = s.preview_rates(science, tax);
        let mut w = s.game.world.clone();
        let committed = w.set_rates(&s.game.rules, 1, science, tax);
        assert_eq!(committed.is_ok(), quote.is_ok());
        if let Ok(q) = quote {
            let city = &w.cities[0];
            assert_eq!(q.science_output, i32::from(city.net_science));
            assert!(q.luxuries + q.taxes + q.science_output > 0);
        }
    }
}

#[test]
fn goal_choices_and_anarchy_turn_are_view_facts() {
    let mut s = session(1);
    choose(&mut s);
    let v = s.view();
    assert_eq!(v.anarchy_choice_turn, None);
    assert!(!v.goal_choices.is_empty());
    assert!(v
        .goal_choices
        .iter()
        .all(|&a| s.game.world.goal_is_valid(&s.game.rules, 1, a)));
    let known = (0..100)
        .find(|&a| !v.goal_choices.contains(&a) && a != 89)
        .unwrap();
    assert!(!s.game.world.goal_is_valid(&s.game.rules, 1, known));
    let predicted = s.view().revolution_choice_turn;
    send(&mut s, Command::Revolution);
    let turn = s.game.world.turn;
    let due = s
        .view()
        .anarchy_choice_turn
        .expect("anarchy has a chooser turn");
    assert_eq!(due & 3, 0);
    assert!(due > turn);
    assert_eq!(
        predicted,
        Some(due),
        "the question can name the chooser turn"
    );
    // The chooser really opens at the predicted turn.
    while !matches!(s.decision, Some(Decision::Government { .. })) {
        next_round(&mut s);
    }
    assert_eq!(s.game.world.turn, due);
}

#[test]
fn reports_are_inert_own_civ_views_that_agree_with_the_quote() {
    let mut s = session(1);
    choose(&mut s);
    // Nothing to report before the first city; units are still counted.
    assert_eq!(
        s.report(ReportFamily::CityStatus),
        Report::CityStatus(vec![])
    );
    let start = s.view();
    let own_units = start
        .observation
        .units
        .iter()
        .filter(|u| u.owner == start.observation.civ)
        .count() as u32;
    let Report::Defense(at_start) = s.report(ReportFamily::Defense) else {
        panic!()
    };
    assert!(own_units > 0);
    assert_eq!(at_start.iter().map(|d| d.active).sum::<u32>(), own_units);
    assert!(at_start.iter().all(|d| d.building == 0));
    let unit = s.view().units[0];
    send(&mut s, Command::BeginFound { unit });
    let Some(Decision::Founding { id, .. }) = s.decision else {
        panic!()
    };
    send(
        &mut s,
        Command::NameCity {
            decision: id,
            name: CityName::new("Reported").unwrap(),
        },
    );
    // Authored buildings (temple, library) so maintenance is non-trivial.
    for b in [4usize, 6] {
        s.game.world.cities[0].buildings[b / 8] |= 1 << (b % 8);
    }
    let before = s.checkpoint("assets");
    let revision = s.revision;
    let view = s.view();
    let Report::CityStatus(rows) = s.report(ReportFamily::CityStatus) else {
        panic!()
    };
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].name, "Reported");
    assert!(view.cities.contains(&rows[0].city), "stable own-city link");
    assert_eq!(rows[0].item, view.observation.cities[0].building.unwrap());
    let Report::Trade {
        rows: trade,
        totals,
        ..
    } = s.report(ReportFamily::Trade)
    else {
        panic!()
    };
    assert_eq!(trade.len(), 1);
    // Palace (capital) + the authored temple and library.
    assert_eq!(trade[0].improvements, 3);
    assert!(trade[0].upkeep >= 0);
    assert_eq!(totals.treasury, view.observation.treasury);
    assert_eq!(totals.net(), totals.taxes - totals.upkeep);
    // The report and the rates quote agree on the current split.
    let r = view.rates.unwrap();
    let quote = s.preview_rates(r.science, r.tax).unwrap();
    assert_eq!(quote.science_output, totals.science);
    assert_eq!(quote.taxes, totals.taxes);
    assert_eq!(quote.maintenance, totals.upkeep);
    // Defense counts only own units and own builds.
    let Report::Defense(defense) = s.report(ReportFamily::Defense) else {
        panic!()
    };
    let own = view
        .observation
        .units
        .iter()
        .filter(|u| u.owner == view.observation.civ)
        .count() as u32;
    assert_eq!(defense.iter().map(|d| d.active).sum::<u32>(), own);
    assert_eq!(own, 0, "the founder was consumed");
    assert!(defense.windows(2).all(|w| w[0].unit_type < w[1].unit_type));
    if let Some(item) = view.observation.cities[0].building.filter(|i| *i >= 0) {
        assert_eq!(
            defense
                .iter()
                .find(|d| d.unit_type == item as u8)
                .map(|d| d.building),
            Some(1)
        );
    }
    // Reports are inert: no revision, journal or state change.
    assert_eq!(s.revision, revision);
    assert_eq!(s.checkpoint("assets"), before);
}

#[test]
fn defense_support_lines_count_homes_and_shields_and_stay_inert() {
    let mut s = session(1);
    choose(&mut s);
    // Before the first city every own unit is homeless and there is no city line.
    let own_units = s
        .view()
        .observation
        .units
        .iter()
        .filter(|u| u.owner == s.human)
        .count() as u32;
    let start = s.defense_support();
    assert_eq!((start.homed, start.homeless), (0, own_units));
    assert!(start.cities.is_empty() && start.shields == 0);
    let unit = s.view().units[0];
    send(&mut s, Command::BeginFound { unit });
    let Some(Decision::Founding { id, .. }) = s.decision else {
        panic!()
    };
    send(
        &mut s,
        Command::NameCity {
            decision: id,
            name: CityName::new("Home").unwrap(),
        },
    );
    // Two authored units on the city tile: one homed there, one without a home.
    let city = s.view().observation.cities[0].clone();
    let proto = s
        .game
        .world
        .units
        .iter()
        .find(|u| u.id != 0)
        .cloned()
        .unwrap_or_else(|| {
            let mut u = s.game.world.units[0].clone();
            u.id = 9_000;
            u
        });
    for (n, home) in [(0u32, city.index as u16), (1, crate::NO_HOME)] {
        let mut u = proto.clone();
        (u.id, u.owner, u.x, u.y, u.home) = (9_100 + n, s.human, city.x, city.y, home);
        u.type_id = 0;
        s.game.world.units.push(u);
    }
    // The world was edited in place: drop the view cached for this revision.
    *s.view_cache.borrow_mut() = None;
    let before = s.checkpoint("assets");
    let revision = s.revision;
    let support = s.defense_support();
    assert_eq!((support.homed, support.homeless), (1, 1));
    assert_eq!(support.cities.len(), 1);
    assert_eq!(support.cities[0].name, "Home");
    assert_eq!(support.cities[0].units, 1);
    assert_eq!(
        support.cities[0].shields,
        s.game.world.unit_support(&s.game.rules, city.index)
    );
    assert_eq!(support.shields, support.cities[0].shields);
    assert!(s.view().cities.contains(&support.cities[0].city));
    assert_eq!(s.revision, revision);
    assert_eq!(s.checkpoint("assets"), before);
}

#[test]
fn attitude_and_wonder_reports_cover_only_own_cities_and_hosts() {
    let mut s = session(1);
    choose(&mut s);
    let unit = s.view().units[0];
    send(&mut s, Command::BeginFound { unit });
    let Some(Decision::Founding { id, .. }) = s.decision else {
        panic!()
    };
    send(
        &mut s,
        Command::NameCity {
            decision: id,
            name: CityName::new("Moody").unwrap(),
        },
    );
    let Report::Attitude(rows) = s.report(ReportFamily::Attitude) else {
        panic!()
    };
    assert_eq!(rows.len(), 1);
    let r = &rows[0];
    assert_eq!(r.name, "Moody");
    // Every citizen is happy, content, unhappy or a specialist.
    let specialists = r.entertainers + r.tax_collectors + r.scientists;
    assert_eq!(
        r.happy + r.content + r.unhappy + specialists,
        i32::from(r.size)
    );
    assert_eq!(r.disorder, r.unhappy > r.happy);
    // No wonder yet; an authored Pyramids host appears with its own city only.
    assert_eq!(s.report(ReportFamily::Wonders), Report::Wonders(vec![]));
    s.game.world.wonders[0] = 0;
    // A foreign civilization's wonder never shows up.
    s.game.world.wonders[1] = 7;
    *s.view_cache.borrow_mut() = None;
    let Report::Wonders(rows) = s.report(ReportFamily::Wonders) else {
        panic!()
    };
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!((rows[0].wonder, rows[0].city_name.as_str()), (0, "Moody"));
    assert!(!rows[0].name.is_empty());
    assert!(s.view().cities.contains(&rows[0].city));
}

#[test]
fn public_reports_list_every_civilization_and_stay_inert() {
    let mut s = session(1);
    choose(&mut s);
    let unit = s.view().units[0];
    send(&mut s, Command::BeginFound { unit });
    let Some(Decision::Founding { id, .. }) = s.decision else {
        panic!()
    };
    send(
        &mut s,
        Command::NameCity {
            decision: id,
            name: CityName::new("Metropolis").unwrap(),
        },
    );
    // Close a round so the population/power caches refresh, then grow the city
    // so the size ranking has a clear winner.
    next_round(&mut s);
    s.game.world.cities[0].size = 9;
    *s.view_cache.borrow_mut() = None;
    let before = s.checkpoint("assets");
    let revision = s.revision;

    // F8: the world's five largest cities, this player's among them.
    let Report::RankedCities(rows) = s.any_report(ReportFamily::RankedCities) else {
        panic!()
    };
    assert!(!rows.is_empty());
    assert!(rows.len() <= 5);
    assert_eq!(
        (rows[0].rank, rows[0].name.as_str(), rows[0].civ),
        (1, "Metropolis", 1)
    );
    // Size, happy and unhappy citizens and ten for each wonder: the original's order (`crate::demographics`).
    let points =
        |r: &RankedCityRow| i32::from(r.size) + r.happy - r.unhappy + 10 * r.wonders.len() as i32;
    assert!(rows.windows(2).all(|w| points(&w[0]) >= points(&w[1])));
    assert!(rows
        .iter()
        .enumerate()
        .all(|(i, r)| i64::from(r.rank) == i as i64 + 1));

    // F9: one row per living civilization, standard components, native score.
    let Report::Score { rows, scenario } = s.any_report(ReportFamily::Score) else {
        panic!()
    };
    assert!(!scenario);
    let alive = (1u8..8).filter(|c| s.game.world.ai_state.alive_mask & (1 << c) != 0);
    assert_eq!(rows.len(), alive.count());
    for r in &rows {
        assert!(r.alive);
        assert_eq!(
            r.score,
            3 * r.advances + 8 * r.population + (r.treasury >> 5),
            "civ {}",
            r.civ
        );
    }
    let own = rows.iter().find(|r| r.civ == 1).unwrap();
    assert_eq!(own.advances, i32::from(s.game.world.research[1].acquired));

    // F11: the original's thirteen lines. Another's figure needs an embassy, of which there is none.
    let Report::Demographics(rows) = s.any_report(ReportFamily::Demographics) else {
        panic!()
    };
    use crate::demographics::{Line, LINES};
    assert_eq!(rows.map(|r| r.line), LINES);
    let figure = |line| rows.iter().find(|r| r.line == line).unwrap().own;
    let city = &s.game.world.cities[s.view().cities[0].slot];
    let size = i32::from(city.size);
    assert_eq!(figure(Line::Population), size * (size + 1) / 2);
    assert_eq!(figure(Line::MilitaryService), 0, "the founder was consumed");
    let living = (1u8..8).filter(|c| s.game.world.ai_state.alive_mask & (1 << c) != 0);
    let living = living.count() as u8;
    for r in &rows {
        assert!((1..=living).contains(&r.rank) && r.best.is_none(), "{r:?}");
    }

    // Public reports are as inert as the own-civilization ones.
    assert_eq!(s.revision, revision);
    assert_eq!(s.checkpoint("assets"), before);
}

fn next_round(s: &mut HumanSession) {
    choose(s);
    send(s, Command::EndTurn);
    ready(s, 256);
}

fn rejected(s: &mut HumanSession, command: Command) {
    let before = s.checkpoint("assets");
    let r = Request {
        civ: s.human,
        revision: s.revision,
        id: s.receipts.len() as u64 + 1,
        command,
    };
    assert!(s.submit(r).is_err(), "{command:?}");
    assert_eq!(s.checkpoint("assets"), before, "{command:?}");
}

#[test]
fn revolution_waits_for_a_multiple_of_four_then_requires_government_and_rate_review() {
    // No direct world edits: every step is reachable from the journal, so the
    // checkpoint round trips below are real replays.
    let mut s = session(1);
    choose(&mut s);
    assert!(s.view().revolution_available);
    send(&mut s, Command::Revolution);
    assert_eq!(s.game.world.governments[1], 0);
    assert!(!s.view().revolution_available);
    assert!(s.game.log().contains("revolution = revolution-started"));
    rejected(&mut s, Command::Revolution);
    let restored = round_trip(&s);
    assert_eq!(restored.game.world.governments[1], 0);
    // Anarchy is playable until the first aligned turn step.
    let mut rounds = 0;
    while !matches!(s.decision, Some(Decision::Government { .. })) {
        assert!(rounds < 5, "no chooser within a turn cycle");
        assert_eq!(s.phase(), Phase::Human);
        next_round(&mut s);
        rounds += 1;
    }
    assert_eq!(s.game.world.turn & 3, 0);
    let Some(Decision::Government { id, eligible }) = s.decision.clone() else {
        unreachable!()
    };
    // A generated start knows no other government's advance.
    assert_eq!(eligible, [1]);
    // Required: nothing else is accepted, and stale or ineligible choices are refused.
    rejected(&mut s, Command::EndTurn);
    rejected(&mut s, Command::Revolution);
    rejected(
        &mut s,
        Command::Government {
            decision: id,
            government: 2,
        },
    );
    rejected(
        &mut s,
        Command::Government {
            decision: id + 1,
            government: 1,
        },
    );
    let restored = round_trip(&s);
    assert_eq!(restored.decision, s.decision);
    send(
        &mut s,
        Command::Government {
            decision: id,
            government: 1,
        },
    );
    assert_eq!(s.game.world.governments[1], 1);
    assert!(s.game.log().contains("government 1 = government-set"));
    // The native setter then opens the rate dialog for review.
    let Some(Decision::Rates { id, view, opening }) = s.decision.clone() else {
        panic!("rate review is required after choosing a government");
    };
    assert_eq!((view.government, view.cap), (1, 6));
    assert_eq!(opening, [view.tax, view.luxury, view.science]);
    rejected(
        &mut s,
        Command::ReviewRates {
            decision: id,
            science: 7,
            tax: 3,
        },
    );
    rejected(&mut s, Command::Rates { science: 5, tax: 5 });
    let restored = round_trip(&s);
    assert_eq!(restored.decision, s.decision);
    send(
        &mut s,
        Command::ReviewRates {
            decision: id,
            science: 5,
            tax: 5,
        },
    );
    assert!(!matches!(s.decision, Some(Decision::Rates { .. })));
    assert_eq!(
        s.view()
            .rates
            .map(|r| (r.government, r.tax, r.luxury, r.science)),
        Some((1, 5, 0, 5))
    );
    let restored = round_trip(&s);
    assert_eq!(restored.view().rates, s.view().rates);
}

#[test]
fn a_known_government_advance_extends_the_chooser_and_the_rate_cap() {
    // Direct tech edit: not reproducible from the journal, so no round trips here.
    let mut s = session(1);
    choose(&mut s);
    s.game.world.techs[1][54 / 8] |= 1 << (54 % 8); // Monarchy
    s.game.world.governments[1] = 0;
    s.game.world.turn = 43;
    next_round(&mut s);
    let Some(Decision::Government { id, eligible }) = s.decision.clone() else {
        panic!("chooser expected");
    };
    assert_eq!(eligible, [1, 2]);
    send(
        &mut s,
        Command::Government {
            decision: id,
            government: 2,
        },
    );
    let Some(Decision::Rates { id, view, opening }) = s.decision.clone() else {
        panic!("rate review expected");
    };
    assert_eq!((view.government, view.cap), (2, 7));
    assert_eq!(opening, [view.tax, view.luxury, view.science]);
    send(
        &mut s,
        Command::ReviewRates {
            decision: id,
            science: 7,
            tax: 3,
        },
    );
    assert_eq!(
        s.view().rates.map(|r| (r.tax, r.luxury, r.science)),
        Some((3, 0, 7))
    );
}

#[test]
fn rate_review_opens_over_cap_shares_at_the_new_governments_limit() {
    let mut s = session(1);
    choose(&mut s);
    s.game.world.governments[1] = 0;
    s.game.world.science_rates[1] = 7;
    s.game.world.tax_rates[1] = 3;
    s.game.world.turn = 43; // the next round closes onto turn 44, an aligned step
    next_round(&mut s);
    let Some(Decision::Government { id, eligible }) = s.decision.clone() else {
        panic!("chooser expected at turn {}", s.game.world.turn);
    };
    assert_eq!(eligible, [1]);
    send(
        &mut s,
        Command::Government {
            decision: id,
            government: 1,
        },
    );
    let Some(Decision::Rates { id, view, opening }) = s.decision.clone() else {
        panic!("rate review expected");
    };
    // Despotism caps each share at 6: science 7 loses one point to tax.
    assert_eq!((view.cap, view.tax, view.science), (6, 3, 7));
    assert_eq!(opening, [4, 0, 6]);
    send(
        &mut s,
        Command::ReviewRates {
            decision: id,
            science: opening[2],
            tax: opening[0],
        },
    );
    assert_eq!(
        s.view().rates.map(|r| (r.tax, r.luxury, r.science)),
        Some((4, 0, 6))
    );
}

#[test]
fn city_unrest_anarchy_consumes_its_first_aligned_turn() {
    let mut s = session(1);
    choose(&mut s);
    s.game.world.governments[1] = 0;
    s.game.world.ai_state.civ_flags[1] |= 1; // set by the city-unrest path
    s.game.world.turn = 43;
    next_round(&mut s);
    assert_eq!(s.game.world.turn, 44);
    assert!(
        s.decision.is_none(),
        "forced anarchy skips the first aligned step"
    );
    assert_eq!(s.game.world.ai_state.civ_flags[1] & 1, 0);
    for _ in 0..3 {
        next_round(&mut s);
        assert!(s.decision.is_none());
    }
    next_round(&mut s);
    assert_eq!(s.game.world.turn, 48);
    assert!(matches!(s.decision, Some(Decision::Government { .. })));
}

#[test]
fn human_research_list_applies_native_thinning_and_goal_steers_only_the_default() {
    let mut s = session(1);
    let rules = s.game.rules.clone();
    let legacy = s.game.world.observe_research(&rules, 1).available;
    let Some(Decision::Research {
        id,
        available,
        default,
    }) = s.decision.clone()
    else {
        panic!("research prompt expected at the start");
    };
    // This start is three points behind the best: three advances are known.
    let known = s.game.world.techs[1];
    let known: Vec<_> = (0..100)
        .filter(|a| known[a / 8] >> (a % 8) & 1 != 0)
        .collect();
    assert_eq!(known, [8, 9, 11]);
    // Native thinning (difficulty 2, acquired 1 from the start): 1, 4, 7 and 10 drop out after the first pick.
    assert_ne!(available, legacy);
    assert_eq!(available, [0, 2, 3, 5, 6]);
    assert_eq!(default, None);
    // A thinned-out advance that the old list allowed is now refused atomically.
    rejected(
        &mut s,
        Command::Research {
            decision: id,
            advance: 4,
        },
    );
    // The fixture tree is flat, so the goal is itself a candidate; the chain case is
    // covered by research::tests::goal_path_follows_prerequisites.
    let goal = 5;
    rejected(&mut s, Command::Goal { advance: Some(100) });
    send(
        &mut s,
        Command::Goal {
            advance: Some(goal),
        },
    );
    let Some(Decision::Research {
        id: same,
        available: still,
        default,
    }) = s.decision.clone()
    else {
        panic!("the pending prompt stays");
    };
    assert_eq!((same, still), (id, available.clone()));
    assert_eq!(default, Some(5));
    assert_eq!(s.view().goal, Some(goal));
    // The goal survives checkpoints (replayed from the journal).
    let restored = round_trip(&s);
    assert_eq!(restored.view().goal, Some(goal));
    assert_eq!(restored.decision, s.decision);
    // The prompt is still required and the goal does not pick for the player.
    send(
        &mut s,
        Command::Research {
            decision: id,
            advance: available[0],
        },
    );
    assert_eq!(s.view().goal, Some(goal));
    send(&mut s, Command::Goal { advance: None });
    assert_eq!(s.view().goal, None);
}

/// Experimental scenario entry (decision 0008, 2026-11-18): an installed
/// scenario starts a human session whose checkpoint records the file, and
/// replays only against the same bytes. Self-skips without CIVTOT_HOME.
#[test]
fn experimental_scenario_session_checkpoints_against_its_file() {
    let Some(home) = std::env::var_os("CIVTOT_HOME") else {
        eprintln!("skipping: CIVTOT_HOME unset");
        return;
    };
    let dir = std::path::Path::new(&home).join("FallRome");
    let Ok(save) = std::fs::read(dir.join("ROMFALL.scn")) else {
        eprintln!("skipping: no FallRome scenario");
        return;
    };
    let rules = tot_kit::parse_rules(&tot_kit::latin1(
        &std::fs::read(dir.join("Rules.txt")).unwrap(),
    ));
    let events = || {
        std::fs::read(dir.join("Events.txt"))
            .ok()
            .and_then(|b| tot_kit::parse_events(&tot_kit::latin1(&b)).ok())
            .map(crate::events::EventEngine::new)
    };
    let pre = crate::scenario::preflight(
        &save,
        &rules,
        events().as_ref().map(|e| &e.file),
        false,
        false,
    )
    .unwrap();
    assert!(pre.civs.len() >= 2, "{pre:?}");
    assert!(pre.gaps.iter().any(|g| g.contains("fresh engine turn")));
    let human = pre.civs[0].civ;
    let policy = crate::campaign::AiPolicy::AiV1;
    let mut s = HumanSession::scenario(
        "FallRome/ROMFALL.scn",
        &save,
        rules.clone(),
        events(),
        human,
        policy,
        9,
    )
    .unwrap();
    // The first civilization moves first, so no opponent round runs here
    // (a FallRome round is slow in debug builds); research and a skip
    // exercise the journal.
    assert_eq!(s.phase(), Phase::Human);
    choose(&mut s);
    if let Some(&unit) = s.view().units.first() {
        send(&mut s, Command::Skip { unit });
    }
    let text = s.checkpoint("scenario-resources");
    let origin = HumanSession::checkpoint_scenario(&text).unwrap();
    assert_eq!(origin.path, "FallRome/ROMFALL.scn");
    assert_eq!(origin.len, save.len());
    let restored = HumanSession::restore_with(
        rules.clone(),
        "scenario-resources",
        &text,
        Some((&save, events())),
    )
    .unwrap();
    assert_eq!(restored.view(), s.view());
    assert_eq!(restored.checkpoint("scenario-resources"), text);
    // The wrong file, or none, never restores.
    let mut other = save.clone();
    other[save.len() - 1] ^= 1;
    assert!(HumanSession::restore_with(
        rules.clone(),
        "scenario-resources",
        &text,
        Some((&other, events()))
    )
    .is_err());
    assert!(HumanSession::restore(rules.clone(), "scenario-resources", &text).is_err());
    // A civilization without units or cities cannot be chosen.
    let dead = (1..8).find(|c| !pre.civs.iter().any(|v| v.civ == *c));
    if let Some(dead) = dead {
        assert!(HumanSession::scenario(
            "FallRome/ROMFALL.scn",
            &save,
            rules,
            events(),
            dead,
            policy,
            9
        )
        .is_err());
    }
}

/// #326: scenario event TEXT boxes reach the human's view in firing order,
/// `No Broadcast` ones only for the triggering civilization; the boxes of a
/// turn clear when the human ends it, and checkpoints rebuild them by replay.
#[test]
fn scenario_event_texts_reach_the_human_view_and_replay() {
    let save = crate::tests_support::synthetic_save_bytes();
    let events = || {
        Some(crate::events::EventEngine::new(
            tot_kit::parse_events(
                "@IF\nTURN\nturn=Every\n@THEN\nTEXT\nA round passes.\nSecond line.\nENDTEXT\n\
                 TEXT\nNo Broadcast\nnobody triggered this\nENDTEXT\n@ENDIF\n",
            )
            .unwrap(),
        ))
    };
    let policy = crate::campaign::AiPolicy::AiV1;
    let mut s = HumanSession::scenario("test.sav", &save, rules(), events(), 1, policy, 9).unwrap();
    assert!(s.view().event_texts.is_empty());
    assert_eq!(s.view().event_serial, 0);
    next_round(&mut s);
    let v = s.view();
    assert_eq!(
        v.event_texts,
        vec!["A round passes.\nSecond line.".to_string()]
    );
    assert_eq!(v.event_serial, 1);
    let text = s.checkpoint("scenario-resources");
    let restored = HumanSession::restore_with(
        rules(),
        "scenario-resources",
        &text,
        Some((&save, events())),
    )
    .unwrap();
    assert_eq!(restored.view(), v);
    // Ending the turn clears the shown boxes; the next round adds one more.
    send(&mut s, Command::EndTurn);
    assert!(s.view().event_texts.is_empty());
    ready(&mut s, 256);
    assert_eq!(s.view().event_texts.len(), 1);
    assert_eq!(s.view().event_serial, 2);
}

/// #327: GIVETECHNOLOGY grants through the shared advance grant, gives the
/// human a discovery notice and replays; an unknown receiver changes nothing.
#[test]
fn scenario_give_technology_grants_notices_and_replays() {
    let save = crate::tests_support::synthetic_save_bytes();
    let events = || {
        Some(crate::events::EventEngine::new(
            tot_kit::parse_events(
                "@IF\nTURN\nturn=Every\n@THEN\nGIVETECHNOLOGY\nreceiver=Testers\ntechnology=0\n\
                 @ENDIF\n@IF\nTURN\nturn=Every\n@THEN\nGIVETECHNOLOGY\nreceiver=Nobody\ntechnology=1\n@ENDIF\n",
            )
            .unwrap(),
        ))
    };
    let knows = |s: &HumanSession, t: usize| s.game.world.techs[1][t / 8] & (1 << (t % 8)) != 0;
    let policy = crate::campaign::AiPolicy::AiV1;
    let mut s = HumanSession::scenario("test.sav", &save, rules(), events(), 1, policy, 9).unwrap();
    assert!(!knows(&s, 0) && !knows(&s, 1));
    next_round(&mut s);
    assert!(knows(&s, 0));
    assert!(!knows(&s, 1));
    assert!(
        s.view().notices.contains(&Notice::Discovery(0)),
        "{:?}",
        s.view().notices
    );
    let text = s.checkpoint("scenario-resources");
    let restored = HumanSession::restore_with(
        rules(),
        "scenario-resources",
        &text,
        Some((&save, events())),
    )
    .unwrap();
    assert_eq!(restored.view(), s.view());
    // Already known: the next round's gift changes nothing and adds no notice.
    next_round(&mut s);
    assert!(!s.view().notices.contains(&Notice::Discovery(0)));
}

/// #328: SCENARIOLOADED fires once when the scenario starts, before the
/// first view, and a restored checkpoint shows the same box.
#[test]
fn scenario_loaded_fires_at_start_and_replays() {
    let save = crate::tests_support::synthetic_save_bytes();
    let events = || {
        Some(crate::events::EventEngine::new(
            tot_kit::parse_events(
                "@IF\nSCENARIOLOADED\n@THEN\nTEXT\nWelcome.\nENDTEXT\n\
                 CHANGEMONEY\nreceiver=Testers\namount=5\n@ENDIF\n",
            )
            .unwrap(),
        ))
    };
    let policy = crate::campaign::AiPolicy::AiV1;
    let plain = HumanSession::scenario("test.sav", &save, rules(), None, 1, policy, 9).unwrap();
    let s = HumanSession::scenario("test.sav", &save, rules(), events(), 1, policy, 9).unwrap();
    let v = s.view();
    assert_eq!(v.event_texts, vec!["Welcome.".to_string()]);
    assert_eq!(s.game.world.treasury[1], plain.game.world.treasury[1] + 5);
    let text = s.checkpoint("loaded");
    let restored =
        HumanSession::restore_with(rules(), "loaded", &text, Some((&save, events()))).unwrap();
    assert_eq!(restored.view(), v);
}

/// The events of the turn a scenario begins on: run once, before anything is played, if the session
/// asks; a session that does not plays and replays as every older one.
#[test]
fn a_new_scenario_may_ask_for_its_opening_events() {
    let mut save = crate::tests_support::synthetic_save_bytes();
    save[660] = 0x50;
    let turn = tot_kit::parse_sav(&save).unwrap().turn;
    let events = || {
        let event = |trigger: &str, gold: i32| {
            format!(
                "@IF\n{trigger}\n@THEN\nTEXT\nGold {gold}.\nENDTEXT\n\
                 CHANGEMONEY\nreceiver=Testers\namount={gold}\n@ENDIF\n"
            )
        };
        let text = event(&format!("TURN\nturn={turn}"), 3)
            + &event("SCENARIOLOADED", 5)
            + &event(&format!("TURN\nturn={}", turn + 1), 7);
        crate::events::EventEngine::new(tot_kit::parse_events(&text).unwrap())
    };
    let start = |save: &[u8], events, human| {
        let policy = crate::campaign::AiPolicy::AiV1;
        HumanSession::scenario("test.scn", save, rules(), events, human, policy, 9).unwrap()
    };
    let send = |s: &mut HumanSession, command| {
        s.submit(Request {
            civ: s.human,
            id: s.next_request_id().unwrap(),
            revision: s.view().revision,
            command,
        })
    };
    let restore = |text: &str| {
        HumanSession::restore_with(rules(), "a", text, Some((&save, Some(events())))).unwrap()
    };
    let mut s = start(&save, Some(events()), 1);
    let old = s.checkpoint("a");
    let gold = s.game.world.treasury[1];
    assert!(s.may_run_opening_events());
    send(&mut s, Command::OpeningEvents).unwrap();
    assert_eq!(s.game.world.treasury[1], gold + 3);
    assert_eq!(s.view().event_texts, ["Gold 5.", "Gold 3."]);
    assert_eq!(s.game.world.turn, turn);
    assert!(send(&mut s, Command::OpeningEvents).is_err(), "only once");
    let text = s.checkpoint("a");
    assert!(text.contains("opening-events"));
    let line = format!("Q {turn} 1 opening-events");
    assert_eq!(s.game.log().lines().last(), Some(line.as_str()));
    let back = restore(&text);
    assert_eq!((back.checkpoint("a"), back.view()), (text, s.view()));
    // Without the question: as before, and too late after the first input.
    let mut quiet = restore(&old);
    assert_eq!(quiet.checkpoint("a"), old);
    assert!(quiet.may_run_opening_events());
    send(&mut quiet, Command::AskLongMoves).unwrap();
    assert!(!quiet.may_run_opening_events());
    assert!(send(&mut quiet, Command::OpeningEvents).is_err());
    assert_eq!(quiet.game.world.treasury[1], gold);
    assert!(!quiet.checkpoint("a").contains("opening-events"));
    // Before the first civ's turn, though the person plays the second.
    let mut second = start(&save, Some(events()), 2);
    assert_eq!(second.phase(), Phase::Opponents);
    send(&mut second, Command::OpeningEvents).unwrap();
    assert_eq!(second.game.world.treasury[1], gold + 3);
    // A game without events, and a save of a scenario being played, have none.
    assert!(!start(&save, None, 1).may_run_opening_events());
    let mut played = save.clone();
    played[660] = 0x80;
    assert!(!start(&played, Some(events()), 1).may_run_opening_events());
}

/// The installed Roman Civil Wars lifts its ban on the Gauls with two events of the turn it begins on:
/// at once in a game that asks for them.
#[test]
fn installed_opening_events_lift_the_ban_on_the_gauls() {
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from) else {
        return;
    };
    let dir = home.join("Scenario/Roman Civil Wars");
    let Ok(bytes) = std::fs::read(dir.join("RomCivWars.SCN")) else {
        return;
    };
    let text = |name| tot_kit::latin1(&std::fs::read(dir.join(name)).unwrap());
    let events = tot_kit::parse_events(&text("Events.txt")).unwrap();
    let mut s = HumanSession::scenario(
        "RomCivWars.SCN",
        &bytes,
        tot_kit::parse_rules(&text("Rules.txt")),
        Some(crate::events::EventEngine::new(events)),
        1,
        crate::campaign::AiPolicy::BuiltIn1,
        7,
    )
    .unwrap();
    let barred = |s: &HumanSession| {
        let world = &s.game.world;
        let gauls = world.civ_by_name("Gauls").unwrap();
        let events = s.game.events.as_ref().unwrap();
        (1..8)
            .filter(|&c| {
                world.talk_forbidden(events, c, gauls) || world.talk_forbidden(events, gauls, c)
            })
            .count()
    };
    assert_eq!((s.game.world.turn, barred(&s)), (1, 4));
    s.submit(Request {
        civ: 1,
        id: s.next_request_id().unwrap(),
        revision: s.view().revision,
        command: Command::OpeningEvents,
    })
    .unwrap();
    assert_eq!((s.game.world.turn, barred(&s)), (1, 0));
}

fn resumed_game(save: &[u8]) -> Result<(Game, bool), String> {
    let mode = crate::scenario::start_mode(&tot_kit::parse_sav(save).unwrap(), &rules(), None, 1);
    Game::scenario_human("test.sav", save, 9, rules(), None, 1, true, mode)
}

/// #197: a resumed save starts from the player's saved knowledge. Tiles out
/// of sight keep the roads/railroads of the player's remembered-improvement
/// array; tiles in sight show today's map; the human moves first and the
/// turn-start step does not run.
#[test]
fn resumed_save_keeps_remembered_improvements_out_of_sight() {
    let mut save = crate::tests_support::synthetic_save_bytes();
    // Single player, player civ 1, human mask 0x02 (bytes 678/680/687).
    save[678] = 0;
    save[680] = 1;
    save[687] = 0x02;
    let sav = tot_kit::parse_sav(&save).unwrap();
    assert_eq!(crate::scenario::resume_blocker(&sav, &rules(), 1), None);
    let (mut game, resumed) = resumed_game(&save).unwrap();
    assert!(resumed);
    let n = game.world.map.terrain.len();
    for i in 0..n {
        game.world.map.visible[i] |= 0x02;
        game.world.map.known_improvements[0][i] = 0x10;
        game.world.map.road[i] = false;
    }
    let sight = game.world.visible_indices(&game.rules, 1);
    assert!(sight.len() < n, "the fixture has tiles out of sight");
    let origin = Origin::Scenario(ScenarioOrigin {
        path: "test.sav".into(),
        len: save.len(),
        fingerprint: crate::player::fnv64(&save),
        seed: 9,
        all_maps: false,
        difficulty: None,
        barbarians: None,
        woman: None,
        leader: None,
    });
    let s = HumanSession::with_game(
        game,
        origin,
        1,
        crate::campaign::AiPolicy::AiV1,
        9,
        1..=7,
        InitialKnowledge::Engine { resumed: true },
    )
    .unwrap();
    assert_eq!(s.phase(), Phase::Human);
    let seen = s.view().observation.seen;
    for (i, t) in seen.iter().enumerate() {
        let t = t.as_ref().expect("every tile was seen");
        assert_eq!(t.road, !sight.contains(&i), "tile {i}");
    }
}

/// #197: what keeps a save from resuming its round.
#[test]
fn resume_blockers_name_the_reason() {
    let base = crate::tests_support::synthetic_save_bytes();
    let blocker = |edit: &dyn Fn(&mut Vec<u8>), civ: u8| {
        let mut save = base.clone();
        save[678] = 0;
        save[680] = 1;
        save[687] = 0x02;
        edit(&mut save);
        crate::scenario::resume_blocker(&tot_kit::parse_sav(&save).unwrap(), &rules(), civ)
    };
    assert_eq!(blocker(&|_| {}, 1), None);
    assert!(blocker(&|_| {}, 2)
        .unwrap()
        .contains("player is civilization 1"));
    assert!(blocker(&|s| s[678] = 1, 1).unwrap().contains("multiplayer"));
    assert!(blocker(&|s| s[687] = 0x06, 1)
        .unwrap()
        .contains("human mask"));
}

#[test]
fn scenario_endgame_is_terminal_and_checkpoint_replay_preserves_outcome_and_text() {
    let mut save = crate::tests_support::synthetic_save_bytes();
    // The classic civ record's already-decoded Future Technology counter.
    save[2944 + 3348 + 25] = 5;
    let events = || {
        Some(crate::events::EventEngine::new(
            tot_kit::parse_events(
                "@IF\nRECEIVEDTECHNOLOGY\nreceiver=Anybody\nfuturetech=5\n@AND\n\
         RANDOMTURN\ndenominator=1\n@THEN\nTEXT\nThe test victory.\nENDTEXT\n\
         ENDGAME\nendscreens=yes\nPLAYAVIFILE\nTest victory.avi\n@ENDIF\n",
            )
            .unwrap(),
        ))
    };
    let mut s = HumanSession::scenario(
        "test.sav",
        &save,
        rules(),
        events(),
        1,
        crate::campaign::AiPolicy::AiV1,
        9,
    )
    .unwrap();
    choose(&mut s);
    send(&mut s, Command::EndTurn);
    ready(&mut s, 256);
    assert_eq!(s.phase(), Phase::GameOver);
    assert!(s.view().decision.is_none());
    assert_eq!(s.view().event_serial, 3);
    assert!(s.view().event_texts[0].contains("Video not played: Test victory.avi"));
    assert_eq!(s.view().event_texts[1], "The test victory.");
    assert!(s.view().event_texts[2].contains("ending and scoring screens are not available"));
    let over = s.game.world.game_over.unwrap();
    assert!(over.endscreens);
    assert_eq!(over.turn, s.game.world.turn);
    let checkpoint = s.checkpoint("victory");
    let mut restored =
        HumanSession::restore_with(rules(), "victory", &checkpoint, Some((&save, events())))
            .unwrap();
    assert_eq!(restored.view(), s.view());
    assert_eq!(restored.checkpoint("victory"), checkpoint);
    for command in [
        Command::EndTurn,
        Command::Goal { advance: None },
        Command::Rates { science: 5, tax: 5 },
    ] {
        let request = Request {
            civ: 1,
            revision: restored.revision,
            id: 9999,
            command,
        };
        assert!(restored.submit(request).is_err());
        assert_eq!(restored.advance(256), 0);
        assert_eq!(restored.checkpoint("victory"), checkpoint);
    }
    let world = &mut restored.game.world;
    let checksum = world.checksum();
    let rng = world.combat_rng.clone();
    assert_eq!(
        world.apply_order(&rules(), None, 1, Order::EndTurn),
        OrderResult::Rejected("game over")
    );
    world.run_turn(&rules(), restored.game.events.as_mut());
    assert_eq!(world.checksum(), checksum);
    assert_eq!(world.combat_rng, rng);
    let mut changed = world.clone();
    changed.game_over.as_mut().unwrap().endscreens = false;
    assert_ne!(changed.checksum(), checksum);
    changed = world.clone();
    changed.game_over.as_mut().unwrap().turn += 1;
    assert_ne!(changed.checksum(), checksum);
    changed.game_over = None;
    assert_ne!(changed.checksum(), checksum);
}

/// #566: a civ born of a civil war has no player; the session gives it the opponents' policy when
/// its turn comes, and a civ that was already living at the start (or the human) is left alone.
#[test]
fn a_civ_born_of_a_civil_war_is_adopted_by_the_session() {
    let mut cfg = config();
    cfg.civilizations = 4;
    for policy in [
        crate::campaign::AiPolicy::AiV1,
        crate::campaign::AiPolicy::BuiltIn1,
    ] {
        let mut s = HumanSession::generated_with_policy(cfg, rules(), 1, policy).unwrap();
        let mut unit = s
            .game
            .world
            .units
            .iter()
            .find(|u| u.owner == 2)
            .unwrap()
            .clone();
        unit.owner = 7;
        unit.id = 9999;
        s.game.world.units.push(unit);
        assert!(s.game.players[7].is_none());
        s.cursor = 7;
        s.advance(1);
        assert!(s.game.players[7].is_some(), "{policy:?}");
        assert!(s.game.players[1].is_none(), "the human seat stays empty");
    }
}

fn duel() -> HumanSession {
    let mut cfg = config();
    cfg.civilizations = 2;
    HumanSession::generated(cfg, rules(), 1).unwrap()
}
/// Answer what is asked and end the turn, until the human is asked again or the game ends.
fn end_round(s: &mut HumanSession) {
    choose(s);
    send(s, Command::EndTurn);
    ready(s, 256);
}
fn remove_civ(s: &mut HumanSession, civ: u8) {
    for u in s.game.world.units.iter_mut().filter(|u| u.owner == civ) {
        u.id = 0;
    }
}
thread_local! {
    /// A civilization that falls at the next round close. Unlike an edit made by a test
    /// between two steps, a restore that replays the journal meets it again.
    static FALLS_AT_CLOSE: std::cell::Cell<Option<u8>> = const { std::cell::Cell::new(None) };
    /// The civilization of `FALLS_AT_CLOSE` falls at the first round close only, and a new
    /// tribe may take its slot.
    static FALLS_AND_RESTARTS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
pub(super) fn before_round_close(world: &mut crate::WorldState) {
    let restarts = FALLS_AND_RESTARTS.get();
    if let Some(civ) = FALLS_AT_CLOSE
        .get()
        .filter(|_| !restarts || world.turn == 1)
    {
        if restarts {
            // Contact and a peace treaty with everyone, which must not carry over.
            for other in 0..8 {
                world.diplomacy[usize::from(civ)][other] |= 0x2005;
                world.diplomacy[other][usize::from(civ)] |= 0x2005;
            }
        } else {
            // No new tribe takes the slot (`0x607638 & 0x100`), so that the game ends.
            world.game_flags |= 0x100;
        }
        for u in world.units.iter_mut().filter(|u| u.owner == civ) {
            u.id = 0;
        }
        // Its Settlers may have founded a city during the round.
        for c in world
            .cities
            .iter_mut()
            .filter(|c| c.owner == u16::from(civ))
        {
            c.city_id = 0;
        }
    }
}
/// Fortify the human's first unit, end the turn and play on to the round close, where `rival`
/// falls and the game ends.
fn conquer_at_round_close(s: &mut HumanSession, rival: u8) -> usize {
    choose(s);
    let human = s.human;
    let slot = s
        .game
        .world
        .units
        .iter()
        .position(|u| u.id != 0 && u.owner == human)
        .unwrap();
    let unit = Entity {
        slot,
        id: s.game.world.units[slot].id,
    };
    send(s, Command::Fortify { unit });
    assert_eq!(s.game.world.units[slot].orders, 1);
    FALLS_AT_CLOSE.set(Some(rival));
    send(s, Command::EndTurn);
    while s.phase() == Phase::Opponents {
        assert_eq!(s.advance(1), 1);
    }
    assert_eq!(s.phase(), Phase::GameOver);
    assert_eq!(
        s.view().ending.unwrap().cause,
        crate::victory::Cause::Conquest
    );
    assert_eq!(s.game.world.turn, 2, "it fell at the round close");
    assert_eq!(s.game.world.units[slot].orders, 1);
    slot
}

#[test]
fn victory_a_conquest_at_the_round_close_holds_the_turn_start_for_keep_playing() {
    let mut s = duel();
    let unit = conquer_at_round_close(&mut s, 2);
    send(&mut s, Command::KeepPlaying);
    assert_eq!(s.phase(), Phase::Human);
    assert_eq!(
        s.game.world.units[unit].orders, 2,
        "Fortified at turn start"
    );

    let text = s.checkpoint("assets");
    let restored = HumanSession::restore(rules(), "assets", &text).unwrap();
    assert_eq!(restored.checkpoint("assets"), text);
    assert_eq!(restored.game.world.checksum(), s.game.world.checksum());
    assert_eq!(restored.game.world.units[unit].orders, 2);
    FALLS_AT_CLOSE.set(None);
}

#[test]
fn victory_a_conquest_within_the_turn_does_not_start_it_again() {
    let mut s = duel();
    choose(&mut s);
    remove_civ(&mut s, 2);
    s.game.check_endings();
    assert_eq!(s.phase(), Phase::GameOver);
    // In anarchy after unrest, each turn start on an aligned turn acts: the first uses up
    // the unrest bit, a second would open the government choice.
    let c = usize::from(s.human);
    s.game.world.turn = 4;
    s.game.world.governments[c] = 0;
    s.game.world.ai_state.civ_flags[c] = 1;
    send(&mut s, Command::KeepPlaying);
    assert_eq!(s.phase(), Phase::Human);
    assert_eq!(s.game.world.ai_state.civ_flags[c], 1);
    assert_eq!(s.view().decision, None);
}

#[test]
fn victory_a_later_human_starts_its_turn_after_a_conquest_at_the_round_close() {
    let mut cfg = config();
    cfg.civilizations = 2;
    let mut s = HumanSession::generated(cfg, rules(), 2).unwrap();
    ready(&mut s, 256);
    let unit = conquer_at_round_close(&mut s, 1);
    send(&mut s, Command::KeepPlaying);
    assert_eq!(s.phase(), Phase::Opponents);
    assert_eq!(s.game.world.units[unit].orders, 1);
    ready(&mut s, 256);
    assert_eq!(s.phase(), Phase::Human);
    assert_eq!(s.game.world.units[unit].orders, 2);
    FALLS_AT_CLOSE.set(None);
}

#[test]
fn victory_retiring_ends_the_game_with_a_score_and_replays() {
    let mut s = duel();
    choose(&mut s);
    let before = s.checkpoint("assets");
    send(&mut s, Command::Retire);
    assert_eq!(s.phase(), Phase::GameOver);
    let ending = s.view().ending.unwrap();
    assert_eq!(ending.cause, crate::victory::Cause::Retired);
    assert_eq!((ending.civ, ending.turn, ending.year), (Some(1), 1, -4000));
    assert_eq!(ending.score.unwrap(), s.game.score(1));
    assert_ne!(s.checkpoint("assets"), before);

    let text = s.checkpoint("assets");
    let restored = HumanSession::restore(rules(), "assets", &text).unwrap();
    assert_eq!(restored.checkpoint("assets"), text);
    assert_eq!(restored.view().ending, Some(ending));
    assert_eq!(restored.game.world.checksum(), s.game.world.checksum());
    let replayed = Game::replay_human(
        {
            let mut cfg = config();
            cfg.civilizations = 2;
            cfg
        },
        rules(),
        1,
        s.game.log(),
    )
    .unwrap();
    assert_eq!(replayed.log(), s.game.log());
    assert_eq!(replayed.ending(), Some(ending));

    let again = Request {
        civ: 1,
        revision: s.revision,
        id: s.next_request_id().unwrap(),
        command: Command::Retire,
    };
    assert!(s.submit(again).is_err());
    let on = Request {
        command: Command::KeepPlaying,
        ..again
    };
    assert_eq!(s.submit(on), Err("play cannot go on"));
}

#[test]
fn victory_disbanding_the_last_settler_is_a_defeat() {
    let mut s = duel();
    choose(&mut s);
    let settlers: Vec<Entity> = s
        .view()
        .units
        .into_iter()
        .filter(|e| {
            s.game
                .rules
                .unit_role(usize::from(s.game.world.units[e.slot].type_id))
                == Some(5)
        })
        .collect();
    assert!(!settlers.is_empty());
    for unit in settlers {
        assert_eq!(s.phase(), Phase::Human);
        send(&mut s, Command::Disband { unit });
    }
    assert_eq!(s.phase(), Phase::GameOver);
    let ending = s.view().ending.unwrap();
    assert_eq!(ending.cause, crate::victory::Cause::Defeat);
    assert_eq!(ending.civ, Some(1));
    assert_eq!(ending.score.unwrap().bonus, 0);
    let text = s.checkpoint("assets");
    let restored = HumanSession::restore(rules(), "assets", &text).unwrap();
    assert_eq!(restored.view().ending, Some(ending));
    assert_eq!(restored.checkpoint("assets"), text);
}

#[test]
fn victory_losing_the_last_rival_is_a_conquest_and_play_may_go_on() {
    let mut s = duel();
    remove_civ(&mut s, 2);
    // Any order notices it: here the answer to the first research question.
    choose(&mut s);
    assert_eq!(s.phase(), Phase::GameOver);
    let ending = s.view().ending.unwrap();
    assert_eq!(ending.cause, crate::victory::Cause::Conquest);
    let score = ending.score.unwrap();
    // 100 per opponent, 2 per turn left of 570, and 400.
    assert_eq!(score.bonus, 100 + 2 * (570 - i32::from(ending.turn)) + 400);
    assert!(score.is_bonus());
    assert_eq!(s.game.world.research_settings.flags & 0x22, 2);

    send(&mut s, Command::KeepPlaying);
    assert_eq!(s.view().ending, None);
    ready(&mut s, 256);
    assert_eq!(s.phase(), Phase::Human);
    assert_eq!(s.game.world.research_settings.flags & 0x22, 0x22);
    end_round(&mut s);
    assert_eq!(s.phase(), Phase::Human);
    send(&mut s, Command::Retire);
    assert_eq!(s.view().ending.unwrap().score, None);
}

#[test]
fn victory_the_year_2000_warns_and_2020_ends_the_game() {
    let mut s = duel();
    let calendar = s.game.world.calendar.unwrap();
    let (difficulty, flags) = (
        s.game.world.difficulty,
        s.game.world.research_settings.flags,
    );
    let turn_of = |year| {
        (1..2000i16)
            .find(|&t| crate::calendar::year(t, difficulty, flags, calendar) == year)
            .unwrap()
    };
    s.game.world.turn = turn_of(2000) - 1;
    end_round(&mut s);
    assert!(s.view().retirement_warning);
    assert_eq!(s.phase(), Phase::Human);
    end_round(&mut s);
    assert!(!s.view().retirement_warning);

    s.game.world.turn = turn_of(2020) - 1;
    end_round(&mut s);
    assert_eq!(s.phase(), Phase::GameOver);
    let ending = s.view().ending.unwrap();
    assert_eq!(ending.cause, crate::victory::Cause::DateLimit);
    assert_eq!(ending.year, 2020);
    assert!(ending.score.is_some());

    let turn = s.game.world.turn;
    send(&mut s, Command::KeepPlaying);
    assert_eq!(s.phase(), Phase::Human);
    end_round(&mut s);
    assert_eq!((s.phase(), s.game.world.turn), (Phase::Human, turn + 1));
}

#[test]
fn victory_a_scenario_gets_no_standard_date_limit() {
    let mut s = duel();
    choose(&mut s);
    s.game.world.research_settings.flags |= 0x80;
    let calendar = s.game.world.calendar.unwrap();
    let (difficulty, flags) = (
        s.game.world.difficulty,
        s.game.world.research_settings.flags,
    );
    for year in [2000, 2020] {
        s.game.world.turn = (1..2000i16)
            .find(|&t| crate::calendar::year(t, difficulty, flags, calendar) == year)
            .unwrap()
            - 1;
        end_round(&mut s);
        assert_eq!(i32::from(s.game.world.year), year);
        assert_eq!(s.phase(), Phase::Human);
        assert!(!s.view().retirement_warning);
        assert_eq!(s.view().ending, None);
    }
}

#[test]
fn victory_a_destroyed_civilization_loses_its_remaining_units() {
    let mut cfg = config();
    cfg.civilizations = 3;
    let mut s = HumanSession::generated(cfg, rules(), 1).unwrap();
    // Leave the second civilization one unit that cannot found a city.
    let settler = |s: &HumanSession, u: &crate::Unit| {
        s.game.rules.unit_role(usize::from(u.type_id)) == Some(5)
    };
    let warrior = (0..64usize)
        .find(|&t| s.game.rules.unit_role(t).is_some_and(|r| r != 5))
        .unwrap();
    let mine: Vec<usize> = (0..s.game.world.units.len())
        .filter(|&i| s.game.world.units[i].owner == 2 && s.game.world.units[i].id != 0)
        .collect();
    assert!(mine.iter().any(|&i| settler(&s, &s.game.world.units[i])));
    for &i in &mine {
        s.game.world.units[i].type_id = warrior as u8;
    }
    assert!(s.game.world.living_civs().contains(&2));
    choose(&mut s);
    assert!(!s.game.world.living_civs().contains(&2));
    assert_eq!(s.phase(), Phase::Human, "another rival is left");
}

#[test]
fn victory_peace_turns_count_from_turn_200() {
    let mut s = duel();
    end_round(&mut s);
    assert_eq!(s.game.score(1).peace, 0);
    s.game.world.turn = 199;
    end_round(&mut s);
    end_round(&mut s);
    assert_eq!(s.game.score(1).peace, 6);
}

/// Rename (#610): a checkpointed command that changes only the name, holds
/// what the original's record holds, and is seen by other civilizations.
#[test]
fn rename_city_is_validated_replayed_and_seen_by_others() {
    let mut s = session(1);
    choose(&mut s);
    let unit = s.view().units[0];
    send(&mut s, Command::BeginFound { unit });
    let Some(Decision::Founding { id, .. }) = s.decision else {
        panic!()
    };
    send(
        &mut s,
        Command::NameCity {
            decision: id,
            name: CityName::new("Athena").unwrap(),
        },
    );
    choose(&mut s);
    let city = s.view().cities[0];
    let before = s.checkpoint("authored-test-resources-v1");
    let refused = [
        (city, "Sixteen letters!"),
        (city, "Αθήνα"),
        (
            Entity {
                slot: city.slot,
                id: city.id + 1,
            },
            "Sparta",
        ),
    ];
    for (city, name) in refused {
        let request = Request {
            civ: 1,
            revision: s.revision,
            id: 900,
            command: Command::RenameCity {
                city,
                name: CityName::new(name).unwrap(),
            },
        };
        assert!(s.submit(request).is_err(), "{name}");
        assert_eq!(s.checkpoint("authored-test-resources-v1"), before);
    }
    let mut expected = s.game.world.cities[city.slot].clone();
    expected.name = "Fifteen chars é".into();
    send(
        &mut s,
        Command::RenameCity {
            city,
            name: CityName::new("Fifteen chars é").unwrap(),
        },
    );
    assert_eq!(s.game.world.cities[city.slot], expected);
    assert_eq!(s.view().observation.cities[0].name, "Fifteen chars é");
    let resumed = round_trip(&s);
    assert_eq!(resumed.view().observation.cities[0].name, "Fifteen chars é");
    let c = &s.game.world.cities[city.slot];
    let tile = s.game.world.map.stored_index(c.x, c.y).unwrap();
    s.game.world.map.visible[tile] |= 1 << 2;
    let other = s.game.world.observe(&s.game.rules, 2, None);
    assert!(other.cities.iter().any(|c| c.name == "Fifteen chars é"));
}

/// The campaign rules give every leader colour 1, so civ 1 is the one that can restart.
#[test]
fn restart_gives_the_new_tribe_a_player_and_replays() {
    let mut cfg = config();
    cfg.civilizations = 2;
    let mut s = HumanSession::generated(cfg, rules(), 2).unwrap();
    ready(&mut s, 256);
    choose(&mut s);
    let old_units: Vec<u32> = s
        .game
        .world
        .units
        .iter()
        .filter(|u| u.id != 0 && u.owner == 1)
        .map(|u| u.id)
        .collect();
    FALLS_AT_CLOSE.set(Some(1));
    FALLS_AND_RESTARTS.set(true);
    end_round(&mut s);
    assert_eq!(s.phase(), Phase::Human);
    assert_eq!(s.view().ending, None);
    assert_eq!(s.game.restarts(1), 1);
    assert!(s.game.world.living_civs().contains(&1));
    assert!(s
        .game
        .world
        .units
        .iter()
        .all(|u| u.owner != 1 || u.id == 0 || !old_units.contains(&u.id)));
    assert!(s.game.players[1].is_some(), "the new tribe has a player");
    assert!(s.view().contacts.is_empty(), "no contact carries over");
    assert_eq!(s.game.world.diplomacy[2][1], 0);
    // The new tribe plays on.
    end_round(&mut s);
    assert_eq!(s.phase(), Phase::Human);

    let text = s.checkpoint("assets");
    let restored = HumanSession::restore(rules(), "assets", &text).unwrap();
    assert_eq!(restored.checkpoint("assets"), text);
    assert_eq!(restored.game.world.checksum(), s.game.world.checksum());
    assert_eq!(restored.game.restarts(1), 1);
    assert!(restored.game.players[1].is_some());
    FALLS_AT_CLOSE.set(None);
    FALLS_AND_RESTARTS.set(false);
}

/// #764: a Go To step at the start of the human's turn can lose the last unit. The game ends
/// there, before the player is asked for anything.
#[test]
fn victory_losing_the_last_unit_at_the_turn_start_is_a_defeat() {
    for human in [1u8, 2] {
        let mut cfg = config();
        cfg.civilizations = 2;
        let mut s = HumanSession::generated(cfg, rules(), human).unwrap();
        ready(&mut s, 256);
        choose(&mut s);
        // The human's only unit becomes a boat that sinks on the open sea, under way there.
        let text = tot_kit::emit_rules(&s.game.rules);
        let boats = text
            .lines()
            .map(|l| {
                if l.starts_with("Pioneers,") {
                    "Pioneers, nil, 2, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 5, nil, 000000000100000"
                } else {
                    l
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
            .replacen("@COSMIC\n3\n2\n", "@COSMIC\n3\n1\n", 1);
        assert_ne!(boats, text);
        s.game.rules = tot_kit::parse_rules(&boats);
        assert_eq!(s.game.rules.cosmic_trireme_loss_chance(), 1, "{boats:.80}");
        let world = &mut s.game.world;
        let unit = world
            .units
            .iter()
            .position(|u| u.id != 0 && u.owner == human)
            .unwrap();
        let (x, y) = (20, 20);
        for tile in 0..world.map.terrain.len() {
            let w = usize::from(world.map.stored_w as u16);
            let (tx, ty) = (2 * (tile % w) + (tile / w) % 2, tile / w);
            if tx.abs_diff(x) < 8 && ty.abs_diff(y) < 8 {
                world.map.terrain[tile] = 10;
            }
        }
        let u = &mut world.units[unit];
        (u.x, u.y) = (x as u16, y as u16);
        (u.orders, u.goto) = (crate::goto::GOTO, Some((x as u16 + 4, y as u16)));
        send(&mut s, Command::EndTurn);
        ready(&mut s, 256);
        assert_eq!(s.phase(), Phase::GameOver, "human {human}");
        assert_eq!(
            s.view().ending.unwrap().cause,
            crate::victory::Cause::Defeat
        );
        assert_eq!(s.decision, None);
        assert!(s
            .game
            .log()
            .ends_with(&format!("Q 2 {human} lost-at-start\n")));
    }
}

/// A retirement before the first order of a turn replays with the turn's start: the log has no
/// order to begin it with.
#[test]
fn victory_retiring_before_any_order_replays_the_turn_start() {
    let mut s = duel();
    choose(&mut s);
    let slot = s.view().units[0].slot;
    let unit = Entity {
        slot,
        id: s.game.world.units[slot].id,
    };
    send(&mut s, Command::Fortify { unit });
    send(&mut s, Command::EndTurn);
    ready(&mut s, 256);
    assert_eq!(s.phase(), Phase::Human);
    assert_eq!(s.game.world.units[slot].orders, 2, "Fortified");
    send(&mut s, Command::Retire);
    let mut cfg = config();
    cfg.civilizations = 2;
    let replayed = Game::replay_human(cfg, rules(), 1, s.game.log()).unwrap();
    assert_eq!(replayed.log(), s.game.log());
    assert_eq!(replayed.world.units[slot].orders, 2);
    assert_eq!(replayed.world.checksum(), s.game.world.checksum());
}

/// #23: only the person's own cities and the world's warming are told, in the turn's order, and
/// pollution on a tile the civ has not seen is not.
#[test]
fn pollution_notices_tell_only_what_the_person_can_see() {
    use crate::pollution::{CityPollution, MapWarming, Meltdown};
    let mut s = session(1);
    let template = crate::boot(&crate::tests_support::synthetic_save(), 1).cities[0].clone();
    s.game.world.cities = (0..5)
        .map(|k| {
            let mut c = template.clone();
            (c.city_id, c.map_id, c.owner) = (k + 1, 0, if k == 3 { 2 } else { 1 });
            c
        })
        .collect();
    let polluted = |notice| CityPollution {
        polluted: Some((4, 4)),
        seen: notice,
        notice,
        counted: 1,
        ..Default::default()
    };
    let melted = CityPollution {
        meltdown: Some(Meltdown {
            seen: true,
            notice: true,
            cities_hit: vec![],
        }),
        ..polluted(true)
    };
    let step = |map, feared, warmed| MapWarming {
        map,
        feared,
        warmed,
    };
    s.record_turn_notices(true, |_| crate::turn::TurnSummary {
        discoveries: vec![(1, 3), (2, 4)],
        pollution: vec![
            (4, melted.clone()),
            (3, melted.clone()),  // another civ's
            (2, polluted(false)), // unseen
            (0, polluted(true)),
        ],
        warming: vec![step(0, false, Some(2)), step(1, true, Some(0))],
        ..Default::default()
    });
    assert_eq!(
        s.view().notices,
        [
            Notice::Discovery(3),
            Notice::Pollution(4),
            Notice::Meltdown(4),
            Notice::Pollution(0),
            Notice::Warmed,
        ]
    );
    s.record_turn_notices(true, |_| crate::turn::TurnSummary {
        warming: vec![step(0, true, None)],
        ..Default::default()
    });
    assert_eq!(s.notices, [Notice::WarmingFeared]);
    s.record_turn_notices(true, |_| crate::turn::TurnSummary {
        pollution: vec![(3, melted), (2, polluted(false))],
        warming: vec![step(0, false, None), step(1, true, Some(0))],
        ..Default::default()
    });
    assert!(s.notices.is_empty());
}

/// "Continue moving unit?" (row 14): a session whose person is asked stops there, takes no other order,
/// comes back from a checkpoint at the same question, and goes the same way after the same answers.
#[test]
fn a_long_move_waits_for_its_answer_over_a_checkpoint() {
    crate::goto::tests::in_time("a session that asks", || {
        let (from, to) = ((23, 7), (40, 32));
        let save = crate::tests_support::rail_loop_save(from, to, false);
        let policy = crate::campaign::AiPolicy::AiV1;
        let open =
            || HumanSession::scenario("test.sav", &save, rules(), None, 1, policy, 9).unwrap();
        let load = |text: &str| {
            HumanSession::restore_with(rules(), "long", text, Some((&save, None))).unwrap()
        };
        let walker = Entity { slot: 0, id: 1 };
        let at = |s: &HumanSession| {
            let u = &s.game.world.units[0];
            (u.x, u.y, u.orders, u.moves_left)
        };

        // Nobody asked: the walk answers itself, and nothing of the box is in the checkpoint.
        let mut old = open();
        choose(&mut old);
        send(&mut old, Command::GoTo { unit: walker, to });
        assert_eq!(old.long_move_question(), None);
        assert_eq!(at(&old).2, crate::unit_orders::NONE, "{:?}", at(&old));
        let text = old.checkpoint("long");
        assert!(!text.contains("long-move"));
        assert_eq!(load(&text).checkpoint("long"), text);

        // Asked: the unit waits on its orders.
        let mut s = open();
        choose(&mut s);
        send(&mut s, Command::AskLongMoves);
        assert!(s.asks_long_moves());
        send(&mut s, Command::GoTo { unit: walker, to });
        assert_eq!(s.long_move_question(), Some(walker));
        assert_eq!(at(&s).2, crate::goto::GOTO);
        let request = |s: &HumanSession, command| Request {
            civ: 1,
            revision: s.revision,
            id: s.next_request_id().unwrap(),
            command,
        };
        let other = Entity { slot: 1, id: 2 };
        for command in [
            Command::EndTurn,
            Command::Skip { unit: other },
            Command::AskLongMoves,
            Command::LongMove {
                unit: other,
                go_on: true,
            },
        ] {
            let r = request(&s, command);
            assert!(s.submit(r).is_err(), "{command:?}");
        }
        let mut waiting = s.checkpoint("long");
        for go_on in [true, true, false] {
            let mut loaded = load(&waiting);
            assert_eq!(loaded.checkpoint("long"), waiting);
            assert_eq!(loaded.long_move_question(), Some(walker));
            let before = at(&s);
            for s in [&mut s, &mut loaded] {
                send(
                    s,
                    Command::LongMove {
                        unit: walker,
                        go_on,
                    },
                );
            }
            assert_eq!(s.view(), loaded.view());
            assert_eq!(s.long_move_question().is_some(), go_on);
            if !go_on {
                assert_eq!(
                    at(&s),
                    (before.0, before.1, crate::unit_orders::NONE, before.3)
                );
            }
            waiting = s.checkpoint("long");
            assert_eq!(loaded.checkpoint("long"), waiting);
        }
        send(&mut s, Command::Skip { unit: other });
        replays_from_its_log(&save, &s);
    });
}

/// #803: a game asks once for a Go To that goes round the units standing on the map now; its checkpoint
/// and its log say so and give the same game. A game that did not ask has nothing of it.
#[test]
fn a_game_that_asks_the_live_units_says_so() {
    let save = crate::tests_support::rail_loop_save((23, 7), (40, 32), false);
    let policy = crate::campaign::AiPolicy::AiV1;
    let mut s = HumanSession::scenario("test.sav", &save, rules(), None, 1, policy, 9).unwrap();
    choose(&mut s);
    assert!(!s.asks_live_units() && !s.checkpoint("live").contains("live-units"));
    send(&mut s, Command::LiveUnits);
    assert!(s.asks_live_units());
    let again = Request {
        civ: 1,
        revision: s.revision,
        id: s.next_request_id().unwrap(),
        command: Command::LiveUnits,
    };
    assert_eq!(s.submit(again).unwrap_err(), "already asked");
    assert!(
        s.game.log().ends_with(" 1 live-units\n"),
        "{}",
        s.game.log()
    );
    let unit = Entity { slot: 0, id: 1 };
    send(&mut s, Command::GoTo { unit, to: (40, 32) });
    let text = s.checkpoint("live");
    let loaded = HumanSession::restore_with(rules(), "live", &text, Some((&save, None))).unwrap();
    assert!(loaded.asks_live_units());
    assert_eq!((loaded.view(), loaded.checkpoint("live")), (s.view(), text));
    replays_from_its_log(&save, &s);
}

/// Rules that close `terrain`.
fn closing_rules(terrain: usize) -> Rules {
    let mut rules = rules();
    let row = &mut rules.sections.get_mut("TERRAIN").unwrap().rows[terrain];
    row.resize(16, String::new());
    row[15] = "yes".into();
    rules
}

/// Terrain the rules close (#117, row 29): a game asks for the rule at its start, the checkpoint and the log say so
/// and play the same game; a game without it lets the unit on, as every older one does.
#[test]
fn a_game_that_closes_terrain_says_so() {
    let save = crate::tests_support::rail_loop_save((23, 7), (40, 32), false);
    let policy = crate::campaign::AiPolicy::AiV1;
    let start =
        |rules| HumanSession::scenario("test.sav", &save, rules, None, 1, policy, 9).unwrap();
    assert!(!start(rules()).may_close_terrain(), "nothing to close");
    let unit = Entity { slot: 0, id: 1 };
    let w = &start(rules()).game.world;
    let (to, terrain) = crate::movement::NEIGHBOURS
        .iter()
        .filter_map(|&(dx, dy)| w.offset_tile(w.units[0].x, w.units[0].y, dx, dy))
        .map(|to| (to, w.map.terrain_at(to.0, to.1).unwrap()))
        .find(|&(to, t)| t != 10 && !w.units.iter().any(|u| u.id != 0 && (u.x, u.y) == to))
        .unwrap();
    let rules = || closing_rules(usize::from(terrain));
    let step = Command::Move { unit, to };

    let mut old = start(rules());
    choose(&mut old);
    send(&mut old, step);
    assert!(
        !old.may_close_terrain() && !old.closes_terrain(),
        "the game has begun"
    );
    let late = Request {
        civ: 1,
        revision: old.revision,
        id: old.next_request_id().unwrap(),
        command: Command::CloseTerrain,
    };
    assert!(old.submit(late).unwrap_err().contains("has begun"));
    assert!(!old.checkpoint("old").contains("close-terrain"));

    let mut s = start(rules());
    assert!(s.may_close_terrain());
    send(&mut s, Command::CloseTerrain);
    assert!(s.closes_terrain() && !s.may_close_terrain());
    choose(&mut s);
    for command in [step, Command::GoTo { unit, to }] {
        let before = s.checkpoint("closed");
        let request = Request {
            civ: 1,
            revision: s.revision,
            id: s.next_request_id().unwrap(),
            command,
        };
        let why = s.submit(request).unwrap_err();
        assert!(
            why == crate::movement::CLOSED_REFUSED || why == "no known route",
            "{why}"
        );
        assert_eq!(s.checkpoint("closed"), before, "a refusal costs nothing");
    }
    send(&mut s, Command::EndTurn);
    let text = s.checkpoint("closed");
    let loaded = HumanSession::restore_with(rules(), "closed", &text, Some((&save, None))).unwrap();
    assert!(loaded.closes_terrain());
    assert_eq!(
        (loaded.view(), loaded.checkpoint("closed")),
        (s.view(), text)
    );
    assert!(s.game.log().contains(" 1 close-terrain\n"));
}

fn automated_scene(marked: bool, rails: bool) -> (HumanSession, Vec<u8>) {
    let save = crate::tests_support::automated_save(marked, rails);
    let policy = crate::campaign::AiPolicy::BuiltIn1;
    let mut s = HumanSession::scenario("test.sav", &save, rules(), None, 1, policy, 9).unwrap();
    choose(&mut s);
    (s, save)
}

/// Automate Settler (#560): the unit works at once and at each start of the person's turns, and the
/// checkpoint and the order log give the same game. The unit AI's state stays out of a game whose opponents
/// have none.
#[test]
fn an_automated_settler_works_until_it_is_taken_back() {
    let (mut s, save) = automated_scene(false, false);
    let [unit, idle] = [0, 1].map(|slot| Entity {
        slot,
        id: slot as u32 + 1,
    });
    let place = |s: &HumanSession| {
        let u = &s.game.world.units[0];
        (u.x, u.y, u.orders, u.moves_left)
    };
    let refused = |s: &mut HumanSession, unit| {
        let r = Request {
            civ: 1,
            revision: s.revision,
            id: s.next_request_id().unwrap(),
            command: Command::Automate { unit },
        };
        s.submit(r).unwrap_err()
    };
    assert_eq!(
        refused(&mut s, Entity { slot: 2, id: 3 }),
        "stale or foreign unit"
    );
    let (plain, before) = (s.game.world.checksum(), place(&s));
    assert!(!s.automation_works() && s.view().automated.is_empty());
    let mut turns = Vec::new();
    send(&mut s, Command::Automate { unit });
    assert!(s.automation_works());
    assert_ne!(s.game.world.checksum(), plain);
    for _ in 0..3 {
        // It has spent the turn's movement, on the way or at a road.
        turns.push(place(&s));
        assert_eq!((place(&s).3, s.view().automated), (0, vec![0]));
        assert!(s.game.world.native_ai.is_none());
        send(&mut s, Command::Skip { unit: idle });
        send(&mut s, Command::EndTurn);
        ready(&mut s, 256);
    }
    assert_ne!(before, turns[0]);
    assert!(
        turns.iter().any(|t| t.2 == crate::terrain_work::ROAD),
        "{turns:?}"
    );
    let road = s
        .game
        .world
        .map
        .stored_index(turns[1].0, turns[1].1)
        .unwrap();
    assert!(s.game.world.map.road[road], "the job is done");
    // The fourth turn of Anarchy asks for a government, and that for the rates.
    if let Some(Decision::Government { id, eligible }) = s.decision.clone() {
        let government = eligible[0];
        send(
            &mut s,
            Command::Government {
                decision: id,
                government,
            },
        );
    }
    if let Some(Decision::Rates { id, opening, .. }) = s.decision.clone() {
        let [tax, _, science] = opening;
        send(
            &mut s,
            Command::ReviewRates {
                decision: id,
                science,
                tax,
            },
        );
    }
    send(&mut s, Command::Fortify { unit });
    assert!(s.view().automated.is_empty());
    let text = s.checkpoint("land");
    let loaded = HumanSession::restore_with(rules(), "land", &text, Some((&save, None))).unwrap();
    assert_eq!((loaded.view(), loaded.checkpoint("land")), (s.view(), text));
    replays_from_its_log(&save, &s);
}

/// A long game under the installed Original rules in which the person automates every Settlers unit: no unit AI
/// run reads a local it lacks, every turn ends, and the checkpoint replays. Prints what came of it.
#[test]
#[ignore = "a measurement of some minutes; needs CIVTOT_HOME"]
fn a_long_game_of_automated_settlers() {
    let home = std::path::PathBuf::from(std::env::var_os("CIVTOT_HOME").unwrap());
    let text = std::fs::read(home.join("Original/Rules.txt")).unwrap();
    let rules = tot_kit::parse_rules(&tot_kit::latin1(&text));
    let var = |name: &str, or: u32| std::env::var(name).map_or(or, |v| v.parse().unwrap());
    let (seed, turns) = (var("AUTOMATED_SEED", 1), var("AUTOMATED_TURNS", 120));
    let policy = std::env::var("AUTOMATED_POLICY").unwrap_or("builtin-1".into());
    let policy = crate::campaign::AiPolicy::parse(&policy).unwrap();
    let mut start = config();
    (start.gameplay_seed, start.world.seed) = (seed, seed);
    let mut s = HumanSession::generated_with_policy(start, rules.clone(), 1, policy).unwrap();
    choose(&mut s);
    send(&mut s, Command::AskLongMoves);
    let (mut given, mut boxes, mut back) = (0, 0, 0);
    let began = std::time::Instant::now();
    for _ in 0..turns {
        for _ in 0..1000 {
            match s.decision.clone() {
                Some(Decision::Research { .. }) => choose(&mut s),
                Some(Decision::Government { id, eligible }) => {
                    let government = eligible[0];
                    send(
                        &mut s,
                        Command::Government {
                            decision: id,
                            government,
                        },
                    );
                }
                Some(Decision::Rates { id, opening, .. }) => {
                    let [tax, _, science] = opening;
                    send(
                        &mut s,
                        Command::ReviewRates {
                            decision: id,
                            science,
                            tax,
                        },
                    );
                }
                Some(other) => panic!("{other:?}"),
                None => {
                    let Some(unit) = s.long_move_question() else {
                        break;
                    };
                    boxes += 1;
                    // Yes twice in three.
                    let go_on = boxes % 3 != 0;
                    send(&mut s, Command::LongMove { unit, go_on });
                }
            }
        }
        if s.phase() != Phase::Human {
            break;
        }
        // Cities build two defenders each, then Settlers.
        let own = |s: &HumanSession, kind: u8| {
            let units = s.game.world.units.iter();
            units
                .filter(|u| u.id != 0 && u.owner == 1 && u.type_id == kind)
                .count()
        };
        let item = if own(&s, 2) < 2 * s.view().cities.len() {
            2
        } else {
            0
        };
        for (city, choices) in s.view().production_choices {
            let building = s.game.world.cities[city.slot].building;
            if building != item && choices.contains(&item) {
                let r = Request {
                    civ: 1,
                    revision: s.revision,
                    id: s.next_request_id().unwrap(),
                    command: Command::Production { city, item },
                };
                let _ = s.submit(r);
            }
        }
        // The first Settlers found four cities; the others are automated.
        let founder = s.view().units.iter().copied().find(|e| {
            let u = &s.game.world.units[e.slot];
            rules.unit_role(usize::from(u.type_id)) == Some(5) && u.moves_left > 0 && !u.automated
        });
        let settling = s.view().cities.len() < 4 && given >= s.view().cities.len() / 2;
        if let Some(unit) = founder.filter(|_| settling || s.view().cities.is_empty()) {
            if s.game.world.found_city_problem(&rules, unit.slot).is_none() {
                send(&mut s, Command::BeginFound { unit });
                if let Some(Decision::Founding { id, .. }) = s.decision.clone() {
                    let name = CityName::new(&format!("Town {}", s.game.world.turn)).unwrap();
                    send(&mut s, Command::NameCity { decision: id, name });
                }
            }
        }
        let v = s.view();
        let own = v.units.iter().find(|e| {
            let u = &s.game.world.units[e.slot];
            rules.unit_role(usize::from(u.type_id)) == Some(5) && !u.automated && u.moves_left > 0
        });
        if let Some(&unit) = own {
            back += usize::from(s.game.world.units[unit.slot].work != 0);
            send(&mut s, Command::Automate { unit });
            given += 1;
            if s.long_move_question().is_some() {
                continue;
            }
        }
        send(&mut s, Command::EndTurn);
        ready(&mut s, 256);
    }
    let w = &s.game.world;
    let ai = w.native_ai.as_deref().or(w.automation.state()).unwrap();
    let cities = w.cities.iter().filter(|c| c.city_id != 0);
    let own = cities.filter(|c| c.owner == 1).count();
    let marked = s.view().automated.len();
    let laid = |bits: u8| {
        w.map
            .improvements
            .iter()
            .filter(|&&b| b & bits != 0)
            .count()
    };
    println!(
        "{} seed {seed}: turn {}, {own} cities, {marked} automated, {given} given ({back} again), {boxes} boxes, \
         road {} irrigation or mine {}, {:?}",
        policy.id(), w.turn, laid(0x10), laid(0x0c), began.elapsed()
    );
    println!("{:?}", ai.tally);
    if policy == crate::campaign::AiPolicy::BuiltIn1 {
        assert_eq!((ai.tally.missing, ai.tally.off_the_map), (0, 0));
    }
    let text = s.checkpoint("long");
    let loaded = HumanSession::restore(rules, "long", &text).unwrap();
    assert_eq!(loaded.checkpoint("long"), text);
}

/// On railroads an automated unit asks "Continue moving unit?" too, over a checkpoint; "No" gives it back to
/// the person with its movement. Nobody asked: it stops by itself where it has come back to a tile.
#[test]
fn an_automated_unit_asks_on_a_long_way() {
    crate::goto::tests::in_time("an automated unit", || {
        let unit = Entity { slot: 0, id: 1 };
        let (mut s, _) = automated_scene(false, true);
        send(&mut s, Command::Automate { unit });
        let left = |s: &HumanSession| s.game.world.units[0].moves_left;
        assert_eq!((s.long_move_question(), left(&s)), (None, 3));
        assert!(s.view().automated.is_empty());

        let (mut s, save) = automated_scene(false, true);
        send(&mut s, Command::AskLongMoves);
        send(&mut s, Command::Automate { unit });
        for go_on in [true, true, false] {
            assert_eq!(s.long_move_question(), Some(unit));
            assert_eq!(s.view().automated, [0]);
            let text = s.checkpoint("rails");
            s = HumanSession::restore_with(rules(), "rails", &text, Some((&save, None))).unwrap();
            assert_eq!(s.checkpoint("rails"), text);
            send(&mut s, Command::LongMove { unit, go_on });
        }
        assert_eq!((s.long_move_question(), left(&s)), (None, 3));
        assert!(s.view().automated.is_empty());
        let idle = Entity { slot: 1, id: 2 };
        send(&mut s, Command::Skip { unit: idle });
        replays_from_its_log(&save, &s);
    });
}

/// The strategy pass marks the person's Settlers as workers once a turn (`0x506850`): one made later in the
/// turn is without the mark until the next.
#[test]
fn an_automated_unit_made_this_turn_has_no_workers_mark_yet() {
    let (mut s, _) = automated_scene(false, false);
    send(
        &mut s,
        Command::Automate {
            unit: Entity { slot: 0, id: 1 },
        },
    );
    let marked = |s: &HumanSession, slot: usize| {
        let ai = s.game.world.automation.state().unwrap();
        let memory = ai.units.get(slot).copied();
        memory.is_some_and(|m| m.flags & crate::strategy_tables::MARK_FOUNDER != 0)
    };
    assert!(marked(&s, 0) && marked(&s, 1), "automated or not");
    let mut late = s.game.world.units[1].clone();
    late.id = 77;
    s.game.world.units.push(late);
    let unit = Entity { slot: 3, id: 77 };
    send(&mut s, Command::Automate { unit });
    assert!(!marked(&s, 3));
}

/// A save with an automated unit plays as it did before there was a command: the unit stands. The first
/// [`Command::Automate`] sets it to work.
#[test]
fn a_loaded_automated_unit_begins_with_the_command() {
    let unit = Entity { slot: 0, id: 1 };
    let idle = Entity { slot: 1, id: 2 };
    let end = |s: &mut HumanSession| {
        send(s, Command::Skip { unit: idle });
        send(s, Command::EndTurn);
        ready(s, 256);
    };
    let [mut marked, mut plain] = [true, false].map(|marked| automated_scene(marked, false).0);
    assert_eq!(marked.view().automated, [0]);
    end(&mut marked);
    end(&mut plain);
    assert!(!marked.automation_works());
    assert_eq!(marked.game.world.checksum(), plain.game.world.checksum());
    send(&mut marked, Command::Automate { unit });
    assert!(marked.automation_works() && marked.game.world.units[0].moves_left == 0);
}

/// The mark is gone with any order the person gives the unit, and the unit then waits for the person.
#[test]
fn an_order_takes_an_automated_unit_back() {
    let mut s = HumanSession::generated(config(), rules(), 1).unwrap();
    choose(&mut s);
    let v = s.view();
    let is_settler = |e: &&Entity| {
        let t = s.game.world.units[e.slot].type_id;
        s.game.rules.unit_role(usize::from(t)) == Some(5)
    };
    let unit = *v.units.iter().find(is_settler).unwrap();
    for command in [
        Command::ClearOrders { unit },
        Command::Fortify { unit },
        Command::Sentry { unit },
    ] {
        s.game.world.units[unit.slot].automated = true;
        assert_eq!(s.build_view(true).automated, [unit.slot]);
        send(&mut s, command);
        assert!(s.view().automated.is_empty(), "{command:?}");
    }
    s.game.world.units[unit.slot].automated = true;
    send(&mut s, Command::Skip { unit });
    assert_eq!(s.view().automated, [unit.slot], "a pass is no order");
}

/// The order log alone gives the same world, questions and answers included.
fn replays_from_its_log(save: &[u8], s: &HumanSession) {
    let (mut start, resumed) = resumed_game(save).unwrap();
    if resumed {
        start.world.mark_turn_begun(1);
    }
    let lines = s.game.log().lines().enumerate().skip(3);
    let again = Game::replay_records(start, lines, |_| {}).unwrap();
    assert_eq!(again.world.checksum(), s.game.world.checksum());
    assert_eq!(again.log(), s.game.log());
}

/// A Go To left standing asks at the start of the person's next turn, behind the turn's required choices;
/// the unit after it is not fortified before the answer. Without the box the turn answers itself.
#[test]
fn a_standing_long_move_asks_at_the_turns_start() {
    crate::goto::tests::in_time("a turn that asks", || {
        let save = crate::tests_support::rail_loop_save((23, 7), (40, 32), true);
        let policy = crate::campaign::AiPolicy::AiV1;
        let play = |asked: bool| {
            let mut s =
                HumanSession::scenario("test.sav", &save, rules(), None, 1, policy, 9).unwrap();
            choose(&mut s);
            assert_eq!(
                s.game.world.units[0].orders,
                crate::goto::GOTO,
                "still to walk"
            );
            if asked {
                send(&mut s, Command::AskLongMoves);
            }
            let unit = Entity { slot: 1, id: 2 };
            send(&mut s, Command::Fortify { unit });
            send(&mut s, Command::EndTurn);
            ready(&mut s, 256);
            assert_eq!(s.phase(), Phase::Human);
            assert!(s.decision.is_none() || s.long_move_question().is_none());
            choose(&mut s);
            s
        };
        let orders = |s: &HumanSession| [0, 1].map(|i| s.game.world.units[i].orders);
        use crate::unit_orders::{FORTIFIED, FORTIFYING, NONE};
        let mut old = play(false);
        assert_eq!(
            (old.long_move_question(), orders(&old)),
            (None, [NONE, FORTIFIED])
        );
        // A replay begins the turn with its first order.
        let second = Entity { slot: 1, id: 2 };
        send(&mut old, Command::Skip { unit: second });
        replays_from_its_log(&save, &old);

        let mut s = play(true);
        let unit = Entity { slot: 0, id: 1 };
        assert_eq!(s.long_move_question(), Some(unit));
        assert_eq!(orders(&s), [crate::goto::GOTO, FORTIFYING]);
        let text = s.checkpoint("long");
        let mut loaded =
            HumanSession::restore_with(rules(), "long", &text, Some((&save, None))).unwrap();
        for s in [&mut s, &mut loaded] {
            send(s, Command::LongMove { unit, go_on: true });
            assert_eq!(s.long_move_question(), Some(unit));
            send(s, Command::LongMove { unit, go_on: false });
            assert_eq!(
                (s.long_move_question(), orders(s)),
                (None, [NONE, FORTIFIED])
            );
            next_round(s);
        }
        assert_eq!(loaded.checkpoint("long"), s.checkpoint("long"));
        choose(&mut s);
        send(&mut s, Command::Skip { unit: second });
        replays_from_its_log(&save, &s);
    });
}

fn found_first(s: &mut HumanSession) {
    let unit = s.view().units[0];
    send(s, Command::BeginFound { unit });
    let Some(Decision::Founding { id, .. }) = s.decision else {
        panic!("a city to name")
    };
    let name = CityName::new("Athens").unwrap();
    send(s, Command::NameCity { decision: id, name });
}

/// The authored rules with advances up to 70, so that slot 60 is Philosophy.
fn rules_with_philosophy() -> Rules {
    let mut rules = rules();
    let rows = &mut rules.sections.get_mut("CIVILIZE").unwrap().rows;
    for id in rows.len()..70 {
        rows.push(vec![
            format!("Advance {id}"),
            "1".into(),
            "0".into(),
            "nil".into(),
            "nil".into(),
            "0".into(),
            "1".into(),
        ]);
    }
    rules
}

/// Philosophy first (#863) in a whole round: the person is asked for the free advance, has it at once and is
/// asked for the next project. With another civ before, there is none.
#[test]
fn the_first_philosophy_is_followed_by_a_free_choice() {
    const PHILOSOPHY: usize = 60;
    for first in [true, false] {
        let mut s = HumanSession::generated(config(), rules_with_philosophy(), 1).unwrap();
        choose(&mut s);
        found_first(&mut s);
        choose(&mut s);
        let w = &mut s.game.world;
        for known in &mut w.techs {
            known[PHILOSOPHY / 8] &= !(1 << (PHILOSOPHY % 8));
        }
        if !first {
            w.techs[2][PHILOSOPHY / 8] |= 1 << (PHILOSOPHY % 8);
        }
        w.research[1].target = PHILOSOPHY as i16;
        w.research[1].progress = 30000;
        // Roads bring the trade, and it the science, in which a discovery is made.
        w.map.road.fill(true);
        w.map.improvements.iter_mut().for_each(|i| *i |= 0x10);
        w.cities[0].size = 6;
        send(&mut s, Command::EndTurn);
        ready(&mut s, 256);
        assert!(s.notices.contains(&Notice::Discovery(PHILOSOPHY)));
        let w = &s.game.world;
        assert_eq!(w.free_research[1], u8::from(first));
        let acquired = w.research[1].acquired;
        let Some(Decision::Research { id, available, .. }) = s.decision.clone() else {
            panic!("a choice after a discovery");
        };
        let advance = available[1];
        send(
            &mut s,
            Command::Research {
                decision: id,
                advance,
            },
        );
        let w = &s.game.world;
        let known = w.techs[1][advance / 8] >> (advance % 8) & 1 != 0;
        assert_eq!(known, first);
        assert_eq!(w.research[1].acquired, acquired + u8::from(first));
        assert_eq!(w.free_research[1], 0);
        let again = matches!(s.decision, Some(Decision::Research { .. }));
        assert_eq!(again, first, "then the next project");
    }
}

/// A scroll that teaches Philosophy leaves the project in hand: it is the free advance, with the next
/// science, and nothing is asked before (`0x4a1f85`).
#[test]
fn a_scroll_of_philosophy_frees_the_project_in_hand() {
    let mut s = HumanSession::generated(config(), rules_with_philosophy(), 1).unwrap();
    choose(&mut s);
    found_first(&mut s);
    choose(&mut s);
    let target = s.game.world.research[1].target;
    assert!(target >= 0);
    s.game
        .world
        .techs
        .iter_mut()
        .for_each(|t| t[7] &= !(1 << 4));
    let rules = s.game.rules.clone();
    assert!(s.game.world.grant_advance_with_rules(&rules, 1, 60));
    s.game.world.science_rates[1] = 6;
    s.require_research();
    assert_eq!(
        (s.game.world.free_research[1], s.decision.is_none()),
        (1, true)
    );
    assert_eq!(
        s.game.world.add_research(&rules, 1, 1),
        Some(target as usize)
    );
    assert_eq!(
        (
            s.game.world.free_research[1],
            s.game.world.research[1].progress
        ),
        (0, 0)
    );
}

/// The words of the journal for a bribe (#883) come back as the same command; others are refused.
#[test]
fn a_bribe_is_kept_in_the_journal() {
    for sabotage in [false, true] {
        let command = Command::BribeUnit {
            unit: Entity { slot: 4, id: 77 },
            to: (12, 30),
            sabotage,
        };
        let text = command.encode();
        let end = if sabotage { " sabotage" } else { "" };
        assert_eq!(text, format!("bribe-unit 4 77 12 30{end}"));
        assert_eq!(Command::decode(&text), Some(command));
    }
    assert_eq!(Command::decode("bribe-unit 4 77 12 30 other"), None);
    assert_eq!(Command::decode("bribe-unit 4 77 12"), None);
}

/// Names of new cities (#117, row 30): a game that asks for them proposes the next name of the tribe's list to the person and
/// gives the computer civs theirs; journal and log hold the lists' mark and none of their text; without the same lists it
/// does not go on. A game that does not ask numbers its cities as before.
#[test]
fn a_game_names_its_cities_from_the_lists() {
    use crate::tribes::tests::{config, player, rules};
    use crate::tribes::Options;
    // A tribe's names are "Place <leader>-<number>"; People 9 has two, then come the common ones.
    let mut text = String::new();
    for i in 0..21 {
        text.push_str(&format!("@PEOPLE {i}\n"));
        for n in 0..if i == 9 { 2 } else { 30 } {
            text.push_str(&format!("Place {i}-{}\n", n + 1));
        }
        text.push_str("@STOP\n\n");
    }
    text.push_str("@EXTRA\nCommon\n@STOP\n");
    let with = |text: &str| Rules {
        city_lists: Some(text.into()),
        ..rules()
    };
    let start = |rules| HumanSession::generated(config(player(9)), rules, 3).unwrap();
    let send = |s: &mut HumanSession, command| {
        let request = Request {
            civ: 3,
            revision: s.view().revision,
            id: s.next_request_id().unwrap(),
            command,
        };
        s.submit(request).map(|_| ())
    };
    let ready = |s: &mut HumanSession| {
        while s.view().phase == Phase::Opponents {
            s.advance(256);
        }
        if let Some(Decision::Research { id, available, .. }) = s.view().decision {
            let advance = available[0];
            let command = Command::Research {
                decision: id,
                advance,
            };
            send(s, command).unwrap();
        }
    };
    let found = |s: &mut HumanSession, name: Option<&str>| {
        let unit = s.view().units[0];
        send(s, Command::BeginFound { unit }).unwrap();
        let Some(Decision::Founding { id: decision, .. }) = s.view().decision else {
            panic!("no name asked for")
        };
        let proposed = s.proposed_city_name();
        let command = match name {
            Some(name) => Command::NameCity {
                decision,
                name: CityName::new(name).unwrap(),
            },
            None => Command::CancelFound { decision },
        };
        send(s, command).unwrap();
        proposed
    };

    let mut s = start(with(&text));
    s.ask_city_names().unwrap();
    ready(&mut s);
    assert_eq!(found(&mut s, None).as_deref(), Some("Place 9-1"));
    assert_eq!(found(&mut s, Some("Mine")).as_deref(), Some("Place 9-1"));
    // The name typed counts as the list's first.
    assert_eq!(s.proposed_city_name().as_deref(), Some("Place 9-2"));
    let w = &mut s.game.world;
    for (counter, next) in [(2, "Common"), (3, "Place 9-1")] {
        w.name_counters[9] = counter;
        assert_eq!(
            w.next_city_name(&s.game.rules, 3).unwrap().2.as_deref(),
            Some(next)
        );
    }
    w.name_counters[9] = 1;
    for _ in 0..12 {
        send(&mut s, Command::EndTurn).unwrap();
        ready(&mut s);
    }
    let w = &s.game.world;
    let mut seen = 0;
    for city in w.cities.iter().filter(|c| c.city_id != 0 && c.owner != 3) {
        let leader = w.ai_state.leader_ids[usize::from(city.owner)];
        let number = city.name.strip_prefix(&format!("Place {leader}-"));
        assert!(number.is_some(), "{} of civ {}", city.name, city.owner);
        seen += 1;
    }
    assert!(seen >= 2, "{seen} cities of computer civs");

    let saved = s.checkpoint("x");
    assert!(!saved.contains("Place") && !s.game.log().contains("Place"));
    let loaded = HumanSession::restore(with(&text), "x", &saved).unwrap();
    assert_eq!(
        (loaded.view(), loaded.checkpoint("x")),
        (s.view(), saved.clone())
    );
    let again = Game::replay_human(config(player(9)), with(&text), 3, s.game.log()).unwrap();
    let names = |w: &crate::WorldState| -> Vec<String> {
        w.cities.iter().map(|c| c.name.clone()).collect()
    };
    assert_eq!(names(&again.world), names(&s.game.world));
    for other in [rules(), with(&text.replace("9-2", "9-3"))] {
        let why = HumanSession::restore(other.clone(), "x", &saved)
            .err()
            .unwrap();
        assert_eq!(why, crate::city_names::LISTS_CHANGED);
        assert!(Game::replay_human(config(player(9)), other, 3, s.game.log()).is_err());
    }
    // Too late, and never for a game without tribes.
    let mut late = start(with(&text));
    ready(&mut late);
    late.ask_city_names().unwrap();
    assert_eq!(found(&mut late, Some("Mine")), None);
    assert!(!late.checkpoint("x").contains("city-names"));
    let mut plain = HumanSession::generated(config(Options::default()), with(&text), 1).unwrap();
    plain.ask_city_names().unwrap();
    assert!(!plain.checkpoint("x").contains("city-names"));
    // Lists nobody asked for change nothing.
    let mut old = start(rules());
    ready(&mut old);
    found(&mut old, Some("Mine"));
    assert_eq!(old.checkpoint("x"), late.checkpoint("x"));
}

/// The corrections a new game asks for (#117): only what its rules need, once, before anything is played; checkpoint
/// and log say which, and a game without them has none.
#[test]
fn a_new_game_asks_for_the_corrections_its_rules_need() {
    let save = crate::tests_support::rail_loop_save((23, 7), (40, 32), false);
    let policy = crate::campaign::AiPolicy::AiV1;
    let start =
        |rules| HumanSession::scenario("test.sav", &save, rules, None, 1, policy, 9).unwrap();
    let mut plain = start(rules());
    plain.ask_corrections().unwrap();
    // The help for a late first city (4) is for all rules; these need no other.
    assert!(plain
        .checkpoint("x")
        .contains(" corrections 18740019593236\n"));
    let spending = || {
        let mut rules = rules();
        let land = (0..rules.sections["UNITS"].rows.len())
            .find(|&t| rules.unit_domain(t) == Some(0))
            .unwrap();
        let row = &mut rules.sections.get_mut("UNITS").unwrap().rows[land];
        row.resize(14, String::new());
        row[13] = "001000000000000".into();
        rules
    };
    let mut s = start(spending());
    let ask = |s: &HumanSession, which| Request {
        civ: 1,
        revision: s.revision,
        id: s.next_request_id().unwrap(),
        command: Command::Corrections { which },
    };
    // The last is no 1: the number is read whole.
    for wrong in [0, 2, 3, 6, 8, (1 << 34) + 1] {
        let request = ask(&s, wrong);
        assert!(s.submit(request).is_err(), "{wrong}");
    }
    s.ask_corrections().unwrap();
    assert!(s.game.world.corrected(crate::air::SPENT_ATTACKERS));
    choose(&mut s);
    send(&mut s, Command::EndTurn);
    let text = s.checkpoint("x");
    assert_eq!(text.matches(" corrections 18740019593237\n").count(), 1);
    let loaded = HumanSession::restore_with(spending(), "x", &text, Some((&save, None))).unwrap();
    assert!(loaded.game.world.corrected(crate::air::SPENT_ATTACKERS));
    // A later build's save asks for one that nobody knows here: it is refused, not played by the lower half.
    let later = (1u64 << 40) + 1077280789;
    let later = text.replace(
        " corrections 18740019593237\n",
        &format!(" corrections {later}\n"),
    );
    assert!(HumanSession::restore_with(spending(), "x", &later, Some((&save, None))).is_err());
    assert_eq!((loaded.view(), loaded.checkpoint("x")), (s.view(), text));
    assert!(s.game.log().contains(" 1 corrections 18740019593237\n"));
    // Too late: a game that has begun without goes on without.
    let mut late = start(spending());
    choose(&mut late);
    send(&mut late, Command::EndTurn);
    late.ask_corrections().unwrap();
    let request = ask(&late, 1);
    assert!(late.submit(request).unwrap_err().contains("has begun"));
    assert!(!late.game.world.corrected(crate::air::SPENT_ATTACKERS));
}

/// Rules with sixteen grounds have their resources sixteen rows on in a new game; one that began before goes on by eleven.
#[test]
fn a_new_game_reads_the_resources_of_sixteen_grounds() {
    use crate::several_maps::SIXTEEN_GROUNDS;
    let save = crate::tests_support::rail_loop_save((23, 7), (40, 32), false);
    let sixteen = || {
        let mut rules = rules();
        let rows = &mut rules.sections.get_mut("TERRAIN").unwrap().rows;
        rows.resize(48, rows[0].clone());
        rules
    };
    let policy = crate::campaign::AiPolicy::AiV1;
    let start =
        |rules| HumanSession::scenario("test.sav", &save, rules, None, 1, policy, 9).unwrap();
    let mut plain = start(rules());
    plain.ask_corrections().unwrap();
    assert!(!plain.game.world.corrected(SIXTEEN_GROUNDS));
    assert!(!plain.game.rules.all_grounds);
    let row = |s: &HumanSession| {
        let worked = crate::terrain_work::terrain_rows(&s.game.rules).len();
        (s.game.world.resource_row(&s.game.rules, 1, 3), worked)
    };
    for (asks, first) in [(true, (19, 16)), (false, (14, 11))] {
        let mut s = start(sixteen());
        if asks {
            s.ask_corrections().unwrap();
        } else {
            s.ask_corrections_but(SIXTEEN_GROUNDS | crate::terrain_work::ALL_GROUNDS)
                .unwrap();
        }
        choose(&mut s);
        send(&mut s, Command::EndTurn);
        let text = s.checkpoint("x");
        let again = HumanSession::restore_with(sixteen(), "x", &text, Some((&save, None))).unwrap();
        assert_eq!((row(&s), row(&again)), (first, first));
        assert_eq!(again.checkpoint("x"), text);
    }
}

/// The size of the world sets the pace of a generated game, barbarians land later with gunpowder, and communism counts a
/// palace distance of 1 where the Rules say 0 (`crate::newgame::AS_ORIGINAL`); a save has it again, a scenario does not ask.
#[test]
fn a_generated_game_begins_as_the_originals_do() {
    use crate::newgame::AS_ORIGINAL;
    let policy = crate::campaign::AiPolicy::AiV1;
    let nought = || {
        let mut rules = rules();
        crate::odd_rules::keep_bounds(&mut rules);
        rules.set_cosmic_row(16, 0);
        rules
    };
    let start = |width, height| {
        let mut config = config();
        (config.world.width, config.world.height) = (width, height);
        HumanSession::generated_with_policy(config, nought(), 1, policy).unwrap()
    };
    let state = |s: &HumanSession| {
        let world = &s.game.world;
        (
            world.research_settings.flags,
            world.game_flags,
            s.game.rules.cosmic_row(16),
        )
    };
    for (width, height, flags) in [(80, 50, 8), (100, 80, 0), (150, 120, 4)] {
        let mut s = start(width, height);
        assert_eq!(state(&s), (0, 0x10, Some(0)));
        s.ask_corrections().unwrap();
        assert_eq!(state(&s), (flags, 0x11, Some(1)));
        assert_ne!(s.corrections_in_force() & AS_ORIGINAL, 0);
        let text = s.checkpoint("x");
        let loaded = HumanSession::restore_with(nought(), "x", &text, None).unwrap();
        assert_eq!(state(&loaded), state(&s));
        assert_eq!(loaded.checkpoint("x"), text);
    }
    let mut s = start(80, 50);
    s.ask_corrections_but(AS_ORIGINAL).unwrap();
    assert_eq!(state(&s), (0, 0x10, Some(0)));
    let save = crate::tests_support::rail_loop_save((23, 7), (40, 32), false);
    let mut s = HumanSession::scenario("test.sav", &save, nought(), None, 1, policy, 9).unwrap();
    let before = state(&s);
    s.ask_corrections().unwrap();
    assert_eq!(state(&s), before);
    assert_eq!(s.corrections_in_force() & AS_ORIGINAL, 0);
}

/// A person at the west edge of a flat world knows nothing of the east (`crate::movement::FLAT_EDGES`): not from the first
/// look, which comes before the correction, not after a turn, and not after a save. Without it the edges meet.
#[test]
fn a_person_sees_no_further_than_the_edge_of_a_flat_world() {
    let policy = crate::campaign::AiPolicy::AiV1;
    let start = |seed: u32| {
        let mut config = config();
        (config.world.width, config.world.height) = (40, 50);
        (config.world.seed, config.gameplay_seed) = (seed, seed);
        config.options.shape.flat = true;
        HumanSession::generated_with_policy(config, rules(), 1, policy).unwrap()
    };
    let over = |s: &HumanSession| s.game.over_the_edge[1].clone();
    let seed = (1..200).find(|&seed| !over(&start(seed)).is_empty());
    let seed = seed.expect("somebody begins at an edge");
    let mut s = start(seed);
    let tiles = over(&s);
    let known = |s: &HumanSession| {
        let own = 1 << s.human;
        let knows = |&&i: &&usize| s.known_tiles[i].is_some();
        let seen = |&&i: &&usize| s.game.world.map.visible[i] & own != 0;
        let all = s.known_tiles.iter().flatten().count();
        let (known, seen) = (tiles.iter().filter(knows), tiles.iter().filter(seen));
        (known.count(), seen.count(), all)
    };
    let (n, _, all) = known(&s);
    assert_eq!(known(&s), (tiles.len(), tiles.len(), all));
    s.ask_corrections().unwrap();
    assert_eq!(known(&s), (0, 0, all - n));
    choose(&mut s);
    send(&mut s, Command::EndTurn);
    assert_eq!(known(&s), (0, 0, all - n));
    let text = s.checkpoint("x");
    let loaded = HumanSession::restore_with(rules(), "x", &text, None).unwrap();
    assert_eq!(loaded.checkpoint("x"), text);
    assert_eq!(known(&loaded), (0, 0, all - n));
    let mut s = start(seed);
    s.ask_corrections_but(crate::movement::FLAT_EDGES).unwrap();
    assert_eq!(known(&s), (n, n, all));
}

/// The person's scouts see two tiles far from the first turn, on the map and in their own knowledge, and after a save; Rules
/// without extended sight do not ask (`crate::player::FAR_SIGHT`).
#[test]
fn a_person_with_far_sight_sees_two_tiles() {
    use crate::player::FAR_SIGHT;
    let sighted = || {
        let mut rules = rules();
        for row in &mut rules.sections.get_mut("UNITS").unwrap().rows {
            if row.len() > 13 {
                row[13] = "000000000000001".into();
            }
        }
        rules
    };
    let start = |rules| HumanSession::generated(config(), rules, 1).unwrap();
    let known = |s: &HumanSession| {
        let own = 1 << s.human;
        let seen = s.game.world.map.visible.iter().filter(|&v| v & own != 0);
        (s.known_tiles.iter().flatten().count(), seen.count())
    };
    let mut s = start(sighted());
    let near = known(&s);
    s.ask_corrections().unwrap();
    assert_ne!(s.corrections_in_force() & FAR_SIGHT, 0);
    let far = known(&s);
    assert!(far.0 > near.0 && far.0 == far.1, "{near:?} {far:?}");
    let sight = s.game.world.visible_indices(&s.game.rules, 1);
    assert!(sight.iter().all(|&i| s.known_tiles[i].is_some()));
    let text = s.checkpoint("x");
    let loaded = HumanSession::restore_with(sighted(), "x", &text, None).unwrap();
    assert_eq!((known(&loaded), loaded.checkpoint("x")), (far, text));
    let mut s = start(sighted());
    s.ask_corrections_but(FAR_SIGHT).unwrap();
    assert_eq!(known(&s), near);
    let mut s = start(rules());
    s.ask_corrections().unwrap();
    assert_eq!(s.corrections_in_force() & FAR_SIGHT, 0);
}

/// The open sea, civ 1 a person's: a ship at (10, 10) with these type flags, and a foreign submarine with `company` beside it.
fn at_sea(flags: &str, submarine_at: (u16, u16), company: bool) -> HumanSession {
    let mut rules = rules();
    let rows = &mut rules.sections.get_mut("UNITS").unwrap().rows;
    for (t, flags) in [(2, flags), (3, "000000000001000"), (4, "000000000000000")] {
        (rows[t][2], rows[t][13]) = ("2".into(), flags.into());
        (rows[t][5], rows[t][6]) = ("4a".into(), "4d".into());
    }
    let mut s = HumanSession::generated(config(), rules, 1).unwrap();
    s.ask_corrections_but(!crate::player::FAR_SIGHT).unwrap();
    choose(&mut s);
    let w = &mut s.game.world;
    w.map.terrain.fill(10);
    w.map.improvements.fill(0);
    let blank = w.units[0].clone();
    let (x, y) = submarine_at;
    let mut units = vec![(1, 2, 10, 10), (2, 3, x, y)];
    if company {
        units.push((2, 4, x, y));
    }
    // The others live on, far away.
    let far = |u: &crate::Unit| u.id != 0 && u.owner != 1;
    let others: Vec<_> = (w.units.iter().filter(|u| far(u)).enumerate())
        .map(|(k, u)| crate::Unit {
            x: 40 + 2 * k as u16,
            y: 40,
            ..u.clone()
        })
        .collect();
    w.units = (units.iter().enumerate())
        .map(|(k, &(owner, type_id, x, y))| crate::Unit {
            id: 500 + k as u32,
            stack_pos: u16::from(k == 2),
            owner,
            type_id,
            x,
            y,
            moves_left: 9,
            ..blank.clone()
        })
        .chain(others)
        .chain([crate::Unit {
            id: 600,
            x: 2,
            y: 40,
            ..blank.clone()
        }])
        .collect();
    s
}

/// Whom a submarine is hidden from: a ship beside it that does not find submarines, unless there is company, and everybody two
/// tiles off. Without the correction it is always in view.
#[test]
fn a_submarine_is_seen_by_those_who_can_find_it() {
    const PLAIN: &str = "000000000000000";
    const FINDER: &str = "100000000000000";
    const FAR: &str = "000000000000001";
    const FAR_FINDER: &str = "100000000000001";
    let shown = |s: &HumanSession| {
        let seen = s.game.world.observe(&s.game.rules, 1, None);
        seen.units.iter().filter(|u| u.owner == 2).count()
    };
    let (beside, off) = ((12, 10), (14, 10));
    for (flags, at, company, count) in [
        (PLAIN, beside, false, 0),
        (FINDER, beside, false, 1),
        (PLAIN, beside, true, 2),
        (FAR, off, false, 0),
        (FAR_FINDER, off, false, 0),
        (FAR_FINDER, off, true, 1),
        (PLAIN, off, true, 0),
    ] {
        let mut s = at_sea(flags, at, company);
        assert_eq!(shown(&s), count, "{flags} {at:?} {company}");
        s.game.world.corrections = 0;
        let all = if at == beside {
            1 + usize::from(company)
        } else {
            0
        };
        assert_eq!(shown(&s), all, "{flags} {at:?} {company}");
    }
    // Once found it stays in view while it lies still, whoever looks on, and is lost when it moves.
    let mut s = at_sea(FINDER, beside, false);
    let rules = s.game.rules.clone();
    s.game.world.reveal(&rules, 1);
    s.game.world.units[0].type_id = 4;
    assert_eq!(shown(&s), 1);
    s.game.world.units[1].x = 11;
    s.game.world.units[1].y = 11;
    assert_eq!(shown(&s), 0);
    s.game.world.reveal(&rules, 1);
    assert_eq!(shown(&s), 0);
}

/// The panel with the odds gives no hidden submarine away: it says nothing there, as on empty sea, until it is found.
#[test]
fn the_odds_say_nothing_of_a_hidden_submarine() {
    let to = (12, 10);
    let mut blind = at_sea("000000000000000", to, false);
    let finds = at_sea("100000000000000", to, false);
    let odds = |s: &HumanSession| s.preview_battle(s.view().units[0], to).is_some();
    assert!(!odds(&blind));
    assert!(odds(&finds));
    let unit = blind.view().units[0];
    send(&mut blind, Command::Move { unit, to });
    assert!(odds(&blind));
}

/// A person's ship runs into a submarine it does not see: it stops with its movement, nobody fights, and the next step is an
/// attack. A computer's fights at once.
#[test]
fn a_ship_runs_into_a_submarine() {
    let to = (12, 10);
    let mut s = at_sea("000000000000000", to, false);
    let unit = s.view().units[0];
    assert_eq!(s.preview_step(unit, to), Ok(None));
    send(&mut s, Command::Move { unit, to });
    assert_eq!(s.last_human, Some(OrderResult::SubmarineFound));
    let w = &s.game.world;
    let (ship, submarine) = (&w.units[0], &w.units[1]);
    assert_eq!((ship.x, ship.y, ship.moves_left), (10, 10, 9));
    assert_eq!((ship.damage, submarine.damage), (0, 0));
    let seen = |s: &HumanSession| s.view().observation.units.iter().any(|u| u.owner == 2);
    assert!(seen(&s));
    send(&mut s, Command::MoveSure { unit, to });
    assert!(
        matches!(s.last_human, Some(OrderResult::Attacked { .. })),
        "{:?}",
        s.last_human
    );

    let mut s = at_sea("000000000000000", to, false);
    s.game.world.human_mask = 0;
    let rules = s.game.rules.clone();
    let order = Order::Move { unit: 0, to };
    let done = s.game.world.apply_order(&rules, None, 1, order);
    assert!(matches!(done, OrderResult::Attacked { .. }), "{done:?}");
}

/// A barbarian submarine and a barbarian fighter attack a person's ship, and the person is told who it was. The submarine
/// strikes unseen.
#[test]
fn a_person_is_told_of_barbarian_ships_and_aircraft() {
    for (domain, role, hidden) in [("2", "2", true), ("1", "3", false)] {
        let mut s = at_sea("000000000000000", (12, 10), false);
        let rows = &mut s.game.rules.sections.get_mut("UNITS").unwrap().rows;
        (rows[3][2], rows[3][4], rows[3][11]) = (domain.into(), "1".into(), role.into());
        (rows[3][5], rows[2][6]) = ("20a".into(), "1d".into());
        if domain == "1" {
            rows[3][13] = "000000000000000".into();
        }
        let w = &mut s.game.world;
        w.corrections |= crate::barbarian_unit::PROWLERS;
        w.units[1].owner = 0;
        s.tell_fights(true);
        for _ in 0..30 {
            s.watched_barbarian_visit();
        }
        let fights = s.take_fights();
        assert_eq!(fights.len(), 1, "{fights:?}");
        let fight = &fights[0];
        assert_eq!((fight.attacker.owner, fight.attacker.kind), (0, 3));
        assert_eq!(fight.defender.as_ref().unwrap().owner, 1);
        assert_eq!(fight.hidden, hidden, "domain {domain}");
        assert!(!fight.blows.is_empty());
    }
}

/// The scenario Mafia has a 0 for the road steps to a move, which the original reads as 1. A new game has it so, the units'
/// moves with it, after a save too; one that began before goes on in threes.
#[test]
fn a_road_multiplier_of_nought_is_one() {
    use crate::odd_rules::ODD_RULES;
    let save = crate::tests_support::rail_loop_save((23, 7), (40, 32), false);
    let policy = crate::campaign::AiPolicy::AiV1;
    let rules = || {
        let mut rules = rules();
        crate::odd_rules::keep_bounds(&mut rules);
        rules
    };
    let nought = || {
        let mut rules = rules();
        rules.set_cosmic_row(0, 0);
        rules
    };
    let start =
        |rules| HumanSession::scenario("test.sav", &save, rules, None, 1, policy, 9).unwrap();
    let moves = |s: &HumanSession| -> u32 {
        let own = |u: &&crate::Unit| u.id != 0 && u.owner == 1;
        let units = s.game.world.units.iter().filter(own);
        units.map(|u| u.moves_left).sum()
    };
    let whole = moves(&start(rules()));
    assert!(whole >= 3);
    for (but, parts) in [(0, 1), (ODD_RULES | crate::movement::ROAD_STEPS, 3)] {
        let mut s = start(nought());
        s.ask_corrections_but(but).unwrap();
        assert_eq!(s.game.world.movement_parts(&s.game.rules), parts);
        assert_eq!(moves(&s) * 3, whole * parts);
        choose(&mut s);
        send(&mut s, Command::EndTurn);
        let text = s.checkpoint("x");
        let source = Some((save.as_slice(), None));
        let loaded = HumanSession::restore_with(nought(), "x", &text, source).unwrap();
        assert_eq!(loaded.checkpoint("x"), text);
        assert_eq!(loaded.game.rules.cosmic_row(0), Some(parts % 3));
        assert_eq!(moves(&loaded), moves(&s));
    }
    // The original's AI counts in the file's road steps as soon as it takes the plans over, and then in no more than ten.
    let mut many = rules();
    many.set_cosmic_row(0, 20);
    let mut s = start(many);
    s.game.world.count_in_road_steps(&s.game.rules);
    assert_eq!(moves(&s) * 3, whole * 20);
    s.ask_corrections().unwrap();
    assert_eq!(s.game.world.movement_parts(&s.game.rules), 10);
    assert_eq!(moves(&s) * 3, whole * 10);
    // Ordinary Rules know no such correction.
    let mut s = start(rules());
    s.ask_corrections().unwrap();
    assert_eq!(s.corrections_in_force() & ODD_RULES, 0);
}

/// The rules a scenario asks ToTPP for (`crate::totpp`): a new game has them, unless the player leaves them out; a saved
/// one goes on as it began; and rules without a row that differs know no such correction.
#[test]
fn a_new_game_follows_the_rules_its_scenario_asks_totpp_for() {
    use crate::totpp::{SCENARIO_RULES, UNASKED};
    let save = crate::tests_support::rail_loop_save((23, 7), (40, 32), false);
    let policy = crate::campaign::AiPolicy::AiV1;
    let asking = |rows: &str| {
        let mut rules = rules();
        crate::totpp::tests::add(&mut rules, rows);
        rules
    };
    let start =
        |rules| HumanSession::scenario("test.sav", &save, rules, None, 1, policy, 9).unwrap();
    // Every new game asks for these.
    const PLAIN: u64 = 20
        | crate::scripts::CITIES_FIRST
        | crate::goto::TAKES_TOWNS
        | crate::production::UNIT_ENDS_SHIELDS
        | crate::native_ai::EVERY_LAND_ROLE
        | crate::losses::SHIP_TAKES_ALL
        | crate::treasury::UNTAXED_BARBARIANS
        | crate::happiness::MOOD_AS_ORIGINAL
        | crate::spaceship::SPACESHIP
        | crate::spaceship::COMPUTERS_SHIPS
        // The fixture's rows of `@COSMIC` are out of the original's bounds.
        | crate::odd_rules::ODD_RULES;
    for (rows, unwanted, written) in [
        ("NoStackKills, 1", 0, PLAIN | SCENARIO_RULES | UNASKED),
        ("NoStackKills, 1", crate::totpp::ALL_PARTS, PLAIN),
        ("NoStackKills, 0", 0, PLAIN),
        (
            "RailroadMultiplier, 1, 5",
            0,
            PLAIN | crate::totpp::SCENARIO_MOVEMENT | UNASKED,
        ),
        ("RailroadMultiplier, 1, 5", crate::totpp::ALL_PARTS, PLAIN),
        ("RoadMultiplier, 1, 3", 0, PLAIN),
    ] {
        let mut s = start(asking(rows));
        s.ask_corrections_but(unwanted).unwrap();
        assert_eq!(s.follows_totpp_rules(), written != PLAIN, "{rows}");
        choose(&mut s);
        send(&mut s, Command::EndTurn);
        let text = s.checkpoint("x");
        assert!(
            text.contains(&format!(" corrections {written}\n")),
            "{rows}"
        );
        let source = Some((save.as_slice(), None));
        let loaded = HumanSession::restore_with(asking(rows), "x", &text, source).unwrap();
        assert_eq!(loaded.follows_totpp_rules(), written != PLAIN, "{rows}");
        assert_eq!(loaded.checkpoint("x"), text);
        // A game without them cannot take them up when it has begun.
        s.ask_corrections().unwrap();
        assert_eq!(s.follows_totpp_rules(), written != PLAIN, "{rows}");
    }
}

/// The remark line of the shipped `@UNITS` that begins with `:` (`UNIT_TABLE`): no city offers it, in no game. A new
/// game's rules end where the original's do, for its players too; an older game goes on with the unit more, so that it
/// replays.
#[test]
fn a_remark_of_the_file_is_no_unit() {
    let with_remark = || {
        let text = tot_kit::emit_rules(&rules());
        let (head, tail) = text.split_once("@UNITS\n").unwrap();
        let types = rules().unit_names().len();
        let end: usize = tail.split_inclusive('\n').take(types).map(str::len).sum();
        let (table, rest) = tail.split_at(end);
        let remark = "\n; Sound effects may be\n: Extra1.wav through extra8.wav\n; 8-bit\n\n";
        tot_kit::parse_rules(&format!("{head}@UNITS\n{table}{remark}{rest}"))
    };
    let types = rules().unit_names().len();
    assert_eq!(
        (with_remark().unit_names().len(), with_remark().unit_types()),
        (types + 1, types)
    );
    let start = || {
        let mut s = HumanSession::generated(config(), with_remark(), 1).unwrap();
        while s.view().phase == Phase::Opponents {
            s.advance(256);
        }
        s
    };
    let offered = |s: &HumanSession| -> Vec<i8> {
        s.view()
            .production_choices
            .iter()
            .flat_map(|(_, items)| items.clone())
            .collect()
    };
    for asks in [false, true] {
        let mut s = start();
        if asks {
            s = HumanSession::generated(config(), with_remark(), 1).unwrap();
            s.ask_corrections().unwrap();
            assert!(s.checkpoint("x").contains(" corrections 18808739069980\n"));
            while s.view().phase == Phase::Opponents {
                s.advance(256);
            }
        }
        assert_eq!(s.game.rules.unit_names().len(), types + usize::from(!asks));
        choose(&mut s);
        let unit = s.view().units[0];
        send(&mut s, Command::BeginFound { unit });
        let Some(Decision::Founding { id, .. }) = s.decision else {
            panic!()
        };
        let name = CityName::new("Rome").unwrap();
        send(&mut s, Command::NameCity { decision: id, name });
        let items = offered(&s);
        assert!(
            items.contains(&0) && items.iter().all(|&i| i < types as i8),
            "{items:?}"
        );
        // What an older game may already hold is still an order it takes.
        let takes = s
            .game
            .world
            .can_set_production(&s.game.rules, 1, 0, types as i8);
        assert_eq!(takes, !asks);
        let text = s.checkpoint("x");
        let again = HumanSession::restore(with_remark(), "x", &text).unwrap();
        assert_eq!((again.view(), again.checkpoint("x")), (s.view(), text));
    }
}

/// The leaders' groups of advances are the file's, which the original's loader puts over the rules' (`0x45f285`): a new
/// game asks for it where they differ in a group that has an advance, and what was begun without goes on without.
#[test]
fn the_files_own_groups_of_advances_hold() {
    let plain = crate::tests_support::rail_loop_save((23, 7), (40, 32), false);
    let policy = crate::campaign::AiPolicy::AiV1;
    let with_groups = || {
        let mut rules = rules();
        let more = "@CIVILIZE2\n3\n0\n\n@LEADERS2\n00020000\n00020000\n00020000\n00020000\n00020000\n00020000\n00020000\n00020000\n";
        let sections = tot_kit::parse_rules(more).sections;
        for name in ["CIVILIZE2", "LEADERS2"] {
            rules
                .sections
                .extend([(name.to_string(), sections[name].clone())]);
        }
        rules
    };
    let asked = |save: &[u8]| {
        let mut s =
            HumanSession::scenario("test.sav", save, with_groups(), None, 1, policy, 9).unwrap();
        s.ask_corrections().unwrap();
        s
    };
    let leader = |s: &HumanSession| s.game.world.ai_state.leader_ids[1] as usize;
    let flag = |s: &HumanSession, tech| s.game.world.tech_group_flag(&s.game.rules, 1, tech);
    let ruled = with_groups().leader_groups();
    let file = |change: &dyn Fn(&mut tot_kit::LeaderGroups)| {
        let (mut save, mut groups) = (plain.clone(), ruled);
        change(&mut groups);
        save[29728..29896].copy_from_slice(groups.as_flattened());
        save
    };
    // As the rules have them, or otherwise only in a group without an advance: nothing to ask for.
    for same in [file(&|_| ()), file(&|g| g[3][5] = 1)] {
        assert!(asked(&same)
            .checkpoint("x")
            .contains(" corrections 18740019593236\n"));
    }
    let who = leader(&asked(&plain));
    assert!(asked(&file(&|g| g[who][3] = 0))
        .checkpoint("x")
        .contains(" corrections 18740019658772\n"));
    let other = file(&|g| (g[who][3], g[who][0]) = (0, 1));
    let s = asked(&other);
    let text = s.checkpoint("x");
    assert!(text.contains(&format!(" corrections {}\n", 18740019593236u64 + 65536)));
    assert_eq!((flag(&s, 0), flag(&s, 1)), (0, 1));
    let source = Some((other.as_slice(), None));
    let again = HumanSession::restore_with(with_groups(), "x", &text, source).unwrap();
    assert_eq!((flag(&again, 0), flag(&again, 1)), (0, 1));
    let old =
        HumanSession::scenario("test.sav", &other, with_groups(), None, 1, policy, 9).unwrap();
    assert_eq!((flag(&old, 0), flag(&old, 1)), (2, 0));
}

/// What a person's city says of its turn: true of the phase that ran, for persons alone, and a
/// phase that nobody hears is the same phase.
#[test]
fn a_city_says_what_befell_it() {
    use crate::city_told::CityTold::*;
    let mut s = session(1);
    choose(&mut s);
    let unit = s.view().units[0];
    send(&mut s, Command::BeginFound { unit });
    let Some(Decision::Founding { id, .. }) = s.decision else {
        panic!()
    };
    let name = CityName::new("Moody").unwrap();
    send(&mut s, Command::NameCity { decision: id, name });
    let rules = s.game.rules.clone();
    let (world, me) = (s.game.world.clone(), s.human);
    let phase = |set: &dyn Fn(&mut crate::WorldState)| {
        let mut w = world.clone();
        set(&mut w);
        let mut computer = w.clone();
        computer.human_mask = 0;
        let silent = computer.run_city_phase(&rules, 0, &mut Default::default());
        assert_eq!(
            silent.unwrap().told,
            [],
            "a computer civ's city says nothing"
        );
        w.run_city_phase(&rules, 0, &mut Default::default())
            .unwrap()
            .told
    };
    let sized = |size, food: i16, flags| {
        phase(&move |w| {
            let c = &mut w.cities[0];
            (c.size, c.food_box, c.flags) = (size, food as u16, flags);
        })
    };
    assert_eq!(sized(1, 1, 0), []);
    assert_eq!(sized(14, 60, 0), [Disorder]);
    assert_eq!(sized(14, 60, 1), [Disorder], "each turn");
    assert_eq!(sized(1, 1, 1), [Restored]);
    assert_eq!(sized(3, -1, 0), [Hunger(None)]);
    assert_eq!(sized(8, 900, 0), [NeedsToGrow(9), Disorder]);
    // Not while the city builds the Aqueduct.
    let builds = phase(&|w| {
        let c = &mut w.cities[0];
        (c.size, c.food_box, c.building) = (8, 900, -9);
    });
    assert_eq!(builds, [Disorder]);
    // It eats six a turn more than it has.
    assert_eq!(sized(20, 14, 0), [FoodLow, Disorder]);
    assert_eq!(sized(20, 40, 0), [Disorder]);
    let settler = phase(&|w| {
        w.cities[0].food_box = -1i16 as u16;
        (w.units[0].id, w.units[0].owner, w.units[0].home) = (1, me, 0);
        w.units[0].type_id = 0;
    });
    assert_eq!(settler, [Hunger(Some(0))]);
    let poor = phase(&|w| {
        w.treasury[usize::from(me)] = 0;
        w.governments[usize::from(me)] = 1;
        w.cities[0].buildings[0] |= 1 << 4 | 1 << 3 | 1 << 5;
    });
    assert_eq!(poor, [Sold(4, 30)]);
    let guard = (0..rules.unit_types())
        .find(|&u| rules.unit_role(u) == Some(1))
        .unwrap() as u8;
    let crowd = phase(&|w| {
        let unit = w.units[0].clone();
        w.units = (0..60)
            .map(|k| {
                let mut u = unit.clone();
                (u.id, u.owner, u.home, u.type_id) = (k + 1, me, 0, guard);
                (u.x, u.y) = (w.cities[0].x, w.cities[0].y);
                u
            })
            .collect();
    });
    let gone = crowd.iter().filter(|t| **t == Unsupported(guard)).count();
    assert!(gone > 0, "{crowd:?}");

    // In a turn: the hunger before the loss, and the name of the city that is gone.
    s.game.world.cities[0].food_box = -1i16 as u16;
    s.record_turn_notices(true, |game| {
        let mut sum = crate::turn::TurnSummary::default();
        let step = game
            .world
            .run_city_phase(&rules, 0, &mut Default::default())
            .unwrap();
        assert!(step.destroyed);
        sum.destroyed_cities.push(0);
        sum.told.extend(step.told.into_iter().map(|t| (0, t)));
        sum
    });
    let told = [Notice::City(0, Hunger(None)), Notice::CityDestroyed(0)];
    assert_eq!(s.notices, told);
    assert_eq!(s.lost_city_name(0), Some("Moody"));
    s.record_turn_notices(true, |_| Default::default());
    assert_eq!(s.lost_city_name(0), None);
}

/// F7 as in the original: every wonder that was ever built, whose it is, and the lost ones.
#[test]
fn the_wonders_of_the_world_are_all_listed() {
    let mut s = session(1);
    choose(&mut s);
    let before = s.checkpoint("assets");
    assert_eq!(
        s.any_report(ReportFamily::Wonders),
        Report::WorldWonders(vec![])
    );
    let mut city = crate::boot(&crate::tests_support::synthetic_save(), 1).cities[0].clone();
    (city.city_id, city.map_id, city.owner, city.name) = (1, 0, 2, "Far".into());
    s.game.world.cities = vec![city];
    s.game.world.wonders[3] = 0;
    s.game.world.wonders[5] = -2;
    s.game.world.wonders[7] = 40;
    let row = |wonder, city| WorldWonderRow { wonder, city };
    let far = Some((0, "Far".to_string(), 2));
    assert_eq!(
        s.any_report(ReportFamily::Wonders),
        Report::WorldWonders(vec![row(3, far), row(5, None), row(7, None)])
    );
    s.game.world.cities.clear();
    s.game.world.wonders = [-1; 28];
    assert_eq!(s.checkpoint("assets"), before);
}

/// A foreign city that the person saw long ago is destroyed, and it was the last in the list: it counts as it was seen, and
/// nobody looks for it where nothing is any more.
#[test]
fn a_remembered_objective_may_be_gone() {
    let mut s = session(1);
    choose(&mut s);
    let unit = s.view().units[0];
    send(&mut s, Command::BeginFound { unit });
    let Some(Decision::Founding { id, .. }) = s.decision else {
        panic!()
    };
    let name = CityName::new("Last").unwrap();
    send(&mut s, Command::NameCity { decision: id, name });
    let own = s.view().observation.cities[0].clone();
    s.game.world.ai_state.scenario_flags = Some(2);
    s.game.world.research_settings.flags |= 0x80;
    let gone = s.game.world.cities.len();
    let seen = crate::player::CityView {
        index: gone,
        owner: 2,
        ..own
    };
    s.known_cities.insert(gone, (77, seen.clone()));
    assert!(s.objectives_seen(std::slice::from_ref(&seen)).is_empty());
    s.seen_worth.insert(gone, (77, 3));
    let counted = s.objectives_seen(&[seen]);
    assert_eq!(counted.len(), 1);
    assert_eq!((counted[0].city, counted[0].worth), (gone, 3));
}
