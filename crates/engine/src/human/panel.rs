//! What a client's panels say of one unit and one square: the strength a unit has where it stands, with every reason for it
//! from the battle's own code ([`crate::combat`]), what the ground gives, whose land it is, and where a unit is under way.
//! Nothing here changes the game, and nothing tells more than the person may know.
use super::{HumanSession, HumanView};
use crate::forecast::Modifiers;
use crate::several_maps::row_on;
use crate::unit_orders::{NONE, SENTRY};
use crate::yields::{RADIUS_DX, RADIUS_DY};
use crate::Unit;

/// A unit where it stands now. The strengths are in eighths of the Rules' figures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stance {
    /// The plain figures of the Rules.
    pub plain_attack: i32,
    pub plain_defense: i32,
    pub attack: i32,
    /// Against a unit that comes by land.
    pub defense: i32,
    pub modifiers: Modifiers,
    pub firepower: i32,
    pub hit_points: i32,
    pub left: i32,
    /// The moves of a whole turn, in parts of one.
    pub moves: u32,
    /// A foreign one: whether it is fortified is hidden, and the figure is that of one which is not.
    pub guessed: bool,
}

/// The ground of a square that the person knows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GroundLook {
    /// Food, shields and trade for a city of the person's without buildings that would change them.
    pub yields: [i32; 3],
    /// What the ground and a river add to the defence of a unit on land, in per cent.
    pub defense: i32,
    /// Whose land it is, where a city that the person knows, or an own one, is near enough to tell.
    pub owner: Option<u8>,
}

impl HumanSession {
    /// `None` for a unit that the person does not see.
    pub fn stance(&self, view: &HumanView, slot: usize) -> Option<Stance> {
        let (world, rules) = (&self.game.world, &self.game.rules);
        let seen = view.observation.units.iter().any(|u| u.index == slot);
        let u = world.units.get(slot).filter(|u| seen && u.id != 0)?;
        let own = u.owner == self.human;
        let shown;
        let u = if own {
            u
        } else {
            // Neither its orders nor how far it has gone, nor whether it has dropped from the sky.
            shown = Unit {
                orders: NONE,
                paradropped: false,
                ..u.clone()
            };
            &shown
        };
        let kind = usize::from(u.type_id);
        let moves = world.movement_allowance(rules, kind, u.owner, u.damage);
        let mut modifiers = Modifiers::default();
        let (attack, defense) = world.strength_here(rules, u, own, &mut modifiers);
        let most = crate::WorldState::hp_max(rules, u);
        Some(Stance {
            plain_attack: rules.unit_attack(kind).unwrap_or(0) as i32 * 8,
            plain_defense: rules.unit_defense(kind).unwrap_or(0) as i32 * 8,
            attack,
            defense,
            modifiers,
            firepower: rules.unit_firepower(kind).unwrap_or(1) as i32,
            hit_points: most,
            left: (most - i32::from(u.damage)).max(0),
            moves,
            guessed: !own,
        })
    }

    /// `None` for a square that the person has never seen.
    pub fn ground_look(&self, view: &HumanView, map: usize, at: (u16, u16)) -> Option<GroundLook> {
        let (world, rules) = (&self.game.world, &self.game.rules);
        let (x, y) = (at.0, row_on(map, at.1));
        let i = world.map.stored_index(x, y)?;
        (*self.known_tiles.get(i)?)?;
        let ground = world.map.ground(i);
        let defense =
            rules.terrain_defense(ground).unwrap_or(2) as i32 + i32::from(world.map.river[i]);
        let claim = world.map.site_bits.get(i).map(|bits| bits & 7);
        // The claim itself is nowhere told: a city that nobody has heard of must not show in it.
        let near = |owner: u8| {
            let cities = view.observation.cities.iter();
            cities.filter(|c| c.owner == owner).any(|c| {
                let (cx, cy) = (i32::from(c.x), i32::from(c.y));
                (RADIUS_DX.iter().zip(RADIUS_DY)).any(|(dx, dy)| {
                    view.observation.wrap_x(cx + dx) == i32::from(at.0)
                        && cy + dy == i32::from(at.1)
                })
            })
        };
        Some(GroundLook {
            yields: world.ground_yield(rules, self.human, (x, y)),
            defense: (defense - 2) * 50,
            owner: claim.filter(|&owner| near(owner)),
        })
    }

    /// Where an own unit is going.
    pub fn goal(&self, slot: usize) -> Option<(u16, u16)> {
        let u = self.own(slot)?;
        u.goto.filter(|_| u.orders & 0x0f == 12)
    }

    /// The land units that travel with an own ship, by slot; and the ship that an own unit travels with.
    pub fn aboard(&self, slot: usize) -> (Vec<usize>, Option<usize>) {
        let (world, rules) = (&self.game.world, &self.game.rules);
        let Some(u) = self.own(slot) else {
            return Default::default();
        };
        let at_sea = world.map.terrain_at(u.x, u.y) == Some(crate::movement::OCEAN_TERRAIN);
        let cargo = |ship: usize| -> Vec<usize> {
            if at_sea {
                return world.select_cargo(rules, ship, false);
            }
            // In port only those that have gone aboard.
            let named = |(_, w): &(usize, &Unit)| {
                w.id != 0
                    && (w.x, w.y) == (u.x, u.y)
                    && w.orders == SENTRY
                    && w.carrier.map(usize::from) == Some(ship)
            };
            let units = world.units.iter().enumerate();
            units.filter(named).map(|(i, _)| i).collect()
        };
        let is_ship = |i: usize| {
            let kind = usize::from(world.units[i].type_id);
            rules.unit_domain(kind) == Some(2) && rules.unit_hold(kind).unwrap_or(0) > 0
        };
        if is_ship(slot) {
            return (cargo(slot), None);
        }
        let ships = (0..world.units.len()).filter(|&i| {
            let s = &world.units[i];
            s.id != 0 && s.owner == u.owner && (s.x, s.y) == (u.x, u.y) && is_ship(i)
        });
        let mut ships = ships.filter(|&ship| cargo(ship).contains(&slot));
        (Vec::new(), ships.next())
    }

    fn own(&self, slot: usize) -> Option<&Unit> {
        let u = self.game.world.units.get(slot)?;
        (u.id != 0 && u.owner == self.human).then_some(u)
    }
}

#[cfg(test)]
mod tests {
    use crate::fights::tests::session;
    use crate::forecast::Why;

    /// The strengths are those which go into a battle on the same ground.
    #[test]
    fn a_stance_is_that_of_the_battle() {
        let mut checked = 0;
        for fortified in [false, true] {
            for terrain in [0, 2, 5] {
                let (mut s, unit, foe, at) = (session(1, &[5], &[2]), 0, 1, (12, 10));
                s.edit_world_for_tests(|w, _| {
                    let i = w.map.stored_index(at.0, at.1).unwrap();
                    w.map.terrain[i] = terrain;
                    w.units[unit].veteran = true;
                    w.units[foe].veteran = fortified;
                    w.units[foe].orders = if fortified { 2 } else { 0xff };
                });
                let view = s.view();
                let own = s.stance(&view, unit).unwrap();
                let other = s.stance(&view, foe).unwrap();
                let entity = view.units.iter().find(|e| e.slot == unit).copied().unwrap();
                let Some(crate::forecast::Forecast::Known(odds)) = s.preview_battle(entity, at)
                else {
                    panic!("no odds")
                };
                assert_eq!(own.attack, odds.attacker.strength);
                assert_eq!(other.defense, odds.defender.strength, "{terrain}");
                assert!(own.modifiers.attack.iter().any(|m| m.why == Why::Veteran));
                // Nothing gives away that it is fortified.
                assert!(other.guessed && !own.guessed);
                assert!(!(other.modifiers.defense.iter()).any(|m| m.why == Why::Fortified));
                assert_eq!(
                    (own.left, own.hit_points),
                    (odds.attacker.now, odds.attacker.hit_points)
                );
                checked += 1;
            }
        }
        assert_eq!(checked, 6);
    }

    #[test]
    fn the_ground_tells_no_unknown_city() {
        let (mut s, unit) = (session(1, &[5], &[2]), 0);
        let at = (10, 10);
        s.edit_world_for_tests(|w, _| {
            let i = w.map.stored_index(at.0, at.1).unwrap();
            w.map.site_bits.resize(w.map.terrain.len(), 0);
            w.map.site_bits[i] = 5;
        });
        let view = s.view();
        let look = s.ground_look(&view, 0, at).expect("it stands there");
        assert_eq!(look.owner, None, "a claim without a city that is known");
        // A square never seen says nothing at all.
        let dark = (0..s.known_tiles.len()).find(|&i| s.known_tiles[i].is_none());
        if let Some(i) = dark {
            let half = usize::from(view.observation.w2) / 2;
            let y = (i / half) as u16;
            let x = ((i % half) * 2) as u16 + (y & 1);
            assert_eq!(s.ground_look(&view, 0, (x, y)), None);
        }
        assert_eq!(s.goal(unit), None);
        assert_eq!(s.aboard(unit), (Vec::new(), None));
    }
}
