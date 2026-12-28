use super::*;
use crate::steal::tests::{list, num, world_of};
use crate::unit_orders::NONE;

const CIVS: [&str; 8] = [
    "Raiders",
    "Reds",
    "Blues",
    "Greens",
    "Old Golds",
    "Whites",
    "Blacks",
    "Greys",
];

/// The probe's types: cost, role, hit points, minimum bribe; the Diplomat's advance is number 5.
fn rules_of(types: &str) -> Rules {
    let mut text = String::from("@COSMIC\n3\n\n@CIVILIZE\n");
    for id in tot_kit::ADVANCE_IDS {
        text += &format!("Adv, 1, 0, nil, nil, 0, 0 ; {id}\n");
    }
    let kinds: Vec<Vec<i64>> = types.split(' ').map(list_of).collect();
    text += "\n@UNITS\n";
    for (t, k) in kinds.iter().enumerate() {
        let (cost, role, hits) = (k[0], k[1], k[2]);
        let needs = tot_kit::ADVANCE_IDS[5];
        text += &format!(
            "Unit {t},nil,0,1.,0,1a,1d,{hits}h,1f,{cost},0,{role},{needs},000000000000000\n"
        );
    }
    text += "\n@UNITS_ADVANCED\n";
    for k in &kinds {
        text += &format!(
            "11111111, 00000000, {}, 0000000000000000,0000000000000000,0000000000000000, 00000000\n",
            k[3]
        );
    }
    tot_kit::parse_rules(&text)
}

fn list_of(t: &str) -> Vec<i64> {
    match t {
        "-" => Vec::new(),
        _ => t.split(',').map(num).collect(),
    }
}

/// An empty land of 40 by 40 with nobody in it.
fn empty() -> WorldState {
    // Any context of the city missions gives a world; its people go.
    let line = include_str!("../../../../docs/evidence/incite-vectors.txt")
        .lines()
        .find(|l| !l.starts_with('#'))
        .unwrap();
    let mut f: Vec<&str> = line.split(' ').collect();
    f[30] = "40";
    let mut w = world_of(&f, line);
    for u in &mut w.units {
        u.id = 0;
    }
    for c in &mut w.cities {
        c.city_id = 0;
    }
    w.map.stored_h = 40;
    w
}

struct Case {
    world: WorldState,
    briber: u8,
    owner: u8,
    person: bool,
    to: (u16, u16),
    pays: bool,
    menu: i64,
}

fn case(base: &WorldState, f: &[&str]) -> Case {
    let (who, set) = (list_of(f[1]), list_of(f[3]));
    let (briber, owner, person) = (who[0] as u8, who[1] as u8, who[2] == 1);
    let to = (who[5] as u16, who[6] as u16);
    let mut w = base.clone();
    let (a, d) = (usize::from(briber), usize::from(owner));
    w.human_mask = u8::from(person) << briber;
    for (slot, c) in list(f[2], list_of).into_iter().enumerate() {
        if w.cities.len() <= slot {
            w.cities.push(base.cities[0].clone());
        }
        let city = &mut w.cities[slot];
        (city.x, city.y, city.owner) = (c[0] as u16, c[1] as u16, c[2] as u16);
        city.buildings = [(c[3] as u8) << 1, 0, 0, 0, 0];
        city.city_id = if c[4] == 1 { 500 + slot as u32 } else { 0 };
        city.map_id = 0;
    }
    (w.treasury[a], w.treasury[d]) = (set[0] as i32, set[1] as i32);
    (w.governments[a], w.governments[d]) = (set[2] as u8, set[3] as u8);
    w.techs[a] = Default::default();
    if set[4] == 1 {
        w.techs[a][0] |= 1 << 5;
    }
    w.game_flags = set[7] as u16;
    w.ai_state.civ_word_1c[a] = set[8] as i16;
    let template = w.units[0].clone();
    w.units.resize(1 + who[7] as usize, template);
    for (slot, u) in w.units.iter_mut().enumerate() {
        u.id = 900 + slot as u32;
        (u.x, u.y) = if slot == 0 { (to.0 - 2, to.1) } else { to };
        (u.owner, u.type_id) = match slot {
            0 => (briber, who[4] as u8),
            1 => (owner, who[3] as u8),
            _ => (owner, 3),
        };
        u.stack_pos = slot.saturating_sub(1) as u16;
        u.damage = if slot == 1 { set[9] as u8 } else { 0 };
        (u.moves_left, u.orders, u.home) = (1, 2, 7);
    }
    // A unit off the map keeps each civ alive.
    for civ in 0..8 {
        let mut u = w.units[0].clone();
        (u.owner, u.id, u.x, u.y) = (civ, 800 + u32::from(civ), 900, 900);
        w.units.push(u);
    }
    Case {
        world: w,
        briber,
        owner,
        person,
        to,
        pays: set[5] == 1,
        menu: set[6],
    }
}

/// The 2,500 native contexts: what is shown, the price, who pays, the unit after it, and the events.
#[test]
fn native_bribe_vectors() {
    let text = include_str!("../../../../docs/evidence/bribe-vectors.txt");
    let mut lines = text.lines();
    let rules = rules_of(lines.next().unwrap().strip_prefix("# types ").unwrap());
    let base = empty();
    let (mut bought, mut computers, mut hurt, mut ran, mut shown) = (0, 0, 0, 0, 0);
    for line in lines.filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        let mut c = case(&base, &f);
        let w = &mut c.world;
        let (a, d) = (usize::from(c.briber), usize::from(c.owner));
        let alive = *list_of(f[3]).last().unwrap() as u8;
        let mut events = EventEngine::new(
            tot_kit::parse_events(
                &f[0]
                    .trim_matches('"')
                    .replace("\\n", "\n")
                    .replace("Raiders", "Barbarians"),
            )
            .unwrap(),
        );
        w.civs = (1..8u8)
            .map(|id| {
                let mut civ = base.civs[0].clone();
                (civ.id, civ.plural) = (id, CIVS[usize::from(id)].into());
                civ
            })
            .collect();

        // The boxes a person meets.
        let mut boxes = Vec::new();
        let mut price = String::from("-");
        let parley = w.envoy_offer(&rules, 0, c.to);
        if let (true, Some(p)) = (c.person, parley) {
            if p.sabotage {
                boxes.push("SABOTAGEOPTIONS");
            }
            if !p.sabotage || c.menu == 0 {
                match p.deal {
                    Deal::NotForSale | Deal::NotAlone => {}
                    Deal::Incorruptible => boxes.push("INCORRUPTIBLE"),
                    Deal::Price { gold, affordable } => {
                        boxes.push(if affordable { "DESERT2" } else { "DESERT" });
                        price = gold.to_string();
                        shown += 1;
                    }
                }
            } else if c.menu == 1 {
                boxes.push("BLEWITUP");
            }
        }
        let boxes = if boxes.is_empty() {
            "-".into()
        } else {
            boxes.join(",")
        };
        assert_eq!((boxes.as_str(), price.as_str()), (f[4], f[5]), "{line}");

        let after = list_of(f[8]);
        let native_bought = after[0] == i64::from(c.briber);
        let word = w.ai_state.civ_word_1c[a];
        let done = if c.person {
            let sabotage = parley.is_some_and(|p| p.sabotage) && c.menu == 1;
            let cancelled = parley.is_some_and(|p| p.sabotage) && c.menu == -1;
            let asked = f[4].ends_with("DESERT2") && !c.pays;
            if cancelled || asked {
                OrderResult::Skipped
            } else {
                w.bribe_order(&rules, Some(&mut events), c.briber, 0, c.to, sabotage)
            }
        } else if w.computer_bribes(&rules, Some(&mut events), c.briber, c.to) {
            computers += 1;
            OrderResult::Moved
        } else {
            OrderResult::Skipped
        };
        assert_eq!(
            matches!(done, OrderResult::Bribed { .. } | OrderResult::Moved),
            native_bought,
            "{done:?} {line}"
        );
        assert_eq!(
            matches!(done, OrderResult::UnitSabotaged { .. }),
            f[10] == "1",
            "{line}"
        );
        bought += usize::from(native_bought);
        hurt += usize::from(f[10] == "1");

        let u = w.units[1].clone();
        assert_eq!(
            [
                i64::from(u.owner),
                i64::from(u.damage),
                i64::from(u.orders),
                i64::from(u.home as u8)
            ],
            [after[0], after[3], after[4], after[5]],
            "{line}"
        );
        if native_bought {
            assert_eq!((after[1], u.orders), (0, NONE));
            let whole = w.movement_allowance(&rules, usize::from(u.type_id), u.owner, u.damage);
            assert_eq!(
                u.moves_left, whole,
                "nothing of its movement is spent: {line}"
            );
            let tile = w.map.stored_index(c.to.0, c.to.1).unwrap();
            assert_eq!(w.map.owner[tile], c.briber);
        } else {
            assert_eq!((after[1], u.moves_left), (2, 1));
        }
        assert_eq!(i64::from(w.ai_state.civ_word_1c[a]), num(f[7]), "{line}");
        assert_eq!(w.ai_state.civ_word_1c[a] - word, i16::from(native_bought));
        // Here an owner whose unit is bribed is a living civ; the probe has dead ones too.
        if alive >> d & 1 == 0 {
            assert_eq!(f[9], "-");
            continue;
        }
        assert_eq!(
            list_of(f[6]),
            [w.treasury[a], w.treasury[d]].map(i64::from),
            "{line}"
        );
        ran += usize::from(f[9] != "-");
    }
    assert!(bought > 380 && computers > 200 && hurt > 100 && ran > 200 && shown > 600);
}

/// A person's answer as an order: refused with the reason, paid with the price, logged and read back;
/// the envoy goes on to the tile it bought, and the events of the scenario see who bribed whom.
#[test]
fn an_order_pays_for_the_unit_and_steps_there() {
    // The last two are the Diplomat and the Spy.
    let rules = rules_of(&[vec!["4,0,1,0"; 46], vec!["3,6,1,0"; 2]].concat().join(" "));
    let line = "x\t1,2,1,3,46,10,10,1\t-\t5000,250,1,1,1,1,0,0,0,0,255";
    let mut start = case(&empty(), &line.split('\t').collect::<Vec<_>>()).world;
    start.units[0].moves_left = 3;
    let order = Order::BribeUnit {
        unit: 0,
        to: (10, 10),
        sabotage: false,
    };
    assert_eq!(order.to_string(), "bribe-unit 0 10 10");
    let parley = start.envoy_offer(&rules, 0, (10, 10)).unwrap();
    // (250 + 750) / (16 + 2) * 4 / 2
    let gold = 110;
    assert_eq!(
        (parley.target, parley.deal, parley.sabotage),
        (
            1,
            Deal::Price {
                gold,
                affordable: true
            },
            false
        )
    );
    let mut w = start.clone();
    let text =
        "@IF\nBRIBEUNIT\nwho=ANYBODY\nwhom=ANYBODY\nunittype=3\n@THEN\nCHANGEMONEY\namount=7\n\
                receiver=TriggerAttacker\n@ENDIF\n";
    let mut events = EventEngine::new(tot_kit::parse_events(text).unwrap());
    let result = w.apply_order(&rules, Some(&mut events), 1, order);
    let bribed = OrderResult::Bribed {
        type_id: 3,
        gold,
        moved: true,
    };
    assert_eq!(
        (&result, result.to_string().as_str()),
        (&bribed, "bribed 3 110 1")
    );
    assert_eq!((w.units[0].x, w.units[0].y, w.units[1].owner), (10, 10, 1));
    assert_eq!((w.treasury[1], w.treasury[2]), (5000 - gold + 7, 250));

    // Each reason, and nothing changes.
    let why = |edit: &dyn Fn(&mut WorldState), sabotage: bool| {
        let mut w = start.clone();
        edit(&mut w);
        let before = w.clone();
        let order = Order::BribeUnit {
            unit: 0,
            to: (10, 10),
            sabotage,
        };
        let OrderResult::Rejected(why) = w.apply_order(&rules, None, 1, order) else {
            panic!("the order was carried out");
        };
        assert_eq!(
            (w.units, w.treasury),
            (before.units, before.treasury),
            "{why}"
        );
        why
    };
    assert_eq!(
        why(&|w| w.treasury[1] = 109, false),
        "not enough gold for the bribe"
    );
    assert_eq!(why(&|w| w.units[0].moves_left = 0, false), "no moves left");
    assert_eq!(why(&|w| w.units[0].x = 6, false), "not beside that unit");
    assert_eq!(why(&|w| w.units[0].owner = 2, false), "not your unit");
    assert_eq!(
        why(&|w| w.units[1].owner = 1, false),
        "no foreign unit there to bribe"
    );
    assert_eq!(
        why(&|w| w.units[0].type_id = 3, false),
        "no foreign unit there to bribe"
    );
    assert!(why(&|w| w.governments[2] = 6, false).contains("Democracy"));
    assert!(why(&|w| (w.units[4].x, w.units[4].y) = (10, 10), false).contains("alone"));
    // A Diplomat never sabotages, nor a Spy without persistent damage.
    assert!(why(&|w| w.game_flags = 0x10, true).contains("cannot sabotage"));
    assert!(why(&|w| w.units[0].type_id = SPY_TYPE, true).contains("cannot sabotage"));
}
