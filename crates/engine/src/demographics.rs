//! The figures of two reports that show the whole world: Demographics (F11, `0x429d77` with the ranks of `0x429b15`) and the
//! Top Five Cities (F8, `0x42954b`), from the unpatched `civ2.bak`. *Native*: `tools/report_windows_check.py`, 400 whole
//! windows and 600 choices, replayed below. They are only shown; no rule asks for them.
use crate::pollution::{burdens, HOOVER_DAM};
use crate::WorldState;
use tot_kit::Rules;

/// The lines in the original's order. Each has its label from `0x175` on in `Labels.txt`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line {
    Approval,
    Population,
    Gnp,
    Goods,
    Land,
    Literacy,
    Disease,
    Pollution,
    LifeExpectancy,
    FamilySize,
    MilitaryService,
    Income,
    Productivity,
}

pub const LINES: [Line; 13] = [
    Line::Approval,
    Line::Population,
    Line::Gnp,
    Line::Goods,
    Line::Land,
    Line::Literacy,
    Line::Disease,
    Line::Pollution,
    Line::LifeExpectancy,
    Line::FamilySize,
    Line::MilitaryService,
    Line::Income,
    Line::Productivity,
];

impl Line {
    /// The fewer the better.
    fn is_a_plague(self) -> bool {
        matches!(self, Line::Disease | Line::Pollution)
    }
}

const ALPHABET: usize = 1;
const WRITING: usize = 0x58;
const LITERACY: usize = 0x2b;
const UNIVERSITY: usize = 0x55;
const MEDICINE: usize = 0x32;
const PYRAMIDS: usize = 0;
const CURE_FOR_CANCER: usize = 27;
/// Marco Polo's Embassy and the United Nations tell what embassies do (`0x429c82`, `0x429c9a`).
const EMBASSIES_EVERYWHERE: [usize; 2] = [9, 24];
const EMBASSY: u32 = 0x80;
const GRANARY: usize = 3;
const AQUEDUCT: usize = 9;
const SEWER_SYSTEM: usize = 23;
const LIBRARY: usize = 6;
const UNIVERSITY_BUILDING: usize = 12;
/// Soldiers of the word `0x5f690e`: units whose role is at most this.
const LAST_ARMED_ROLE: u8 = 4;
/// The most a population counts in units of 10,000 (`0x42fc94`).
const MOST_PEOPLE: i32 = 32_000;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CivFacts {
    /// Alphabet, Writing, Literacy, University; and Medicine.
    pub letters: [bool; 4],
    pub medicine: bool,
    pub pyramids: bool,
    pub cure: bool,
    pub soldiers: i32,
    /// How many advances it knows.
    pub advances: i32,
    /// The squares it owns.
    pub land: i32,
}

/// A city after it has been worked out anew.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CityFacts {
    pub owner: usize,
    pub size: i32,
    pub happy: i32,
    pub unhappy: i32,
    pub luxuries: i32,
    pub tax: i32,
    pub food: i32,
    pub shields: i32,
    pub trade: i32,
    /// [`crate::pollution::burdens`].
    pub divisor: i32,
    pub factor: i32,
    pub granary: bool,
    pub aqueduct: bool,
    pub sewer: bool,
    pub library: bool,
    pub university: bool,
}

/// One line of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shown {
    pub line: Line,
    /// The person's own figure; the family size in tenths.
    pub own: i32,
    /// 1 for the best.
    pub rank: u8,
    /// Whose the best is and its figure, the family size whole; `None` where it is the person's own.
    pub best: Option<(u8, i32)>,
}

/// The figures of all civs in one line.
fn figures(line: Line, civs: &[CivFacts; 8], cities: &[CityFacts]) -> [i32; 8] {
    std::array::from_fn(|c| {
        let civ = &civs[c];
        let sum = |f: &dyn Fn(&CityFacts) -> i32| -> i32 {
            cities.iter().filter(|k| k.owner == c).map(f).sum()
        };
        // Nobody divides by nothing: one more than there are.
        let people = 1 + sum(&|k| k.size);
        let income = || sum(&|k| 2 * k.luxuries + k.tax);
        let disease = || {
            let sheltered = sum(&|k| {
                let ways = [k.granary || civ.pyramids, k.aqueduct, k.sewer];
                k.size * ways.iter().filter(|&&w| w).count() as i32
            });
            let ill = 50 * people / (sheltered + people);
            let ill = if civ.medicine { ill / 2 } else { ill };
            if civ.cure {
                ill / 2
            } else {
                ill
            }
        };
        let dirt = || {
            sum(&|k| {
                let smoke = k.shields / k.divisor.max(1) - 20;
                (smoke + k.size * k.factor / 4).max(0)
            })
        };
        match line {
            Line::Approval => 50 * sum(&|k| k.size + k.happy - k.unhappy) / people,
            Line::Population => {
                let all = sum(&|k| (k.size * (k.size + 1) / 2).max(1));
                all.clamp(1, MOST_PEOPLE)
            }
            Line::Gnp => income(),
            Line::Goods => sum(&|k| k.shields),
            Line::Land => civ.land,
            Line::Literacy => {
                let schools = |k: &CityFacts| i32::from(k.library) + i32::from(k.university);
                let read = 2 * (2 * people + sum(&|k| k.size * schools(k))) / people;
                let doubled = civ.letters.iter().filter(|&&l| l).count();
                (read << doubled).clamp(0, 100)
            }
            Line::Disease => disease(),
            Line::Pollution => dirt(),
            Line::LifeExpectancy => (1800 / (disease() + 20) - 10 * dirt() / people).clamp(20, 99),
            Line::FamilySize => 40 * sum(&|k| k.food - 2 * k.size) / people + 20,
            Line::MilitaryService => 10 * civ.soldiers / people,
            // Where the product could grow too large the division comes first.
            Line::Income if income() < 30_000 / (civ.advances + 1) => {
                civ.advances * income() / people
            }
            Line::Income => income() / people * civ.advances,
            Line::Productivity => 10 * sum(&|k| k.shields + k.trade + k.food) / people,
        }
    })
}

/// The window of civ `own`. `alive` has a bit for each civ in play, and `told` says of which others one hears.
pub fn window(
    own: u8,
    alive: u8,
    told: impl Fn(u8) -> bool,
    civs: &[CivFacts; 8],
    cities: &[CityFacts],
) -> [Shown; 13] {
    LINES.map(|line| {
        let mut all = figures(line, civs, cities);
        let shown = all[usize::from(own)];
        if line == Line::FamilySize {
            all = all.map(|v| v / 10);
        }
        if line.is_a_plague() {
            all = all.map(|v| -v);
        }
        let others = (1..8u8).filter(|c| alive >> c & 1 != 0);
        let ahead = others
            .clone()
            .filter(|&c| all[usize::from(c)] > all[usize::from(own)]);
        let rank = 1 + ahead.count() as u8;
        // The first of the best; below this nobody is (`0x429b25`).
        let (mut best, mut whose) = (-9999, own);
        for c in others {
            if all[usize::from(c)] > best {
                (best, whose) = (all[usize::from(c)], c);
            }
        }
        // The plagues are turned back, and with them whatever else is not above nothing (`0x429c0d`).
        let best = if best <= 0 { -best } else { best };
        let best = (whose != own && told(whose)).then_some((whose, best));
        Shown {
            line,
            own: shown,
            rank,
            best,
        }
    })
}

/// What a city counts for among the first five: its size, more with happy and less with unhappy citizens, and ten for each
/// wonder.
fn points(size: i32, happy: i32, unhappy: i32, wonders: usize) -> i32 {
    size + happy - unhappy + 10 * wonders as i32
}

/// The five with the most points, the first first; of equals the one in the earlier slot. A city below nothing is none.
fn first_five(cities: impl Iterator<Item = (usize, i32)>) -> Vec<(usize, i32)> {
    let mut all: Vec<_> = cities.filter(|c| c.1 >= 0).collect();
    all.sort_by_key(|&(slot, points)| (std::cmp::Reverse(points), slot));
    all.truncate(5);
    all
}

impl WorldState {
    fn city_facts(&self, rules: &Rules, index: usize) -> CityFacts {
        let city = &self.cities[index];
        let civ = (city.owner & 15) as u8;
        let output = self.city_output(rules, index);
        let finance = self.city_finance(rules, index);
        let mood = self.city_happiness_stages_with_luxuries(rules, index, finance.luxuries)[4];
        let hoover = self.has_active_wonder(rules, civ, HOOVER_DAM);
        let (divisor, factor) = burdens(city, hoover, |a| self.knows_advance_native(civ, a));
        CityFacts {
            owner: usize::from(civ),
            size: i32::from(city.size),
            happy: mood.happy,
            unhappy: mood.unhappy,
            luxuries: finance.luxuries,
            tax: finance.taxes,
            food: output.food,
            shields: output.shields,
            // The total `0x653850` still has what corruption takes: whoever wants the rest subtracts `0x653800`, and this
            // window does not (*static*, `0x42a012`).
            trade: output.trade + output.corruption,
            divisor,
            factor,
            granary: city.has_building(GRANARY),
            aqueduct: city.has_building(AQUEDUCT),
            sewer: city.has_building(SEWER_SYSTEM),
            library: city.has_building(LIBRARY),
            university: city.has_building(UNIVERSITY_BUILDING),
        }
    }

    /// F11 for civ `own`.
    pub(crate) fn demographics(&self, rules: &Rules, own: u8) -> [Shown; 13] {
        let live = |k: &usize| self.cities[*k].city_id != 0 && self.cities[*k].map_id == 0;
        let cities = (0..self.cities.len()).filter(live);
        let cities: Vec<CityFacts> = cities.map(|k| self.city_facts(rules, k)).collect();
        let owners = self.owners_after_the_pass_of(own);
        let civs = std::array::from_fn(|c| {
            let civ = c as u8;
            let knows = |a: usize| self.knows_advance_native(civ, a);
            let soldiers = self.units.iter().filter(|u| {
                let role = rules.unit_role(usize::from(u.type_id)).unwrap_or(0);
                u.id != 0 && u.owner == civ && role <= LAST_ARMED_ROLE
            });
            CivFacts {
                letters: [ALPHABET, WRITING, LITERACY, UNIVERSITY].map(knows),
                medicine: knows(MEDICINE),
                pyramids: self.has_active_wonder(rules, civ, PYRAMIDS),
                cure: self.has_active_wonder(rules, civ, CURE_FOR_CANCER),
                soldiers: soldiers.count() as i32,
                advances: i32::from(self.research[c].acquired),
                land: owners.iter().filter(|&&o| o == civ).count() as i32,
            }
        });
        let words = self.diplomacy.get(usize::from(own)).copied();
        let words = words.unwrap_or_default();
        let everywhere = EMBASSIES_EVERYWHERE
            .iter()
            .any(|&w| self.has_active_wonder(rules, own, w));
        let told = |c: u8| everywhere || words[usize::from(c)] & EMBASSY != 0;
        window(own, self.ai_state.alive_mask, told, &civs, &cities)
    }

    /// F8: the slots of the first five cities.
    pub(crate) fn top_five(&self, rules: &Rules) -> Vec<usize> {
        let live = |(_, c): &(usize, &crate::City)| c.city_id != 0 && c.map_id == 0;
        let cities = self.cities.iter().enumerate().filter(live);
        let points = cities.map(|(slot, city)| {
            let luxuries = self.city_finance(rules, slot).luxuries;
            let mood = self.city_happiness_stages_with_luxuries(rules, slot, luxuries)[4];
            let wonders = self.wonders.iter().filter(|&&w| w == slot as i16).count();
            let points = points(city.size.into(), mood.happy, mood.unhappy, wonders);
            (slot, points)
        });
        first_five(points).into_iter().map(|c| c.0).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers(s: &str) -> Vec<i32> {
        s.split(':').map(|n| n.parse().unwrap()).collect()
    }

    fn lines(file: &str) -> impl Iterator<Item = (Vec<&str>, &str)> {
        let cases = file.lines().filter(|l| !l.starts_with('#'));
        cases.map(|l| {
            let (case, result) = l.split_once(" -> ").unwrap();
            (case.split(" | ").collect(), result)
        })
    }

    /// Trade goes in with what corruption takes, and the person's land with the free tiles that its cities work.
    #[test]
    fn the_figures_are_those_the_original_reads() {
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let rules = tot_kit::parse_rules(&format!(
            "{}\n{}",
            include_str!("../tests/fixtures/campaign-rules.txt"),
            include_str!("../tests/fixtures/builtin-settings.txt")
        ));
        (w.cities[0].city_id, w.cities[0].map_id) = (100, 0);
        let own = (w.cities[0].owner & 15) as u8;
        w.cities[0].worked = u32::MAX >> 11;
        w.cities[0].buildings = Default::default();
        w.map.improvements.iter_mut().for_each(|i| *i |= 0x10);
        w.map.terrain.fill(1);
        let output = w.city_output(&rules, 0);
        assert!(output.corruption > 0, "{output:?}");
        let trade = output.trade + output.corruption;
        assert_eq!(w.city_facts(&rules, 0).trade, trade);
        // Nobody's before; then what is worked and has nobody on it.
        w.map.owner.fill(15);
        w.units.clear();
        let after = w.owners_after_the_pass_of(own);
        let mine = after.iter().filter(|&&o| o == own).count();
        assert!(mine > 1, "{mine}");
        let land = |w: &WorldState| w.demographics(&rules, own).map(|s| (s.line, s.own));
        assert!(land(&w).contains(&(Line::Land, mine as i32)));
        assert_eq!(w.owners_after_the_pass_of(own ^ 1), w.map.owner);
        assert!(w.map.owner.iter().all(|&o| o == 15), "it only looks");
    }

    #[test]
    fn native_top_five_vectors() {
        let file = include_str!("../../../docs/evidence/top-five-vectors.txt");
        let mut cases = 0;
        for (case, result) in lines(file) {
            let wonders: Vec<i32> = (case[1].split(' ').map(|w| w.parse().unwrap())).collect();
            let cities = case[0].split(',').filter(|c| *c != "-").map(numbers);
            let cities = cities.enumerate().filter(|(_, c)| c[0] != 0);
            let first = first_five(cities.map(|(slot, c)| {
                let own = wonders.iter().filter(|&&w| w == slot as i32).count();
                (slot, points(c[1], c[2], c[3], own))
            }));
            let native = result.split(' ').map(numbers).filter(|c| c[0] != -1);
            let native: Vec<_> = native.map(|c| (c[0] as usize, c[1])).collect();
            assert_eq!(first, native, "{case:?}");
            cases += 1;
        }
        assert_eq!(cases, 600);
    }

    #[test]
    fn native_demographics_vectors() {
        let file = include_str!("../../../docs/evidence/demographics-vectors.txt");
        let bit = |n: i32, k: usize| n >> k & 1 != 0;
        let mut cases = 0;
        for (case, result) in lines(file) {
            let (own, alive) = case[0].split_once(' ').unwrap();
            let (own, alive): (u8, u8) = (own.parse().unwrap(), alive.parse().unwrap());
            let all: Vec<_> = case[1].split(' ').map(numbers).collect();
            let civs: [CivFacts; 8] = std::array::from_fn(|c| CivFacts {
                letters: std::array::from_fn(|k| bit(all[c][0], k)),
                medicine: bit(all[c][0], 4),
                pyramids: bit(all[c][1], 0),
                cure: bit(all[c][1], 1),
                soldiers: all[c][2],
                advances: all[c][3],
                land: all[c][4],
            });
            let me = &all[usize::from(own)];
            let told = |c: u8| me[1] & 12 != 0 || bit(me[5], c.into());
            let cities = case[2].split(' ').filter(|c| *c != "-").map(numbers);
            let cities: Vec<CityFacts> = cities
                .filter(|c| c[0] != 0)
                .map(|c| CityFacts {
                    owner: c[1] as usize,
                    size: c[2],
                    happy: c[3],
                    unhappy: c[4],
                    luxuries: c[5],
                    tax: c[6],
                    food: c[7],
                    shields: c[8],
                    trade: c[9],
                    divisor: c[10],
                    factor: c[11],
                    granary: bit(c[12], 0),
                    aqueduct: bit(c[12], 1),
                    sewer: bit(c[12], 2),
                    library: bit(c[12], 3),
                    university: bit(c[12], 4),
                })
                .collect();
            let shown = window(own, alive, told, &civs, &cities);
            let words = shown.map(|s| {
                let figure = match s.line {
                    // It is worded by a routine of its own, which the probe leaves out.
                    Line::Population => "p".into(),
                    Line::FamilySize => format!("{}.{}", s.own / 10, s.own % 10),
                    _ => s.own.to_string(),
                };
                let best = s.best.map_or("-".into(), |(c, n)| format!("{c}={n}"));
                format!("{figure}:{}:{best}", s.rank)
            });
            assert_eq!(words.join(" "), result, "{case:?}");
            cases += 1;
        }
        assert_eq!(cases, 400);
    }
}
