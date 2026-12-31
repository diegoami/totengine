//! The barbarians' aircraft (`0x50b725`) and warships without a hold (`0x50c6d0`), called by their unit AI
//! ([`super`]). Evidence: `tools/barbarian_prowl_check.py`.
//!
//! * A **missile** flies at the enemy worth most within its range; without one it goes home.
//! * An **aircraft** that must turn back goes home. A fighter or a helicopter hunts an enemy within five steps that it can
//!   beat, if it can come home after; else it flies home, rests there, or roams where there is no city at all. A bomber
//!   makes for the city worth most within its moves.
//! * A **warship** hunts an enemy within five steps that it can beat, at sea or on the shore of its sea.
//!
//! Whoever finds nothing goes on with the common routine, as the original does.
use super::{Oracle, Visit, ORDERS_GOTO, ORDERS_NONE};
use crate::movement::NEIGHBOURS;

const MISSILE: u32 = 0x1000;
/// The roles of a fighter and of a warship.
const FIGHTER: u8 = 3;
pub(super) const WARSHIP: u8 = 2;
/// An attack that no aircraft of this kind bombs with: a nuclear one.
const NUCLEAR: i32 = 0x63;
/// As far as it hunts.
const HUNT: i32 = 5;
/// No city, or no enemy yet.
const FAR: i32 = 9999;
/// The orders of a unit that rests in its city (`0x50c24a`).
const ORDERS_REST: u8 = 8;

impl Visit<'_> {
    fn rand(ask: &mut dyn Oracle) -> i32 {
        ask.draw(0, i32::from(i16::MAX))
    }

    /// `0x566c40`: half the distance in x and y together.
    fn half(&self, to: (i32, i32)) -> i32 {
        (self.w.x_distance(self.at.0, to.0) + (self.at.1 - to.1).abs()) >> 1
    }

    /// The type's bytes as the original has them: range, hit points in tens, firepower, price, hold.
    fn stat(&self, t: u8, which: fn(&tot_kit::Rules, usize) -> Option<u32>) -> i32 {
        i32::from(which(self.rules, usize::from(t)).unwrap_or(0) as u8 as i8)
    }

    fn enemies(&self) -> impl Iterator<Item = (usize, &crate::Unit, (i32, i32))> {
        let ours = self.civ;
        let units = self.w.units.iter().enumerate();
        let foes = units.filter(move |(_, u)| u.id != 0 && u.owner != ours);
        foes.map(|(slot, u)| (slot, u, (i32::from(u.x), i32::from(u.y))))
    }

    /// The tiles beside another, over the seam of a round world.
    fn beside(&self, at: (i32, i32)) -> impl Iterator<Item = (i32, i32)> + '_ {
        let to = move |&(dx, dy): &(i32, i32)| (self.w.wrap_x(at.0 + dx), at.1 + dy);
        NEIGHBOURS
            .iter()
            .map(to)
            .filter(|t| self.w.on_map(t.0, t.1))
    }

    /// `0x57054f`: barbarians stand on the tile.
    fn ours_on(&self, at: (i32, i32)) -> bool {
        self.w.head_of(at).is_some_and(|u| u.owner == self.civ)
    }

    fn whole(&self, u: &crate::Unit) -> i32 {
        let t = usize::from(u.type_id);
        self.w.movement_allowance(self.rules, t, u.owner, u.damage) as i32
    }

    fn flies_home(&mut self) {
        self.plan.end = super::End::Home;
    }

    /// `0x50b725`. False: it goes on with the common routine.
    pub(super) fn fly(&mut self, ask: &mut dyn Oracle) -> bool {
        let me = &self.w.units[self.unit];
        let (parts, whole) = (self.w.movement_parts(self.rules) as i32, self.whole(me));
        let left = me.moves_left as i32;
        let flags = self.rules.unit_flags(usize::from(me.type_id)).unwrap_or(0);
        if flags & MISSILE != 0 {
            self.launch(whole / parts, ask);
            return true;
        }
        let range = self.stat(me.type_id, |r, t| r.unit_range(t));
        let aloft = i32::from(me.work as i8);
        let moves = match range {
            0 => 2 * whole,
            _ => (range - aloft - 1) * whole + left,
        } / parts;
        let own = (0..self.w.cities.len())
            .filter(|&c| self.w.cities[c].city_id != 0 && self.w.cities[c].map_id == 0)
            .filter(|&c| self.owner(c) == self.civ)
            .map(|c| self.half(self.place(c)));
        let home = own.min().unwrap_or(FAR).min(FAR);
        let turns_back = match range {
            1 => self.plan.orders != ORDERS_GOTO && whole >> 1 >= left && moves == home,
            2 => range / 2 <= aloft && moves >= home,
            _ => false,
        };
        if turns_back {
            self.flies_home();
            return true;
        }
        if self.kind.role == FIGHTER || self.kind.role == 0 && range == 0 {
            if let Some((prey, distance)) = self.prey(|_, _| true) {
                let returns = moves - distance >= home && distance == 1;
                let goes = match range {
                    0 => true,
                    _ => (distance <= moves || moves < home) && (returns || moves < home),
                };
                if goes {
                    self.go_to(prey, ORDERS_GOTO);
                    return true;
                }
            }
            // `0x42fffc` for the barbarians' own cities.
            match self.w.unit_ai_nearest_city(self.at, Some(self.civ)) {
                (None, _) => self.roam(ask),
                (_, 0) => {
                    self.plan.memory.last = -1;
                    self.plan.orders = ORDERS_REST;
                    self.plan.spent = true;
                }
                _ => self.flies_home(),
            }
            return true;
        }
        if self.kind.role != 0 || self.kind.attack >= NUCLEAR || self.plan.orders == ORDERS_GOTO {
            return false;
        }
        match self.target(left / parts) {
            Some(city) => {
                self.go_to(self.place(city), ORDERS_GOTO);
                true
            }
            None => false,
        }
    }

    /// `0x50b7ee..0x50bb65`: the missile's target, or home.
    fn launch(&mut self, reach: i32, ask: &mut dyn Oracle) {
        let mut best = (-1, None);
        let luck = 6 - i32::from(self.w.difficulty);
        for (slot, u, at) in self.enemies() {
            if !self.w.on_map(at.0, at.1) || reach < self.half(at) {
                continue;
            }
            let price = self.stat(u.type_id, |r, t| r.unit_cost(t));
            let (mut worth, bits) = (price, self.bits(at));
            let holder = self.w.map.owner[self.w.index(at.0, at.1).unwrap()];
            let company = self.w.stack_at(at).count();
            if bits & 0xC2 == 2 && holder != 0 && holder != 15 {
                if company == 1 {
                    worth *= 2;
                }
                if self.beside(at).any(|t| self.ours_on(t)) {
                    worth *= 2;
                }
            } else if bits & 0x42 == 0x42 && holder == 0 {
                let all = self.w.stack_at(at);
                worth = all
                    .map(|(_, u)| self.stat(u.type_id, |r, t| r.unit_cost(t)))
                    .sum();
            }
            if self.w.is_ocean_tile(at.0, at.1) {
                worth *= 2;
            }
            if bits & 0x42 == 0x40 {
                worth *= 2;
            }
            worth += self.stat(u.type_id, |r, t| r.unit_hold(t));
            let draw = if luck > 1 { Self::rand(ask) % luck } else { 0 };
            worth += (price * draw) >> 1;
            if worth >= best.0 {
                best = (worth, Some((slot, at)));
            }
        }
        match best.1 {
            Some((_, at)) => self.go_to(at, ORDERS_GOTO),
            None => self.flies_home(),
        }
    }

    /// The nearest enemy within five steps that the unit can beat, and how far it is: a person's before others, one alone
    /// before one in company; the last of equals (`0x50be5a..0x50c13d`, `0x50c768..0x50cb1e`).
    fn prey(&self, may: impl Fn(&crate::Unit, (i32, i32)) -> bool) -> Option<((i32, i32), i32)> {
        let force = |u: &crate::Unit, strength: i32| {
            let hits = 10 * self.stat(u.type_id, |r, t| r.unit_hits(t));
            let fire = self.stat(u.type_id, |r, t| r.unit_firepower(t));
            strength * hits * fire * if u.veteran { 3 } else { 2 }
        };
        let me = &self.w.units[self.unit];
        let attack = force(me, self.kind.attack);
        let air = |t: u8| self.rules.unit_domain(usize::from(t)) == Some(1);
        let mut best = (FAR, None);
        for (_, u, at) in self.enemies() {
            let distance = self.half(at);
            if !may(u, at) || distance > HUNT {
                continue;
            }
            let alone = self.w.stack_at(at).count() == 1;
            if !air(u.type_id) || self.kind.domain != 1 {
                let mut defence = force(u, self.stat(u.type_id, |r, t| r.unit_defense(t)));
                if alone && self.stat(u.type_id, |r, t| r.unit_hold(t)) != 0 {
                    defence *= 2;
                }
                let ground = self.w.map.ground(self.w.index(at.0, at.1).unwrap());
                let cover = self.rules.terrain_defense(ground).unwrap_or(2) as i32;
                if 2 * attack < 3 * ((defence * cover) >> 1) {
                    continue;
                }
            }
            let mut score = distance;
            if !self.human(u.owner) {
                score *= 2;
            }
            score -= i32::from(self.stat(u.type_id, |r, t| r.unit_range(t)) != 0);
            score -= i32::from(alone);
            if score <= best.0 {
                best = (score, Some((at, distance)));
            }
        }
        best.1
    }

    /// `0x50c28f..0x50c328`: nowhere is a city; it keeps its direction, more or less.
    fn roam(&mut self, ask: &mut dyn Oracle) {
        if self.plan.orders != ORDERS_NONE {
            return;
        }
        let last = i32::from(self.plan.memory.last);
        let mut k = last;
        if last < 0 || Self::rand(ask) & 3 == 0 {
            k = (last + Self::rand(ask) % 5 - 2) & 7;
        }
        let (dx, dy) = NEIGHBOURS[k as usize];
        self.go_to((self.at.0 + dx, self.at.1 + dy), ORDERS_GOTO);
    }

    /// `0x50c3a4..0x50c63a`: the bomber's city, by its size, its garrison, and what is near it.
    fn target(&self, reach: i32) -> Option<usize> {
        let mut best = (-FAR, None);
        for c in 0..self.w.cities.len() {
            let city = &self.w.cities[c];
            let at = self.place(c);
            if city.city_id == 0 || city.map_id != 0 || self.owner(c) == self.civ {
                continue;
            }
            let garrison = self.w.stack_at(at).count() as i32;
            if self.half(at) > reach || garrison == 0 {
                continue;
            }
            let mut worth = 10 * i32::from(city.size as i8) - 25 * garrison;
            if self.landmass(at) == self.landmass(self.at) {
                worth += 40;
            }
            worth += 60 * self.beside(at).filter(|&t| self.ours_on(t)).count() as i32;
            if worth >= best.0 {
                best = (worth, Some(c));
            }
        }
        best.1
    }

    /// `0x50c6d0`. False: it goes on with the common routine.
    pub(super) fn hunt(&mut self) -> bool {
        let sea = self.landmass(self.at);
        let on_our_sea = |u: &crate::Unit, at: (i32, i32)| {
            self.rules.unit_domain(usize::from(u.type_id)) != Some(1)
                && (self.landmass(at) == sea || self.beside(at).any(|t| self.landmass(t) == sea))
        };
        match self.prey(on_our_sea) {
            Some((at, _)) => {
                self.go_to(at, ORDERS_GOTO);
                true
            }
            None => false,
        }
    }
}
