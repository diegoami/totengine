//! Which part of the spaceship the original's AI builds next (#97): `0x55281f(civ, 0)` with `0x553a60` and `0x553a10`, from
//! the unpatched `civ2.bak` (`tools/ai_space_check.py`: 3,000 native contexts).
//!
//! Modules come before components, and both before structurals, as far as the frame carries them. A ship that would come
//! within fifteen years and before every person's leaves the components out. If a person's ship is under way and comes no
//! later, engines are added even beyond what the frame carries.

/// The groups of parts, in the order of the improvements 36 to 38.
pub const STRUCTURAL: usize = 0;
pub const COMPONENT: usize = 1;
pub const MODULE: usize = 2;
/// The kinds of parts in each: structurals; propulsion, fuel; habitation, life support, solar panels.
const KINDS: [std::ops::Range<usize>; 3] = [0..1, 1..3, 3..6];
/// The most of each group (`0x5517ba`).
const LIMITS: [i32; 3] = [39, 16, 12];
/// Years within which a ship is as good as there.
const SOON: i32 = 15;

/// Another civ's ship as the choice sees it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Rival {
    pub launched: bool,
    /// The year of arrival; 0 for none. The original writes it before the launch too: when the ship as it is would come.
    pub arrives: i32,
}

/// What the choice reads of the civ's own ship.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plan {
    pub ship: Rival,
    pub parts: [i32; 6],
    /// What the frame carries of each kind (`0x5515d0`).
    pub carried: [i32; 6],
    /// The civ knows the advance of each group.
    pub knows: [bool; 3],
    pub year: i32,
    /// The year in which the ship as it is would come (`0x65b64c`).
    pub arrival: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NextPart {
    /// The ship is under way.
    Launched,
    Nothing,
    Group(usize),
}

impl Plan {
    fn there(&self, group: usize) -> i32 {
        self.parts[KINDS[group].clone()].iter().sum()
    }

    fn room(&self, group: usize) -> i32 {
        self.carried[KINDS[group].clone()].iter().sum()
    }

    /// Fewer than the frame carries are of use (`0x5518cd` under `0x55172e`).
    fn short(&self, group: usize) -> bool {
        let used = |k: usize| self.parts[k].max(0).min(self.carried[k]);
        KINDS[group].clone().map(used).sum::<i32>() < self.room(group)
    }

    /// `0x553a60`: the civ may build one. The first of a group it may have even without room for it.
    fn may(&self, group: usize) -> bool {
        let there = self.there(group);
        (there == 0 || there < self.room(group)) && there < LIMITS[group] && self.knows[group]
    }

    /// The part to build next; `persons` are the ships of the people.
    pub fn next(&self, persons: &[Rival]) -> NextPart {
        if self.ship.launched {
            return NextPart::Launched;
        }
        let dates = persons.iter().map(|p| p.arrives).filter(|&y| y > 0);
        let first = dates.min().unwrap_or(9999);
        let own = self.ship.arrives;
        let ahead = own != 0 && own - self.year < SOON && own < first;
        let wanted = |&group: &usize| self.short(group) && !(group == COMPONENT && ahead);
        let mut group = STRUCTURAL;
        let others = [MODULE, COMPONENT];
        if others.iter().any(wanted) || !self.short(STRUCTURAL) || !self.may(STRUCTURAL) {
            let found = others.into_iter().find(|g| wanted(g) && self.may(*g));
            group = found.unwrap_or(STRUCTURAL);
        }
        let mut rivals = persons.iter();
        let chased = group == STRUCTURAL
            && rivals.any(|p| p.launched && p.arrives <= self.arrival)
            && self.there(COMPONENT) < LIMITS[COMPONENT]
            && self.knows[COMPONENT];
        if chased && (1..3).any(|k| self.parts[k] <= self.carried[k]) {
            NextPart::Group(COMPONENT)
        } else if self.may(group) {
            NextPart::Group(group)
        } else {
            NextPart::Nothing
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_ai_space_vectors() {
        let text = include_str!("../../../../docs/evidence/ai-space-vectors.txt");
        let numbers = |t: &str| -> Vec<i32> { t.split(':').map(|n| n.parse().unwrap()).collect() };
        let mut seen = [0; 5];
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = line.split(' ').collect();
            let (h, knows) = (numbers(f[0]), numbers(f[3]));
            let ships: Vec<Rival> = (f[4].split(',').map(numbers))
                .map(|n| Rival {
                    launched: n[0] & 2 != 0,
                    arrives: n[1],
                })
                .collect();
            let plan = Plan {
                ship: ships[h[0] as usize],
                parts: numbers(f[1]).try_into().unwrap(),
                carried: numbers(f[2]).try_into().unwrap(),
                knows: [0, 1, 2].map(|k| knows[k] != 0),
                year: h[2],
                arrival: h[3],
            };
            let persons = (1..8).filter(|c| h[1] >> c & 1 != 0);
            let persons: Vec<Rival> = persons.map(|c| ships[c]).collect();
            let next = match plan.next(&persons) {
                NextPart::Launched => -1,
                NextPart::Nothing => -2,
                NextPart::Group(k) => k as i32,
            };
            assert_eq!(next.to_string(), f[5], "{line}");
            seen[(next + 2) as usize] += 1;
        }
        assert_eq!(seen, [369, 319, 914, 893, 505]);
    }
}
