//! What the Foreign Minister knows (`REPORTFOREIGN`, `0x4271e1`): the person's standing, how each civ in contact likes
//! them, and what an embassy tells (`INTELLCITY`, `0x426d1a`). To be looked at only: nothing changes and nothing is kept.

use super::*;

const CONTACT: u32 = 1;
const EMBASSY: u32 = 0x80;
const PALACE: usize = 1;
/// Marco Polo's Embassy and the United Nations (`0x427331`).
const EMBASSIES_EVERYWHERE: [usize; 2] = [9, 24];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForeignReport {
    /// 0 (pathetic) to 6 (supreme), the original's labels 236 to 242.
    pub power: u8,
    /// 0 (spotless) to 7 (atrocious), the original's labels 228 to 235.
    pub reputation: u8,
    pub civs: Vec<ForeignCiv>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForeignCiv {
    pub civ: u8,
    /// How it is ruled, for the title of its leader alone, which the original gives of every civ in contact (`0x4274e1`).
    pub ruled: u8,
    /// The line of `@ATTITUDES`, 0 for worship to 8; `None` where the game's rules for the computer civs have no moods.
    pub mood: Option<u8>,
    /// What the embassy tells; without one nothing.
    pub known: Option<Intelligence>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Intelligence {
    pub government: u8,
    pub treasury: i32,
    /// Advances that they have and the person lacks, and the other way.
    pub theirs: Vec<usize>,
    pub ours: Vec<usize>,
    pub cities: Vec<ForeignCity>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForeignCity {
    pub name: String,
    pub size: u16,
    pub capital: bool,
    /// The wonder that it builds.
    pub wonder: Option<usize>,
}

/// Whether the person is told what `civ` has: by an embassy, or by a wonder that is one everywhere.
pub(super) fn tells(world: &crate::WorldState, rules: &tot_kit::Rules, us: u8, civ: u8) -> bool {
    let word = world.diplomacy.get(usize::from(us));
    let word = word.map_or(0, |words| words[usize::from(civ)]);
    let mut everywhere = EMBASSIES_EVERYWHERE.iter();
    word & EMBASSY != 0 || everywhere.any(|&w| world.has_active_wonder(rules, us, w))
}

impl HumanSession {
    pub fn foreign_report(&self) -> ForeignReport {
        let world = &self.game.world;
        let me = usize::from(self.human);
        let words = world.diplomacy.get(me).copied().unwrap_or_default();
        let tells = |civ: u8| tells(world, &self.game.rules, self.human, civ);
        let met = (1..8u8).filter(|&c| c != self.human);
        let met = met.filter(|&c| words[usize::from(c)] & CONTACT != 0);
        let met = met.filter(|&c| world.ai_state.alive_mask & (1 << c) != 0);
        ForeignReport {
            power: world.ai_state.power_ranks[me].clamp(1, 7) - 1,
            reputation: world.ai_state.reputation[me].min(7),
            civs: met
                .map(|civ| ForeignCiv {
                    civ,
                    ruled: world.governments[usize::from(civ)],
                    mood: world.mood_towards(&self.game.rules, civ, self.human),
                    known: tells(civ).then(|| self.intelligence(civ)),
                })
                .collect(),
        }
    }

    fn intelligence(&self, civ: u8) -> Intelligence {
        let world = &self.game.world;
        let (me, them) = (usize::from(self.human), usize::from(civ));
        let knows = |c: usize, t: usize| world.techs[c][t / 8] >> (t % 8) & 1 != 0;
        let only = |a: usize, b: usize| {
            (0..tot_kit::MOST_ADVANCES)
                .filter(|&t| knows(a, t) && !knows(b, t))
                .collect()
        };
        let cities = world.cities.iter();
        let cities = cities.filter(|c| c.city_id != 0 && c.owner & 15 == u16::from(civ));
        Intelligence {
            government: world.governments[them],
            treasury: world.treasury[them],
            theirs: only(them, me),
            ours: only(me, them),
            cities: cities
                .map(|c| ForeignCity {
                    name: c.name.clone(),
                    size: c.size & 0xff,
                    capital: c.has_building(PALACE),
                    wonder: usize::try_from(-40 - i32::from(c.building)).ok(),
                })
                .collect(),
        }
    }
}
