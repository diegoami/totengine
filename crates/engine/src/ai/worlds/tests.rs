use super::*;
use crate::campaign::AiPolicy;
use crate::human::{HumanSession, ScenarioInput};
use crate::player::{Across, Game};
use crate::WorldState;

fn read(file: &str) -> Option<Vec<u8>> {
    let home = std::path::PathBuf::from(std::env::var_os("CIVTOT_HOME")?);
    let read = std::fs::read(home.join(file)).ok();
    if read.is_none() {
        eprintln!("skipping: {file} not installed");
    }
    read
}

fn watch(bots: &str, seed: u64) -> Option<HumanSession> {
    let (save, rules) = (read("Midgard/Midgard.SCN")?, read("Midgard/Rules.txt")?);
    let input = ScenarioInput {
        path: "Midgard/Midgard.SCN",
        snapshot: &save,
        rules: tot_kit::parse_rules(&String::from_utf8_lossy(&rules)),
        events: None,
    };
    let lineup = crate::lineup::LineUp::parse(bots).unwrap();
    Some(HumanSession::watch_on_all_maps(input, 1, lineup, None, seed, 0).unwrap())
}

fn play_to(s: &mut HumanSession, turn: i16) {
    while s.view().observation.turn < turn && s.advance(512) > 0 {}
}

/// Midgard on all its maps, before anybody has moved.
fn midgard() -> Option<Game> {
    let (save, rules) = (read("Midgard/Midgard.SCN")?, read("Midgard/Rules.txt")?);
    let rules = tot_kit::parse_rules(&String::from_utf8_lossy(&rules));
    let mode = crate::human::ScenarioStartMode::FreshTurn;
    let game = Game::scenario_human_on("m", &save, 3, rules, None, 1, true, mode, true);
    Some(game.unwrap().0)
}

fn worlds(game: &Game, civ: u8) -> Worlds {
    let player = |rules: &Rules| {
        let bot = super::super::second::BuiltIn2::new(rules, 3, civ)?;
        Ok(Box::new(bot) as Box<dyn Player>)
    };
    Worlds::new(&game.rules, civ, game.world.map.maps(), player).unwrap()
}

/// Whom each civ has on each map: units and cities.
fn count(w: &WorldState, civ: u8) -> [(usize, usize); 4] {
    std::array::from_fn(|map| {
        let units = w.units.iter().filter(|u| u.id != 0 && u.owner == civ);
        let cities = w.cities.iter();
        let cities = cities.filter(|c| c.city_id != 0 && (c.owner & 15) as u8 == civ);
        (
            units.filter(|u| map_of(u.y) == map).count(),
            cities.filter(|c| map_of(c.y) == map).count(),
        )
    })
}

/// With either bot in every seat each people lives on at home, whatever its map, and several go to another. The same
/// game comes out twice.
#[test]
fn every_people_plays_and_some_cross() {
    for bots in ["builtin-1", "builtin-2"] {
        let Some(mut s) = watch(bots, 4) else { return };
        play_to(&mut s, 30);
        let mut now = [[(0, 0); 4]; 8];
        s.edit_world_for_tests(|w, _| now = std::array::from_fn(|c| count(w, c as u8)));
        for (civ, home) in [(1, 0), (2, 0), (3, 2), (4, 2), (5, 1), (6, 0), (7, 3)] {
            let (units, cities) = now[civ][home];
            assert!(
                units >= 3 && cities >= 1,
                "{bots}: civ {civ} {:?}",
                now[civ]
            );
        }
        let log = s.order_log().to_string();
        let crossed = |civ: u8| {
            let own = format!(" C {civ} cross ");
            log.lines()
                .filter(|l| l.contains(&own) && l.ends_with("= crossed"))
                .count()
        };
        let who: Vec<u8> = (1..8).filter(|&c| crossed(c) > 0).collect();
        assert!(who.len() >= 2, "{bots}: {who:?}");
        // Nobody asks to cross where he may not.
        assert!(!log
            .lines()
            .any(|l| l.contains(" cross ") && l.contains("rejected")));
        let mut again = watch(bots, 4).unwrap();
        play_to(&mut again, 30);
        assert_eq!(again.order_log(), log, "{bots}");
    }
}

/// On one map the seat has the bot itself, on several the wrapper: seen by what it asks to be told.
#[test]
fn one_map_keeps_the_bot_itself() {
    let Some(game) = midgard() else { return };
    let (save, rules) = (
        read("Midgard/Midgard.SCN").unwrap(),
        read("Midgard/Rules.txt").unwrap(),
    );
    let rules = tot_kit::parse_rules(&String::from_utf8_lossy(&rules));
    let mode = crate::human::ScenarioStartMode::FreshTurn;
    let one = Game::scenario_human("m", &save, 3, rules, None, 1, true, mode)
        .unwrap()
        .0;
    let asks = |game: &Game| {
        let bot = AiPolicy::BuiltIn1.player_in(game, 3, 1).unwrap();
        bot.looks_across(1, 0)
    };
    assert!(asks(&game) && !asks(&one));
    // Nor where no way joins the maps: Warring States has two, and links between others.
    assert!(joined(&game.rules, 4) && joined(&game.rules, 2) && !joined(&game.rules, 1));
    let links = |text: &str| {
        let text = format!("@MAP_TRANSPORT_RELATIONSHIPS\n{text}\n\n");
        joined(&tot_kit::parse_rules(&text), 2)
    };
    assert!(!links("1,2\n3,4\n1,3") && links("1,2\n0,1"));
}

/// The observation tells of the passages on known tiles alone, and of units only what was asked.
#[test]
fn a_civ_knows_the_passages_it_has_seen() {
    let Some(mut game) = midgard() else { return };
    let w = &mut game.world;
    let look = |w: &WorldState, civ: u8, units: &[usize]| {
        let seen = w.observe(&game.rules, civ, None);
        w.look_across(&game.rules, &seen, units)
    };
    assert_eq!(
        look(w, 2, &[]),
        Across {
            sites: vec![],
            open: vec![]
        }
    );
    for tile in &mut w.map.visible {
        *tile |= 1 << 2;
    }
    let all = look(w, 2, &[]).sites;
    // Twelve records, of which one has no tile; each end leads to the other.
    assert_eq!(all.len(), 22);
    for &(at, to) in &all {
        let (map, plain) = split(at);
        assert!(all.contains(&(place_on(to, plain), map)), "{at:?}");
        assert_eq!(
            map + to,
            2,
            "all are between the surface and the Underworld"
        );
    }
    // The settler outside a city, of the people below, is the one who may cross.
    let settlers = (0..w.units.len()).filter(|&i| w.units[i].id != 0 && w.units[i].owner == 4);
    let settlers: Vec<usize> = settlers.collect();
    assert_eq!(look(w, 4, &settlers).open, [(7, vec![0])]);
    assert!(look(w, 4, &settlers[..1]).open.is_empty());
}

/// A passage draws an army only from land that has less to offer, only for soldiers who can take it, and shows as a city.
#[test]
fn a_passage_is_shown_where_it_leads_to_better() {
    let Some(mut game) = midgard() else { return };
    let civ = 2;
    let mut bot = worlds(&game, civ);
    // One of its warriors beside a passage of the surface; everything there is known.
    let site = (73, 25);
    let soldier = game
        .world
        .units
        .iter()
        .position(|u| u.id != 0 && u.owner == civ)
        .unwrap();
    let warrior = 2;
    {
        let w = &mut game.world;
        (w.units[soldier].x, w.units[soldier].y) = site;
        let there = w.map.stored_index(site.0, site.1).unwrap();
        w.map.owner[there] = civ;
        w.units[soldier].type_id = warrior;
        w.cities.iter_mut().for_each(|c| c.city_id = 0);
        let surface = w.map.surface();
        w.map.visible[..surface]
            .iter_mut()
            .for_each(|t| *t |= 1 << civ);
    }
    let sees = |game: &Game| {
        let w = &game.world;
        let mut seen = w.observe(&game.rules, civ, None);
        seen.across = Some(w.look_across(&game.rules, &seen, &[soldier]));
        seen
    };
    let obs = sees(&game);
    bot.plan(&obs);
    assert!(bot.passages[0].contains(&(site, 2)), "{:?}", bot.passages);
    let shown = bot.shown(&obs, 0);
    let city = shown.cities.iter().find(|c| (c.x, c.y) == site).unwrap();
    assert!(city.index >= PASSAGE && city.owner != civ);
    assert_eq!(bot.crossing(&obs, soldier), Some(2));
    // Who has just come stays a while.
    bot.came.insert(soldier, obs.turn - STAY + 1);
    assert_eq!(bot.crossing(&obs, soldier), None);
    bot.came.insert(soldier, obs.turn - STAY);
    assert_eq!(bot.crossing(&obs, soldier), Some(2));

    // Riders cannot use it, so nobody is sent there.
    let mut riders = obs.clone();
    riders
        .units
        .iter_mut()
        .filter(|u| u.owner == civ)
        .for_each(|u| u.type_id = 18);
    bot.plan(&riders);
    assert!(bot.passages[0].is_empty(), "{:?}", bot.passages);

    // A settler from below found the way open; the riders beside him still cannot take it.
    let mut found = riders.clone();
    let mut settler = found
        .units
        .iter()
        .find(|u| u.index == soldier)
        .unwrap()
        .clone();
    (settler.index, settler.type_id) = (10_000, 73);
    found.units.push(settler);
    found.across.as_mut().unwrap().open = vec![(10_000, vec![2])];
    bot.plan(&found);
    assert!(bot.open.contains(&(site, 2)));
    assert!(bot.passages[0].is_empty(), "{:?}", bot.passages);

    // A foreign city on the same land comes first.
    let mut foe = obs.clone();
    let near = (site.0 + 1, site.1 + 1);
    let near = [
        near,
        (site.0 - 1, site.1 + 1),
        (site.0 + 1, site.1 - 1),
        (site.0 - 1, site.1 - 1),
    ];
    let near = near.into_iter().find(|&at| {
        let i = foe.index(at.0.into(), at.1.into()).unwrap();
        foe.seen[i].is_some_and(|t| t.terrain != OCEAN_TERRAIN)
    });
    foe.cities.push(CityView {
        index: 900,
        name: "Foe".into(),
        owner: 6,
        x: near.unwrap().0,
        y: near.unwrap().1,
        size: 1,
        building: None,
        shield_box: None,
        output: None,
    });
    bot.plan(&foe);
    assert!(
        !bot.passages[0].iter().any(|p| p.0 == site),
        "{:?}",
        bot.passages
    );

    // Known on both sides, with nothing beyond that is not here as well.
    for tile in &mut game.world.map.visible {
        *tile |= 1 << civ;
    }
    bot.plan(&sees(&game));
    assert!(bot.passages.iter().all(Vec::is_empty), "{:?}", bot.passages);
}

/// Each map's player reads that map's terrains; to a people whose settlers fly the sea is poor land and their fliers
/// are soldiers; closed ground is as the sea.
#[test]
fn each_player_reads_its_own_map() {
    let Some(mut game) = midgard() else { return };
    let name = |rules: &Rules, t: usize| rules.section("TERRAIN").unwrap().rows[t][0].clone();
    let names: Vec<String> = (0..4)
        .map(|m| name(&rules_of(&game.rules, m, false), 0))
        .collect();
    assert_eq!(
        names,
        ["Haunted Forest", "Sea Floor", "Bedrock", "Hurricane"]
    );
    let hawkman = 4;
    let land = rules_of(&game.rules, 3, true);
    assert_eq!(land.unit_domain(hawkman), Some(0));
    assert_eq!(name(&land, usize::from(OPEN_SEA)), "Open sea");
    assert_eq!(
        rules_of(&game.rules, 3, false).unit_domain(hawkman),
        Some(1)
    );

    game.world.map.visible.fill(0xFF);
    let ground = |civ: u8, map: usize| {
        let bot = worlds(&game, civ);
        let seen = game.world.observe(&game.rules, civ, None);
        let mut n = [0; 16];
        for t in bot.view(&seen, map).seen.into_iter().flatten() {
            n[usize::from(t.terrain)] += 1;
        }
        n
    };
    // The Underworld's bedrock (0) and the sea floor's mantlerock (6) are closed.
    let (deep, floor) = (ground(4, 2), ground(5, 1));
    assert_eq!((deep[0], floor[6]), (0, 0));
    assert!(deep[10] > 6000 && floor[10] > 3000);
    let sky = ground(7, 3);
    assert_eq!(sky[10], 0);
    assert!(sky[15] > 6000);
    assert!(worlds(&game, 7).flies && !worlds(&game, 4).flies);
}

/// A settler whose land is full goes to a passage step by step and crosses; the map's player does not order it about.
#[test]
fn a_settler_without_room_travels() {
    let Some(mut game) = midgard() else { return };
    let civ = 2;
    let site = (73, 25);
    let settler = game
        .world
        .units
        .iter()
        .position(|u| u.id != 0 && u.owner == civ)
        .unwrap();
    let w = &mut game.world;
    w.units
        .iter_mut()
        .filter(|u| u.owner != civ)
        .for_each(|u| u.id = 0);
    let surface = w.map.surface();
    w.map.visible[..surface]
        .iter_mut()
        .for_each(|t| *t |= 1 << civ);
    (w.units[settler].x, w.units[settler].y) = site;
    let there = w.map.stored_index(site.0, site.1).unwrap();
    w.map.owner[there] = civ;
    let mut bot = worlds(&game, civ);
    let sees = |game: &Game| {
        let w = &game.world;
        let mut seen = w.observe(&game.rules, civ, None);
        seen.across = Some(w.look_across(&game.rules, &seen, &[settler]));
        seen
    };
    // Room enough: it stays.
    bot.plan(&sees(&game));
    assert!(bot.travellers.is_empty());
    // Cities everywhere: it goes. Two steps away it begins to walk.
    let full = |mut obs: Observation, bot: &Worlds| {
        let land = Worlds::land(&bot.view(&obs, 0));
        let columns = usize::from(obs.w2 / 2);
        let dry = (0..land.region.len()).filter(|&i| land.region[i].is_some() && i % 3 == 0);
        let at = |i: usize| {
            (
                (2 * (i % columns) + ((i / columns) & 1)) as u16,
                (i / columns) as u16,
            )
        };
        let (x, y) = site;
        let far = dry
            .map(at)
            .filter(|&t| t != site && t.0.abs_diff(x) + t.1.abs_diff(y) > 4);
        for (k, (x, y)) in far.enumerate() {
            obs.cities.push(CityView {
                index: 1000 + k,
                name: String::new(),
                owner: civ,
                x,
                y,
                size: 1,
                building: None,
                shield_box: None,
                output: None,
            });
        }
        obs
    };
    let obs = full(sees(&game), &bot);
    bot.plan(&obs);
    assert_eq!(
        bot.travellers.get(&settler),
        Some(&vec![]),
        "it stands on it"
    );
    assert_eq!(bot.crossing(&obs, settler), Some(2));
    let one = bot.shown(&obs, 0);
    assert_eq!(
        one.units
            .iter()
            .find(|u| u.index == settler)
            .unwrap()
            .moves_left,
        0
    );

    let beside = NEIGHBOURS.iter().find_map(|&(dx, dy)| {
        let at = ((site.0 as i32 + dx) as u16, (site.1 as i32 + dy) as u16);
        let i = obs.index(at.0.into(), at.1.into())?;
        obs.seen[i]
            .filter(|t| t.terrain != OCEAN_TERRAIN)
            .map(|_| at)
    });
    (game.world.units[settler].x, game.world.units[settler].y) = beside.unwrap();
    let obs = full(sees(&game), &bot);
    bot.plan(&obs);
    assert_eq!(bot.travellers.get(&settler), Some(&vec![site]));
    let order = bot.travel(&obs);
    assert_eq!(
        order,
        Some(Order::Move {
            unit: settler,
            to: site
        })
    );
    assert_eq!(bot.at_passage, Some(settler), "next it is asked about");
}

type Told = std::rc::Rc<std::cell::RefCell<Vec<(usize, Option<OrderResult>)>>>;

/// A player that gives one order a turn and keeps what it was told.
struct Teller(usize, Told, bool);

impl Player for Teller {
    fn act(&mut self, obs: &Observation) -> Order {
        self.1.borrow_mut().push((self.0, obs.last_result.clone()));
        self.2 = !self.2;
        match self.2 {
            true => Order::Move {
                unit: self.0,
                to: (3, 5),
            },
            false => Order::EndTurn,
        }
    }
    fn fresh(&self) -> Box<dyn Player> {
        Box::new(Teller(self.0, self.1.clone(), false))
    }
}

/// Each player gives its orders for its own map and hears the results of those alone.
#[test]
fn a_player_hears_only_of_its_own_orders() {
    let Some(game) = midgard() else { return };
    // The people below have somebody on the surface as well.
    let mut obs = game.world.observe(&game.rules, 4, None);
    let own = obs.units.iter().position(|u| u.owner == 4).unwrap();
    obs.units[own].y = split((0, obs.units[own].y)).1 .1;
    let told = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let players = (0..4).map(|m| Box::new(Teller(m, told.clone(), false)) as Box<dyn Player>);
    let kinds = vec![Kind::default(); game.rules.unit_names().len()];
    let mut bot = Worlds::with(4, players.collect(), kinds, vec![0; 4], false);
    let mut orders = Vec::new();
    obs.last_result = Some(OrderResult::Rejected("before"));
    loop {
        let order = bot.act(&obs);
        if order == Order::EndTurn {
            break;
        }
        orders.push(order);
        obs.last_result = Some(OrderResult::Rejected(["first", "second"][orders.len() - 1]));
    }
    let to = |map: usize| Order::Move {
        unit: map,
        to: place_on(map, (3, 5)),
    };
    assert!(
        orders == [to(0), to(2)] || orders == [to(2), to(0)],
        "{orders:?}"
    );
    let told = told.borrow();
    let heard: Vec<_> = told.iter().map(|t| t.1.clone()).collect();
    let said = |why| Some(OrderResult::Rejected(why));
    assert_eq!(heard, [None, said("first"), None, said("second")]);
}

/// Rules that change in the middle of a game reach the players of all maps, the ways between them included.
#[test]
fn the_players_learn_new_rules() {
    let Some(game) = midgard() else {
        return;
    };
    let mut shut = game.rules.clone();
    shut.sections.remove("MAP_TRANSPORT_RELATIONSHIPS");
    let player = |rules: &Rules| {
        let bot = super::super::second::BuiltIn2::new(rules, 3, 1)?;
        Ok(Box::new(bot) as Box<dyn Player>)
    };
    let mut bot = Worlds::new(&shut, 1, game.world.map.maps(), player).unwrap();
    let ways = |bot: &Worlds| -> usize {
        let kinds = bot.kinds.iter();
        kinds.map(|k| k.by_site.len() + k.by_itself.len()).sum()
    };
    assert_eq!(ways(&bot), 0);
    bot.closed.fill(0);
    bot.learn_rules(&game.rules);
    let whole = worlds(&game, 1);
    assert_eq!((ways(&bot), &bot.closed), (ways(&whole), &whole.closed));
    assert!(ways(&bot) > 0 && bot.closed.iter().any(|&c| c != 0));
}
