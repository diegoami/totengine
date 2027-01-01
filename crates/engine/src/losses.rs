//! Unit losses (#563): who dies with a beaten unit, and Triremes lost at
//! sea. Re-derived from unpatched `civ2.bak` and checked against native
//! vectors (`docs/evidence/unit-loss.json`, `tools/unit_loss_check.py`).
//!
//! The original move `0x54c69b(unit, direction, 3)` was executed on 800
//! contexts, reaching the battle routine `0x541425` for attacks. Its rules,
//! as this module implements them:
//!
//! * **Stack kill** (`0x544698`). A defender beaten on a tile without a city,
//!   a fortress (improvement bits `& 0x42 == 0x40`) or an owned airbase
//!   (`== 0x42` on a tile with an owner) takes every unit on the tile with it
//!   (`0x53fef0`, head of the stack first). Otherwise only the loser dies
//!   (`0x53fd49`), a ship after its cargo. Each of those deaths raises
//!   UNITKILLED (`0x4d32f7`) when events are on, in that order; a Trireme
//!   lost at sea raises none.
//! * **Cargo.** A ship beaten at sea while it is not stack-killed (an
//!   attacker that loses) takes its cargo: the land units it would carry if
//!   it sailed on ([`WorldState::select_cargo`]). Other ships on the tile,
//!   and the units sentried for them, survive; units sentried for the sunk
//!   ship beyond its hold are woken, and the tile's stack is re-ordered
//!   ships first.
//! * **Trireme loss** (`0x55053d`). A unit of the local human player whose
//!   type has the Trireme flag (`0x20`) and which has no movement left after
//!   a move, or after an attack it survived, is checked unless its civ owns
//!   an active Lighthouse (wonder 3). The chance is `@COSMIC` row 1 ("1 in x
//!   chance Trireme lost"), doubled to at least 2 with Seafaring (75) and
//!   doubled again with Navigation (57). With a chance above 1 the CRT
//!   generator draws `rand() % chance`, else the roll is 0. A roll of 0 sinks
//!   the ship unless land is next to it (the 8 neighbours), and with it
//!   every unit on its tile, other ships and their cargo included
//!   (`0x56c376`). The local player is told (`TRIREME`).
//!
//! * **A disbanded ship** (`0x56c376` again, `tools/ship_disband_check.py`). At sea it takes every unit of its square with
//!   it, other ships too; in port, or a passenger, goes alone. In older games the ship always goes alone
//!   ([`SHIP_TAKES_ALL`]).
//!
//! * **Attacks from ships.** A land unit at sea attacks a foreign neighbour
//!   only with the amphibious flag (`0x4`, Marines); any other is refused
//!   with `AMPHIB`, spending nothing; its orders are cleared.
//!
//! Ships lost in port, and cargo on land, are outside the vectors.

use tot_kit::Rules;

use crate::WorldState;

/// The Trireme flag (Rules unit flags bit 5, type record `+4 & 0x20`).
pub const FLAG_TRIREME: u32 = 1 << 5;
/// "Can make amphibious assaults" (Rules unit flags bit 2, `+4 & 0x4`).
pub const FLAG_AMPHIBIOUS: u32 = 1 << 2;
/// The correction ([`WorldState::corrections`]) by which a ship disbanded at sea takes its square with it.
pub(crate) const SHIP_TAKES_ALL: u64 = 1048576;
const LIGHTHOUSE: usize = 3;
const SEAFARING: usize = 75;
const NAVIGATION: usize = 57;

impl WorldState {
    /// A unit lost in battle, for the score and the reports: one byte for each type, which stays at 255. Not part of the
    /// checksum: it follows from what was played.
    pub(crate) fn count_casualty(&mut self, unit: &crate::Unit) {
        let of = self.ai_state.casualties.get_mut(usize::from(unit.owner));
        if let Some(n) = of.and_then(|types| types.get_mut(usize::from(unit.type_id))) {
            *n = n.saturating_add(1);
        }
    }

    /// The units that `civ` has lost in battle.
    pub fn casualties(&self, civ: u8) -> i32 {
        let types = self.ai_state.casualties[usize::from(civ)].iter();
        types.map(|&n| i32::from(n)).sum()
    }

    /// True when `unit`, a land unit at sea, may not attack a foreign
    /// neighbour: only amphibious units fight from a ship (`AMPHIB`). The
    /// order is refused and nothing changes.
    pub fn attack_from_ship_refused(&self, rules: &Rules, unit: usize) -> bool {
        let u = &self.units[unit];
        let t = usize::from(u.type_id);
        rules.unit_domain(t) == Some(0)
            && self.map.terrain_at(u.x, u.y) == Some(crate::movement::OCEAN_TERRAIN)
            && rules.unit_flags(t).unwrap_or(0) & FLAG_AMPHIBIOUS == 0
    }

    /// True when a defender beaten on (x, y) takes the whole stack with it.
    pub fn stack_dies(&self, x: u16, y: u16) -> bool {
        if self.city_at(x, y).is_some() {
            return false;
        }
        let Some(i) = self.map.stored_index(x, y) else {
            return true;
        };
        match self.map.improvements[i] & 0x42 {
            0x40 => false,
            0x42 => self.map.owner[i] == 15,
            _ => true,
        }
    }

    /// The units that die with `unit`: a ship's cargo at sea.
    pub(crate) fn dies_with(&self, rules: &Rules, unit: usize) -> Vec<usize> {
        let u = &self.units[unit];
        let at_sea = self.map.terrain_at(u.x, u.y) == Some(crate::movement::OCEAN_TERRAIN);
        if at_sea && rules.unit_domain(usize::from(u.type_id)) == Some(2) {
            self.select_cargo(rules, unit, false)
        } else {
            Vec::new()
        }
    }

    /// After `ship`, or another carrier, died: units on its tile still sentried for it (beyond
    /// a ship's hold) are woken.
    pub(crate) fn release_cargo(&mut self, ship: usize, (x, y): (u16, u16)) {
        for i in self.tile_stack(x, y) {
            let u = &mut self.units[i];
            if u.orders == crate::unit_orders::SENTRY && u.carrier == Some(ship as u16) {
                u.orders = crate::unit_orders::NONE;
                u.carrier = None;
            }
        }
    }

    /// Remove `units`, returning copies of their last state.
    pub(crate) fn kill_units(&mut self, units: &[usize]) -> Vec<crate::Unit> {
        units
            .iter()
            .map(|&i| {
                let last = self.units[i].clone();
                self.remove_land_unit(i);
                last
            })
            .collect()
    }

    /// The other units that go down with `unit` when it is disbanded.
    pub(crate) fn lost_with(&self, rules: &Rules, unit: usize) -> Vec<usize> {
        let u = &self.units[unit];
        let at_sea = rules.unit_domain(usize::from(u.type_id)) == Some(2)
            && self.map.terrain_at(u.x, u.y) == Some(crate::movement::OCEAN_TERRAIN);
        if !at_sea || self.corrections & SHIP_TAKES_ALL == 0 {
            return Vec::new();
        }
        if self.mended() {
            return self.select_cargo(rules, unit, false);
        }
        let mut lost = self.tile_stack(u.x, u.y);
        lost.retain(|&i| i != unit);
        lost
    }

    fn knows_advance_bit(&self, civ: u8, advance: usize) -> bool {
        self.techs[usize::from(civ)]
            .get(advance / 8)
            .is_some_and(|b| b & (1 << (advance % 8)) != 0)
    }

    /// The Trireme check after `unit` moved or attacked and survived
    /// (`0x55053d`). Returns the units lost (the ship first, then the rest
    /// of its tile in stack order), empty when it stays afloat.
    pub(crate) fn trireme_check(&mut self, rules: &Rules, unit: usize) -> Vec<crate::Unit> {
        let u = &self.units[unit];
        let owner = u.owner;
        let flags = rules.unit_flags(usize::from(u.type_id)).unwrap_or(0);
        if u.id == 0
            || flags & FLAG_TRIREME == 0
            || self.human_mask & (1 << (owner & 7)) == 0
            || u.moves_left > 0
            || self.has_active_wonder(rules, owner, LIGHTHOUSE)
        {
            return Vec::new();
        }
        let mut chance = rules.cosmic_trireme_loss_chance() as i64;
        if self.knows_advance_bit(owner, SEAFARING) {
            chance = (2 * chance).max(2);
        }
        if self.knows_advance_bit(owner, NAVIGATION) {
            chance <<= 1;
        }
        let roll = if chance - 1 > 0 {
            i64::from(self.combat_rng.rand()) % chance
        } else {
            0
        };
        if roll != 0 {
            return Vec::new();
        }
        let (x, y) = (self.units[unit].x, self.units[unit].y);
        // Nine offsets (`0x5d1600`/`0x5d1610`): the eight neighbours and the
        // ship's own tile, so a ship in port (a city is land) stays afloat.
        let land_near = crate::movement::NEIGHBOURS
            .iter()
            .chain(&[(0, 0)])
            .any(|&(dx, dy)| {
                self.offset_tile(x, y, dx, dy).is_some_and(|(nx, ny)| {
                    self.map
                        .terrain_at(nx, ny)
                        .is_some_and(|t| t != crate::movement::OCEAN_TERRAIN)
                })
            });
        if land_near {
            return Vec::new();
        }
        // `0x56c376` -> `0x56b9a4(ship, 0, 0)`: everything on the tile goes
        // down with it, other ships and their cargo too.
        let lost: Vec<usize> = std::iter::once(unit)
            .chain(self.tile_stack(x, y).into_iter().filter(|&i| i != unit))
            .collect();
        self.kill_units(&lost)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use crate::combat::CrtRand;
    use tot_kit::Rules;

    /// A probe unit type: (id, domain, moves, attack, defense, hp, firepower,
    /// hold, flags).
    type ProbeType = (u8, u8, u8, u8, u8, u8, u8, u8, u32);
    const TYPES: [ProbeType; 10] = [
        (20, 0, 1, 1, 1, 1, 1, 0, 0),
        (21, 0, 1, 4, 2, 1, 1, 0, 0),
        (22, 0, 2, 2, 3, 2, 1, 0, 0),
        (23, 0, 1, 6, 2, 2, 2, 0, 0),
        (30, 2, 3, 1, 1, 1, 1, 2, 0x20),
        (31, 2, 4, 4, 2, 2, 1, 3, 0),
        (32, 2, 5, 6, 4, 3, 2, 0, 0),
        (33, 2, 3, 2, 2, 1, 1, 4, 0x20),
        (24, 0, 1, 4, 2, 1, 1, 0, 0x4),
        (26, 1, 4, 2, 1, 1, 1, 0, 0),
    ];
    const MOVE_COST: [u8; 11] = [1, 1, 1, 2, 2, 3, 1, 2, 2, 2, 1];
    const DEFENSE: [u8; 11] = [2, 2, 2, 3, 4, 6, 2, 2, 3, 3, 2];
    const DX: [i32; 8] = [1, 2, 1, 0, -1, -2, -1, 0];
    const DY: [i32; 8] = [-1, 0, 1, 2, 1, 0, -1, -2];

    fn flags_text(flags: u32) -> String {
        (0..15)
            .rev()
            .map(|b| if flags & (1 << b) != 0 { '1' } else { '0' })
            .collect()
    }

    /// Rules with the probe's unit types, the Original @TERRAIN move and
    /// defence columns and the case's Trireme chance.
    pub(crate) fn rules(chance: u32) -> Rules {
        let mut text = format!("@COSMIC\n3 ; Road movement multiplier\n{chance} ; 1 in x chance Trireme lost\n\n@UNITS\n");
        for id in 0..35u8 {
            let t = TYPES
                .iter()
                .find(|t| t.0 == id)
                .copied()
                .unwrap_or((id, 0, 1, 1, 1, 1, 1, 0, 0));
            text += &format!(
                "Unit{id},nil,{},{},0,{}a,{}d,{}h,{}f,1,{},1,nil,{}\n",
                t.1,
                t.2,
                t.3,
                t.4,
                t.5,
                t.6,
                t.7,
                flags_text(t.8)
            );
        }
        text += "\n@TERRAIN\n";
        for (t, (cost, defense)) in MOVE_COST.iter().zip(DEFENSE).enumerate() {
            text += &format!("T{t},{cost},{defense},0,0,0,no,0,0,0,no,0,0,0,no,no\n");
        }
        tot_kit::parse_rules(&text)
    }

    fn list(field: &str) -> Vec<usize> {
        if field == "-" {
            return Vec::new();
        }
        field.split('+').map(|v| v.parse().unwrap()).collect()
    }

    fn records(field: &str) -> Vec<Vec<i64>> {
        field
            .split('+')
            .map(|r| r.split(',').map(|v| v.parse().unwrap()).collect())
            .collect()
    }

    /// The probes' map of 20 by 20 squares.
    pub(crate) fn ground(
        terrain: Vec<u8>,
        improvements: Vec<u8>,
        owner: Vec<u8>,
    ) -> crate::MapState {
        let n = terrain.len();
        crate::MapState {
            stored_w: 10,
            stored_h: 20,
            terrain,
            landmass: vec![1; n],
            landmass_values: vec![100; 2 * n],
            landmass_sizes: Vec::new(),
            fertile_land: Vec::new(),
            site_bits: vec![0; n],
            fertility: vec![0; n],
            special: vec![false; n],
            river: vec![false; n],
            road: vec![false; n],
            rail: vec![false; n],
            improvements,
            visible: vec![0; n],
            known_improvements: std::array::from_fn(|_| vec![0; n]),
            owner,
            resource_seed: 0,
            huts_enabled: false,
            other_seeds: Vec::new(),
        }
    }

    /// Every native vector of `0x54c69b` with battles and Trireme checks,
    /// replayed through `step_unit`: who lives, where, with what
    /// orders, movement, damage and veteran status; both tile stacks; the
    /// CRT draws and end state; the UNITKILLED reports in order; and whether
    /// the local player is told a Trireme was lost.
    #[test]
    fn native_unit_loss_vectors() {
        let mut checked = std::collections::BTreeMap::<String, usize>::new();
        for line in include_str!("../../../docs/evidence/unit-loss-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            replay(line, None, 0);
            let kind = line.split_whitespace().next().unwrap();
            *checked.entry(kind.to_string()).or_default() += 1;
        }
        assert_eq!(checked.values().sum::<usize>(), 1300, "{checked:?}");
    }

    /// `tools/casualties_check.py`: whom the original has counted as lost after each of those moves.
    #[test]
    fn native_casualties() {
        let lines = |text: &'static str| {
            text.lines()
                .filter(|l| !l.starts_with('#') && !l.is_empty())
        };
        let moves = lines(include_str!("../../../docs/evidence/unit-loss-vectors.txt"));
        let counts = lines(include_str!(
            "../../../docs/evidence/casualties-vectors.txt"
        ));
        let (mut seen, mut some) = (0, 0);
        for (line, counted) in moves.zip(counts) {
            let (before, counted) = counted.split_once(' ').unwrap();
            let before: u8 = before.parse().unwrap();
            let w = replay(line, None, before);
            let mut ours = Vec::new();
            for (civ, types) in w.ai_state.casualties.iter().enumerate() {
                let lost = types.iter().enumerate().filter(|(_, &n)| n != before);
                ours.extend(lost.map(|(t, n)| format!("{civ},{t},{n}")));
            }
            let ours = if ours.is_empty() {
                "-".into()
            } else {
                ours.join("+")
            };
            assert_eq!(ours, counted, "{line}");
            (seen, some) = (seen + 1, some + usize::from(counted != "-"));
        }
        assert_eq!((seen, some), (1300, 741));
    }

    /// Every vector of `tools/ship_disband_check.py`: who is left on the square when a person disbands a ship or another
    /// unit, at sea and ashore. An older game loses the one unit.
    #[test]
    fn native_disbanded_ships() {
        let rules = rules(2);
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut took, mut lines) = (0, 0);
        let text = include_str!("../../../docs/evidence/ship-disband-vectors.txt");
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let (before, after) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = before.split(' ').collect();
            let mut w = base.clone();
            w.cities.clear();
            w.human_mask = 1 << 1;
            let (x, y) = (4, 4);
            (w.units[0].x, w.units[0].y) = (x, y);
            let terrain = if f[0] == "sea" { 10 } else { 2 };
            w.map = ground(vec![terrain; 200], vec![1; 200], vec![1; 200]);
            let tile = w.map.stored_index(x, y).unwrap();
            let mut unit = w.units[0].clone();
            unit.id = 0;
            w.units = vec![unit; 16].into();
            let mut there = Vec::new();
            for (pos, r) in f[2..].iter().enumerate() {
                let r: Vec<i32> = r.split(',').map(|v| v.parse().unwrap()).collect();
                let u = &mut w.units[r[0] as usize];
                (u.id, u.type_id, u.owner) = (100 + r[0] as u32, r[1] as u8, 1);
                (u.stack_pos, u.carrier) = (pos as u16, u16::try_from(r[2]).ok());
                there.push(r[0] as usize);
            }
            let alive = |w: &crate::WorldState| -> Vec<usize> {
                (0..16).filter(|&i| w.units[i].id != 0).collect()
            };
            let slot: usize = f[1].parse().unwrap();
            let mut old = w.clone();
            w.corrections = super::SHIP_TAKES_ALL;
            let lost = w.lost_with(&rules, slot).len();
            w.disband_unit(&rules, 1, slot).unwrap();
            let left: Vec<usize> = match after {
                "-" => Vec::new(),
                slots => slots.split(',').map(|s| s.parse().unwrap()).collect(),
            };
            assert_eq!(alive(&w), left, "{line}");
            assert_eq!(lost, there.len() - 1 - left.len(), "{line}");
            assert_eq!(w.map.improvements[tile] & 1 == 0, left.is_empty(), "{line}");
            old.disband_unit(&rules, 1, slot).unwrap();
            there.retain(|&i| i != slot);
            assert_eq!(alive(&old), there, "{line}");
            (took, lines) = (took + usize::from(lost > 0), lines + 1);
        }
        assert_eq!((took, lines), (71, 400));
    }

    /// One move of `tools/unit_loss_check.py`, with ToTPP's `NoStackKills` if a value is given
    /// (`tools/totpp_battle_check.py`).
    pub(crate) fn replay(line: &str, row: Option<i64>, before: u8) -> crate::WorldState {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let f: Vec<&str> = line.split_whitespace().collect();
        let mut rules = rules(f[6].parse().unwrap());
        let mut w = base.clone();
        if let Some(row) = row {
            crate::totpp::tests::add(&mut rules, &format!("NoStackKills, {row}"));
            w.corrections |= crate::totpp::SCENARIO_RULES;
        }
        let n = 200;
        let units = records(f[9]);
        let (mx, my) = (units[0][3] as i32, units[0][4] as i32);
        let mut terrain = vec![10u8; n];
        let window = (my - 4..=my + 4)
            .flat_map(|y| (mx - 4..=mx + 4).map(move |x| (x, y)))
            .filter(|(x, y)| (x + y) % 2 == 0);
        for ((x, y), c) in window.zip(f[1].chars()) {
            terrain[(y * 10 + x / 2) as usize] = if c == 'o' { 10 } else { c as u8 - b'0' };
        }
        let direction: usize = f[4].parse().unwrap();
        let (dx, dy) = ((mx + DX[direction]) as u16, (my + DY[direction]) as u16);
        // `improvement,owner` and, for the coast kind, `,city owner,landfall choice`.
        let improvement: Vec<i32> = f[2].split(',').map(|v| v.parse().unwrap()).collect();
        let mut improvements = vec![0u8; n];
        let mut owner = vec![15u8; n];
        let dest = (dy as usize) * 10 + dx as usize / 2;
        improvements[dest] = improvement[0] as u8;
        owner[dest] = improvement[1] as u8;
        w.map = ground(terrain, improvements, owner);
        let setting: Vec<u8> = f[8].split(',').map(|v| v.parse().unwrap()).collect();
        (w.human_mask, w.difficulty, w.game_flags) = (setting[2], setting[1], 0x10);
        w.techs = [[0; 32]; 8];
        let mover_owner = units[0][2] as u8;
        let techs = setting[0];
        for (bit, advance) in [(1u8, 75usize), (2, 57)] {
            if techs & bit != 0 {
                w.techs[usize::from(mover_owner)][advance / 8] |= 1 << (advance % 8);
            }
        }
        let template = w.cities[0].clone();
        w.cities.clear();
        w.wonders.iter_mut().for_each(|c| *c = -1);
        if f[7] == "1" {
            let mut city = template.clone();
            (city.x, city.y, city.owner, city.map_id, city.city_id) =
                (0, 0, u16::from(mover_owner), 0, 900);
            w.cities.push(city.clone());
            w.wonders[3] = 0;
        }
        let city_owner = improvement.get(2).copied().unwrap_or(-1);
        if city_owner >= 0 {
            let mut city = w.cities.first().cloned().unwrap_or(template.clone());
            (city.x, city.y, city.owner, city.map_id, city.city_id) =
                (dx, dy, city_owner as u16, 0, 901);
            city.size = 3;
            w.cities.push(city);
        }
        let landfall_choice = improvement.get(3) == Some(&1);
        w.ai_state.casualties = [[before; 80]; 8];
        let mut unit = w.units[0].clone();
        unit.id = 0;
        w.units = vec![unit; 16].into();
        let mover = f[3].parse::<usize>().unwrap();
        w.combat_rng = CrtRand::new(f[5].parse().unwrap());
        for r in &units {
            let u = &mut w.units[r[0] as usize];
            (u.type_id, u.owner, u.id) = (r[1] as u8, r[2] as u8, 100 + r[0] as u32);
            (u.x, u.y, u.orders) = (r[3] as u16, r[4] as u16, r[5] as u8);
            (u.goto, u.damage, u.veteran) = (None, 0, r[8] == 1);
            u.carrier = (r[5] == 3 && r[7] >= 0).then_some(r[7] as u16);
            u.home = crate::NO_HOME;
        }
        for r in &units {
            let i = r[0] as usize;
            let (t, o) = (usize::from(w.units[i].type_id), w.units[i].owner);
            w.units[i].moves_left = w
                .movement_allowance(&rules, t, o, 0)
                .saturating_sub(r[6] as u32);
        }
        for stack in [list(f[10]), list(f[11])] {
            for (pos, &s) in stack.iter().enumerate() {
                w.units[s].stack_pos = pos as u16;
            }
        }
        let refused = w.attack_from_ship_refused(&rules, mover)
            && w.units
                .iter()
                .any(|u| u.id != 0 && (u.x, u.y) == (dx, dy) && u.owner != mover_owner);
        assert_eq!(
            refused,
            f[13].split('+').any(|p| p == "AMPHIB"),
            "AMPHIB: {line}"
        );
        // The move routine first attacks foreign units and meets cities;
        // only then does a ship steered onto land offer landfall (#634).
        let popups: Vec<&str> = f[13].split('+').collect();
        let offered = popups
            .iter()
            .find(|p| p.starts_with("LANDFALL=") || p.starts_with("NOLANDFALL="))
            .copied();
        let landfall = w.landfall_at(&rules, mover, (dx, dy));
        let c = u8::from(landfall_choice);
        let expected = match landfall {
            Some(crate::transport::Landfall::Unit(_)) => Some(format!("LANDFALL={c}")),
            Some(crate::transport::Landfall::NoMovesLeft) => Some(format!("NOLANDFALL={c}")),
            _ => None,
        };
        assert_eq!(offered.map(str::to_string), expected, "landfall: {line}");
        let out = match landfall {
            Some(crate::transport::Landfall::Unit(_)) if landfall_choice => {
                w.make_landfall(&rules, mover, dx, dy).expect("landfall")
            }
            Some(_) => crate::movement::MoveOutcome::default(),
            None => w.step_unit(&rules, mover, dx, dy),
        };
        let enemy_city = city_owner >= 0 && city_owner != i32::from(mover_owner);
        let defended = w
            .units
            .iter()
            .any(|u| u.id != 0 && (u.x, u.y) == (dx, dy) && u.owner != mover_owner);
        assert_eq!(
            popups.contains(&"OCCUPY"),
            enemy_city && !defended && out.battle.is_none(),
            "OCCUPY: {line}"
        );
        let told = f[13].split('+').any(|p| p == "TRIREME");
        assert_eq!(
            !out.lost_at_sea.is_empty() && mover_owner == 1,
            told,
            "Trireme notice: {line}"
        );
        let reported: Vec<String> = out.battle.as_ref().map_or(Vec::new(), |b| {
            b.kill_events
                .iter()
                .map(|u| format!("UNITKILLED:{}:{}:{}", u.type_id, b.winner_owner(), u.owner))
                .collect()
        });
        let native: Vec<&str> = f[13]
            .split('+')
            .filter(|p| p.starts_with("UNITKILLED"))
            .collect();
        assert_eq!(reported, native, "UNITKILLED: {line}");
        assert_eq!(w.combat_rng.draws().to_string(), f[14], "draws: {line}");
        assert_eq!(w.combat_rng.state().to_string(), f[15], "CRT state: {line}");
        for r in records(f[16]) {
            let (s, u) = (r[0] as usize, &w.units[r[0] as usize]);
            assert_eq!(i64::from(u.id != 0), r[1], "{s} alive: {line}");
            if r[1] == 0 {
                continue;
            }
            // Movement left (the original's spent byte may overshoot the
            // allowance; the engine's counter stops at zero).
            let left = w
                .movement_allowance(&rules, usize::from(u.type_id), u.owner, u.damage)
                .saturating_sub(r[5] as u32);
            assert_eq!(
                (i64::from(u.x), i64::from(u.y), i64::from(u.orders)),
                (r[2], r[3], r[4]),
                "{s} at/orders: {line}"
            );
            assert_eq!(u.moves_left, left, "{s} movement: {line}");
            assert_eq!(i64::from(u.damage), r[6], "{s} damage: {line}");
            assert_eq!(i64::from(u.veteran), r[7], "{s} veteran: {line}");
        }
        let (ox, oy) = (mx as u16, my as u16);
        let stack = |x, y| w.tile_stack(x, y);
        assert_eq!(stack(ox, oy), list(f[17]), "origin stack: {line}");
        assert_eq!(stack(dx, dy), list(f[18]), "dest stack: {line}");
        if let Some(after) = f.get(19) {
            let city = w
                .city_at(dx, dy)
                .map(|c| format!("{},{}", w.cities[c].owner, w.cities[c].size));
            assert_eq!(city.as_deref().unwrap_or("-"), *after, "city: {line}");
        }
        w
    }

    /// The Original rules, and a world of ocean with a strip of land at
    /// x < 2 and `land` tiles, holding civ 1's (human) Trireme at (8, 10)
    /// with Settlers sentried aboard and nothing else. `None` without
    /// `CIVTOT_HOME`.
    fn original_sea(land: &[(u16, u16)]) -> Option<(Rules, crate::WorldState)> {
        let home = std::env::var_os("CIVTOT_HOME")?;
        let rules = tot_kit::parse_rules(&tot_kit::latin1(
            &std::fs::read(std::path::Path::new(&home).join("Original/Rules.txt")).unwrap(),
        ));
        assert_eq!(rules.cosmic_trireme_loss_chance(), 2);
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let n = 200;
        let x_of = |i: usize| (2 * (i % 10) + (i / 10) % 2) as u16;
        let is_land = |i: usize| x_of(i) < 2 || land.contains(&(x_of(i), (i / 10) as u16));
        w.map = crate::MapState {
            stored_w: 10,
            stored_h: 20,
            terrain: (0..n).map(|i| if is_land(i) { 2 } else { 10 }).collect(),
            landmass: vec![1; n],
            landmass_values: vec![100; 2 * n],
            landmass_sizes: Vec::new(),
            fertile_land: Vec::new(),
            site_bits: vec![0; n],
            fertility: vec![0; n],
            special: vec![false; n],
            river: vec![false; n],
            road: vec![false; n],
            rail: vec![false; n],
            improvements: vec![0; n],
            visible: vec![0xff; n],
            known_improvements: std::array::from_fn(|_| vec![0; n]),
            owner: vec![15; n],
            resource_seed: 0,
            huts_enabled: false,
            other_seeds: Vec::new(),
        };
        w.cities.iter_mut().for_each(|c| c.city_id = 0);
        w.wonders = [-1; 28];
        w.techs = [[0; 32]; 8];
        let mut trireme = w.units[0].clone();
        (trireme.type_id, trireme.owner, trireme.x, trireme.y) =
            (type_id(&rules, "Trireme"), 1, 8, 10);
        (
            trireme.orders,
            trireme.carrier,
            trireme.goto,
            trireme.stack_pos,
        ) = (crate::unit_orders::NONE, None, None, 0);
        let mut settlers = trireme.clone();
        (settlers.type_id, settlers.id, settlers.stack_pos) =
            (type_id(&rules, "Settlers"), trireme.id + 1, 1);
        (settlers.orders, settlers.carrier) = (crate::unit_orders::SENTRY, Some(0));
        w.units = vec![trireme, settlers].into();
        w.human_mask = 1 << 1;
        w.start_turn(&rules);
        Some((rules, w))
    }

    fn type_id(rules: &Rules, name: &str) -> u8 {
        rules
            .unit_names()
            .iter()
            .position(|n| n.trim() == name)
            .unwrap() as u8
    }

    /// A city of `owner` at `(x, y)`, reusing a cleared record.
    fn add_city(w: &mut crate::WorldState, owner: u16, (x, y): (u16, u16)) -> usize {
        let mut city = w.cities[0].clone();
        (city.x, city.y, city.owner, city.map_id, city.city_id) = (x, y, owner, 0, 900 + x as u32);
        w.cities.push(city);
        w.cities.len() - 1
    }

    /// A unit of `type_name` for `owner` at `(x, y)`, last in its stack.
    fn add_unit(
        w: &mut crate::WorldState,
        rules: &Rules,
        type_name: &str,
        owner: u8,
        at: (u16, u16),
    ) {
        let mut u = w.units[1].clone();
        (u.type_id, u.owner, u.id) = (type_id(rules, type_name), owner, 500 + w.units.len() as u32);
        (u.x, u.y, u.orders, u.carrier) = (at.0, at.1, crate::unit_orders::NONE, None);
        u.stack_pos = w.tile_stack(at.0, at.1).len() as u16;
        u.moves_left = w.movement_allowance(rules, usize::from(u.type_id), owner, 0);
        w.units.push(u);
    }

    /// #563 acceptance at engine level, Original rules: a Trireme carrying
    /// Settlers spends its last move in open ocean, the roll comes up 0 and
    /// both are lost; the order result says so and the log replays.
    #[test]
    fn trireme_with_settlers_lost_in_open_ocean_replays() {
        use crate::player::{Order, OrderResult};
        let Some((rules, mut w)) = original_sea(&[]) else {
            return;
        };
        // The next CRT draw is even: rand() % 2 == 0 sinks the Trireme.
        w.combat_rng = CrtRand::new(0);
        let initial = w.clone();
        let mut log = Vec::new();
        let mut results = Vec::new();
        for x in [10, 12, 14] {
            let order = Order::Move {
                unit: 0,
                to: (x, 10),
            };
            log.push(order);
            results.push(w.apply_order(&rules, None, 1, order));
        }
        assert_eq!(
            results,
            [
                OrderResult::Moved,
                OrderResult::Moved,
                OrderResult::LostAtSea {
                    after_attack: false
                }
            ]
        );
        assert_eq!(results[2].to_string(), "lost-at-sea");
        assert!(w.units.iter().all(|u| u.id == 0), "ship and cargo lost");
        assert_eq!(w.combat_rng.draws(), 1, "one roll, after the last move");
        let mut replay = initial;
        for order in &log {
            let parsed = Order::parse(&order.to_string()).unwrap();
            assert_eq!(&parsed, order);
            replay.apply_order(&rules, None, 1, parsed);
        }
        assert_eq!(replay.checksum(), w.checksum());
    }

    /// #633: the original's land test (`0x55053d`) covers the ship's own
    /// tile, so a Trireme ending its move in its own city on a one-tile
    /// island takes the roll and stays afloat, with the city's units.
    #[test]
    fn trireme_entering_its_own_island_city_stays_afloat() {
        use crate::player::{Order, OrderResult};
        let Some((rules, mut w)) = original_sea(&[(14, 10)]) else {
            return;
        };
        add_city(&mut w, 1, (14, 10));
        add_unit(&mut w, &rules, "Warriors", 1, (14, 10));
        w.combat_rng = CrtRand::new(0); // the roll that sinks it at sea
        let results: Vec<_> = [10, 12, 14]
            .map(|x| {
                w.apply_order(
                    &rules,
                    None,
                    1,
                    Order::Move {
                        unit: 0,
                        to: (x, 10),
                    },
                )
            })
            .into();
        assert_eq!(
            results,
            vec![OrderResult::Moved, OrderResult::Moved, OrderResult::Moved]
        );
        assert_eq!(w.combat_rng.draws(), 1, "the roll is taken, as natively");
        assert!(w.units.iter().all(|u| u.id != 0), "nothing sinks in port");
        assert_eq!((w.units[0].x, w.units[0].y), (14, 10));
    }

    /// #634: a ship steered onto land offers landfall only where the move
    /// meets no foreign unit and no city. A loaded ship attacks shore units,
    /// is refused at an undefended enemy city, and cannot land its cargo on
    /// either; only a ship can make landfall.
    #[test]
    fn loaded_ship_attacks_the_shore_and_lands_only_on_empty_land() {
        use crate::player::{Order, OrderResult};
        use crate::transport::Landfall;
        let Some((rules, mut w)) = original_sea(&[(10, 8), (10, 12), (9, 11)]) else {
            return;
        };
        w.units[0].x = 10;
        w.units[1].x = 10;
        add_unit(&mut w, &rules, "Warriors", 2, (10, 8));
        let city = add_city(&mut w, 2, (10, 12));
        let tile = w.map.stored_index(10, 12).unwrap();
        w.map.owner[tile] = 2;
        assert_eq!(w.landfall_at(&rules, 0, (10, 8)), None, "enemy units");
        assert_eq!(w.landfall_at(&rules, 0, (10, 12)), None, "enemy city");
        assert_eq!(w.landfall_at(&rules, 0, (9, 11)), Some(Landfall::Unit(1)));
        assert_eq!(w.landfall_at(&rules, 1, (9, 11)), None, "not a ship");
        for to in [(10, 8), (10, 12)] {
            assert_eq!(
                w.apply_order(&rules, None, 1, Order::Landfall { unit: 0, to }),
                OrderResult::Rejected("no unit can make landfall")
            );
        }
        assert_eq!(
            w.apply_order(
                &rules,
                None,
                1,
                Order::Landfall {
                    unit: 1,
                    to: (9, 11)
                }
            ),
            OrderResult::Rejected("no unit can make landfall"),
            "the cargo is not a ship"
        );
        // The undefended enemy city refuses the ship (`OCCUPY`).
        let before = w.checksum();
        let refused = w.apply_order(
            &rules,
            None,
            1,
            Order::Move {
                unit: 0,
                to: (10, 12),
            },
        );
        assert!(matches!(refused, OrderResult::Rejected(_)), "{refused:?}");
        assert_eq!(w.checksum(), before);
        assert_eq!((w.cities[city].owner, w.map.owner[tile]), (2, 2));
        // The shore units are attacked.
        let attacked = w.apply_order(
            &rules,
            None,
            1,
            Order::Move {
                unit: 0,
                to: (10, 8),
            },
        );
        assert!(
            matches!(attacked, OrderResult::Attacked { .. }),
            "{attacked:?}"
        );
    }
}
