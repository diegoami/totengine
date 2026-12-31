//! Settlers/Engineers terrain work (#560): the human job command and the
//! per-turn job progress, re-derived from unpatched `civ2.bak` and checked
//! against native vectors (`docs/evidence/terrain-work.json`,
//! `tools/terrain_work_check.py`).
//!
//! * The human job command `0x548073(job)` refuses with the original's
//!   message keys (Settlers role only; per-job advances and tile rules), then
//!   performs the first turn of work at once through `0x4a2560`.
//! * The per-turn progress `0x4a2560(unit, job)`, which the owner's order
//!   dispatch `0x4a399a` runs for orders 4..11, writes the job as the unit's
//!   orders, pools the work of another Settlers-role unit on the same job in
//!   the stack, adds one turn of work (two for Engineers), and completes the
//!   job for every such unit when the work reaches the job's turns.
//!
//! Jobs: 4 fortress, 5 road/railroad, 6 irrigation/farmland, 7 mine,
//! 8 transform, 9 pollution clean-up, 10 airbase, and in games on all maps
//! 11, a transporter ([`crate::map_building`]), which has a command of its own.

use tot_kit::Rules;

use crate::WorldState;

pub const FORTRESS: u8 = 4;
pub const ROAD: u8 = 5;
pub const IRRIGATE: u8 = 6;
pub const MINE: u8 = 7;
pub const TRANSFORM: u8 = 8;
pub const POLLUTION: u8 = 9;
pub const AIRBASE: u8 = 10;
pub const TRANSPORTER: u8 = 11;

/// Advances the command checks (`0x49c820`).
pub const BRIDGE_BUILDING: u8 = 7;
pub const CONSTRUCTION: u8 = 0x12;
pub const RADIO: u8 = 0x42;
pub const RAILROAD: u8 = 0x43;
pub const REFRIGERATION: u8 = 0x46;

const OCEAN: u8 = crate::movement::OCEAN_TERRAIN;
const ROAD_BIT: u8 = 0x10;
const RAIL_BIT: u8 = 0x20;

/// The terrain abbreviations built into the executable at `0x5d11e8`
/// (24-byte stride); the @TERRAIN loader's result parser `0x4904f4` matches
/// names against these, after "no" (-1) and "yes" (-2). ToTPP has five more, for maps with sixteen grounds
/// (`TOTPP.dll` 0.18.4: the sixteen names at `0x10037450`, put into the loader's table at `0x1001d140`, static).
const ABBREVIATIONS: [&str; 16] = [
    "Drt", "Pln", "Grs", "For", "Hil", "Mou", "Tun", "Gla", "Swa", "Jun", "Oce", "Bbb", "Ccc",
    "Ddd", "Eee", "Fff",
];

/// The land is worked on all of ToTPP's sixteen grounds, and turned into them, where the rules have as many
/// ([`Rules::all_grounds`]). Before, the names of the five further ones were unknown and nothing could be done on them.
pub(crate) const ALL_GROUNDS: u64 = 2147483648;

/// The terrain-table fields terrain work reads (`0x5d11f0`, loader
/// `0x4141f4`): move cost `+0`, transform `+5`, irrigation/mine results
/// `+6/+7` (-1 no, -2 improve in place, else the resulting terrain) and
/// their turns `+0xa/+0xb`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerrainRow {
    pub move_cost: i32,
    pub transform: i8,
    pub results: [i8; 2],
    pub turns: [i32; 2],
}

fn parse_result(word: &str, grounds: usize) -> i8 {
    let word = word.trim();
    if word.eq_ignore_ascii_case("no") {
        -1
    } else if word.eq_ignore_ascii_case("yes") {
        -2
    } else {
        ABBREVIATIONS[..grounds]
            .iter()
            .position(|a| *a == word)
            .map_or(-3, |i| i as i8)
    }
}

/// The base terrain rows of `rules`, the first map's: 11, or 16 where they are known and there.
pub fn terrain_rows(rules: &Rules) -> Vec<TerrainRow> {
    terrain_rows_from(rules, 0)
}

/// The same from row `first` on ([`crate::several_maps::ground_of`]).
pub(crate) fn terrain_rows_from(rules: &Rules, first: usize) -> Vec<TerrainRow> {
    let Some(section) = rules.section("TERRAIN") else {
        return Vec::new();
    };
    let grounds = match rules.all_grounds {
        true => crate::several_maps::grounds_from(rules, first),
        false => 11,
    };
    section
        .rows
        .iter()
        .skip(first)
        .take(grounds)
        .map(|r| {
            let n = |i: usize| r.get(i).and_then(|f| f.trim().parse().ok()).unwrap_or(0);
            let w = |i: usize| r.get(i).map_or(-1, |f| parse_result(f, grounds));
            TerrainRow {
                move_cost: n(1),
                transform: w(14),
                results: [w(6), w(10)],
                turns: [n(8), n(12)],
            }
        })
        .collect()
}

/// The rules close terrain `t` to units: "yes" in its last column (record `+0x16`, -2).
pub fn impassable(rules: &Rules, t: usize) -> bool {
    rules
        .section("TERRAIN")
        .and_then(|s| s.rows.get(t))
        .and_then(|r| r.get(15))
        .is_some_and(|v| v.trim().eq_ignore_ascii_case("yes"))
}

/// The terrains [`impassable`] to units on `map`, bit `t` for terrain `t`.
pub(crate) fn closed_terrains(rules: &Rules, map: usize) -> u16 {
    let first = crate::several_maps::GROUND_APART * map;
    (0..16)
        .filter(|&t| impassable(rules, first + t))
        .fold(0, |mask, t| mask | 1 << t)
}

/// The tile facts the job command and progress read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobTile {
    pub terrain: u8,
    pub river: bool,
    pub improvements: u8,
    /// `0x57042e`: city bits with an owner.
    pub city: bool,
    /// `0x547f75`: ocean, river or irrigation on a diagonal neighbour or here.
    pub water: bool,
}

impl JobTile {
    fn ocean(self) -> bool {
        self.terrain == OCEAN
    }
    fn airbase(self) -> bool {
        self.improvements & 0x42 == 0x42
    }
    fn fortress_alone(self) -> bool {
        self.improvements & 0x42 == 0x40
    }
    fn polluted(self) -> bool {
        self.improvements & 0x82 == 0x80
    }
}

/// Who may do the work: the Settlers role (5) for every job; transform also
/// needs Engineers (type id 1, or @UNITS_ADVANCED G flag `0x20`), which also
/// work twice as fast (`0x4a283a`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Worker {
    pub settler: bool,
    pub engineer: bool,
}

impl Worker {
    pub fn of(rules: &Rules, type_id: u8) -> Worker {
        let id = usize::from(type_id);
        let settler = rules.unit_role(id) == Some(5);
        Worker {
            settler,
            engineer: id == 1 || (settler && rules.unit_advanced_flags(id) & 0x20 != 0),
        }
    }
}

/// Why the human job command refuses: the original's message key, and for
/// an advance message the advance it names (`0x4a2510`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Refusal {
    pub key: &'static str,
    pub advance: Option<u8>,
}

impl Refusal {
    /// A player-facing reason for the original message key.
    pub fn message(self) -> &'static str {
        match self.key {
            "ONLYSETTLERS" => "only Settlers and Engineers do terrain work",
            "RADIO" => "an airbase needs Radio",
            "CONSTRUCTION" => "a fortress needs Construction",
            "BRIDGEBUILDING" => "a road across a river needs Bridge Building",
            "RAILROADS" => "a railroad needs Railroad",
            "FARMLAND" => "farmland needs Refrigeration",
            "ALREADYAIR" => "there is already an airbase here",
            "ALREADYTRANSPORTER" => "there is already a transporter here",
            "NOLINK" => "from this map the unit can build no transporter",
            "NOPLACE" => "at this place on the other map no transporter can stand",
            "ALREADYROAD" => "there is already a railroad here",
            "ALREADYMINING" => "there is already a mine here",
            "ALREADYFARMLAND" => "there is already farmland here",
            "POLLUTED" => "clean up the pollution first",
            "NOWATER" => "irrigation needs water nearby",
            "ENGINEERS" => "only Engineers can transform terrain",
            "NOPOLLUTION" => "there is no pollution here",
            "not your unit" => "not your unit",
            _ => "that terrain cannot be improved this way",
        }
    }
}

fn refuse(key: &'static str) -> Option<Refusal> {
    Some(Refusal { key, advance: None })
}

fn needs(key: &'static str, advance: u8) -> Option<Refusal> {
    Some(Refusal {
        key,
        advance: Some(advance),
    })
}

/// The human job command's checks (`0x548073`), in the original's order.
pub fn job_refusal(
    job: u8,
    worker: Worker,
    tile: JobTile,
    rows: &[TerrainRow],
    knows: impl Fn(u8) -> bool,
) -> Option<Refusal> {
    if !worker.settler {
        return refuse("ONLYSETTLERS");
    }
    match job {
        AIRBASE => {
            if !knows(RADIO) {
                return needs("RADIO", RADIO);
            }
            if tile.city || tile.fortress_alone() || tile.ocean() {
                return refuse("CANTIMPROVE");
            }
            if tile.airbase() {
                return refuse("ALREADYAIR");
            }
            if tile.polluted() {
                return refuse("POLLUTED");
            }
        }
        TRANSPORTER => {
            if tile.city || tile.fortress_alone() || tile.airbase() || tile.ocean() {
                return refuse("CANTIMPROVE");
            }
            if tile.improvements & 0x82 == 0x82 {
                return refuse("ALREADYTRANSPORTER");
            }
            if tile.polluted() {
                return refuse("POLLUTED");
            }
        }
        FORTRESS => {
            if !knows(CONSTRUCTION) {
                return needs("CONSTRUCTION", CONSTRUCTION);
            }
            // The fortress-alone test precedes ALREADYFORT, so an existing
            // fortress reports CANTIMPROVE (0x5483ec).
            if tile.city || tile.ocean() || tile.airbase() || tile.fortress_alone() {
                return refuse("CANTIMPROVE");
            }
        }
        ROAD => {
            if tile.city || tile.ocean() {
                return refuse("CANTIMPROVE");
            }
            if tile.river && !knows(BRIDGE_BUILDING) {
                return needs("BRIDGEBUILDING", BRIDGE_BUILDING);
            }
            if tile.improvements & RAIL_BIT != 0 {
                return refuse("ALREADYROAD");
            }
            if tile.improvements & ROAD_BIT != 0 && !knows(RAILROAD) {
                return needs("RAILROADS", RAILROAD);
            }
        }
        IRRIGATE | MINE => {
            let row = rows.get(usize::from(tile.terrain))?;
            let result = row.results[usize::from(job - IRRIGATE)];
            if result >= 0 {
                return None;
            }
            if result == -1 || tile.city {
                return refuse("CANTIMPROVE");
            }
            if job == MINE {
                if tile.improvements & 0x0c == 0x08 {
                    return refuse("ALREADYMINING");
                }
            } else {
                if !tile.water {
                    return refuse("NOWATER");
                }
                if tile.improvements & 0x0c == 0x0c {
                    return refuse("ALREADYFARMLAND");
                }
                if tile.improvements & 0x04 != 0 && !knows(REFRIGERATION) {
                    return needs("FARMLAND", REFRIGERATION);
                }
            }
        }
        TRANSFORM => {
            if tile.ocean() {
                return refuse("CANTIMPROVE");
            }
            if !worker.engineer {
                return refuse("ENGINEERS");
            }
        }
        POLLUTION => {
            if !tile.polluted() {
                return refuse("NOPOLLUTION");
            }
        }
        _ => return refuse("CANTIMPROVE"),
    }
    None
}

/// Turns of work a job needs on this tile (`0x4a25ec..0x4a26db`).
pub fn job_turns(job: u8, tile: JobTile, rows: &[TerrainRow], transform_base: i32) -> i32 {
    let Some(row) = rows.get(usize::from(tile.terrain)) else {
        return 1;
    };
    match job {
        FORTRESS => row.move_cost / 2 + 3,
        ROAD => {
            let per = if tile.improvements & ROAD_BIT != 0 {
                4
            } else {
                2
            };
            per * row.move_cost + if tile.river { 2 } else { 0 }
        }
        IRRIGATE => row.turns[0],
        MINE => row.turns[1],
        TRANSFORM => row.move_cost * transform_base,
        _ => 4,
    }
}

/// The tile after a job completes (`0x4a299f..0x4a2ead`): terrain id and
/// improvement byte.
pub fn job_completion(
    job: u8,
    tile: JobTile,
    rows: &[TerrainRow],
    knows: impl Fn(u8) -> bool,
) -> (u8, u8) {
    let (mut terrain, mut imp) = (tile.terrain, tile.improvements);
    let row = |t: u8| rows.get(usize::from(t)).copied();
    // After a terrain change, improvements the new terrain cannot hold in
    // place are dropped (0x4a2c04..0x4a2ca0).
    let settle = |terrain: u8, imp: &mut u8| {
        if let Some(r) = row(terrain) {
            if r.results[0] != -2 && *imp & 0x04 != 0 {
                *imp &= !0x0c;
            }
            if r.results[1] != -2 && *imp & 0x0c == 0x08 {
                *imp &= !0x08;
            }
        }
    };
    match job {
        FORTRESS if !tile.city => imp = (imp | 0x40) & !0x02,
        ROAD => {
            if imp & ROAD_BIT != 0 || tile.city {
                if knows(RAILROAD) {
                    imp |= ROAD_BIT | RAIL_BIT;
                }
            } else {
                imp |= ROAD_BIT;
            }
        }
        IRRIGATE | MINE => {
            let k = usize::from(job - IRRIGATE);
            let result = row(terrain).map_or(-1, |r| r.results[k]);
            if result >= 0 {
                terrain = result as u8;
                settle(terrain, &mut imp);
            } else if job == IRRIGATE {
                if imp & 0x04 != 0 {
                    if knows(REFRIGERATION) {
                        imp |= 0x0c;
                    }
                } else {
                    imp = (imp & !0x08) | 0x04;
                }
            } else {
                imp = (imp & !0x04) | 0x08;
            }
        }
        TRANSFORM => {
            if let Some(r) = row(terrain).filter(|r| r.transform >= 0) {
                terrain = r.transform as u8;
                settle(terrain, &mut imp);
            }
        }
        POLLUTION => imp &= !0x80,
        AIRBASE if !tile.city => imp |= 0x42,
        _ => {}
    }
    (terrain, imp)
}

/// Whether these orders are a terrain job this module runs.
pub fn is_job(orders: u8) -> bool {
    (FORTRESS..=TRANSPORTER).contains(&orders)
}

/// Native water-source neighbours `0x5d15ec/0x5d15f4`.
const WATER: [(i32, i32); 5] = [(1, -1), (1, 1), (-1, 1), (-1, -1), (0, 0)];

impl WorldState {
    fn job_tile(&self, x: u16, y: u16) -> Option<JobTile> {
        let i = self.map.stored_index(x, y)?;
        let improvements = self.map.improvements[i];
        // 0x547f75 wraps x through 0x566ae2 (#565).
        let water = WATER.iter().any(|&(dx, dy)| {
            let Some((nx, ny)) = self.offset_tile(x, y, dx, dy) else {
                return false;
            };
            self.map.stored_index(nx, ny).is_some_and(|j| {
                self.map.terrain[j] & 0x0f == OCEAN
                    || self.map.river[j]
                    || self.map.improvements[j] & 0x04 != 0
            })
        });
        Some(JobTile {
            terrain: self.map.terrain[i] & 0x0f,
            river: self.map.river[i],
            improvements,
            city: improvements & 0xc2 == 0x02 && self.map.owner[i] != 0x0f,
            water,
        })
    }

    pub(crate) fn knows_advance(&self, civ: u8, advance: u8) -> bool {
        self.techs
            .get(usize::from(civ))
            .is_some_and(|bits| bits[usize::from(advance / 8)] & (1 << (advance % 8)) != 0)
    }

    /// The checks of the human job command (`0x548073`).
    pub(crate) fn job_problem(
        &self,
        rules: &Rules,
        civ: u8,
        unit: usize,
        job: u8,
    ) -> Result<(), Refusal> {
        let u = self
            .units
            .get(unit)
            .filter(|u| u.id != 0 && u.owner == civ)
            .ok_or(Refusal {
                key: "not your unit",
                advance: None,
            })?;
        let (x, y, type_id) = (u.x, u.y, u.type_id);
        let tile = self
            .job_tile(x, y)
            .filter(|_| job != TRANSPORTER)
            .ok_or(Refusal {
                key: "CANTIMPROVE",
                advance: None,
            })?;
        let rows = terrain_rows_from(rules, crate::several_maps::ground_of(y));
        if let Some(refusal) = job_refusal(job, Worker::of(rules, type_id), tile, &rows, |a| {
            self.knows_advance(civ, a)
        }) {
            return Err(refusal);
        }
        Ok(())
    }

    /// The human job command (`0x548073`): check, then the first turn of
    /// work.
    pub fn start_terrain_job(
        &mut self,
        rules: &Rules,
        civ: u8,
        unit: usize,
        job: u8,
    ) -> Result<(), Refusal> {
        self.job_problem(rules, civ, unit, job)?;
        self.work_terrain_job(rules, unit, job);
        Ok(())
    }

    /// Where a person's unit can build a transporter to from here, map by map: whether the place there is open, and of
    /// which kinds (`0x548073` with job 11, `0x5733a0`).
    pub(crate) fn transporters_to_build(
        &self,
        rules: &Rules,
        civ: u8,
        unit: usize,
    ) -> Result<Vec<crate::crossing::Buildable>, Refusal> {
        let no = |key| Refusal { key, advance: None };
        let u = (self.units.get(unit)).filter(|u| u.id != 0 && u.owner == civ);
        let u = u.ok_or(no("not your unit"))?;
        let tile = self.job_tile(u.x, u.y).ok_or(no("CANTIMPROVE"))?;
        if self.map.maps() < 2 {
            return Err(no("NOLINK"));
        }
        let worker = Worker::of(rules, u.type_id);
        if let Some(refusal) = job_refusal(TRANSPORTER, worker, tile, &[], |_| true) {
            return Err(refusal);
        }
        let maps = self.buildable(rules, unit);
        if maps.is_empty() {
            return Err(no("NOLINK"));
        }
        Ok(maps)
    }

    /// A person's unit begins a transporter to `map`.
    pub(crate) fn start_transporter(
        &mut self,
        rules: &Rules,
        civ: u8,
        unit: usize,
        (map, kind): (usize, u8),
    ) -> Result<(), Refusal> {
        let maps = self.transporters_to_build(rules, civ, unit)?;
        let to = maps.iter().find(|to| to.map == map && to.open);
        if to.is_none_or(|to| !to.kinds.contains(&kind)) {
            return Err(Refusal {
                key: "NOPLACE",
                advance: None,
            });
        }
        self.to_build.insert(unit, kind << 4 | map as u8);
        self.work_terrain_job(rules, unit, TRANSPORTER);
        Ok(())
    }

    /// One turn of work (`0x4a2560`).
    pub(crate) fn work_terrain_job(&mut self, rules: &Rules, unit: usize, job: u8) {
        let (x, y, owner) = {
            let u = &self.units[unit];
            (u.x, u.y, u.owner)
        };
        let Some(tile) = self.job_tile(x, y) else {
            return;
        };
        let rows = terrain_rows_from(rules, crate::several_maps::ground_of(y));
        let transform_base = rules.cosmic_row(12).unwrap_or(20) as i32;
        let needed = job_turns(job, tile, &rows, transform_base);
        self.units[unit].orders = job;
        let settler =
            |w: &WorldState, i: usize| rules.unit_role(usize::from(w.units[i].type_id)) == Some(5);
        let mut stack: Vec<usize> = (0..self.units.len())
            .filter(|&i| self.units[i].id != 0 && (self.units[i].x, self.units[i].y) == (x, y))
            .collect();
        stack.sort_by_key(|&i| self.units[i].stack_pos);
        // Take over the work of the first other worker on the same job.
        if let Some(&partner) = stack
            .iter()
            .find(|&&i| i != unit && settler(self, i) && self.units[i].orders == job)
        {
            let pooled = self.units[unit].work.wrapping_add(self.units[partner].work);
            self.units[unit].work = pooled;
            self.units[partner].work = 0;
        }
        let gain = if Worker::of(rules, self.units[unit].type_id).engineer {
            2
        } else {
            1
        };
        self.units[unit].work = self.units[unit].work.wrapping_add(gain);
        if i32::from(self.units[unit].work as i8) < needed {
            return;
        }
        for &i in &stack {
            if settler(self, i) && self.units[i].orders == job {
                self.units[i].work = 0;
                self.units[i].orders = crate::unit_orders::NONE;
            }
        }
        if job == POLLUTION && tile.polluted() {
            // 0x4a2e87: one polluted tile less.
            let polluted = &mut self.warming.at(y).polluted;
            *polluted = polluted.wrapping_sub(1);
        }
        let (terrain, mut imp) = job_completion(job, tile, &rows, |a| self.knows_advance(owner, a));
        if job == TRANSPORTER && !tile.city {
            let aim = self.to_build.get(&unit).copied().unwrap_or(0);
            self.put_transporter((x, y), usize::from(aim & 15), aim >> 4);
            imp = (imp | 0x82) & !0x40;
        }
        let i = self.map.stored_index(x, y).expect("job tile is on the map");
        self.map.terrain[i] = terrain;
        self.map.improvements[i] = imp;
        self.map.road[i] = imp & ROAD_BIT != 0;
        self.map.rail[i] = imp & RAIL_BIT != 0;
        // 0x57027a: the owner remembers the tile as it is now.
        if let Some(known) = self
            .map
            .known_improvements
            .get_mut(usize::from(owner).wrapping_sub(1))
        {
            if let Some(cell) = known.get_mut(i) {
                *cell = imp;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The derived Original terrain table the probe wrote into the vectors'
    /// header (numbers only; no Rules.txt is committed).
    fn rows() -> Vec<TerrainRow> {
        rows_of(ORIGINAL, 11)
    }

    const ORIGINAL: &str = include_str!("../../../docs/evidence/terrain-work-vectors.txt");
    /// The same with ToTPP's sixteen grounds and its own patch (`tools/totpp_work_check.py`), over a drawn table.
    const SIXTEEN: &str = include_str!("../../../docs/evidence/totpp-work-vectors.txt");

    fn rows_of(text: &str, grounds: usize) -> Vec<TerrainRow> {
        let table = text.lines().next().unwrap().split(": ").nth(1).unwrap();
        table
            .split_whitespace()
            .take(grounds)
            .map(|row| {
                let v: Vec<i32> = row.split(',').map(|n| n.parse().unwrap()).collect();
                TerrainRow {
                    move_cost: v[0],
                    transform: v[1] as i8,
                    results: [v[2] as i8, v[3] as i8],
                    turns: [v[4], v[5]],
                }
            })
            .collect()
    }

    /// ToTPP's sixteen grounds: worked on, and named in the columns, where the rules have as many and the game asks for it.
    #[test]
    fn the_five_grounds_of_totpp_are_worked_on() {
        let table = |rows: usize| {
            let row = |i: usize| match i {
                2 => "Grassland,1,2,2,1,1,Eee,0,1,2,Mou,0,2,2,Ccc,no,\n".to_string(),
                11 => "Broken Ground,3,2,1,1,0,yes,1,6,0,no,0,0,0,Grs,no,\n".to_string(),
                _ => format!("G{i},1,2,0,0,0,no,0,0,0,no,0,0,0,no,no,\n"),
            };
            let rows: String = (0..rows).map(row).collect();
            let mut rules = tot_kit::parse_rules(&format!("@TERRAIN\n{rows}\n"));
            rules.all_grounds = true;
            rules
        };
        let dry = |terrain: u8| JobTile {
            terrain,
            improvements: 0,
            river: false,
            water: false,
            city: false,
        };
        let engineer = Worker {
            settler: true,
            engineer: true,
        };
        let does = |rules: &Rules, job: u8, terrain: u8| {
            let (tile, rows) = (dry(terrain), terrain_rows(rules));
            let no = job_refusal(job, engineer, tile, &rows, |_| true).map(|r| r.key);
            let after = job_completion(job, tile, &rows, |_| true).0;
            (no, job_turns(job, tile, &rows, 20), after)
        };
        let new = table(48);
        assert_eq!(terrain_rows(&new).len(), 16);
        assert_eq!(does(&new, IRRIGATE, 2), (None, 1, 14));
        assert_eq!(does(&new, MINE, 2), (None, 2, 5));
        assert_eq!(does(&new, TRANSFORM, 2), (None, 20, 12));
        assert_eq!(does(&new, TRANSFORM, 11), (None, 60, 2));
        assert_eq!(does(&new, ROAD, 11).1, 6);
        assert_eq!(does(&new, IRRIGATE, 11).0, Some("NOWATER"));
        assert_eq!(does(&new, IRRIGATE, 14).0, Some("CANTIMPROVE"));
        // Games that do not ask for it, and rules with eleven, know neither the names nor the grounds.
        let old = Rules {
            all_grounds: false,
            ..table(48)
        };
        for rules in [old, table(33)] {
            assert_eq!(terrain_rows(&rules).len(), 11);
            assert_eq!(does(&rules, IRRIGATE, 2).0, Some("NOWATER"));
            assert_eq!(does(&rules, MINE, 2), (None, 2, 5));
            assert_eq!(does(&rules, TRANSFORM, 2).2, 2);
            assert_eq!(does(&rules, ROAD, 11).1, 1);
        }
    }

    /// The engine's own reading of the installed Original Rules.txt gives
    /// the table the native probe used.
    #[test]
    fn installed_rules_give_the_probed_terrain_table() {
        let Some(home) = std::env::var_os("CIVTOT_HOME") else {
            return;
        };
        let rules = tot_kit::parse_rules(&tot_kit::latin1(
            &std::fs::read(std::path::Path::new(&home).join("Original/Rules.txt")).unwrap(),
        ));
        assert_eq!(terrain_rows(&rules), rows());
        assert_eq!(rules.cosmic_row(12), Some(20));
    }

    struct Case<'a> {
        f: Vec<&'a str>,
    }

    impl Case<'_> {
        fn n(&self, i: usize) -> i64 {
            self.f[i].parse().unwrap()
        }
        fn list(&self, i: usize) -> Vec<i64> {
            if self.f[i] == "-" {
                return vec![];
            }
            self.f[i].split(',').map(|v| v.parse().unwrap()).collect()
        }
    }

    const WATER_NEIGHBOURS: [usize; 4] = [0, 2, 4, 6];

    /// Rebuild the probe's tile from one vector line.
    fn tile(c: &Case) -> JobTile {
        let terrain = c.n(2) as u8;
        let river = c.n(3) != 0;
        let improvements = c.n(4) as u8;
        let neighbours = c.list(6);
        let water = terrain == OCEAN
            || river
            || improvements & 0x04 != 0
            || WATER_NEIGHBOURS
                .iter()
                .any(|&k| neighbours[k] as u8 == OCEAN);
        JobTile {
            terrain,
            river,
            improvements,
            city: improvements & 0xc2 == 0x02,
            water,
        }
    }

    fn worker(type_id: i64) -> Worker {
        // Probe types: 0 Settlers, 1 Engineers (type id 1), 2 non-settler,
        // 3 Settlers role with @UNITS_ADVANCED G 0x20.
        Worker {
            settler: type_id != 2,
            engineer: type_id == 1 || type_id == 3,
        }
    }

    fn vectors(text: &str) -> Vec<String> {
        text.lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
            .map(String::from)
            .collect()
    }

    /// A road through the order and the owner's turn-start passes: the
    /// first turn of work at the command, the rest at later turn starts,
    /// then the map's road bit (which movement and yields read) and the
    /// unit's orders.
    #[test]
    fn world_road_job_runs_through_turn_starts() {
        let rules = tot_kit::parse_rules(
            "@COSMIC\n3\n2\n2\n10\n10\n1\n2\n7\n14\n8\n12\n10\n20\n\n\
             @UNITS\n\
             Settlers,nil,0,1,0,0,1,1,1,3,0,5,nil,000000000000000\n\
             Warriors,nil,0,1,0,1,1,1,1,1,0,1,nil,000000000000000\n\n\
             @TERRAIN\n\
             Desert,1,2,0,1,0,yes,1,5,5,yes,1,5,3,Pln,no\n\
             Plains,2,2,1,1,0,yes,1,5,1,For,0,15,0,Grs,no\n",
        );
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (x, y) = (2u16, 2u16);
        (w.units[0].x, w.units[0].y, w.units[0].owner) = (x, y, 1);
        let i = w.map.stored_index(x, y).unwrap();
        w.map.terrain[i] = 1; // Plains: move 2, so a road needs 2 * 2 = 4 turns.
        (w.map.improvements[i], w.map.river[i], w.map.owner[i]) = (0, false, 1);
        // A non-settler is refused with the original's key.
        (w.units[1].owner, w.units[1].type_id) = (1, 1);
        (w.units[1].x, w.units[1].y) = (x, y);
        assert_eq!(
            w.start_terrain_job(&rules, 1, 1, ROAD).unwrap_err().key,
            "ONLYSETTLERS"
        );
        w.start_terrain_job(&rules, 1, 0, ROAD).unwrap();
        assert_eq!((w.units[0].orders, w.units[0].work), (ROAD, 1));
        assert!(!crate::unit_orders::awaits_orders(w.units[0].orders));
        for turn in 2..=4 {
            w.turn_begun = 0;
            assert!(w.begin_civ_turn(&rules, 1));
            assert!(!w.begin_civ_turn(&rules, 1), "once per round");
            let done = turn == 4;
            assert_eq!(w.map.road[i], done, "turn {turn}");
        }
        assert_eq!(w.map.improvements[i] & ROAD_BIT, ROAD_BIT);
        assert_eq!(
            (w.units[0].orders, w.units[0].work),
            (crate::unit_orders::NONE, 0)
        );
    }

    #[test]
    fn job_command_matches_native_refusals_and_first_turn() {
        for (text, grounds) in [(ORIGINAL, 11), (SIXTEEN, 16)] {
            job_commands(text, &rows_of(text, grounds));
        }
    }

    fn job_commands(text: &str, rows: &[TerrainRow]) {
        let mut checked = 0;
        for line in vectors(text).iter().filter(|l| l.starts_with("job ")) {
            let c = Case {
                f: line.split_whitespace().collect(),
            };
            let job = c.n(1) as u8;
            let t = tile(&c);
            let advances = c.list(7);
            let knows = |a: u8| advances.contains(&i64::from(a));
            let w = worker(c.list(8)[0]);
            let refusal = job_refusal(job, w, t, rows, knows);
            let (orders, counter, terrain, imp, keys, asked) =
                (c.n(11), c.n(12), c.n(13), c.n(14), c.f[15], c.f[16]);
            match refusal {
                Some(r) => {
                    assert_eq!(keys, r.key, "{line}");
                    assert_eq!(
                        asked,
                        r.advance.map_or("-".into(), |a| a.to_string()),
                        "{line}"
                    );
                    assert_eq!((orders, counter), (255, 0), "{line}");
                    assert_eq!(
                        (terrain as u8, imp as u8),
                        (t.terrain | u8::from(t.river) << 7, t.improvements),
                        "{line}"
                    );
                }
                None => {
                    assert_eq!(keys, "-", "{line}");
                    // The first turn of work runs at once.
                    let gain: i64 = if w.engineer { 2 } else { 1 };
                    let needed = job_turns(job, t, rows, 20);
                    if gain >= i64::from(needed) {
                        let (nt, ni) = job_completion(job, t, rows, knows);
                        assert_eq!((orders, counter), (255, 0), "{line}");
                        assert_eq!((terrain as u8 & 0x0f, imp as u8), (nt, ni), "{line}");
                    } else {
                        assert_eq!((orders, counter), (i64::from(job), gain), "{line}");
                        assert_eq!(imp as u8, t.improvements, "{line}");
                    }
                }
            }
            checked += 1;
        }
        assert_eq!(checked, 7 * 160);
    }

    /// Rules text giving the probe's terrain table (from the vectors'
    /// header) and its four unit types: 0 Settlers, 1 Engineers (type id 1),
    /// 2 a non-settler, 3 Settlers role with @UNITS_ADVANCED G `0x20`.
    fn probe_rules() -> Rules {
        rules_of(&rows())
    }

    fn rules_of(rows: &[TerrainRow]) -> Rules {
        let word = |v: i8| match v {
            -1 => "no".to_string(),
            -2 => "yes".to_string(),
            t => ABBREVIATIONS[t as usize].to_string(),
        };
        let mut text = String::from("@COSMIC\n3\n2\n2\n10\n10\n1\n2\n7\n14\n8\n12\n10\n20\n\n");
        text += "@UNITS\n\
                 Settlers,nil,0,1,0,0,1,1,1,3,0,5,nil,000000000000000\n\
                 Engineers,nil,0,1,0,0,1,1,1,3,0,5,nil,000000000000000\n\
                 Warriors,nil,0,1,0,1,1,1,1,1,0,1,nil,000000000000000\n\
                 Workers,nil,0,1,0,0,1,1,1,3,0,5,nil,000000000000000\n\n";
        text += "@UNITS_ADVANCED\n";
        for flags in ["00000000", "00000000", "00000000", "00100000"] {
            text += &format!("11111111,0,0,0,0,0,{flags}\n");
        }
        text += "\n@TERRAIN\n";
        // A table of sixteen grounds is known by the rows of its resources, which are not asked for here.
        let more = if rows.len() > 11 { 3 } else { 1 };
        for (k, r) in (0..more).flat_map(|_| rows.iter().enumerate()) {
            text += &format!(
                "{},{},1,0,0,0,{},1,{},0,{},1,{},0,{},no\n",
                ABBREVIATIONS[k],
                r.move_cost,
                word(r.results[0]),
                r.turns[0],
                word(r.results[1]),
                r.turns[1],
                word(r.transform),
            );
        }
        let mut rules = tot_kit::parse_rules(&text);
        rules.all_grounds = rows.len() > 11;
        rules
    }

    /// Every native `work` vector replayed through the production per-turn
    /// path `work_terrain_job` (`0x4a2560`), with the vector's unit types,
    /// orders, counters, tile and advances placed in a world. The tile's
    /// water test is not set up: neither the turns nor the completion read it.
    #[test]
    fn job_progress_matches_native_turns_and_completion() {
        for (text, grounds) in [(ORIGINAL, 11), (SIXTEEN, 16)] {
            job_progress(text, &rows_of(text, grounds));
        }
    }

    fn job_progress(text: &str, rows: &[TerrainRow]) {
        let rules = rules_of(rows);
        assert_eq!(terrain_rows(&rules), rows);
        for (k, expected) in [(0u8, false), (1, true), (2, false), (3, true)] {
            assert_eq!(Worker::of(&rules, k).engineer, expected, "type {k}");
            assert_eq!(Worker::of(&rules, k).settler, k != 2, "type {k}");
        }
        let (x, y) = (2u16, 2u16);
        let mut checked = 0;
        let mut engineer_cases = 0;
        for line in vectors(text).iter().filter(|l| l.starts_with("work ")) {
            let c = Case {
                f: line.split_whitespace().collect(),
            };
            let job = c.n(1) as u8;
            let units = c.list(8);
            let (turns, terrain, imp) = (c.n(11), c.n(12), c.n(13));
            let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
            let i = w.map.stored_index(x, y).unwrap();
            w.map.terrain[i] = c.n(2) as u8;
            w.map.river[i] = c.n(3) != 0;
            w.map.improvements[i] = c.n(4) as u8;
            w.map.owner[i] = 1;
            w.techs[1] = [0; 32];
            for a in c.list(7) {
                w.techs[1][a as usize / 8] |= 1 << (a % 8);
            }
            assert_eq!(w.units.len(), 2);
            for (k, u) in w.units.iter_mut().enumerate() {
                if let Some(&type_id) = units.get(k) {
                    (u.x, u.y, u.owner, u.type_id) = (x, y, 1, type_id as u8);
                    u.orders = c.list(9)[k] as u8;
                    u.work = c.list(10)[k] as u8;
                    u.stack_pos = k as u16;
                } else {
                    // A lone worker: the second slot stands elsewhere.
                    (u.x, u.y) = (0, 0);
                }
            }
            if Worker::of(&rules, w.units[0].type_id).engineer {
                engineer_cases += 1;
            }
            let mut n = 0;
            while w.units[0].orders == job && n < 80 {
                w.work_terrain_job(&rules, 0, job);
                n += 1;
            }
            assert_eq!(n, turns, "{line}");
            assert_eq!(
                (w.map.terrain[i] & 0x0f, w.map.improvements[i]),
                (terrain as u8 & 0x0f, imp as u8),
                "{line}"
            );
            assert_eq!(w.map.river[i], terrain as u8 & 0x80 != 0, "{line}");
            let slots = 0..units.len();
            let orders: Vec<i64> = slots
                .clone()
                .map(|k| i64::from(w.units[k].orders))
                .collect();
            let work: Vec<i64> = slots.map(|k| i64::from(w.units[k].work)).collect();
            assert_eq!(c.list(14), orders, "{line}");
            assert_eq!(c.list(15), work, "{line}");
            checked += 1;
        }
        assert_eq!(checked, 7 * 80);
        assert!(engineer_cases >= 100, "{engineer_cases} Engineers cases");
    }

    #[test]
    fn native_settler_dispatch_spends_a_visit_on_one_job() {
        let vectors = include_str!("../../../docs/evidence/ai-settler-dispatch-vectors.txt");
        let rules = probe_rules();
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (x, y) = (2, 2);
        let tile = base.map.stored_index(x, y).unwrap();
        let mut checked = 0;
        for line in vectors.lines().skip(1) {
            let (inputs, visits) = line.split_once(" -> ").unwrap();
            let mode = inputs.split_whitespace().next().unwrap();
            let case = Case {
                f: inputs.split_whitespace().skip(2).collect(),
            };
            let mut world = base.clone();
            (
                world.map.terrain[tile],
                world.map.river[tile],
                world.map.improvements[tile],
            ) = (case.n(2) as u8, case.n(3) != 0, case.n(4) as u8);
            world.map.owner[tile] = 1;
            world.techs[1] = [0; 32];
            for advance in case.list(7) {
                world.techs[1][advance as usize / 8] |= 1 << (advance % 8);
            }
            (world.units[1].x, world.units[1].y) = (0, 0);
            let u = &mut world.units[0];
            (u.x, u.y, u.owner, u.type_id) = (x, y, 1, case.n(8) as u8);
            (u.orders, u.work) = (case.n(9) as u8, case.n(10) as u8);
            u.moves_left = if mode == "exhausted" { 0 } else { 3 };
            if mode == "new" {
                // The native probe directs the decision to install this order.
                u.orders = case.n(1) as u8;
            }
            let id = u.id;
            for (visit, fields) in visits.split_whitespace().enumerate() {
                if visit == 2 {
                    world.units[0].moves_left = 3;
                }
                let answer = i32::from(mode == "refused" && visit < 2);
                assert!(!world.finish_native_order(&rules, None, 1, 0, id, Some(answer)));
                let u = &world.units[0];
                let terrain = world.map.terrain[tile] | (u8::from(world.map.river[tile]) << 7);
                let expected: Vec<u8> = fields
                    .split(',')
                    .take(5)
                    .map(|field| field.parse().unwrap())
                    .collect();
                assert_eq!(
                    [
                        u.orders,
                        u.work,
                        3 - u.moves_left as u8,
                        terrain,
                        world.map.improvements[tile]
                    ],
                    expected.as_slice(),
                    "visit {visit}, {line}"
                );
            }
            checked += 1;
        }
        assert_eq!(checked, 2_000);
    }
}
