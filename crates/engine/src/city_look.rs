//! Which picture of the `Cities` sheet a city has: the original's routine `0x53805c`. *Native*,
//! `tools/city_look_check.py`, `docs/evidence/city-look-vectors.txt`. Only what is seen; no rule asks for it.
use crate::restart::LEADERS;
use crate::WorldState;
use tot_kit::Rules;

const PALACE: usize = 1;
const CITY_WALLS: usize = 8;
const GREAT_WALL: usize = 6;
const RENAISSANCE: u8 = 6;
const INDUSTRIAL: u8 = 4;
const MODERN: u8 = 5;

/// A place on the sheet: the row of a style (0 to 3) or an era, one of four sizes, and the walled half.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CityLook {
    pub row: u8,
    pub column: u8,
    pub walled: bool,
}

/// The row: the civ's style, and each era that it has reached in the place of the last. Invention, Industrialization, and
/// Automobile with Electronics; in the Fantasy game three advances of its own. The barbarians (civ 0) know nothing.
pub(crate) fn row(civ: u8, style: u8, fantasy: bool, techs: &tot_kit::KnownAdvances) -> u8 {
    let knows = |a: usize| civ != 0 && techs[a / 8] >> (a % 8) & 1 != 0;
    let (renaissance, industrial, modern) = if fantasy {
        (knows(94), knows(93), knows(91))
    } else {
        (knows(38), knows(37), knows(5) && knows(24))
    };
    match (modern, industrial, renaissance) {
        (true, ..) => MODERN,
        (_, true, _) => INDUSTRIAL,
        (_, _, true) => RENAISSANCE,
        _ => style,
    }
}

/// Whose faces a civ's citizens have in `People`: 0 ancient, 1 renaissance, 2 industrial, 3 modern (`0x43ab23`, *static*).
pub fn age_of_faces(techs: &[u8]) -> u8 {
    let knows = |a: usize| techs.get(a / 8).is_some_and(|b| b >> (a % 8) & 1 != 0);
    match () {
        _ if knows(24) && knows(5) => 3,
        _ if knows(37) => 2,
        _ if knows(38) && knows(60) => 1,
        _ => 0,
    }
}

/// The column of a city of `size`; a capital that `grand` is said of has the next one.
fn column(row: u8, size: u16, grand: bool) -> u8 {
    let steps = match row {
        0..=3 => [3, 5, 7],
        INDUSTRIAL => [4, 7, 10],
        _ => [4, 10, 18],
    };
    let column = steps.iter().filter(|&&s| size > s).count() as u8;
    (column + u8::from(grand)).min(3)
}

/// Whether the palace shows: to its own player, and at the three lowest levels that of a computer's civ.
fn grand(palace: bool, own: bool, difficulty: u8, person: bool) -> bool {
    palace && (own || difficulty <= 2 && !person)
}

/// Where the style of a scenario's or a saved game's civs comes from.
#[derive(Debug, Clone, Default)]
pub struct CityStyles {
    /// The style in each leader's row of the Rules.
    leaders: Vec<u8>,
    /// In a saved game, a person's own choice.
    chosen: [Option<u8>; 8],
}

impl CityStyles {
    /// For the game that began from this file; a generated game has its own.
    pub fn of(rules: &Rules, file: &[u8]) -> Self {
        let chosen = match tot_kit::parse_sav(file) {
            // The dialog before a scenario writes the leader's own (`0x4186a4..0x4186cd`).
            Ok(save) if !crate::scenario::is_scenario_file(&save) => std::array::from_fn(|c| {
                let person = save.human_mask >> c & 1 != 0;
                Some(save.city_styles[c]).filter(|&s| person && s < 4)
            }),
            _ => [None; 8],
        };
        let rows = crate::tribes::tribe_rows(rules);
        let leaders = rows.iter().take(LEADERS).map(|r| r.style.min(3)).collect();
        Self { leaders, chosen }
    }
}

impl WorldState {
    /// The picture of `owner`'s city of `size` at `at`. `None` in a generated game without tribes, whose civs have no style.
    /// `viewer` is the civ that looks.
    pub(crate) fn city_look(
        &self,
        rules: &Rules,
        styles: &CityStyles,
        viewer: u8,
        owner: u8,
        size: u16,
        at: (u16, u16),
    ) -> Option<CityLook> {
        let world = self;
        let civ = usize::from(owner & 7);
        let own = world.civs.iter().find(|c| c.id == owner);
        let style = own
            .and_then(|c| c.style)
            .or(styles.chosen[civ])
            .or_else(|| {
                let leader = usize::try_from(world.ai_state.leader_ids[civ]).ok()?;
                styles.leaders.get(leader).copied()
            })?;
        let city = (world.cities.iter())
            .find(|c| c.city_id != 0 && (c.x, c.y) == at && c.owner & 7 == u16::from(owner & 7));
        let has = |b: usize| city.is_some_and(|c| c.has_building(b));
        let person = world.human_mask >> civ & 1 != 0;
        let row = row(owner & 7, style, world.game_mode == 2, &world.techs[civ]);
        let grand = grand(has(PALACE), owner == viewer, world.difficulty, person);
        Some(CityLook {
            row,
            column: column(row, size, grand),
            walled: has(CITY_WALLS) || world.has_active_wonder(rules, owner, GREAT_WALL),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_city_look_vectors() {
        let mut seen = std::collections::BTreeSet::new();
        for line in include_str!("../../../docs/evidence/city-look-vectors.txt").lines() {
            let Some((given, want)) = line.split_once(" -> ").filter(|_| !line.starts_with('#'))
            else {
                continue;
            };
            let f: Vec<&str> = given.split('|').collect();
            let n = |k: usize| f[k].parse::<u8>().unwrap();
            let advances = u128::from_str_radix(f[7], 16).unwrap().to_le_bytes();
            let techs = &crate::tests_support::known(&advances[..13]);
            let (owner, person) = (n(4), n(2) >> n(4) & 1 != 0);
            let style = if person { n(6) } else { n(5) };
            let row = row(owner, style, n(0) == 2, techs);
            let grand = grand(n(9) == 1, owner == n(1), n(3), person);
            let walled = n(10) == 1 || n(11) == 1;
            let got = format!(
                "{row} {} {}",
                column(row, n(8).into(), grand),
                u8::from(walled)
            );
            assert_eq!(got, want, "{line}");
            seen.insert(got);
        }
        assert_eq!(seen.len(), 56);
    }
}
