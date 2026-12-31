//! A person's day tried out beforehand, for a plan of the day: orders are given to a copy, and only what is certain is
//! answered from it.
//!
//! Two walls keep the game's secrets. The copy has none: whatever the person does not see or know is taken out of it as it
//! is made, and it has dice of its own. And where an order comes to something that nobody can know beforehand, the copy
//! says that and nothing else, and stays as it was before the order.
use super::{HumanSession, Phase};
use crate::WorldState;

/// Why nobody can say beforehand what an order comes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Unknown {
    /// Dice are thrown.
    Roll,
    /// More of the map comes into sight, whatever is there.
    Sight,
    /// Something of another civ changes by it, or between it and us.
    Theirs,
    /// The game asks something, or goes on to the others.
    Question,
}

/// What came of an order in a draft.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Attempt<T> {
    Done(T),
    /// The game does not take it, and why.
    Refused(String),
    Unknown(Unknown),
}

pub struct Draft {
    session: HumanSession,
    /// The tiles in sight as the draft began; what stands there is known.
    sight: Vec<usize>,
}

impl HumanSession {
    /// A copy to try the day on. `None` while the others move or something is asked, and in a game with scripts, which
    /// are one with the game and would hear of it.
    pub fn draft(&self) -> Option<Draft> {
        let asked = self.decision.is_some() || self.long_move_question().is_some();
        if self.phase() != Phase::Human || asked || self.game.world.has_scripts() {
            return None;
        }
        let mut session = self.clone();
        session.forget_what_is_hidden();
        let world = &session.game.world;
        let sight = world.visible_indices(&session.game.rules, session.human);
        Some(Draft { session, sight })
    }

    fn forget_what_is_hidden(&mut self) {
        let view = self.view();
        let us = self.human;
        self.journal.clear();
        self.receipts.clear();
        self.fights.clear();
        self.view_cache.take();
        let living = self.game.world.living_civs();
        let sight = self.game.world.visible_indices(&self.game.rules, us);
        let world = &mut self.game.world;
        for (slot, u) in world.units.iter_mut().enumerate() {
            if u.id == 0 || u.owner == us {
                continue;
            }
            if !view.observation.units.iter().any(|seen| seen.index == slot) {
                u.id = 0;
                continue;
            }
            // Seen, but not what it is about.
            u.moves_left = 0;
            u.orders = 0xff;
            u.work = 0;
            u.goto = None;
            u.home = crate::NO_HOME;
            (u.moved, u.paradropped, u.automated) = (false, false, false);
        }
        for (slot, c) in world.cities.iter_mut().enumerate() {
            if c.city_id == 0 || c.owner & 15 == u16::from(us) {
                continue;
            }
            let known = self.known_cities.get(&slot);
            let Some((_, seen)) = known.filter(|(id, _)| *id == c.city_id) else {
                c.city_id = 0;
                continue;
            };
            c.size = seen.size;
            c.owner = c.owner & !15 | u16::from(seen.owner);
            // Walls are seen where the city itself is.
            let walls = c.buildings[1] & 1;
            let in_sight =
                (world.map.stored_index(c.x, c.y)).is_some_and(|i| sight.binary_search(&i).is_ok());
            c.buildings = [0, if in_sight { walls } else { 0 }, 0, 0, 0];
            c.building = 0;
            (c.food_box, c.shield_box) = (0, 0);
            (c.flags, c.specialists) = (0, 0);
        }
        // Who is unknown is not extinct: something of each stays, beyond the map.
        for civ in living {
            if !world.civ_alive(civ) {
                let slot = world.units.iter().position(|u| u.id == 0);
                let mut someone = crate::Unit {
                    id: u32::MAX - u32::from(civ),
                    owner: civ,
                    ..world.units[0].clone()
                };
                (someone.x, someone.y, someone.moves_left) = (u16::MAX, u16::MAX, 0);
                (someone.goto, someone.carrier, someone.home) = (None, None, crate::NO_HOME);
                match slot {
                    Some(slot) => world.units[slot] = someone,
                    None => world.units.push(someone),
                }
            }
        }
        for civ in (0..8).filter(|&civ| civ != usize::from(us)) {
            world.treasury[civ] = 0;
        }
        world.native_ai = None;
        world.rng = crate::rng::Lcg64::new(1);
        world.combat_rng = crate::combat::CrtRand::new(1);
        world.rng_seed = 1;
    }
}

/// What of the others an order can change.
fn theirs(w: &WorldState, us: u8) -> impl Iterator<Item = (u32, u16, u8)> + '_ {
    let units = w.units.iter().filter(move |u| u.id != 0 && u.owner != us);
    let cities = (w.cities.iter()).filter(move |c| c.city_id != 0 && c.owner & 15 != u16::from(us));
    units
        .map(|u| (u.id, u.x, u.damage))
        .chain(cities.map(|c| (c.city_id, c.size, c.owner as u8)))
}

impl Draft {
    /// The board as the draft has it.
    pub fn session(&self) -> &HumanSession {
        &self.session
    }

    /// To be put in the place of a game that is looked at; orders are given by [`Self::attempt`].
    pub fn session_mut(&mut self) -> &mut HumanSession {
        &mut self.session
    }

    /// Gives an order to the copy. Where it comes to something unknown, or is refused, the copy is as before.
    pub fn attempt<T>(
        &mut self,
        order: impl FnOnce(&mut HumanSession) -> Result<T, String>,
    ) -> Attempt<T> {
        let before = self.session.clone();
        let done = order(&mut self.session);
        let what = match done {
            Err(why) => Attempt::Refused(why),
            Ok(done) => match self.unknown_since(&before) {
                Some(unknown) => Attempt::Unknown(unknown),
                None => return Attempt::Done(done),
            },
        };
        self.session = before;
        what
    }

    fn unknown_since(&self, before: &HumanSession) -> Option<Unknown> {
        let (s, us) = (&self.session, before.human);
        let (now, was) = (&s.game.world, &before.game.world);
        if s.phase() != Phase::Human || s.decision.is_some() || s.long_move_question().is_some() {
            return Some(Unknown::Question);
        }
        if (&now.rng, &now.combat_rng) != (&was.rng, &was.combat_rng) {
            return Some(Unknown::Roll);
        }
        let bonds = |w: &WorldState| w.diplomacy[usize::from(us)];
        if bonds(now) != bonds(was) || !theirs(now, us).eq(theirs(was, us)) {
            return Some(Unknown::Theirs);
        }
        let sight = now.visible_indices(&s.game.rules, us);
        let wider = sight.iter().any(|i| self.sight.binary_search(i).is_err());
        wider.then_some(Unknown::Sight)
    }
}

#[cfg(test)]
mod tests {
    use super::super::given::tests::{game, give};
    use super::super::{Command, Request};
    use super::*;

    fn order(s: &mut HumanSession, command: Command) -> Result<(), String> {
        let request = Request {
            civ: 1,
            revision: s.view().revision,
            id: s.next_request_id()?,
            command,
        };
        s.submit(request).map(|_| ()).map_err(str::to_string)
    }

    fn at(s: &HumanSession, slot: usize) -> (u16, u16) {
        let u = &s.game.world.units[slot];
        (u.x, u.y)
    }

    /// The steps from the start widen the sight, whatever is there; what stays at home is certain. The game itself has
    /// nothing of it.
    #[test]
    fn a_step_into_the_unknown_ends_the_draft() {
        let s = game();
        let unit = s.view().units[0];
        let (x, y) = at(&s, unit.slot);
        let before = (s.board(), s.inputs(), s.revision);
        let mut draft = s.draft().unwrap();
        let mut wide = 0;
        let mut came = Vec::new();
        for (dx, dy) in [
            (1, -1),
            (2, 0),
            (1, 1),
            (0, 2),
            (-1, 1),
            (-2, 0),
            (-1, -1),
            (0, -2),
        ] {
            let to = ((x as i32 + dx) as u16, (y as i32 + dy) as u16);
            let board = draft.session().board();
            let here = s.refusal(Command::Move { unit, to });
            match draft.attempt(|s| order(s, Command::Move { unit, to })) {
                Attempt::Refused(why) => assert_eq!(Some(why.as_str()), here),
                Attempt::Unknown(what) => {
                    assert!(here.is_none());
                    wide += usize::from(what == Unknown::Sight);
                    came.push(what);
                }
                Attempt::Done(()) => panic!("a step that shows nothing new"),
            }
            assert_eq!(draft.session().board(), board, "as before the order");
        }
        assert!(wide > 0, "{came:?}");
        let stays = draft.attempt(|s| order(s, Command::Fortify { unit }));
        assert_eq!(stays, Attempt::Done(()));
        assert_ne!(draft.session().board(), s.board());
        let over = draft.attempt(|s| order(s, Command::EndTurn));
        assert_eq!(over, Attempt::Unknown(Unknown::Question));
        assert_eq!((s.board(), s.inputs(), s.revision), before);
    }

    /// What is out of sight is not on the copy, and what is in sight is there without its secrets.
    #[test]
    fn the_copy_has_nothing_that_is_hidden() {
        let mut s = game();
        let own = s.view().units[0].slot;
        let (x, y) = at(&s, own);
        let world = &mut s.game.world;
        let mut near = world.units[own].clone();
        (near.owner, near.id, near.x) = (2, 9001, x + 2);
        (near.goto, near.home, near.moves_left) = (Some((x, y)), 0, 3);
        let mut far = near.clone();
        far.id = 9002;
        let sight = world.visible_indices(&s.game.rules, 1);
        let map = &world.map;
        let hidden = (0..map.stored_w * map.stored_h)
            .filter(|i| sight.binary_search(i).is_err())
            .map(|i| {
                let y = i / map.stored_w;
                ((i % map.stored_w * 2 + y % 2) as u16, y as u16)
            })
            .next()
            .unwrap();
        (far.x, far.y) = hidden;
        world.units.extend([near, far]);
        world.treasury[2] = 777;
        world.rng = crate::rng::Lcg64::new(7);
        s.revision += 1;
        assert!(s.view().observation.units.iter().any(|u| u.owner == 2));
        let draft = s.draft().unwrap();
        let there = &draft.session().game.world;
        assert!(!there.units.iter().any(|u| u.id == 9002));
        let seen = there.units.iter().find(|u| u.id == 9001).unwrap();
        assert_eq!(
            (seen.goto, seen.home, seen.moves_left),
            (None, crate::NO_HOME, 0)
        );
        assert_eq!(there.treasury[2], 0);
        assert_eq!(there.treasury[1], s.game.world.treasury[1]);
        assert_ne!(there.rng, s.game.world.rng);

        // Beside it a blow is a matter of dice, or of theirs.
        let mut draft = draft;
        let unit = s.view().units[0];
        let blow = Command::Move {
            unit,
            to: (x + 2, y),
        };
        let strikes = s.refusal(blow).is_none();
        let came = draft.attempt(|s| order(s, blow));
        assert_eq!(matches!(came, Attempt::Unknown(_)), strikes, "{came:?}");
    }

    #[test]
    fn there_is_no_draft_while_the_others_move() {
        let mut s = game();
        give(&mut s, Command::EndTurn).unwrap();
        assert!(s.draft().is_none());
    }
}
