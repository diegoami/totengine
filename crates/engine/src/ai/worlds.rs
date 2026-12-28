//! `builtin-1` and `builtin-2` in a game on several maps ([`crate::several_maps`]): one player for each map, which sees
//! that map alone with plain places and the Rules with its table of terrains, and the way between them. They know
//! nothing of it, and play a game on one map as before.
//!
//! **How an army finds its way across.** Land that hangs together on a map is a *region*, as far as the civ knows it.
//! A region with a foreign city is where soldiers are wanted; after it comes what lies beyond a passage and was never
//! seen, then a region with an unknown edge. Where a passage leads to better than there is here, the map's player is
//! shown a foreign city on it that nobody holds: it gathers soldiers, buys them near it and marches there, and a soldier
//! who comes to stand on it crosses. A settler goes the same way from a region without a place for a city, step by step.
//!
//! A passage is a transporter on a known tile, or for a civ whose units cross by themselves a place where one of them
//! found the command open. The civ knows of them what a person sees ([`crate::player::Across`]).
//!
//! **Fliers.** A civ whose settlers fly has no land units at all; they leave aircraft standing. Its types without
//! a range are shown to the players as land units, and the open sea as poor land.
//!
//! All of it is ours; the original's AI has its own (`docs/tracks/fragments/plan-several-maps.md`, slice 6).

use super::{NEIGHBOURS, ROLE_SETTLE};
use crate::movement::OCEAN_TERRAIN;
use crate::player::{CityView, Observation, Order, OrderResult, Player};
use crate::several_maps::{map_of, place_on, split, GROUND_APART};
use std::collections::{HashMap, HashSet, VecDeque};
use tot_kit::Rules;

type Tile = (u16, u16);

/// The slots of the cities that are shown on passages.
const PASSAGE: usize = 1_000_000;
/// Turns a unit stays on a map before it goes back.
const STAY: i16 = 10;
/// Tiles between a new city and the next, as `builtin-1` founds them.
const APART: i32 = 3;
/// A row of the terrain table that no tile of today's games has: the sea to one who flies.
const OPEN_SEA: u8 = 15;

/// What a region is worth to soldiers.
const FOE: i32 = 30;
const UNSEEN: i32 = 20;
const EDGE: i32 = 10;

/// How a unit type crosses.
#[derive(Debug, Clone, Default)]
struct Kind {
    soldier: bool,
    settler: bool,
    /// The pairs of maps between which it may use a transporter, and those between which it goes by itself.
    by_site: Vec<(usize, usize)>,
    by_itself: Vec<(usize, usize)>,
}

impl Kind {
    fn goes(pairs: &[(usize, usize)], from: usize, to: usize) -> bool {
        pairs.contains(&(from, to)) || pairs.contains(&(to, from))
    }
}

/// The regions of a map: that of each tile, and what each has.
#[derive(Default)]
struct Land {
    region: Vec<Option<usize>>,
    foe: Vec<bool>,
    /// Unknown land or sea begins there.
    edge: Vec<bool>,
    /// There is a place for a city.
    room: Vec<bool>,
}

pub struct Worlds {
    civ: u8,
    players: Vec<Box<dyn Player>>,
    kinds: Vec<Kind>,
    /// The terrains of each map that nobody enters.
    closed: Vec<u16>,
    flies: bool,
    turn: i16,
    /// The maps whose players have not ended this turn, the next one first.
    left: Vec<usize>,
    /// The player who gave the last order.
    asked: Option<usize>,
    /// The passages worth taking on each map, and where they lead.
    passages: Vec<Vec<(Tile, usize)>>,
    /// Settlers on their way to another map, with the way still to go, last step first.
    travellers: HashMap<usize, Vec<Tile>>,
    /// The unit whose ways across are asked for now.
    at_passage: Option<usize>,
    /// The player's last order was not given on.
    refused: bool,
    /// Places with their map from which one who crosses by himself was let through, and the map beyond.
    open: HashSet<(Tile, usize)>,
    /// When a unit came to its map.
    came: HashMap<usize, i16>,
}

/// Whether the Rules join two of so many maps by a way that units take. Where only a scenario's scripts do (Warring
/// States), the seat keeps the bot itself.
pub(crate) fn joined(rules: &Rules, maps: usize) -> bool {
    let inside = |&(a, b): &(u8, u8)| a != b && usize::from(a.max(b)) < maps;
    rules.transport_relationships().iter().any(inside)
}

impl Worlds {
    /// `player` makes the player of one map from its Rules.
    pub fn new(
        rules: &Rules,
        civ: u8,
        maps: usize,
        player: impl Fn(&Rules) -> Result<Box<dyn Player>, String>,
    ) -> Result<Self, String> {
        let settles = |t: &usize| {
            rules.unit_role(*t) == Some(ROLE_SETTLE) && rules.unit_civ_mask(*t) >> civ & 1 != 0
        };
        let settlers: Vec<usize> = (0..rules.unit_names().len()).filter(settles).collect();
        let flies =
            !settlers.is_empty() && settlers.iter().all(|&t| rules.unit_domain(t) == Some(1));
        let players = (0..maps)
            .map(|map| player(&rules_of(rules, map, flies)))
            .collect::<Result<_, String>>()?;
        let (kinds, closed) = Self::tables(rules, maps, flies);
        Ok(Self::with(civ, players, kinds, closed, flies))
    }

    /// What the Rules say of the unit types and of the ground of each map.
    fn tables(rules: &Rules, maps: usize, flies: bool) -> (Vec<Kind>, Vec<u16>) {
        let types = 0..rules.unit_names().len();
        let links = rules.transport_relationships();
        let pairs = |field: u16| {
            let links = links.iter().enumerate().take(16);
            links
                .filter(|(i, _)| field >> i & 1 != 0)
                .map(|(_, &(a, b))| (usize::from(a), usize::from(b)))
                .collect::<Vec<_>>()
        };
        let kinds = types.map(|t| {
            let domain = rules.unit_domain(t).unwrap_or(0);
            let ashore = domain == 0 || flies && domain == 1 && rules.unit_range(t) == Some(0);
            let role = rules.unit_role(t).unwrap_or(0);
            Kind {
                soldier: ashore && role < ROLE_SETTLE && rules.unit_attack(t).unwrap_or(0) > 0,
                settler: ashore && role == ROLE_SETTLE,
                by_site: pairs(rules.unit_map_field(t, 4)),
                by_itself: pairs(rules.unit_map_field(t, 5)),
            }
        });
        let closed = (0..maps).map(|m| crate::terrain_work::closed_terrains(rules, m));
        (kinds.collect(), closed.collect())
    }

    fn with(
        civ: u8,
        players: Vec<Box<dyn Player>>,
        kinds: Vec<Kind>,
        closed: Vec<u16>,
        flies: bool,
    ) -> Self {
        Self {
            civ,
            passages: vec![Vec::new(); players.len()],
            players,
            kinds,
            closed,
            flies,
            turn: i16::MIN,
            left: Vec::new(),
            asked: None,
            travellers: HashMap::new(),
            at_passage: None,
            refused: false,
            open: HashSet::new(),
            came: HashMap::new(),
        }
    }

    /// The map as its player is shown it: closed ground is as the sea, and a traveller has no movement left.
    fn view(&self, obs: &Observation, map: usize) -> Observation {
        let mut one = obs.on_map(map);
        for tile in one.seen.iter_mut().flatten() {
            if self.closed[map] >> tile.terrain & 1 != 0 {
                tile.terrain = OCEAN_TERRAIN;
            } else if self.flies && tile.terrain == OCEAN_TERRAIN {
                tile.terrain = OPEN_SEA;
            }
        }
        one
    }

    /// The same with the travellers' orders out of the player's hands, and the passages as cities to be had.
    fn shown(&self, obs: &Observation, map: usize) -> Observation {
        let mut one = self.view(obs, map);
        for u in one.units.iter_mut() {
            if self.travellers.contains_key(&u.index) {
                u.moves_left = 0;
            }
        }
        for (i, &((x, y), _)) in self.passages[map].iter().enumerate() {
            one.cities.push(CityView {
                index: PASSAGE + i,
                name: String::new(),
                // The barbarians', whom nobody has a treaty with.
                owner: 0,
                x,
                y,
                size: 1,
                building: None,
                shield_box: None,
                output: None,
            });
        }
        one
    }

    fn land(one: &Observation) -> Land {
        let mut land = Land {
            region: vec![None; one.seen.len()],
            ..Land::default()
        };
        let place = |i: usize| {
            let columns = usize::from(one.w2 / 2);
            let y = i / columns;
            ((2 * (i % columns) + (y & 1)) as u16, y as u16)
        };
        let dry = |i: usize| one.seen[i].is_some_and(|t| t.terrain != OCEAN_TERRAIN);
        let near = |at: Tile, d: i32| {
            one.cities.iter().any(|c| {
                let (ax, ay, bx, by) = (at.0.into(), at.1.into(), c.x.into(), c.y.into());
                crate::placement::diamond_distance(one.w2.into(), one.wraps, ax, ay, bx, by) <= d
            })
        };
        for start in 0..one.seen.len() {
            if land.region[start].is_some() || !dry(start) {
                continue;
            }
            let region = land.foe.len();
            let (mut edge, mut room) = (false, false);
            land.region[start] = Some(region);
            let mut queue = vec![start];
            while let Some(i) = queue.pop() {
                let at = place(i);
                let open = one.seen[i].is_some_and(|t| t.terrain != OPEN_SEA);
                room = room || open && !near(at, APART);
                for step in NEIGHBOURS {
                    let to = one.beside(at, step);
                    let Some(k) = to.and_then(|t| one.index(t.0.into(), t.1.into())) else {
                        continue;
                    };
                    edge |= one.seen[k].is_none();
                    if land.region[k].is_none() && dry(k) {
                        land.region[k] = Some(region);
                        queue.push(k);
                    }
                }
            }
            land.foe.push(false);
            land.edge.push(edge);
            land.room.push(room);
        }
        for c in one.cities.iter().filter(|c| c.owner != one.civ) {
            let at = one.index(c.x.into(), c.y.into());
            if let Some(region) = at.and_then(|i| land.region[i]) {
                land.foe[region] = true;
            }
        }
        land
    }

    /// At the turn's start: the passages worth taking, and the settlers who take one.
    fn plan(&mut self, obs: &Observation) {
        let maps = self.players.len();
        let own = |o: u8| o == self.civ;
        let units = || obs.units.iter().filter(|u| own(u.owner));
        let here: HashSet<usize> = units().map(|u| u.index).collect();
        self.came.retain(|u, _| here.contains(u));
        let views: Vec<Observation> = (0..maps).map(|m| self.view(obs, m)).collect();
        let lands: Vec<Land> = views.iter().map(Self::land).collect();
        let region = |map: usize, at: Tile| {
            let i = views[map].index(at.0.into(), at.1.into())?;
            lands[map].region[i]
        };
        let seen = |map: usize, at: Tile| {
            let i = views[map].index(at.0.into(), at.1.into());
            i.is_some_and(|i| views[map].seen[i].is_some())
        };
        let across = obs.across.as_ref();
        // Where somebody who crosses by himself stands, he finds out whether he may.
        for u in units().filter(|u| u.moves_left > 0) {
            let open = across.and_then(|a| a.open.iter().find(|o| o.0 == u.index));
            for to in 0..maps {
                let kind = &self.kinds[usize::from(u.type_id)];
                if Kind::goes(&kind.by_itself, map_of(u.y), to) {
                    if open.is_some_and(|o| o.1.contains(&to)) {
                        self.open.insert(((u.x, u.y), to));
                    } else {
                        self.open.remove(&((u.x, u.y), to));
                    }
                }
            }
        }
        // Every passage the civ's units can take: from a map and a place to a map.
        let mut ways: Vec<(usize, Tile, usize, bool)> = Vec::new();
        for &(at, to) in across.iter().flat_map(|a| &a.sites) {
            let (map, at) = split(at);
            let takes = |u: &&crate::player::UnitView| {
                let kind = &self.kinds[usize::from(u.type_id)];
                map_of(u.y) == map && Kind::goes(&kind.by_site, map, to)
            };
            if to < maps && region(map, at).is_some() && units().any(|u| takes(&u)) {
                ways.push((map, at, to, true));
            }
        }
        for (map, land) in lands.iter().enumerate() {
            for to in (0..maps).filter(|&to| to != map) {
                let one = &views[map];
                let from = units().filter(|u| {
                    let kind = &self.kinds[usize::from(u.type_id)];
                    map_of(u.y) == map
                        && (kind.soldier || kind.settler)
                        && Kind::goes(&kind.by_itself, map, to)
                });
                // The nearest of the places found open, for each region where such a unit stands.
                let mut found: HashSet<usize> = HashSet::new();
                let mut starts: Vec<Tile> = from.map(|u| split((u.x, u.y)).1).collect();
                let home = |c: &&CityView| own(c.owner) && map_of(c.y) == map;
                // From the cities first, where armies gather.
                let homes = obs.cities.iter().filter(home).map(|c| split((c.x, c.y)).1);
                starts.splice(0..0, homes);
                for start in starts {
                    // Once for each region: its land hangs together.
                    if !region(map, start).is_some_and(|r| found.insert(r)) {
                        continue;
                    }
                    let may = |at: Tile| self.open.contains(&(place_on(map, at), to));
                    let way = walk(one, land, start, may);
                    if let Some(at) = way.map(|w| w.first().copied().unwrap_or(start)) {
                        ways.push((map, at, to, false));
                    }
                }
            }
        }
        let worth = |map: usize, r: Option<usize>, at: Tile| match r {
            Some(r) if lands[map].foe[r] => FOE,
            Some(r) if lands[map].edge[r] => EDGE,
            Some(_) => 0,
            None if seen(map, at) => 0,
            None => UNSEEN,
        };
        // Whether soldiers of the civ who are on that map can take the way.
        let marches = |map: usize, to: usize, site: bool| {
            units().any(|u| {
                let kind = &self.kinds[usize::from(u.type_id)];
                let pairs = if site { &kind.by_site } else { &kind.by_itself };
                kind.soldier && map_of(u.y) == map && Kind::goes(pairs, map, to)
            })
        };
        let marched: Vec<_> = ways.iter().filter(|w| marches(w.0, w.2, w.3)).collect();
        // What can be reached through passages counts almost as much as what is here.
        let mut value: HashMap<(usize, usize), i32> = HashMap::new();
        for _ in 0..maps {
            for &&(map, at, to, _) in &marched {
                let (Some(near), far) = (region(map, at), region(to, at)) else {
                    continue;
                };
                let own = worth(map, Some(near), at);
                let there = far.and_then(|r| value.get(&(to, r)).copied());
                let there = there.unwrap_or_else(|| worth(to, far, at)) - 1;
                let v = value.entry((map, near)).or_insert(own);
                *v = (*v).max(there);
            }
        }
        for list in &mut self.passages {
            list.clear();
        }
        for &(map, at, to, _) in marched {
            let near = region(map, at).expect("a way begins ashore");
            let far = region(to, at);
            let there = far.and_then(|r| value.get(&(to, r)).copied());
            let there = there.unwrap_or_else(|| worth(to, far, at)) - 1;
            let list = &mut self.passages[map];
            // It is the best there is from here, and better than what is here.
            if value.get(&(map, near)) == Some(&there)
                && !one_of(&views[map], at)
                && !list.iter().any(|p| p.0 == at)
            {
                list.push((at, to));
            }
        }
        // Settlers without a place for a city.
        self.travellers.clear();
        for u in units().filter(|u| self.kinds[usize::from(u.type_id)].settler) {
            let ((map, at), kind) = (split((u.x, u.y)), &self.kinds[usize::from(u.type_id)]);
            let Some(r) = region(map, at) else { continue };
            if u.moves_left == 0 || lands[map].room[r] || lands[map].edge[r] {
                continue;
            }
            let goes = |&&(m, p, to, site): &&(usize, Tile, usize, bool)| {
                let pairs = if site { &kind.by_site } else { &kind.by_itself };
                let far = region(to, p);
                m == map
                    && region(m, p) == Some(r)
                    && Kind::goes(pairs, m, to)
                    && far.map_or(!seen(to, p), |r| lands[to].room[r] || lands[to].edge[r])
            };
            let goals: HashSet<Tile> = ways.iter().filter(goes).map(|w| w.1).collect();
            let way = walk(&views[map], &lands[map], at, |t| goals.contains(&t));
            if let Some(way) = way {
                self.travellers.insert(u.index, way);
            }
        }
    }

    /// Where the unit goes from the place it stands on, if it stands on a passage and may.
    fn crossing(&self, obs: &Observation, unit: usize) -> Option<usize> {
        let u = obs.units.iter().find(|u| u.index == unit)?;
        let open = &obs.across.as_ref()?.open;
        let open = &open.iter().find(|o| o.0 == unit)?.1;
        let (map, at) = split((u.x, u.y));
        let stays = |since: &i16| obs.turn - since < STAY;
        if self.came.get(&unit).is_some_and(stays) {
            return None;
        }
        if self.travellers.get(&unit).is_some_and(Vec::is_empty) {
            return open.first().copied();
        }
        let kind = &self.kinds[usize::from(u.type_id)];
        let passage = self.passages[map].iter().find(|p| p.0 == at)?;
        (kind.soldier && open.contains(&passage.1)).then_some(passage.1)
    }
}

/// Whether a known city stands there.
fn one_of(one: &Observation, at: Tile) -> bool {
    one.cities.iter().any(|c| (c.x, c.y) == at)
}

/// The shortest way over the region's land from `start` to a tile that will do, its last step first.
fn walk(
    one: &Observation,
    land: &Land,
    start: Tile,
    will_do: impl Fn(Tile) -> bool,
) -> Option<Vec<Tile>> {
    let at = |t: Tile| one.index(t.0.into(), t.1.into());
    let units = one.units.iter().filter(|u| u.owner != one.civ);
    let cities = one.cities.iter().filter(|c| c.owner != one.civ);
    let taken: HashSet<Tile> = (units.map(|u| (u.x, u.y)))
        .chain(cities.map(|c| (c.x, c.y)))
        .collect();
    let mut from: HashMap<Tile, Tile> = HashMap::from([(start, start)]);
    let mut queue = VecDeque::from([start]);
    while let Some(tile) = queue.pop_front() {
        if will_do(tile) {
            let mut way = Vec::new();
            let mut last = tile;
            while last != start {
                way.push(last);
                last = from[&last];
            }
            return Some(way);
        }
        for step in NEIGHBOURS {
            let Some(to) = one.beside(tile, step) else {
                continue;
            };
            let ashore = at(to).is_some_and(|i| land.region[i].is_some());
            if ashore && !from.contains_key(&to) && !taken.contains(&to) {
                from.insert(to, tile);
                queue.push_back(to);
            }
        }
    }
    None
}

/// The Rules as the player of one map reads them: that map's terrains stand where the first map's do.
fn rules_of(rules: &Rules, map: usize, flies: bool) -> Rules {
    let mut here = rules.clone();
    // No city of this map builds what field B bars from it.
    if let Some(fields) = here.sections.get_mut("UNITS_ADVANCED") {
        for (t, row) in fields.rows.iter_mut().enumerate() {
            if let Some(civs) = row
                .first_mut()
                .filter(|_| rules.unit_map_field(t, 1) >> map & 1 != 0)
            {
                *civs = "0".into();
            }
        }
    }
    if let Some(terrain) = here.sections.get_mut("TERRAIN") {
        let rows = terrain.rows.iter().skip(GROUND_APART * map);
        terrain.rows = rows.take(GROUND_APART).cloned().collect();
        while terrain.rows.last().is_some_and(Vec::is_empty) {
            terrain.rows.pop();
        }
        if let Some(sea) = terrain
            .rows
            .get_mut(usize::from(OPEN_SEA))
            .filter(|_| flies)
        {
            *sea = ["Open sea", "1", "2", "0", "0", "0"]
                .map(String::from)
                .into();
        }
    }
    if flies {
        let hovers: Vec<usize> = (0..rules.unit_names().len())
            .filter(|&t| rules.unit_domain(t) == Some(1) && rules.unit_range(t) == Some(0))
            .collect();
        if let Some(units) = here.sections.get_mut("UNITS") {
            for t in hovers {
                if let Some(domain) = units.rows.get_mut(t).and_then(|r| r.get_mut(2)) {
                    *domain = "0".into();
                }
            }
        }
    }
    here
}

impl Player for Worlds {
    fn learn_rules(&mut self, rules: &Rules) {
        (self.kinds, self.closed) = Self::tables(rules, self.players.len(), self.flies);
        for (map, player) in self.players.iter_mut().enumerate() {
            player.learn_rules(&rules_of(rules, map, self.flies));
        }
    }

    fn fresh(&self) -> Box<dyn Player> {
        let players = self.players.iter().map(|p| p.fresh()).collect();
        let (kinds, closed) = (self.kinds.clone(), self.closed.clone());
        Box::new(Self::with(self.civ, players, kinds, closed, self.flies))
    }

    fn reads_economy(&self, turn: i16) -> bool {
        turn != self.turn
            || self
                .left
                .iter()
                .any(|&m| self.players[m].reads_economy(turn))
    }

    fn looks_closer(&self) -> bool {
        self.players.iter().any(|p| p.looks_closer())
    }

    fn looks_across(&self, turn: i16, unit: usize) -> bool {
        turn != self.turn || self.at_passage == Some(unit)
    }

    fn action_cap(&self) -> usize {
        self.players.iter().map(|p| p.action_cap()).sum()
    }

    fn act(&mut self, obs: &Observation) -> Order {
        let mut waiting: Vec<usize> = self.at_passage.take().into_iter().collect();
        if self.turn != obs.turn {
            self.turn = obs.turn;
            self.asked = None;
            self.plan(obs);
            let lives = |m: usize| {
                (obs.units.iter()).any(|u| u.owner == self.civ && map_of(u.y) == m)
                    || (obs.cities.iter()).any(|c| c.owner == self.civ && map_of(c.y) == m)
            };
            let maps = self.players.len();
            // Another map comes first each turn, for the gold is spent in that order.
            let first = obs.turn.unsigned_abs() as usize % maps;
            self.left = (0..maps)
                .map(|m| (first + m) % maps)
                .filter(|&m| lives(m))
                .collect();
            let own = obs.units.iter().filter(|u| u.owner == self.civ);
            waiting = own.map(|u| u.index).collect();
        }
        for unit in waiting {
            if let Some(map) = self.crossing(obs, unit) {
                self.asked = None;
                self.travellers.remove(&unit);
                self.came.insert(unit, obs.turn);
                // The next who stands there is asked for at the next order.
                self.at_passage = self.next_at_passage(obs, unit);
                return Order::Cross { unit, map };
            }
        }
        if let Some(order) = self.travel(obs) {
            self.asked = None;
            return order;
        }
        while let Some(&map) = self.left.first() {
            let mut one = self.shown(obs, map);
            if self.refused {
                one.last_result = Some(OrderResult::Rejected("it cannot dig in over the sea"));
            } else if self.asked != Some(map) {
                one.last_result = None;
            }
            self.refused = false;
            self.asked = Some(map);
            let mut order = self.players[map].act(&one);
            match order {
                Order::EndTurn => {
                    self.left.remove(0);
                    self.asked = None;
                    continue;
                }
                // One who flies is shown the sea as land; there he only hovers.
                Order::Fortify { unit } if self.hovers(obs, unit) => {
                    self.refused = true;
                    continue;
                }
                Order::OccupyCity { unit, city } if city >= PASSAGE => {
                    let to = self.passages[map][city - PASSAGE].0;
                    self.at_passage = Some(unit);
                    order = Order::Move { unit, to };
                }
                _ => {}
            }
            if let Some(to) = order.place_mut() {
                *to = place_on(map, *to);
            }
            return order;
        }
        Order::EndTurn
    }
}

impl Worlds {
    fn hovers(&self, obs: &Observation, unit: usize) -> bool {
        let at = obs.units.iter().find(|u| u.index == unit);
        let at = at.and_then(|u| obs.index(u.x.into(), u.y.into()));
        self.flies && at.is_some_and(|i| obs.seen[i].is_some_and(|t| t.terrain == OCEAN_TERRAIN))
    }

    /// Another unit on a passage besides `unit`.
    fn next_at_passage(&self, obs: &Observation, unit: usize) -> Option<usize> {
        let next = obs.units.iter().find(|u| {
            let (map, at) = split((u.x, u.y));
            u.owner == self.civ
                && u.index != unit
                && u.moves_left > 0
                && !self.came.contains_key(&u.index)
                && self.passages[map].iter().any(|p| p.0 == at)
        });
        next.map(|u| u.index)
    }

    /// The next step of a settler on the way to a passage.
    fn travel(&mut self, obs: &Observation) -> Option<Order> {
        let units = obs.units.iter().filter(|u| u.owner == self.civ);
        for u in units {
            let Some(way) = self.travellers.get_mut(&u.index) else {
                continue;
            };
            let (map, at) = split((u.x, u.y));
            if u.moves_left == 0 || way.is_empty() {
                continue;
            }
            let to = *way.last().expect("not empty");
            let near = NEIGHBOURS.iter().any(|&(dx, dy)| {
                let x = i32::from(at.0) + dx;
                let x = if obs.wraps {
                    x.rem_euclid(obs.w2.into())
                } else {
                    x
                };
                (x, i32::from(at.1) + dy) == (to.0.into(), to.1.into())
            });
            // After a step that was refused it still stands before that one, and waits for the next turn.
            if !near {
                way.clear();
                continue;
            }
            way.pop();
            if way.is_empty() {
                self.at_passage = Some(u.index);
            }
            let to = place_on(map, to);
            return Some(Order::Move { unit: u.index, to });
        }
        None
    }
}

#[cfg(test)]
mod tests;
