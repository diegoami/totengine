//! Bribing a unit in the open (#883): what the move routine asks when a Diplomat or Spy steps onto units of
//! another civ outside a city (`0x4a88c9`, call `0x54d115`), and the scenario trigger BRIBEUNIT (`0x574aeb`).
//!
//! Native-verified (`tools/bribe_check.py`, `docs/evidence/bribe-vectors.txt`, evidence §Bribing a unit):
//!
//! * **Who can be bribed.** A unit alone on its tile, whose type has no minimum bribe of -1 (`@UNITS_ADVANCED`
//!   field C), of a civ that is no Democracy (a person is told).
//! * **The price** is `(the owner's gold + 750) / (distance to its nearest Palace + 2) * the unit's cost`, 30,000
//!   when that is negative; halved but for Settlers (role 5); at least the type's minimum bribe. The distance is
//!   at most 16, and at most 10 when the **briber** is a Communism, which makes it dearer.
//! * **A computer civ** pays when it knows the Diplomat's advance and has twice the price. It buys no Caravans.
//!   Its unit AI also asks from afar, beside any land unit of its own ([`crate::native_ai`]).
//! * **A person** is shown the price, and may pay when the gold is there.
//! * **The unit** becomes the briber's at once: full movement, no orders, at home in the nearest city if that is
//!   the briber's, else nowhere. Damage and veterans stay. The briber's civ word `+0x1c` goes up by one.
//! * **Then the step goes on**, onto a tile that is now the briber's own. A unit not bribed ends it: the envoy
//!   loses its orders, no movement, and no treaty is broken (static, `0x54d5ed`).
//!
//! A person's Spy may sabotage the unit instead, in games with persistent damage (game flag `0x10`): the unit loses
//! half of the hit points it has left and the Spy runs its escape `0x4a46c6` ([`crate::steal`]); the step ends.

use tot_kit::Rules;

use crate::combat::GAME_FLAG_PERSISTENT_DAMAGE;
use crate::diplomat::{ROLE_DIPLOMAT, SPY_TYPE};
use crate::events::{Ctx, EventEngine};
use crate::player::{Order, OrderResult};
use crate::WorldState;

/// The type whose advance a computer civ must know (`0x5f4e43`).
const DIPLOMAT_TYPE: usize = 46;
const ROLE_SETTLERS: u8 = 5;
const ROLE_CARAVAN: u8 = 7;
const COMMUNISM: u8 = 3;
const DEMOCRACY: u8 = 6;

/// What the owner's side says to a bribe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Deal {
    /// More than one unit stands there: nothing is offered and nobody is told.
    NotAlone,
    /// Nor for a type that cannot be bribed.
    NotForSale,
    /// The owner is a Democracy (`@INCORRUPTIBLE`).
    Incorruptible,
    /// The price, and whether the briber's gold covers it (`@DESERT2`, else `@DESERT`).
    Price { gold: i32, affordable: bool },
}

/// What a person's envoy meets on a tile in the open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Parley {
    /// A unit on the tile, the only one unless the deal is [`Deal::NotAlone`].
    pub target: usize,
    pub deal: Deal,
    /// A Spy may sabotage the unit instead (`@SABOTAGEOPTIONS`).
    pub sabotage: bool,
}

impl WorldState {
    /// Whether the step of `unit` onto `to` goes to `0x4a88c9`: a land unit of role 6, units of
    /// another civ, no city (`0x54cf7c..0x54d115`).
    pub(crate) fn meets_in_the_open(&self, rules: &Rules, unit: usize, to: (u16, u16)) -> bool {
        let u = &self.units[unit];
        let t = usize::from(u.type_id);
        rules.unit_role(t) == Some(ROLE_DIPLOMAT)
            && rules.unit_domain(t).unwrap_or(0) == 0
            && self.city_on_tile(to.0, to.1).is_none()
            && self
                .units
                .iter()
                .any(|o| o.id != 0 && (o.x, o.y) == to && o.owner != u.owner)
    }

    /// The one unit on the tile `to`: a stack is neither bribed nor sabotaged.
    fn alone_at(&self, to: (u16, u16)) -> Option<usize> {
        let mut there = (0..self.units.len())
            .filter(|&k| self.units[k].id != 0 && (self.units[k].x, self.units[k].y) == to);
        there.next().filter(|_| there.next().is_none())
    }

    /// `0x4a7ed0..0x4a818f`: what the bribe of `target` costs `briber`.
    fn bribe_deal(&self, rules: &Rules, target: usize, briber: u8) -> Deal {
        let u = &self.units[target];
        let t = usize::from(u.type_id);
        let least = rules.unit_min_bribe(t);
        if least == -1 {
            return Deal::NotForSale;
        }
        let civ = |c: u8| usize::from(c & 7);
        if self.governments[civ(u.owner)] == DEMOCRACY {
            return Deal::Incorruptible;
        }
        let mut distance = self.palace_distance(u.owner, u.x, u.y);
        if self.governments[civ(briber)] == COMMUNISM {
            distance = distance.min(10);
        }
        let cost = i32::from(rules.unit_cost(t).unwrap_or(0) as u8 as i8);
        let mut gold =
            (self.treasury[civ(u.owner)].wrapping_add(750) / (distance + 2)).wrapping_mul(cost);
        if gold < 0 {
            gold = 30_000;
        }
        if rules.unit_role(t) != Some(ROLE_SETTLERS) {
            gold /= 2;
        }
        let gold = gold.max(least);
        Deal::Price {
            gold,
            affordable: self.treasury[civ(briber)] >= gold,
        }
    }

    /// What the own envoy `unit` of a person meets on `to`; `None` when its step there is an
    /// ordinary one.
    pub fn envoy_offer(&self, rules: &Rules, unit: usize, to: (u16, u16)) -> Option<Parley> {
        self.units.get(unit).filter(|u| u.id != 0)?;
        if !self.meets_in_the_open(rules, unit, to) {
            return None;
        }
        let Some(target) = self.alone_at(to) else {
            let there = |o: &crate::Unit| o.id != 0 && (o.x, o.y) == to;
            return Some(Parley {
                target: self.units.iter().position(there)?,
                deal: Deal::NotAlone,
                sabotage: false,
            });
        };
        Some(Parley {
            target,
            deal: self.bribe_deal(rules, target, self.units[unit].owner),
            sabotage: self.units[unit].type_id == SPY_TYPE
                && self.game_flags & GAME_FLAG_PERSISTENT_DAMAGE != 0,
        })
    }

    /// What a computer civ pays for the unit alone on `to`, if it does (`0x4a7fe0`, `0x4a8110`, `0x4a81ba`).
    fn computer_pays(&self, rules: &Rules, briber: u8, to: (u16, u16)) -> Option<(usize, i32)> {
        let target = self.alone_at(to)?;
        let Deal::Price { gold, .. } = self.bribe_deal(rules, target, briber) else {
            return None;
        };
        let raw = rules.unit_prereq_raw(DIPLOMAT_TYPE);
        let known =
            self.knows(rules, briber, raw) && (briber != 0 || matches!(raw, None | Some("nil")));
        let caravan =
            rules.unit_role(usize::from(self.units[target].type_id)) == Some(ROLE_CARAVAN);
        (known && !caravan && self.treasury[usize::from(briber & 7)] / 2 >= gold)
            .then_some((target, gold))
    }

    /// `0x4a8434..0x4a8591` and the events: `target` changes hands for `gold`.
    fn change_sides(
        &mut self,
        rules: &Rules,
        events: Option<&mut EventEngine>,
        target: usize,
        briber: u8,
        gold: i32,
    ) {
        let to = usize::from(briber & 7);
        let treasury = &mut self.treasury[to];
        *treasury = treasury.wrapping_sub(gold);
        let word = &mut self.ai_state.civ_word_1c[to];
        *word = word.wrapping_add(1);
        let u = &self.units[target];
        let (owner, type_id, at, damage) = (u.owner, usize::from(u.type_id), (u.x, u.y), u.damage);
        self.count_type(owner, type_id, false);
        self.count_type(briber, type_id, true);
        let home = self
            .nearest_city(at.0, at.1)
            .filter(|&(c, _)| (self.cities[c].owner & 0x0f) as u8 == briber);
        let moves_left = self.movement_allowance(rules, type_id, briber, damage);
        let u = &mut self.units[target];
        u.owner = briber;
        u.home = home.map_or(crate::NO_HOME, |(c, _)| c as u16);
        u.moves_left = moves_left;
        u.orders = crate::unit_orders::NONE;
        self.notice(target, owner);
        if let Some(i) = self.map.stored_index(at.0, at.1) {
            self.map.owner[i] = briber & 0x0f;
        }
        if let Some(events) = events {
            let names = self.event_civ_names();
            let ctx = Ctx {
                attacker: Some(names[to].clone()),
                defender: Some(names[usize::from(owner & 7)].clone()),
                unit_type: Some(type_id as i32),
                turn: Some(i32::from(self.turn)),
                ..Default::default()
            };
            self.fire_event(rules, events, "BRIBEUNIT", &ctx);
        }
        // `0x4a8804`.
        self.tell_scripts(crate::scripts::Hook::BribeUnit {
            unit: target,
            from: owner,
        });
    }

    /// A computer civ asks for the unit on `to` (`0x4a7eb3`): its envoy steps there, or its unit AI finds an
    /// attack hopeless (`0x51a00b`, `0x51a622`) and buys from afar. Whether it bribed.
    pub(crate) fn computer_bribes(
        &mut self,
        rules: &Rules,
        events: Option<&mut EventEngine>,
        briber: u8,
        to: (u16, u16),
    ) -> bool {
        let Some((target, gold)) = self.computer_pays(rules, briber, to) else {
            return false;
        };
        self.change_sides(rules, events, target, briber, gold);
        true
    }

    /// A person's answer at the tile `to` beside the envoy `unit`: pay for the unit there and
    /// step onto its tile, or have the Spy sabotage it.
    pub(crate) fn bribe_order(
        &mut self,
        rules: &Rules,
        mut events: Option<&mut EventEngine>,
        civ: u8,
        unit: usize,
        to: (u16, u16),
        sabotage: bool,
    ) -> OrderResult {
        let Some(u) = self.units.get(unit).filter(|u| u.id != 0 && u.owner == civ) else {
            return OrderResult::Rejected("not your unit");
        };
        if u.moves_left == 0 {
            return OrderResult::Rejected("no moves left");
        }
        if !self.adjacent((u.x, u.y), to) {
            return OrderResult::Rejected("not beside that unit");
        }
        let id = u.id;
        let Some(parley) = self.envoy_offer(rules, unit, to) else {
            return OrderResult::Rejected("no foreign unit there to bribe");
        };
        let target = parley.target;
        let type_id = self.units[target].type_id;
        if sabotage {
            if !parley.sabotage {
                return OrderResult::Rejected("this unit cannot sabotage units");
            }
            let hits = 10 * rules.unit_hits(usize::from(type_id)).unwrap_or(1) as i32;
            let left = (hits - i32::from(self.units[target].damage)).max(0);
            let hurt = &mut self.units[target].damage;
            *hurt = hurt.wrapping_add((left / 2) as u8);
            let mut rng = std::mem::replace(&mut self.combat_rng, crate::combat::CrtRand::new(0));
            let escape = self.spy_escape(rules, unit, 0, 0, &mut || rng.rand());
            self.combat_rng = rng;
            return OrderResult::UnitSabotaged {
                type_id,
                used_up: escape.lost,
            };
        }
        let gold = match parley.deal {
            Deal::NotAlone => {
                return OrderResult::Rejected("only a unit alone on its square can be bribed")
            }
            Deal::NotForSale => return OrderResult::Rejected("that unit cannot be bribed"),
            Deal::Incorruptible => {
                return OrderResult::Rejected("the units of a Democracy cannot be bribed")
            }
            Deal::Price {
                affordable: false, ..
            } => return OrderResult::Rejected("not enough gold for the bribe"),
            Deal::Price { gold, .. } => gold,
        };
        self.change_sides(rules, events.as_deref_mut(), target, civ, gold);
        // An event may have ended the game or taken the envoy.
        let moved = self.units[unit].id == id
            && self.apply_order(rules, events, civ, Order::Move { unit, to }) == OrderResult::Moved;
        OrderResult::Bribed {
            type_id,
            gold,
            moved,
        }
    }
}

#[cfg(test)]
mod tests;
