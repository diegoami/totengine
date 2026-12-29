//! What the original's AI decides about the spaceship (#97), from the unpatched `civ2.bak` (`tools/ai_space_check.py`:
//! 4,500 native contexts): whether a person may be first in space (`0x5537c9`), which part a civ builds next (`0x55281f`),
//! and whether a computer launches (`0x5530eb..0x553464`).
//!
//! The AI has no moment of its own for the launch: it decides inside `0x552c3e`, the routine that adds a finished part.
//! The ship itself, its structure, chance and travel, is not here; its answers are inputs.
//!
//! **Native quirk, ported.** On the two highest levels a computer looks whether another computer's ship is under way, but
//! compares the arrival with that of civ 0, the barbarians', which is always 0; so nobody ever holds back for it.

/// The kinds of parts, in the order of the improvements 36 to 38.
pub const STRUCTURAL: usize = 0;
pub const COMPONENT: usize = 1;
pub const MODULE: usize = 2;

/// A launch needs this chance of success in per cent; more than the second is reason enough.
const FAIR: i32 = 40;
const GOOD: i32 = 75;
/// A person with a ship and so much gold will soon finish it.
const RICH: i32 = 1000;
/// Components can wait for a ship of the civ's own that arrives within so many years.
const SOON: i32 = 15;

/// What of a civ's record counts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Racer {
    /// Bits 0 and 1 of its ship's flags: there is one; it has been launched.
    pub ship: bool,
    pub launched: bool,
    /// The year of arrival; 0 for none. For a ship not launched yet it is the year in which it would come as it is.
    pub arrives: i32,
    /// Structurals, then two of the components' and three of the modules' counts.
    pub parts: [i16; 6],
    /// It knows the advance of the structurals.
    pub space_flight: bool,
    pub gold: i32,
    /// The byte `0x607772`.
    pub rank: u8,
}

fn has(mask: u8, civ: usize) -> bool {
    mask >> civ & 1 != 0
}

/// `0x55376f`: the race is open once the Apollo Program stands (its city is not -1), or a person has been told of it.
pub fn race_is_open(scenario: bool, apollo: bool, told: u8, human_mask: u8) -> bool {
    !scenario && (apollo || told & human_mask != 0)
}

/// `0x5537c9`: whether `civ`, a computer's, has a person's ship to fear. `costs` are the shield rows of the kinds.
pub fn fears_a_person(
    civ: usize,
    human_mask: u8,
    difficulty: u8,
    costs: [u8; 3],
    civs: &[Racer; 8],
) -> bool {
    if civs[civ].launched || difficulty == 0 || has(human_mask, civ) {
        return false;
    }
    let persons = || (1..8).filter(|&c| has(human_mask, c)).map(|c| &civs[c]);
    let worth = |racer: &Racer| -> i32 {
        let parts = racer.parts.iter().enumerate();
        parts
            .map(|(k, &n)| i32::from(n) * i32::from(costs[k.div_ceil(2).min(MODULE)]))
            .sum()
    };
    persons().any(|p| p.launched)
        || persons().any(|p| p.space_flight && worth(p) >= worth(&civs[civ]))
}

/// The ship's own answers for one kind of part.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Need {
    pub there: i32,
    pub wanted: i32,
    /// The civ may build one more (`0x553a60`).
    pub may: bool,
}

/// What only the wish to be faster than a person asks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Faster {
    /// The components are complete (`0x553a10`); the civ knows their advance.
    pub complete: bool,
    pub knows: bool,
    /// Propulsion and fuel: there, and wanted (`0x5515d0`).
    pub thrust: (i32, i32),
    pub fuel: (i32, i32),
}

/// `0x55281f`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NextPart {
    /// The ship is under way.
    Launched,
    Nothing,
    Kind(usize),
}

/// The part `civ` builds next. `arrival` is the year in which the ship as it is would come, `year` the present one.
pub fn next_part(
    civ: usize,
    human_mask: u8,
    (year, arrival): (i32, i32),
    civs: &[Racer; 8],
    needs: [Need; 3],
    faster: Faster,
) -> NextPart {
    let own = &civs[civ];
    if own.launched {
        return NextPart::Launched;
    }
    let persons = || (1..8).filter(|&c| has(human_mask, c)).map(|c| &civs[c]);
    let first = persons().map(|p| p.arrives).filter(|&y| y > 0);
    let first = first.min().unwrap_or(9999).min(9999);
    let ahead = own.arrives != 0 && own.arrives - year < SOON && own.arrives < first;
    let short = |kind: usize| needs[kind].there < needs[kind].wanted;
    let other = short(MODULE) || !ahead && short(COMPONENT);
    let mut kind = STRUCTURAL;
    if other || !short(STRUCTURAL) || !needs[STRUCTURAL].may {
        let wanted = |&k: &usize| needs[k].may && !(k == COMPONENT && ahead) && short(k);
        kind = [MODULE, COMPONENT]
            .into_iter()
            .find(wanted)
            .unwrap_or(STRUCTURAL);
    }
    let rival = || persons().any(|p| p.launched && p.arrives <= arrival);
    if kind == STRUCTURAL && rival() && !faster.complete && faster.knows {
        let little = |(there, wanted): (i32, i32)| there <= wanted;
        if little(faster.thrust) || little(faster.fuel) {
            return NextPart::Kind(COMPONENT);
        }
    }
    if needs[kind].may {
        NextPart::Kind(kind)
    } else {
        NextPart::Nothing
    }
}

/// Whether the computer's `civ` launches now that a part is added. `chance` is the ship's, `limits` are the most
/// structurals, propulsion and fuel units a ship has.
pub fn launches(
    civ: usize,
    human_mask: u8,
    difficulty: u8,
    chance: i32,
    limits: [i32; 3],
    civs: &[Racer; 8],
) -> bool {
    let own = &civs[civ];
    if has(human_mask, civ) || own.launched || chance < FAIR {
        return false;
    }
    if (0..3).all(|k| i32::from(own.parts[k]) >= limits[k]) {
        return true;
    }
    let persons = || (1..8).filter(|&c| has(human_mask, c)).map(|c| &civs[c]);
    let rival = persons().filter(|p| p.launched).map(|p| p.arrives).min();
    if let Some(theirs) = rival {
        return theirs > own.arrives;
    }
    let computers = || (1..8).filter(|&c| c != civ && !has(human_mask, c));
    let beaten = |c: usize| civs[c].launched && civs[0].arrives > civs[c].arrives;
    if difficulty >= 4 && computers().any(beaten) {
        return false;
    }
    chance > GOOD || persons().any(|p| own.rank < p.rank || p.ship && p.gold >= RICH)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers(text: &str) -> Vec<i32> {
        text.split(':').map(|n| n.parse().unwrap()).collect()
    }

    fn racers(text: &str, read: impl Fn(&[i32]) -> Racer) -> [Racer; 8] {
        let all: Vec<Racer> = text.split(',').map(|c| read(&numbers(c))).collect();
        all.try_into().unwrap()
    }

    fn parts(n: &[i32]) -> [i16; 6] {
        std::array::from_fn(|k| n[k] as i16)
    }

    #[test]
    fn native_ai_space_vectors() {
        let text = include_str!("../../../../docs/evidence/ai-space-vectors.txt");
        let (mut races, mut launched, mut kinds) = (0, 0, [0; 5]);
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = line.split(' ').collect();
            let h = numbers(f[1]);
            let (civ, humans) = (h[0] as usize, h[1] as u8);
            let answer: i32 = f.last().unwrap().parse().unwrap();
            let flags = |n: i32| (n & 1 != 0, n & 2 != 0);
            match f[0] {
                "R" => {
                    let costs = numbers(f[2]);
                    let civs = racers(f[3], |n| Racer {
                        ship: flags(n[0]).0,
                        launched: flags(n[0]).1,
                        parts: parts(&n[1..]),
                        space_flight: n[7] != 0,
                        ..Racer::default()
                    });
                    let open = race_is_open(h[4] & 0x80 != 0, h[5] != -1, h[6] as u8, humans);
                    let costs = [0, 1, 2].map(|k: usize| costs[k] as u8);
                    let fears = fears_a_person(civ, humans, h[2] as u8, costs, &civs);
                    // The rules may leave the race out (`0x607640 & 2`).
                    let mine = open && h[3] & 2 == 0 && fears;
                    assert_eq!(i32::from(mine), answer, "{line}");
                    races += answer;
                }
                "N" => {
                    let civs = racers(f[2], |n| Racer {
                        launched: flags(n[0]).1,
                        arrives: n[1],
                        ..Racer::default()
                    });
                    let needs: Vec<Need> = (f[3].split(',').map(numbers))
                        .map(|n| Need {
                            there: n[0],
                            wanted: n[1],
                            may: n[2] != 0,
                        })
                        .collect();
                    let m = numbers(f[4]);
                    let faster = Faster {
                        complete: m[0] != 0,
                        knows: m[1] != 0,
                        thrust: (m[2], m[3]),
                        fuel: (m[4], m[5]),
                    };
                    let needs = needs.try_into().unwrap();
                    let next = next_part(civ, humans, (h[2], h[3]), &civs, needs, faster);
                    let mine = match next {
                        NextPart::Launched => -1,
                        NextPart::Nothing => -2,
                        NextPart::Kind(k) => k as i32,
                    };
                    assert_eq!(mine, answer, "{line}");
                    kinds[(answer + 2) as usize] += 1;
                }
                _ => {
                    let civs = racers(f[3], |n| Racer {
                        ship: flags(n[0]).0,
                        launched: flags(n[0]).1,
                        arrives: n[1],
                        parts: parts(&n[2..]),
                        gold: n[8],
                        rank: n[9] as u8,
                        ..Racer::default()
                    });
                    let limits = numbers(f[2]).try_into().unwrap();
                    let goes = launches(civ, humans, h[2] as u8, h[3], limits, &civs);
                    assert_eq!(i32::from(goes), answer, "{line}");
                    launched += answer;
                }
            }
        }
        assert_eq!(
            (races, launched, kinds),
            (335, 719, [315, 101, 627, 86, 371])
        );
    }
}
