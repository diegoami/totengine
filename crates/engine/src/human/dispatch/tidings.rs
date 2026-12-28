//! What the computer civs' moves come to besides battles, for the person to hear of ([`super`]): it follows from
//! the world before a move and after it.
//!
//! Who is told, in the original (static, the routines' own conditions; a game of one person at one machine):
//!
//! * a person's own loss: the person;
//! * wonders and capitals, a civ's end, a civil war: everybody;
//! * treaties, wars and conquests between two others: who has an embassy with one of them, Marco Polo's or the United
//!   Nations ([`Before::hears`]).
//!
//! Where it tells nobody and the person has lost something nevertheless, as by pillage, we tell.

use super::{Dispatch, PactNews, Side, Work};
use crate::WorldState;
use tot_kit::Rules;

const PEACE: u32 = 4;
const ALLIANCE: u32 = 8;
const EMBASSY: u32 = 0x80;
const WAR: u32 = 0x2000;
/// Items of a city's production: `-FIRST_WONDER` is the first wonder.
const FIRST_WONDER: i8 = 40;
const PALACE: usize = 1;
const PARTISANS: u8 = 9;
const ROLE_DIPLOMAT: u8 = 6;
/// Marco Polo's Embassy and the United Nations (`0x444a61`).
const EMBASSIES_EVERYWHERE: [usize; 2] = [9, 24];
/// Irrigation and mine, and the fortress.
const WORKS: u8 = 0x4c;

struct City {
    id: u32,
    owner: u8,
    item: i8,
    palace: bool,
    name: String,
    partners: Vec<i16>,
    at: (u16, u16),
}

/// Which wonders of which civ the person has been told about: bit 0 begun, bit 1 given up (`0x5e6e90`).
pub(super) type Rumours = [[u8; 28]; 8];

/// The world before a move, as far as it is told of.
pub(super) struct Before {
    cities: Vec<Option<City>>,
    words: [[u32; 8]; 8],
    wonders: [i16; 28],
    techs: Vec<[u8; 13]>,
    alive: [bool; 8],
    restarts: [u8; 8],
    /// The person's envoys, by slot and `id`, and where they stood.
    envoys: Vec<(usize, u32, (u16, u16))>,
    partisans: Vec<u32>,
    /// Works, road and railroad on the tiles about the person's cities.
    works: Vec<(usize, (u16, u16), u8)>,
}

fn works(world: &WorldState, tile: usize) -> u8 {
    world.map.improvements[tile] & WORKS
        | u8::from(world.map.road[tile])
        | u8::from(world.map.rail[tile]) << 1
}

impl Before {
    pub(super) fn new(game: &crate::player::Game, human: u8) -> Self {
        let world = &game.world;
        let own = |u: &&crate::Unit| u.id != 0 && u.owner == human;
        let cities = world.cities.iter().map(|c| {
            (c.city_id != 0).then(|| City {
                id: c.city_id,
                owner: (c.owner & 15) as u8,
                item: c.building,
                palace: c.has_building(PALACE),
                name: c.name.clone(),
                partners: c.route_partners[..c.route_count.clamp(0, 3) as usize].to_vec(),
                at: (c.x, c.y),
            })
        });
        let cities: Vec<Option<City>> = cities.collect();
        let mut around: Vec<(usize, (u16, u16), u8)> = Vec::new();
        for city in cities.iter().flatten().filter(|c| c.owner == human) {
            for (dx, dy) in crate::yields::RADIUS_DX
                .into_iter()
                .zip(crate::yields::RADIUS_DY)
                .take(21)
            {
                let at = world.offset_tile(city.at.0, city.at.1, dx, dy);
                if let Some((at, i)) =
                    at.and_then(|(x, y)| Some(((x, y), world.map.stored_index(x, y)?)))
                {
                    let here = works(world, i);
                    if here != 0 {
                        around.push((i, at, here));
                    }
                }
            }
        }
        around.sort_unstable();
        around.dedup();
        Before {
            cities,
            words: world.diplomacy,
            wonders: world.wonders,
            techs: world.techs.to_vec(),
            alive: std::array::from_fn(|c| world.civ_alive(c as u8)),
            restarts: std::array::from_fn(|c| game.restarts(c as u8)),
            envoys: (world.units.iter().enumerate())
                .filter(|(_, u)| own(u))
                .filter(|(_, u)| {
                    game.rules.unit_role(usize::from(u.type_id)) == Some(ROLE_DIPLOMAT)
                })
                .map(|(i, u)| (i, u.id, (u.x, u.y)))
                .collect(),
            partisans: (world.units.iter())
                .filter(own)
                .filter(|u| u.type_id == PARTISANS)
                .map(|u| u.id)
                .collect(),
            works: around,
        }
    }

    pub(super) fn word(&self, a: u8, b: u8) -> u32 {
        self.words[usize::from(a & 7)][usize::from(b & 7)]
    }

    fn city(&self, slot: usize) -> Option<&City> {
        self.cities.get(slot)?.as_ref()
    }

    /// The city of the slot now, if it is the one of before.
    fn now<'w>(&self, world: &'w WorldState, slot: usize) -> Option<&'w crate::City> {
        let id = self.city(slot)?.id;
        world.cities.get(slot).filter(|c| c.city_id == id)
    }

    /// Whether the person hears of what `a` and `b` do with each other.
    fn hears(world: &WorldState, rules: &Rules, human: u8, a: u8, b: u8) -> bool {
        let word = |other: u8| world.diplomacy[usize::from(human)][usize::from(other & 7)];
        (word(a) | word(b)) & EMBASSY != 0
            || (EMBASSIES_EVERYWHERE.iter()).any(|&w| world.has_active_wonder(rules, human, w))
    }

    /// The wonders that go to `civ` with the person's city.
    pub(super) fn wonders_of(&self, slot: usize, civ: u8) -> Vec<Dispatch> {
        let held = (0..self.wonders.len()).filter(|&w| self.wonders[w] == slot as i16);
        held.map(|w| Dispatch::WonderLost {
            civ,
            wonder: w as u8,
        })
        .collect()
    }

    /// What follows on the loss of a person's city: an advance the conqueror takes, and those who fight on.
    pub(super) fn after_the_fall(
        &self,
        world: &WorldState,
        human: u8,
        civ: u8,
        taken: &[(u16, u16)],
    ) -> Vec<Dispatch> {
        let (c, h) = (usize::from(civ), usize::from(human));
        let known = |t: &[u8; 13], a: usize| t[a / 8] >> (a % 8) & 1 != 0;
        let mut out: Vec<Dispatch> = (0..100)
            .filter(|&a| known(&world.techs[c], a) && !known(&self.techs[c], a))
            .filter(|&a| known(&world.techs[h], a))
            .map(|a| Dispatch::AdvanceTaken {
                civ,
                advance: a as u8,
            })
            .collect();
        let raised = world.units.iter().any(|u| {
            u.id != 0
                && u.owner == human
                && u.type_id == PARTISANS
                && !self.partisans.contains(&u.id)
        });
        let mut cities = self.cities.iter().flatten();
        if let Some(city) = cities.find(|c| raised && taken.contains(&c.at)) {
            out.push(Dispatch::Partisans {
                city: city.name.clone(),
            });
        }
        out
    }

    /// The person's envoys that are somewhere else without the person's doing.
    pub(super) fn envoys_sent_home(&self, world: &WorldState, human: u8, civ: u8) -> Vec<Dispatch> {
        let gone = self.envoys.iter().filter_map(|&(slot, id, at)| {
            let u = world
                .units
                .get(slot)
                .filter(|u| u.id == id && u.owner == human)?;
            ((u.x, u.y) != at).then_some(Dispatch::EnvoyExpelled {
                civ,
                kind: u.type_id,
                at,
            })
        });
        gone.collect()
    }

    /// Works about the person's cities that are gone where a unit of `civ` stands.
    pub(super) fn pillaged(&self, world: &WorldState, civ: u8) -> Vec<Dispatch> {
        let lost = self.works.iter().filter(|&&(i, at, before)| {
            before & !works(world, i) != 0
                && world.map.improvements[i] & 2 == 0
                && (world.units.iter()).any(|u| u.id != 0 && u.owner == civ && (u.x, u.y) == at)
        });
        lost.map(|&(_, at, _)| Dispatch::Pillaged { civ, at })
            .collect()
    }

    /// Trade routes of the person's cities that ended with the other city.
    pub(super) fn trade_ended(&self, world: &WorldState, human: u8) -> Vec<Dispatch> {
        let mut out = Vec::new();
        for (slot, before) in self.cities.iter().enumerate() {
            let Some(before) = before.as_ref().filter(|c| c.owner == human) else {
                continue;
            };
            let Some(now) = self
                .now(world, slot)
                .filter(|c| c.owner & 15 == u16::from(human))
            else {
                continue;
            };
            let mut left = now.route_partners[..now.route_count.clamp(0, 3) as usize].to_vec();
            for &partner in &before.partners {
                if let Some(k) = left.iter().position(|&p| p == partner) {
                    left.remove(k);
                } else if let Some(with) = usize::try_from(partner).ok().and_then(|p| self.city(p))
                {
                    out.push(Dispatch::TradeEnded {
                        city: before.name.clone(),
                        with: with.name.clone(),
                    });
                }
            }
        }
        out
    }

    /// What everybody hears, or who has embassies. `turn`: `civ`'s turn began, else it gave an order.
    pub(super) fn of_the_world(
        &self,
        game: &crate::player::Game,
        human: u8,
        civ: u8,
        turn: bool,
        rumours: &mut Rumours,
    ) -> Vec<Dispatch> {
        let (world, rules) = (&game.world, &game.rules);
        let mut out = self.wonder_news(world, human, civ, rumours);
        let hears = |a: u8, b: u8| Self::hears(world, rules, human, a, b);
        for (slot, before) in self.cities.iter().enumerate() {
            let Some(before) = before else { continue };
            let Some(now) = self.now(world, slot) else {
                continue;
            };
            let owner = (now.owner & 15) as u8;
            if turn && owner == civ && before.owner == civ && civ != human {
                let had = self
                    .cities
                    .iter()
                    .flatten()
                    .any(|c| c.owner == civ && c.palace);
                // Its first Palace moves nothing.
                if had && now.has_building(PALACE) && !before.palace {
                    out.push(Dispatch::CapitalMoved {
                        civ,
                        city: now.name.clone(),
                    });
                }
            }
            if owner != before.owner && ![owner, before.owner].contains(&human) && owner < 8 {
                let word = |c: u8| world.diplomacy[usize::from(human)][usize::from(c & 7)];
                let side = if word(owner) & ALLIANCE != 0 {
                    Side::AllyWon
                } else if word(before.owner) & ALLIANCE != 0 {
                    Side::AllyLost
                } else if hears(owner, before.owner) {
                    Side::Others
                } else {
                    continue;
                };
                out.push(Dispatch::CityTaken {
                    civ: owner,
                    from: before.owner,
                    city: now.name.clone(),
                    side,
                });
            }
        }
        for a in 1..8u8 {
            for b in a + 1..8 {
                if a == human || b == human || !(self.alive[a as usize] && self.alive[b as usize]) {
                    continue;
                }
                let (x, y) = (usize::from(a), usize::from(b));
                let change = pact(self.words[x][y], world.diplomacy[x][y]);
                if let Some(pact) = change.filter(|_| hears(a, b)) {
                    // Who moves is named first.
                    let (civ, other) = if b == civ { (b, a) } else { (a, b) };
                    out.push(Dispatch::Pact { civ, other, pact });
                }
            }
        }
        for c in (1..8u8).filter(|&c| c != human) {
            let k = usize::from(c);
            let alive = world.civ_alive(c);
            if self.alive[k] && (!alive || game.restarts(c) != self.restarts[k]) {
                let by = (!turn && civ != c).then_some(civ);
                out.push(Dispatch::CivDestroyed { civ: c, by });
            } else if !self.alive[k] && alive {
                // A civil war gives the new civ cities that were another's.
                let from = self.cities.iter().enumerate().find_map(|(slot, before)| {
                    let now = self.now(world, slot)?;
                    (now.owner & 15 == u16::from(c)).then_some(before.as_ref()?.owner)
                });
                if let Some(civ) = from {
                    out.push(Dispatch::CivilWar { civ, rebels: c });
                }
            }
        }
        out
    }

    /// Wonders of the other civs, begun, changed for another, given up (`0x434d81`) and built.
    fn wonder_news(
        &self,
        world: &WorldState,
        human: u8,
        civ: u8,
        rumours: &mut Rumours,
    ) -> Vec<Dispatch> {
        let mut out = Vec::new();
        if civ == human || civ == 0 {
            return out;
        }
        let told = &mut rumours[usize::from(civ & 7)];
        let wonder = |item: i8| (item <= -FIRST_WONDER).then(|| (-(item + FIRST_WONDER)) as usize);
        for w in 0..self.wonders.len() {
            let Some(city) = usize::try_from(world.wonders[w])
                .ok()
                .and_then(|c| world.cities.get(c))
            else {
                continue;
            };
            if self.wonders[w] == -1 && city.owner & 15 == u16::from(civ) {
                let city = Some(city.name.clone());
                let wonder = w as u8;
                out.push(Dispatch::Wonder {
                    civ,
                    wonder,
                    work: Work::Built,
                    city,
                });
            }
        }
        // What the civ's other cities build, before and now.
        let elsewhere = |slot: usize, item: i8| {
            let mut cities = world.cities.iter().enumerate();
            cities.any(|(k, c)| {
                k != slot && c.city_id != 0 && c.owner & 15 == u16::from(civ) && c.building == item
            })
        };
        for (slot, before) in self.cities.iter().enumerate() {
            let Some(before) = before.as_ref().filter(|c| c.owner == civ) else {
                continue;
            };
            let Some(now) = self
                .now(world, slot)
                .filter(|c| c.owner & 15 == u16::from(civ))
            else {
                continue;
            };
            let (old, new) = (wonder(before.item), wonder(now.building));
            if old == new {
                continue;
            }
            let unbuilt = |w: usize| world.wonders.get(w) == Some(&-1);
            let given_up = old.filter(|&w| unbuilt(w) && !elsewhere(slot, before.item));
            let (work, about) = match (new, given_up) {
                (Some(w), _) if elsewhere(slot, now.building) || w >= told.len() => continue,
                (Some(w), Some(old)) => (Work::ChangedFrom(old as u8), w),
                (Some(w), None) if told[w] & 1 == 0 => {
                    told[w] |= 1;
                    (Work::Begun, w)
                }
                (None, Some(old)) if old < told.len() && told[old] & 2 == 0 => {
                    told[old] |= 2;
                    (Work::GivenUp, old)
                }
                _ => continue,
            };
            out.push(Dispatch::Wonder {
                civ,
                wonder: about as u8,
                work,
                city: None,
            });
        }
        out
    }
}

/// What a change of two civs' treaty word says to others (`0x526aca`, `0x5292d6`).
fn pact(before: u32, now: u32) -> Option<PactNews> {
    let (came, went) = (now & !before, before & !now);
    if came & ALLIANCE != 0 {
        Some(PactNews::Alliance)
    } else if came & PEACE != 0 {
        Some(PactNews::Peace)
    } else if came & WAR != 0 {
        Some(if before & (PEACE | ALLIANCE) == PEACE {
            PactNews::PeaceBroken
        } else {
            PactNews::War
        })
    } else if went & ALLIANCE != 0 {
        Some(PactNews::AllianceEnded)
    } else if went & WAR != 0 {
        Some(PactNews::WarOver)
    } else {
        None
    }
}
