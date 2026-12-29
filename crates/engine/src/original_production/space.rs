//! How the original's AI builds its spaceship (#97), from the unpatched `civ2.bak`: which part comes next, `0x55281f(civ,
//! group)` with `0x553a60` and `0x553a10` (`tools/ai_space_check.py`: 4,500 native contexts), and what the production chooser
//! makes of it, `0x482338..0x4826b5` (`tools/original_production_composed_check.py --ships`: whole native choosers).
//!
//! The chooser only ever names structurals: components and modules have no points in its switch. When the city has finished
//! one, the same question is asked again with the group the city worked on, and its answer is what is built.
//!
//! Modules come before components, and both before structurals, as far as the frame carries them. A ship that would come
//! within fifteen years and before every person's leaves the components out. If a person's ship is under way and comes no
//! later, engines are added even beyond what the frame carries.

use super::home_improvements::{Candidate, ImprovementBest, ImprovementPoints, NO_CANDIDATE};

/// The groups of parts, in the order of the improvements 36 to 38.
pub const STRUCTURAL: usize = 0;
pub const COMPONENT: usize = 1;
pub const MODULE: usize = 2;
/// The kinds of parts in each: structurals; propulsion, fuel; habitation, life support, solar panels.
const KINDS: [std::ops::Range<usize>; 3] = [0..1, 1..3, 3..6];
/// The most components a ship has (`0x5517ba`). The limits of the other groups change nothing: no frame carries more.
const COMPONENTS: i32 = 16;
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
        (there == 0 || there < self.room(group)) && self.knows[group]
    }

    /// The part to build next if `asked` is thought of; `persons` are the ships of the people. The chooser asks for
    /// structurals, which are only built if nothing else is of use.
    pub fn next(&self, asked: usize, persons: &[Rival]) -> NextPart {
        if self.ship.launched {
            return NextPart::Launched;
        }
        let dates = persons.iter().map(|p| p.arrives).filter(|&y| y > 0);
        let first = dates.min().unwrap_or(9999);
        let own = self.ship.arrives;
        let ahead = own != 0 && own - self.year < SOON && own < first;
        let wanted =
            |group: usize| self.short(group) && self.may(group) && !(group == COMPONENT && ahead);
        let mut group = asked;
        if asked == STRUCTURAL || !wanted(asked) {
            let found = [MODULE, COMPONENT, STRUCTURAL]
                .into_iter()
                .find(|&g| wanted(g));
            group = found.unwrap_or(asked);
        }
        let mut rivals = persons.iter();
        let chased = group == STRUCTURAL
            && rivals.any(|p| p.launched && p.arrives <= self.arrival)
            && self.there(COMPONENT) < COMPONENTS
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

/// What the chooser reads of the ships. `None` in its place: the game has no ships, and nobody builds one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ships {
    /// The race is on, Apollo stands, and the civ has not launched (`0x49f84d`).
    pub open: bool,
    /// The answer of [`Plan::next`] for structurals is a part.
    pub useful: bool,
    /// The city's owner is a person, and has 38 structurals or more.
    pub person_has_the_frame: bool,
    /// A person has begun a ship (`0x487cfd`); one has launched, and the game is not over (`0x607640` bit 2).
    pub begun: bool,
    pub launched: bool,
    /// The parts at their price: the civ's own, and those of the first person by rank (`0x607770`).
    pub worth: i32,
    pub leading_worth: i32,
}

/// What it reads besides them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Site {
    pub policy: i8,
    pub landmass_marked: bool,
    pub at_war: bool,
    /// See [`super::home_improvements::HomeImprovementInputs::race`].
    pub race: u8,
    pub difficulty: u8,
    /// The city lacks more than one defender (`-0x2b0`).
    pub undefended: bool,
    /// The civ's other cities at work on parts, and the people's.
    pub own_cities: i32,
    pub persons_cities: i32,
    pub disorder: bool,
    /// Twice the shields less the support, and the most any city of the civ has (`0x5f7370`).
    pub shields: i32,
    pub best_shields: i32,
}

/// `0x482338..0x4826b5`: the points of a structural, which stands for any part, and whether what was best until now is forgotten.
pub fn points(ships: &Ships, site: &Site) -> (ImprovementPoints, bool) {
    let mut raw = ImprovementPoints {
        points: NO_CANDIDATE,
        marked: false,
    };
    if !ships.useful || ships.person_has_the_frame {
        return (raw, false);
    }
    raw.points = if ships.begun { 2 } else { 4 };
    if site.policy != 0 && !site.landmass_marked {
        raw.marked = site.at_war;
    }
    if site.race > 1 && site.difficulty != 0 {
        raw.points -= 1 + i32::from(ships.launched);
        if !site.undefended {
            raw.marked = site.at_war;
        }
    }
    let behind = site.own_cities == 0
        || site.persons_cities >= site.own_cities && ships.leading_worth >= ships.worth
        || ships.launched;
    let strong = site.best_shields >> 1 <= site.shields || site.shields >= 20;
    (
        raw,
        behind && !site.disorder && site.difficulty != 0 && strong,
    )
}

impl ImprovementBest {
    /// The part takes the place of whatever was chosen, but not in the advice about buildings.
    pub fn forget(&mut self) {
        self.overall = Candidate {
            score: NO_CANDIDATE,
            ..self.overall
        };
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
            let next = match plan.next(h[4] as usize, &persons) {
                NextPart::Launched => -1,
                NextPart::Nothing => -2,
                NextPart::Group(k) => k as i32,
            };
            assert_eq!(next.to_string(), f[5], "{line}");
            seen[(next + 2) as usize] += 1;
        }
        assert_eq!(seen, [550, 449, 1403, 1471, 627]);
    }
}
