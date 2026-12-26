//! The barbarians' turn and their ransom (#876), in a small scenario: a barbarian beside the
//! person's empty city.
use super::*;

const CITY: (u16, u16) = (6, 6);
const RAIDER: (u16, u16) = (5, 7);

/// `snapshot` with the city's garrison sent to the edge of its land, a barbarian of type `kind` beside the city, and
/// `gold` in the treasury of the city's owner.
fn raid(kind: u8, gold: i32) -> Vec<u8> {
    let mut bytes = snapshot();
    let sav = tot_kit::parse_sav(&bytes).unwrap();
    let units = sav.unit_region.0;
    let tile = |x: u16, y: u16| usize::from(y) * 8 + usize::from(x) / 2;
    let fields = tiles_at(&bytes);
    let mut place = |slot: usize, from: (u16, u16), to: (u16, u16), owner: u8| {
        let at = units + 40 * slot;
        bytes[at..at + 2].copy_from_slice(&to.0.to_le_bytes());
        bytes[at + 2..at + 4].copy_from_slice(&to.1.to_le_bytes());
        bytes[at + 9] = owner;
        bytes[fields + 6 * tile(from.0, from.1) + 1] &= !1;
        let new = fields + 6 * tile(to.0, to.1);
        bytes[new + 1] |= 1;
        bytes[new + 5] = owner << 4;
    };
    place(0, CITY, (4, 4), 1);
    place(3, (12, 10), RAIDER, 0);
    bytes[units + 40 * 3 + 8] = kind;
    let purse = tot_kit::OFF_CIV_PROPS + 3348 + 10;
    bytes[purse..purse + 4].copy_from_slice(&gold.to_le_bytes());
    bytes
}

/// Where the six bytes of the tiles stand in the file.
fn tiles_at(bytes: &[u8]) -> usize {
    let sav = tot_kit::parse_sav(bytes).unwrap();
    let fields = &sav.maps[0].tile_fields;
    bytes
        .windows(fields.len())
        .position(|w| w == &fields[..])
        .unwrap()
}

fn awake(save: &[u8]) -> HumanSession {
    let mut s = current(save);
    assert!(s.may_wake_barbarians() && !s.barbarians_move());
    send(&mut s, Command::WakeBarbarians).unwrap();
    assert!(s.barbarians_move());
    assert_eq!(
        send(&mut s, Command::WakeBarbarians).unwrap_err(),
        "the barbarians move already"
    );
    s
}

/// The person's turn ends; the others play until the person is needed again.
fn round(s: &mut HumanSession) {
    send(s, Command::EndTurn).unwrap();
    while s.phase() == Phase::Opponents {
        s.advance(1);
    }
}

fn barbarians(s: &HumanSession) -> Vec<(u16, u16)> {
    let units = s.game.world.units.iter();
    units
        .filter(|u| u.id != 0 && u.owner == 0)
        .map(|u| (u.x, u.y))
        .collect()
}

fn owner(s: &HumanSession) -> u16 {
    s.game.world.cities[0].owner
}

#[test]
fn a_ransom_is_asked_and_either_answer_replays() {
    let save = raid(1, 400);
    for pay in [true, false] {
        let mut s = awake(&save);
        round(&mut s);
        // It comes during the round, before the person's own turn.
        assert_eq!((s.phase(), s.cursor), (Phase::Human, 0));
        let gold = s.game.world.treasury[1];
        let Some(Decision::Ransom {
            id,
            city,
            gold: asked,
        }) = s.view().decision
        else {
            panic!("no ransom asked: {:?}", s.view().decision);
        };
        assert_eq!((city, asked), (Entity { slot: 0, id: 1 }, gold / 2));
        assert_eq!(barbarians(&s), [RAIDER]);

        // Nothing else goes on meanwhile, and no other question is answered with it.
        for command in [
            Command::EndTurn,
            Command::Goal { advance: None },
            Command::AskLongMoves,
        ] {
            assert_eq!(
                send(&mut s, command).unwrap_err(),
                "the barbarians wait for an answer"
            );
        }
        assert_eq!(s.advance(16), 0);
        let wrong = Command::AnswerRansom {
            decision: id + 1,
            pay,
        };
        assert_eq!(send(&mut s, wrong).unwrap_err(), "no such ransom");

        // Saved with the question open, it opens with it again.
        let open = s.checkpoint(DEPS);
        assert_eq!(restore(&save, &open).unwrap().view(), s.view());

        send(&mut s, Command::AnswerRansom { decision: id, pay }).unwrap();
        assert_eq!(s.phase(), Phase::Opponents);
        assert_eq!(s.view().decision, None);
        if pay {
            assert_eq!(s.game.world.treasury[1], gold - asked);
            assert_eq!((owner(&s), barbarians(&s).len()), (1, 0));
            // The person's own unit on the city's land stays.
            assert_eq!(s.game.world.units[0].id, 1);
        } else {
            assert_eq!(owner(&s), 0);
            assert_eq!(barbarians(&s), [CITY]);
            assert_eq!(
                s.game.world.treasury[0] + s.game.world.treasury[1],
                gold,
                "the loot"
            );
        }
        let text = s.checkpoint(DEPS);
        assert!(text.contains("wake-barbarians"));
        let mut back = restore(&save, &text).unwrap();
        assert_eq!(back.checkpoint(DEPS), text);
        while s.phase() == Phase::Opponents {
            assert_eq!(s.advance(8), back.advance(8));
        }
        assert_eq!(back.checkpoint(DEPS), s.checkpoint(DEPS));
        // Asked once; then the person's turn has come.
        assert_eq!((s.cursor, s.ransom_asked()), (1, false));
    }
}

/// The order log alone tells the same story, the questions and answers among its lines.
#[test]
fn the_order_log_replays_the_barbarians() {
    let save = raid(1, 400);
    for pay in [true, false] {
        let mut s =
            HumanSession::scenario("test.sav", &save, rules(), None, 1, AiPolicy::AiV1, 9).unwrap();
        send(&mut s, Command::WakeBarbarians).unwrap();
        round(&mut s);
        let Some(Decision::Ransom { id, .. }) = s.view().decision else {
            panic!("no ransom asked");
        };
        send(&mut s, Command::AnswerRansom { decision: id, pay }).unwrap();
        while s.phase() == Phase::Opponents {
            s.advance(8);
        }
        let sav = tot_kit::parse_sav(&save).unwrap();
        let mode = crate::scenario::start_mode(&sav, &rules(), None, 1);
        let (start, _) =
            Game::scenario_human("test.sav", &save, 9, rules(), None, 1, true, mode).unwrap();
        let log = s.game.log().to_string();
        assert!(log.contains(if pay { "ransom pay" } else { "ransom refuse" }));
        let again = Game::replay_records(start, log.lines().enumerate().skip(3), |_| {}).unwrap();
        assert_eq!(again.log(), log);
        assert_eq!(again.world.checksum(), s.game.world.checksum());
    }
}

#[test]
fn who_cannot_pay_is_not_asked() {
    let mut s = awake(&raid(1, 40));
    round(&mut s);
    assert_eq!((owner(&s), s.cursor), (0, 1));
    assert!(!s.ransom_asked());
}

/// Older games, and sessions that do not ask, play as they did.
#[test]
fn without_the_command_the_barbarians_stand_still() {
    let mut s = current(&raid(1, 400));
    round(&mut s);
    assert_eq!((owner(&s), barbarians(&s)), (1, vec![RAIDER]));
    assert!(!s.checkpoint(DEPS).contains("barbarian"));
    assert!(!s.game.log().contains("barbarian"));
}
