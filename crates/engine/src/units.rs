//! The units of a world, and where they stand.
//!
//! It is a list like any other, which everybody reads and changes as such. Whoever asks for the units of one square
//! ([`Units::on`]) goes through all of them no more than once as long as nothing changes: the second question since the last
//! change makes a table, and the next change throws it away. A question that stands alone therefore costs what it did, and
//! the answer is the same either way.
use crate::Unit;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

#[derive(Default)]
pub struct Units {
    list: Vec<Unit>,
    /// Somebody has asked since the last change.
    asked: AtomicBool,
    table: OnceLock<Table>,
}

/// Chains of slots: squares that share a number share a chain.
struct Table {
    first: Box<[u32; CHAINS]>,
    next: Vec<u32>,
}

const CHAINS: usize = 2048;
const NONE: u32 = u32::MAX;

fn chain(x: u16, y: u16) -> usize {
    (usize::from(x) / 2 + usize::from(y) * 75) % CHAINS
}

impl Table {
    fn of(list: &[Unit]) -> Self {
        let mut table = Self {
            first: Box::new([NONE; CHAINS]),
            next: vec![NONE; list.len()],
        };
        // From the last to the first, so that a chain has its slots in their order.
        for (i, u) in list.iter().enumerate().rev().filter(|(_, u)| u.id != 0) {
            let first = &mut table.first[chain(u.x, u.y)];
            table.next[i] = *first;
            *first = i as u32;
        }
        table
    }
}

impl Units {
    /// The slots of the live units on a square, in their order.
    pub fn on(&self, x: u16, y: u16) -> Vec<usize> {
        let here = |u: &Unit| u.id != 0 && (u.x, u.y) == (x, y);
        if self.table.get().is_none() && !self.asked.swap(true, Ordering::Relaxed) {
            let all = self.list.iter().enumerate();
            return all.filter(|(_, u)| here(u)).map(|(i, _)| i).collect();
        }
        let table = self.table.get_or_init(|| Table::of(&self.list));
        let (mut found, mut at) = (Vec::new(), table.first[chain(x, y)]);
        while let Some(u) = self.list.get(at as usize) {
            if here(u) {
                found.push(at as usize);
            }
            at = table.next[at as usize];
        }
        found
    }
}

impl Deref for Units {
    type Target = Vec<Unit>;

    fn deref(&self) -> &Vec<Unit> {
        &self.list
    }
}

impl DerefMut for Units {
    fn deref_mut(&mut self) -> &mut Vec<Unit> {
        *self.asked.get_mut() = false;
        self.table.take();
        &mut self.list
    }
}

impl Clone for Units {
    fn clone(&self) -> Self {
        self.list.clone().into()
    }
}

impl From<Vec<Unit>> for Units {
    fn from(list: Vec<Unit>) -> Self {
        Self {
            list,
            ..Default::default()
        }
    }
}

impl FromIterator<Unit> for Units {
    fn from_iter<I: IntoIterator<Item = Unit>>(units: I) -> Self {
        units.into_iter().collect::<Vec<_>>().into()
    }
}

impl<'a> IntoIterator for &'a Units {
    type Item = &'a Unit;
    type IntoIter = std::slice::Iter<'a, Unit>;

    fn into_iter(self) -> Self::IntoIter {
        self.list.iter()
    }
}

impl<'a> IntoIterator for &'a mut Units {
    type Item = &'a mut Unit;
    type IntoIter = std::slice::IterMut<'a, Unit>;

    fn into_iter(self) -> Self::IntoIter {
        self.deref_mut().iter_mut()
    }
}

impl std::fmt::Debug for Units {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        self.list.fmt(f)
    }
}

impl PartialEq for Units {
    fn eq(&self, other: &Self) -> bool {
        self.list == other.list
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::CrtRand;

    /// Whatever is changed between two questions, the answer is that of a walk through all units: the first time, which walks,
    /// and the second, which has the table.
    #[test]
    fn a_square_has_the_units_that_stand_on_it() {
        let mut rng = CrtRand::new(7);
        let mut below = |n: u32| rng.rand() as u32 % n;
        let mut units = Units::default();
        let (mut full, mut shared) = (0, 0);
        for round in 0..3000 {
            match below(6) {
                0 | 1 => {
                    units.push(Unit {
                        type_id: 0,
                        owner: 1,
                        x: below(6) as u16,
                        y: 1024 * below(2) as u16 + below(5) as u16,
                        is_leader: false,
                        moves_left: 0,
                        veteran: false,
                        damage: 0,
                        orders: 0xff,
                        stack_pos: 0,
                        work: 0,
                        moved: false,
                        paradropped: false,
                        automated: false,
                        goto: None,
                        carrier: None,
                        home: crate::NO_HOME,
                        id: round + 1,
                    });
                }
                2 if units.len() > 40 => {
                    let i = below(units.len() as u32) as usize;
                    units.remove(i);
                }
                3 if !units.is_empty() => {
                    let i = below(units.len() as u32) as usize;
                    units[i].id = 0;
                }
                _ => {
                    for u in &mut units {
                        if u.id % 5 == round % 5 {
                            // To a square that shares its chain with others.
                            u.x = (u.x + 150) % 300;
                        }
                    }
                }
            }
            let at = (
                below(2) as u16 * 150 + below(6) as u16,
                1024 * below(2) as u16 + below(5) as u16,
            );
            let here = |u: &Unit| u.id != 0 && (u.x, u.y) == at;
            let all = units.iter().enumerate();
            let walked: Vec<usize> = all.filter(|(_, u)| here(u)).map(|(i, _)| i).collect();
            let copy = units.clone();
            for _ in 0..3 {
                assert_eq!(units.on(at.0, at.1), walked, "round {round}");
                assert_eq!(copy.on(at.0, at.1), walked, "round {round}");
            }
            assert!(units.table.get().is_some());
            full += usize::from(!walked.is_empty());
            shared += usize::from(walked.len() > 1);
        }
        assert!(full > 300 && shared > 100, "{full} {shared}");
        assert!(units.on(u16::MAX, u16::MAX).is_empty());
    }
}
