//! The restart of a destroyed computer civilization by a new tribe: what `0x48bb52` does after
//! it has removed the units (`0x42fb16`, the sweep that hides the map, then the new-civ
//! initializer `0x488499` for the same slot). The three parts of the initializer are the ported
//! kernels of [`crate::new_civ`]; this module supplies their inputs from the world and applies
//! their writes and recorded calls. The inputs the world lacks and the policy for each are listed
//! in `docs/tracks/fragments/M.md` (and the evidence index once registered).
//!
//! **Departure from the original:** an all-AI game restarts tribes too
//! ([`RESTART_IN_ALL_AI_GAMES`]). The original returns before the initializer unless some human
//! other than the destroyed civ is in the game (`~(1 << civ) & human_mask != 0`,
//! `0x48c09b..0x48c09f`, read from the disassembly, not executed).
//!
//! The leader use counts and the landmass words are engine policy, not native-checked. In a
//! generated game without tribes the new tribe keeps the label `Civilization N`, so a player cannot
//! tell it from the dead one by name; with tribes ([`crate::tribes`]) it takes a leader of its
//! slot's colour, so no living tribe has its name.

use tot_kit::Rules;

use crate::new_civ::{
    finish_civ, new_civ_setup, start_search, EndLeader, EndUnit, FinishEnv, FinishInputs, Leader,
    NewCivEnd, StartEnd, StartInputs,
};
use crate::site::SiteMap;
use crate::yields::{RADIUS_DX, RADIUS_DY};
use crate::{Unit, WorldState};

/// Engine policy: restart destroyed tribes in a game with no human, which the original does not.
pub(crate) const RESTART_IN_ALL_AI_GAMES: bool = true;

/// Records of the leader table.
pub(crate) const LEADERS: usize = 21;

/// The civ record stride, and the record words the restart reads from the kernels' writes.
const STRIDE: u32 = 3348;
const LEADER_WORD: u32 = 0x5f68ae;
const SCIENCE: u32 = 0x5f68bb;
const ACQUIRED: u32 = 0x5f68b8;
const TAX: u32 = 0x5f68bc;

/// What the restart reads of one `@LEADERS` row.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct LeaderRow {
    /// Column 3: the colour, which is the civ slot the leader can take.
    pub colour: i16,
    /// Column 2.
    pub female: bool,
    /// Column 4: the city style.
    pub style: u8,
    /// Column 9, the byte the initializer turns into the science and tax rates.
    pub trait_civilize: i8,
    /// Column 8, -1 to 1: the bent for expansion (`0x606f49`), read by the strategy pass.
    pub trait_expand: i8,
    /// Columns 0, 1, 5 and 6 (male and female name, plural, adjective); empty without the row.
    pub names: [String; 4],
}

/// The leader table of the rules. Rules without the 21 rows fall back to the civil war's policy:
/// leader `i` belongs to civ `i % 7 + 1`.
pub(crate) fn leader_rows(rules: &Rules) -> [LeaderRow; LEADERS] {
    let rows = rules
        .section("LEADERS")
        .map(|s| s.rows.as_slice())
        .unwrap_or_default();
    std::array::from_fn(|i| {
        let fallback = LeaderRow {
            colour: (i % 7 + 1) as i16,
            ..LeaderRow::default()
        };
        let Some(row) = rows.get(i).filter(|_| rows.len() >= LEADERS) else {
            return fallback;
        };
        let text = |k: usize| row.get(k).map_or("", |f| f.trim()).to_string();
        let number = |k: usize| row.get(k).and_then(|f| f.trim().parse::<i32>().ok());
        LeaderRow {
            colour: number(3).map_or(fallback.colour, |v| v.clamp(1, 7) as i16),
            female: number(2) == Some(1),
            style: number(4).map_or(0, |v| v.clamp(0, 3) as u8),
            trait_civilize: number(9).map_or(0, |v| v as i8),
            trait_expand: number(8).map_or(0, |v| v as i8),
            names: [text(0), text(1), text(5), text(6)],
        }
    })
}

/// The leader's bent for expansion, -1 to 1; 0 for no leader.
pub(crate) fn expansion(rules: &Rules, leader: i16) -> i32 {
    usize::try_from(leader)
        .ok()
        .filter(|&l| l < LEADERS)
        .map_or(0, |l| i32::from(leader_rows(rules)[l].trait_expand))
}

/// The leader table as this world reads it.
fn world_rows(world: &WorldState, rules: &Rules) -> [LeaderRow; LEADERS] {
    if world.has_tribes() {
        crate::tribes::tribe_rows(rules)
    } else {
        leader_rows(rules)
    }
}

/// How often each leader has been taken at boot: each civ in `standing` counts one, its saved
/// leader when that leader is of its colour, else the first of its colour.
pub(crate) fn initial_uses(world: &WorldState, rules: &Rules, standing: u8) -> [u8; LEADERS] {
    let rows = world_rows(world, rules);
    let mut uses = [0u8; LEADERS];
    for civ in (1..8u8).filter(|c| standing & (1 << c) != 0) {
        let colour = i16::from(civ);
        let saved = usize::try_from(world.ai_state.leader_ids[usize::from(civ)])
            .ok()
            .filter(|&l| rows.get(l).is_some_and(|r| r.colour == colour));
        if let Some(l) = saved.or_else(|| rows.iter().position(|r| r.colour == colour)) {
            uses[l] = uses[l].saturating_add(1);
        }
    }
    uses
}

/// Count the leader of a civ born outside this module (a civil war).
pub(crate) fn mark_used(uses: &mut [u8; LEADERS], leader: i16) {
    if let Some(n) = usize::try_from(leader).ok().and_then(|l| uses.get_mut(l)) {
        *n = n.saturating_add(1);
    }
}

/// `0x42fb16(civ)`: no city remembers that `civ` knows it.
pub(crate) fn forget_cities(world: &mut WorldState, civ: u8) {
    for city in &mut world.cities {
        city.known_to &= !(1 << civ);
    }
}

/// The sweep before the initializer: no tile is visible to `civ` any more, nor remembered.
pub(crate) fn hide_map(world: &mut WorldState, civ: u8) {
    for tile in &mut world.map.visible {
        *tile &= !(1 << civ);
    }
    if let Some(known) = world
        .map
        .known_improvements
        .get_mut(usize::from(civ).wrapping_sub(1))
    {
        known.fill(0);
    }
}

/// The answers [`finish_civ`] asks of the world.
struct Env<'a> {
    world: &'a WorldState,
    can_second: bool,
}

impl FinishEnv for Env<'_> {
    fn visible(&self, x: i32, y: i32) -> u8 {
        let tile = u16::try_from(x)
            .ok()
            .zip(u16::try_from(y).ok())
            .and_then(|(x, y)| self.world.map.stored_index(x, y));
        tile.map_or(0, |t| self.world.map.visible[t])
    }

    fn can_build(&self, _civ: u8, _kind: u8) -> bool {
        self.can_second
    }

    /// The palette is not modelled.
    fn rgb(&self) -> (u8, u8, u8) {
        (0, 0, 0)
    }

    fn shade(&self, _civ: u8) -> i32 {
        0
    }
}

/// Plains and grassland tiles per region (the word `0x61bcaa`, counted by `0x40328f` when the map is
/// made and never again); a map without the table is counted as it stands.
pub(crate) fn fertile_landmass_tiles(world: &WorldState) -> [i16; 256] {
    let mut fertile = [0i16; 256];
    if !world.map.fertile_land.is_empty() {
        for (to, &from) in fertile.iter_mut().zip(&world.map.fertile_land) {
            *to = from;
        }
        return fertile;
    }
    for (tile, &terrain) in world.map.terrain.iter().enumerate() {
        if matches!(terrain & 0xf, 1 | 2) {
            let n = &mut fertile[usize::from(world.map.landmass[tile])];
            *n = n.saturating_add(1);
        }
    }
    fertile
}

/// Per landmass, fertile land and the cities of civs 1..7 (`0x5f6e70` summed).
pub(crate) fn landmass_tables(world: &WorldState) -> (Vec<i16>, Vec<u32>) {
    let mut cities = vec![0u32; 256];
    for c in &world.cities {
        if c.city_id == 0 || c.map_id != 0 || !(1..8).contains(&(c.owner & 15)) {
            continue;
        }
        if let Some(t) = world.map.stored_index(c.x, c.y) {
            cities[usize::from(world.map.landmass[t])] += 1;
        }
    }
    (fertile_landmass_tiles(world).to_vec(), cities)
}

/// The science and tax rate bytes among `writes`.
fn apply_rates(world: &mut WorldState, writes: &std::collections::BTreeMap<u32, u8>, civ: u8) {
    let base = u32::from(civ) * STRIDE;
    if let Some(&v) = writes.get(&(SCIENCE + base)) {
        world.science_rates[usize::from(civ)] = v;
    }
    if let Some(&v) = writes.get(&(TAX + base)) {
        world.tax_rates[usize::from(civ)] = v;
    }
}

/// Run `0x488499(civ)` for the destroyed computer civilization `civ`, whose units are gone.
/// Returns true when a new tribe stands in the slot; otherwise the slot stays dead. Draws from
/// the CRT generator in the original's order.
pub(crate) fn restart(
    world: &mut WorldState,
    rules: &Rules,
    civ: u8,
    uses: &mut [u8; LEADERS],
) -> bool {
    let c = usize::from(civ);
    let bit = 1u8 << civ;
    let alive_before = world.ai_state.alive_mask;
    // Of the alive mask the kernels read only the civ's own bit to any effect here: the rest
    // decides a return code and a game-end write that the caller's own conquest test replaces.
    let alive = alive_before | bit;
    let rows = world_rows(world, rules);
    let leaders = std::array::from_fn(|i| Leader {
        owner: rows[i].colour,
        used: uses[i],
        alt: u8::from(rows[i].female),
        ..Leader::default()
    });
    let saved_leader = world.ai_state.leader_ids[c];
    let inputs = world.new_civ_inputs(c, leaders, alive);
    // `0x4a2098` reads the civ's leader before the new one is picked.
    let filter: Vec<bool> = (0..100)
        .map(|a| world.tech_group_flag(rules, civ, a) == 0)
        .collect();
    let rng = &mut world.combat_rng;
    let setup = new_civ_setup(&inputs, &mut || rng.rand(), &|a| filter[a]);
    let removed = |world: &mut WorldState| {
        world.ai_state.alive_mask = alive_before & !bit;
        false
    };
    if setup.end != NewCivEnd::SearchStarts {
        return removed(world);
    }
    // The record is reset whether or not the tribe can then be placed.
    world.techs[c] = [0; 13];
    world.research[c] = tot_kit::ResearchState::default();
    world.free_research[c] = 0;
    world.ai_state.city_landmasses[c] = [0; 256];
    world.ai_state.landmass_flags[c] = [0; 256];
    world.apply_new_civ_writes(&setup.writes);
    apply_rates(world, &setup.writes, civ);
    // The leader word is written only when a leader was picked: the pick counts as a use even
    // when the placement fails.
    if setup
        .writes
        .contains_key(&(LEADER_WORD + u32::from(civ) * STRIDE))
    {
        let leader = world.ai_state.leader_ids[c];
        mark_used(uses, leader);
        // `0x4890c9`: the tribe names its cities from the first again.
        if let Some(n) = (usize::try_from(leader).ok()).and_then(|l| world.name_counters.get_mut(l))
        {
            *n = 0;
        }
    }
    for &advance in &setup.granted {
        world.grant_advance(civ, usize::from(advance));
    }
    let leader = world.ai_state.leader_ids[c];
    let settings = rules.section("INITIAL_SETTINGS");
    let setting = |l: usize, k: usize, default: u8| {
        settings
            .and_then(|s| s.rows.get(l))
            .and_then(|r| r.get(k))
            .and_then(|f| f.trim().parse::<u8>().ok())
            .unwrap_or(default)
    };
    let (landmass_words, landmass_cities) = landmass_tables(world);
    let width = 2 * world.map.stored_w as i32;
    let height = world.map.stored_h as i32;
    let flat = world.game_flags & 0x8000 != 0;
    let start = StartInputs {
        civ,
        human_mask: world.human_mask,
        alive_mask: alive,
        turn: world.turn,
        flat,
        width,
        height,
        units: world
            .units
            .iter()
            .filter(|u| u.id != 0)
            .map(|u| (i32::from(u.x), i32::from(u.y)))
            .collect(),
        landmass_words,
        landmass_cities,
        leader_byte: setting(usize::try_from(leader).unwrap_or(0), 0, 0),
    };
    let mut map = SiteMap::of(&world.map, &world.cities, world.game_flags);
    let rng = &mut world.combat_rng;
    let found = start_search(&start, &mut || rng.rand(), &mut map);
    let StartEnd::Found { x, y, attempts, .. } = found.end else {
        return removed(world);
    };
    let end_leaders: [EndLeader; LEADERS] = std::array::from_fn(|i| EndLeader {
        colour: rows[i].trait_civilize,
        first: setting(i, 1, 0),
        second: setting(i, 2, 3),
    });
    let second = end_leaders[usize::try_from(leader).unwrap_or(0).min(LEADERS - 1)].second;
    let finish = FinishInputs {
        civ,
        human_mask: world.human_mask,
        alive_mask: alive,
        turn: world.turn,
        difficulty: world.difficulty,
        game_flags: world.game_flags,
        option_word: world.research_settings.flags,
        width,
        height,
        active_map: 0,
        leader,
        saved_leader,
        roll: setup.roll,
        // The executable's preset table holds (-1, -1) for every leader.
        preset: [(-1, -1); 24],
        offsets: std::array::from_fn(|k| (RADIUS_DX[k] as i8, RADIUS_DY[k] as i8)),
        leaders: end_leaders,
        units: world
            .units
            .iter()
            .map(|u| EndUnit {
                x: i32::from(u.x),
                y: i32::from(u.y),
                map: 0,
                owner: u.owner as i8,
                live: u.id != 0,
            })
            .collect(),
        current_civ: -1,
    };
    let env = Env {
        world,
        can_second: world.can_build_unit(rules, civ, usize::from(second)),
    };
    let done = finish_civ(&finish, (x, y, attempts), &env);
    world.apply_new_civ_writes(&done.writes);
    apply_rates(world, &done.writes, civ);
    if done.ret != 1 {
        return removed(world);
    }
    world.ai_state.alive_mask = alive_before | bit;
    // `0x5f68b8 = 1`: what the initializer granted is known, but not counted.
    world.research[c].acquired = done.writes[&(ACQUIRED + u32::from(civ) * STRIDE)];
    for call in &done.calls {
        apply_call(world, rules, civ, call);
    }
    let female = world.ai_state.civ_flags[c] & 0x200 != 0;
    if let Some(row) = usize::try_from(leader).ok().and_then(|l| rows.get(l)) {
        rename(world, civ, row, female);
    }
    true
}

/// One recorded call of [`finish_civ`] the world has a use for.
fn apply_call(world: &mut WorldState, rules: &Rules, civ: u8, call: &str) {
    let f: Vec<&str> = call.split(':').collect();
    let number = |k: usize| f.get(k).and_then(|v| v.parse::<usize>().ok());
    match f[0] {
        "delete" => {
            if let Some(slot) = number(1) {
                world.kill_units(&[slot]);
            }
        }
        "unit" => {
            let (Some(kind), Some(x), Some(y)) = (number(1), number(3), number(4)) else {
                return;
            };
            if kind >= rules.unit_names().len() {
                return;
            }
            let moves_left = world.movement_allowance(rules, kind, civ, 0);
            world.allocate_unit(
                rules,
                Unit {
                    type_id: kind as u8,
                    owner: civ,
                    x: x as u16,
                    y: y as u16,
                    is_leader: false,
                    moves_left,
                    veteran: false,
                    damage: 0,
                    orders: crate::unit_orders::NONE,
                    stack_pos: 0,
                    work: 0,
                    moved: false,
                    paradropped: false,
                    automated: false,
                    goto: None,
                    carrier: None,
                    home: crate::NO_HOME,
                    id: 0,
                },
            );
        }
        "claim" => {
            let (Some(x), Some(y)) = (number(1), number(2)) else {
                return;
            };
            if let Some(tile) = world.map.stored_index(x as u16, y as u16) {
                world.map.visible[tile] |= 1 << civ;
            }
        }
        _ => {}
    }
}

/// The new tribe's names. A generated game without tribes keeps its engine labels (`Civilization N`).
fn rename(world: &mut WorldState, civ: u8, row: &LeaderRow, female: bool) {
    let [male_name, female_name, plural, adjective] = &row.names;
    let label = format!("Civilization {civ}");
    let Some(entry) = world.civs.iter_mut().find(|c| c.id == civ) else {
        return;
    };
    if plural.is_empty() || entry.plural == label {
        return;
    }
    let leader = if female { female_name } else { male_name };
    entry.names = vec![leader.clone(), plural.clone(), adjective.clone()];
    entry.plural = plural.clone();
    entry.style = entry.style.map(|_| row.style);
}

#[cfg(test)]
pub(crate) mod tests;
