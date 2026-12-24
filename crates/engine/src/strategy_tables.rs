//! The tables part of the original's turn-start strategy pass (track E3, #117): `0x5063c6..0x50841e` of `0x505df1(civ)`, from the
//! unpatched `civ2.bak` executed by `tools/strategy_tables_check.py` (evidence `strategy-tables.md`), and the human civs' fewest and
//! most wonders per group, `0x473ac9`.
//!
//! The original runs the pass for every civ, people included, in the civ's turn after its cities and before its moves. It rebuilds
//! what the unit AI and the computer's purchases read, in five parts:
//!
//! 1. *clear* (`0x5063c6`): the wonders the civ has per group of seven (a working wonder in a city of the civ, `0x444a61`); the civ's
//!    tables emptied, but for the policies and the city counts; the founding notes (kind `0x15`, value above 0) counted per landmass.
//! 2. *founders* (`0x506758`): bits `0x80`, `0x100` and `0x200` of every unit's word `+6` cleared. A person's settlers (role 5) all
//!    get `0x200`, the founder's mark; so does any settler without a home on land, which marks a city of its civ less than 4 away
//!    (the nearest one of anybody, city flag `0x40`: it has its founder).
//! 3. *units* (`0x5069d9`): counts per type, military units (role 4 or less) and attack strength per landmass and in all, ships,
//!    caravans with a home. Damaged foreign units in sight become notes. Orders 1 and 2 set bit `0x100`; a computer's land unit asleep
//!    ashore, and any unit with orders `0x10` or more, wakes up, and one without orders beside a foreign unit gets orders `0x10`; a
//!    land unit at sea sleeps. Settlers with a home get the founder's mark while the landmass has fewer of them than it needs.
//! 4. *cities* (`0x5073fc`): city counts, sizes, items in production; foreign cities of hostile civs and empty cities become notes.
//! 5. *lands* (`0x507957`): the civ word's bit 2 (at war with somebody), and for landmasses 1 to 254 the marks (`0x5f7170`) and the
//!    policy (`0x5f7270`): 0 attack, 1 defend, 4 expand by sea, 5 grow. The names of the values are this port's reading of the rules
//!    that set them. A computer city on a landmass whose policy changed is asked for a new item (`0x4357ec`, `0x434d81`).
//!
//! [`WorldState::strategy_tables`] runs all five. **Nothing calls it** (slice E1 of decision 0010 does). The range makes **no random
//! draw**, so the kernel takes none.
//!
//! Engine policy and limits: one map (a home city on another map than its unit is not modelled), no network game (`0x607652` is 0).
//! The production chooser runs in the middle of part 5 in the original, when later landmasses still have their old policies; here the
//! asks are reported. A tile's units are asked through `unit_owner_at`, so they are only as right as that reader.

use crate::ai_ferry::AiSlot;
use crate::placement::diamond_distance;
use crate::site::SiteMap;
use crate::WorldState;
use tot_kit::Rules;

/// Bits of a unit's word `+6` that the pass owns.
pub const MARK_80: u16 = 0x80;
pub const MARK_FORTIFIED: u16 = 0x100;
pub const MARK_FOUNDER: u16 = 0x200;
/// City flags the pass sets: a founder is at hand; a caravan calls it home.
pub const CITY_HAS_FOUNDER: u32 = 0x40;
pub const CITY_HAS_CARAVAN: u32 = 0x1000;
/// The policies.
pub const ATTACK: u8 = 0;
pub const DEFEND: u8 = 1;
pub const EXPAND: u8 = 4;
pub const GROW: u8 = 5;

const FOUNDING_NOTE: i8 = 0x15;
const SLEEP: u8 = 3;
const ALERT: u8 = 0x10;
const NO_ORDERS: u8 = 0xFF;
const NO_HOME: u8 = 0xFF;
const SETTLER: i32 = 5;
const CARAVAN: i32 = 7;
const CITY_WALLS: usize = 8;
const MAP_MAKING: usize = 46;
/// Treaty word bits.
const CEASE_FIRE_OR_PEACE: u32 = 6;
const PEACE: u32 = 4;
const ALLIED: u32 = 8;
const HOSTILE: u32 = 0x20;
const WAR: u32 = 0x2000;

/// What the pass keeps for a civ and the world does not hold (decision 0010, "The new block"). Offsets are those of the civ record at
/// `0x5f68a0 + 3348 * civ`; the absolute addresses are civ 0's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CivTables {
    /// `0x5f7270`: policy per landmass.
    pub policy: [u8; 256],
    /// `0x5f7070`: caravans with a home, by the landmass they are on.
    pub caravans: [u8; 256],
    /// `0x5f6f70`: the sizes of the civ's cities per landmass, summed.
    pub sizes: [u8; 256],
    /// `0x5f6a70` (the record's "wants"): units of role 4 or less per landmass.
    pub military: [u16; 256],
    /// `0x5f6c70` (the record's "fears"): their and all other units' attack summed per landmass.
    pub strength: [u16; 256],
    /// `0x5f68bf`: wonders the civ has, by group of seven.
    pub wonders: [u8; 4],
    /// `0x5f6980`: units per type.
    pub types: [u8; 80],
    /// `0x5f6a20`: cities building each unit type.
    pub building: [u8; 80],
    /// `0x5f5a98`: units, but for those with attack 99.
    pub units: u32,
    /// `0x5f690e`, `0x5f6912`: military units, ships.
    pub military_units: u16,
    pub ships: u16,
    /// `0x5f6918`, `0x5f6916`: attack, and attack and defence, summed.
    pub attack: u16,
    pub attack_defence: u16,
    /// `0x5f73b2`: the AI notes.
    pub notes: [AiSlot; 48],
}

impl Default for CivTables {
    /// A new civ's tables, as the native initializer leaves them (`new_civ`).
    fn default() -> Self {
        let empty = AiSlot {
            x: 0,
            y: 0,
            map: 0,
            kind: -1,
            value: 0,
        };
        CivTables {
            policy: [GROW; 256],
            caravans: [0; 256],
            sizes: [0; 256],
            military: [0; 256],
            strength: [0; 256],
            wonders: [0; 4],
            types: [0; 80],
            building: [0; 80],
            units: 0,
            military_units: 0,
            ships: 0,
            attack: 0,
            attack_defence: 0,
            notes: [empty; 48],
        }
    }
}

/// What the pass reads and writes of a unit beside the world's record.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UnitMarks {
    /// Word `+6`; only [`MARK_80`], [`MARK_FORTIFIED`] and [`MARK_FOUNDER`] are touched.
    pub flags: u16,
    /// Byte `+0x0b`: the civs that see the unit.
    pub seen: u8,
}

/// The landmass records at `0x61bca8` (40 bytes apart).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LandmassRecords {
    /// Word `+0`: land tiles.
    pub size: [i16; 256],
    /// Word `+2`: plains and grassland tiles.
    pub open: [i16; 256],
}

/// What the pass needs besides the world and the tables.
#[derive(Debug, Clone, Copy)]
pub struct StrategyInputs<'a> {
    pub civ: usize,
    /// The byte `0x607655`, the civ whose turn it is: notes of kinds 2 and 3 send units only for this one.
    pub active: i32,
    /// The byte `0x606f49 + 60 * leader`, -1 to 1: the leader's bent for expansion.
    pub expansion: i32,
    pub landmasses: &'a LandmassRecords,
    /// `0x568f99` per unit slot: moves left, in thirds.
    pub moves_left: &'a [i32],
}

/// What the pass did besides the tables.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StrategyReport {
    /// The frame variable `-0x444`, which the stance part (`0x508423`) reads: the civ's settlers.
    pub settlers: i32,
    /// Units a note sent on their way (go-to orders).
    pub sent: Vec<usize>,
    /// Cities asked for a new item, with the landmass, in the original's order.
    pub asks: Vec<(usize, usize)>,
}

/// The frame variables that pass from part to part.
#[derive(Debug, Clone)]
struct Frame {
    /// `-0x444`.
    settlers: i32,
    /// `-0x850`: settlers per landmass.
    founders: [i32; 256],
    /// `-0x440`: founding notes per landmass.
    sites: [i32; 256],
    /// `-0x18`: the civ's cities on landmasses 1 to 254.
    land_cities: i32,
}

/// A unit type's row, as the original's signed bytes.
#[derive(Debug, Clone, Copy)]
struct TypeRow {
    domain: i32,
    attack: i32,
    defence: i32,
    hits: i32,
    role: i32,
    /// Byte `+0x24`, bit `0x20`.
    extra_founder: bool,
}

fn type_rows(rules: &Rules) -> Vec<TypeRow> {
    let byte = |v: Option<u32>| i32::from(v.unwrap_or(0) as u8 as i8);
    let count = rules.section("UNITS").map_or(0, |s| s.rows.len());
    (0..count)
        .map(|t| TypeRow {
            domain: byte(rules.unit_domain(t).map(u32::from)),
            attack: byte(rules.unit_attack(t)),
            defence: byte(rules.unit_defense(t)),
            hits: byte(rules.unit_hits(t).map(|h| h.wrapping_mul(10))),
            role: byte(rules.unit_role(t).map(u32::from)),
            extra_founder: rules.unit_advanced_flags(t) & 0x20 != 0,
        })
        .collect()
}

struct Pass<'a> {
    w: &'a mut WorldState,
    rules: &'a Rules,
    types: Vec<TypeRow>,
    sites: SiteMap,
    inputs: StrategyInputs<'a>,
    t: &'a mut [CivTables; 8],
    marks: &'a mut [UnitMarks],
    f: Frame,
    report: StrategyReport,
}

impl<'a> Pass<'a> {
    fn new(
        w: &'a mut WorldState,
        rules: &'a Rules,
        inputs: StrategyInputs<'a>,
        t: &'a mut [CivTables; 8],
        marks: &'a mut [UnitMarks],
    ) -> Self {
        assert!(inputs.civ < 8);
        assert!(
            marks.len() >= w.units.len(),
            "the pass needs the marks of every unit slot"
        );
        assert!(
            inputs.moves_left.len() >= w.units.len(),
            "the pass needs the moves left of every unit slot"
        );
        Pass {
            types: type_rows(rules),
            sites: SiteMap::from_world(w),
            w,
            rules,
            inputs,
            t,
            marks,
            f: Frame {
                settlers: 0,
                founders: [0; 256],
                sites: [0; 256],
                land_cities: 0,
            },
            report: StrategyReport::default(),
        }
    }

    fn human(&self, civ: usize) -> bool {
        self.w.human_mask >> (civ & 7) & 1 != 0
    }

    fn treaty(&self, other: usize) -> u32 {
        self.w.diplomacy[self.inputs.civ][other & 7]
    }

    /// `0x5701fc`: the landmass of a tile, none for ocean; an outside tile is on landmass 0.
    fn landmass(&self, x: i32, y: i32, map: usize) -> Option<usize> {
        (!self.sites.is_ocean(x, y, map)).then(|| self.sites.landmass(x, y, map))
    }

    fn unit_at(&self, u: usize) -> (i32, i32) {
        let unit = &self.w.units[u];
        (i32::from(unit.x as i16), i32::from(unit.y as i16))
    }

    fn city_at(&self, c: usize) -> (i32, i32) {
        let city = &self.w.cities[c];
        (i32::from(city.x as i16), i32::from(city.y as i16))
    }

    /// `0x4796d0` for the civ, on the only map.
    fn note(&mut self, (x, y): (i32, i32), kind: i32, value: i32) {
        // `0x56ca80` passes over a unit off the map.
        let moves: Vec<i32> = (0..self.w.units.len())
            .map(|u| {
                let (ux, uy) = self.unit_at(u);
                if self.sites.inside(ux, uy) {
                    self.inputs.moves_left[u]
                } else {
                    0
                }
            })
            .collect();
        let civ = self.inputs.civ;
        let sent = self.w.ai_note(
            self.rules,
            &mut self.t[civ].notes,
            civ as i32,
            (x, y),
            kind,
            value,
            0,
            self.inputs.active,
            &moves,
        );
        for (u, _, _) in sent {
            // The go-to's x stands where a sleeper's ship did (word `+0x14`).
            self.w.units[u].carrier = None;
            self.report.sent.push(u);
        }
    }

    /// `0x5692f7`: the unit sleeps, in no ship; one asleep already is left as it is.
    fn sleep(&mut self, u: usize) {
        let unit = &mut self.w.units[u];
        if unit.orders != SLEEP {
            unit.carrier = None;
            unit.goto = None;
        }
        unit.orders = SLEEP;
    }

    /// Part 1, `0x5063c6..0x506758`.
    fn clear(&mut self) {
        let civ = self.inputs.civ;
        // A wonder of group 2 that scenario options switch off (`0x444a6a`).
        let off = self.w.research_settings.flags & 0x80 != 0
            && self.w.ai_state.scenario_flags.unwrap_or(0) & 1 != 0;
        let mut wonders = [0u8; 4];
        for wonder in 0..28 {
            let city = usize::try_from(self.w.wonders[wonder]).ok();
            let own = city
                .and_then(|c| self.w.cities.get(c))
                .is_some_and(|c| usize::from(c.owner) == civ);
            if own
                && !(wonder == 20 && off)
                && self.w.has_active_wonder(self.rules, civ as u8, wonder)
            {
                wonders[wonder / 7] += 1;
            }
        }
        let old = &self.t[civ];
        self.t[civ] = CivTables {
            wonders,
            policy: old.policy,
            notes: old.notes,
            ..CivTables::default()
        };
        self.w.ai_state.landmass_flags[civ] = [0; 256];
        self.w.city_counts[civ] = 0;
        self.w.ai_state.population[civ] = 0;
        self.f.founders = [0; 256];
        self.f.sites = [0; 256];
        for note in self.t[civ].notes {
            if note.kind == FOUNDING_NOTE && note.value > 0 {
                let (x, y, map) = (i32::from(note.x), i32::from(note.y), note.map as usize);
                if let Some(land) = self.landmass(x, y, map) {
                    self.f.sites[land] += 1;
                }
            }
        }
    }

    /// Part 2, `0x506758..0x5069d9`.
    fn founders(&mut self) {
        let civ = self.inputs.civ;
        for u in 0..self.w.units.len() {
            let unit = &self.w.units[u];
            if unit.id == 0 || usize::from(unit.owner) != civ {
                continue;
            }
            self.marks[u].flags &= !(MARK_80 | MARK_FORTIFIED | MARK_FOUNDER);
            if self.types[usize::from(unit.type_id)].role != SETTLER {
                continue;
            }
            let home = unit.home;
            if self.human(civ) {
                self.marks[u].flags |= MARK_FOUNDER;
            }
            if home != NO_HOME {
                continue;
            }
            self.f.settlers += 1;
            let (x, y) = self.unit_at(u);
            let Some(land) = self.landmass(x, y, 0) else {
                continue;
            };
            self.marks[u].flags |= MARK_FOUNDER;
            self.f.founders[land] += 1;
            if let Some((city, distance)) = self.sites.nearest_city(x, y) {
                let city = &mut self.w.cities[city];
                if distance < 4 && usize::from(city.owner) == civ {
                    city.flags |= CITY_HAS_FOUNDER;
                }
            }
        }
    }

    /// Part 3, `0x5069d9..0x5073fc`.
    fn units(&mut self) {
        let civ = self.inputs.civ;
        for u in 0..self.w.units.len() {
            if self.w.units[u].id == 0 {
                continue;
            }
            if usize::from(self.w.units[u].owner) == civ {
                self.own_unit(u);
            } else {
                self.foreign_unit(u);
            }
        }
    }

    /// `0x506a55..0x506bac`: a foreign unit in sight, of a civ without cease-fire or peace, with half its hit points gone or more, is
    /// worth a note while the game keeps damage.
    fn foreign_unit(&mut self, u: usize) {
        let unit = &self.w.units[u];
        let hits = self.types[usize::from(unit.type_id)].hits;
        if self.w.game_flags & 0x10 == 0
            || self.treaty(usize::from(unit.owner)) & CEASE_FIRE_OR_PEACE != 0
            || self.marks[u].seen >> self.inputs.civ & 1 == 0
            || hits / 2 < (hits - i32::from(unit.damage)).max(0)
        {
            return;
        }
        let (x, y) = self.unit_at(u);
        let kind = if self.sites.is_ocean(x, y, 0) { 2 } else { 0 };
        self.note((x, y), kind, 1);
    }

    /// `0x506bb1..0x5073f7`.
    fn own_unit(&mut self, u: usize) {
        let civ = self.inputs.civ;
        let type_id = usize::from(self.w.units[u].type_id);
        let row = self.types[type_id];
        let home = self.w.units[u].home;
        if let Some(n) = self.t[civ].types.get_mut(type_id) {
            *n = n.wrapping_add(1);
        }
        if row.attack >= 99 {
            return;
        }
        if matches!(self.w.units[u].orders, 1 | 2) {
            self.marks[u].flags |= MARK_FORTIFIED;
        }
        let (x, y) = self.unit_at(u);
        let mut land = None;
        if self.sites.inside(x, y) {
            land = self.landmass(x, y, 0);
            if !self.human(civ) {
                self.wake(u, (x, y), row.domain, land.is_none());
            }
            if land.is_none() && row.domain == 0 {
                self.sleep(u);
            }
        } else {
            self.sleep(u);
        }
        let t = &mut self.t[civ];
        t.units = t.units.wrapping_add(1);
        if row.role <= 4 {
            t.military_units = t.military_units.wrapping_add(1);
            if let Some(land) = land {
                t.military[land] = t.military[land].wrapping_add(1);
            }
        }
        if row.role == CARAVAN && home != NO_HOME {
            if let Some(city) = self.w.cities.get_mut(usize::from(home)) {
                city.flags |= CITY_HAS_CARAVAN;
            }
            if let Some(land) = land {
                t.caravans[land] = t.caravans[land].wrapping_add(1);
            }
        }
        if row.role == SETTLER && home != NO_HOME {
            self.f.settlers += 1;
            let Some(land) = land else {
                return; // At sea it is not even counted below (`0x506f9f`).
            };
            self.settler(u, (x, y), land, usize::from(home));
        }
        let t = &mut self.t[civ];
        if row.domain == 2 {
            t.ships = t.ships.wrapping_add(1);
        }
        t.attack = t.attack.wrapping_add(row.attack as u16);
        t.attack_defence = t
            .attack_defence
            .wrapping_add((row.attack + row.defence) as u16);
        if let Some(land) = land {
            t.strength[land] = t.strength[land].wrapping_add(row.attack as u16);
        }
    }

    /// `0x506d04..0x506e05`: the orders of a computer's unit.
    fn wake(&mut self, u: usize, at: (i32, i32), domain: i32, ocean: bool) {
        let orders = &mut self.w.units[u].orders;
        if *orders == SLEEP && (domain != 0 || !ocean) {
            *orders = NO_ORDERS;
        }
        if *orders as i8 >= ALERT as i8 {
            *orders = NO_ORDERS;
        }
        if *orders == NO_ORDERS && self.w.adjacent_enemy(at, self.inputs.civ) >= 0 {
            self.w.units[u].orders = ALERT;
        }
    }

    /// `0x506fa4..0x5072b5`: a settler with a home, on land.
    fn settler(&mut self, u: usize, at: (i32, i32), land: usize, home: usize) {
        let civ = self.inputs.civ;
        self.f.founders[land] += 1;
        // The count the civ's last pass left: the city part comes later.
        let cities = i32::from(self.w.ai_state.city_landmasses[civ][land]);
        if cities != 0 {
            let per = match self.w.governments[civ] {
                0 | 1 => 4,
                2..=4 => 3,
                _ => 2,
            };
            let mut need = (per / 2 - self.inputs.expansion + cities - 1) / per;
            let type_id = self.w.units[u].type_id;
            if type_id == 1 || self.types[usize::from(type_id)].extra_founder {
                need += 1;
            }
            if self.f.founders[land] <= need.min(self.f.sites[land]) {
                self.marks[u].flags |= MARK_FOUNDER;
            }
        }
        let human = self.human(civ);
        let mark = &mut self.marks[u].flags;
        let Some(city) = self.w.cities.get_mut(home) else {
            return;
        };
        if city.flags & CITY_HAS_FOUNDER != 0 && *mark & MARK_FOUNDER != 0 && !human {
            self.f.founders[land] -= 1;
            *mark &= !MARK_FOUNDER;
        }
        let (cx, cy) = (i32::from(city.x as i16), i32::from(city.y as i16));
        let sites = &self.sites;
        if *mark & MARK_FOUNDER != 0
            && diamond_distance(sites.width, sites.flat, at.0, at.1, cx, cy) <= 4
        {
            city.flags |= CITY_HAS_FOUNDER;
        }
    }

    /// `0x57054f` on a city's tile: nobody's unit stands there.
    fn empty(&self, at: (i32, i32)) -> bool {
        self.w
            .map
            .stored_index(at.0 as u16, at.1 as u16)
            .and_then(|i| self.w.unit_owner_at(i))
            .is_none()
    }

    /// Part 4, `0x5073fc..0x507957`.
    fn cities(&mut self) {
        let civ = self.inputs.civ;
        self.w.ai_state.city_landmasses[civ] = [0; 256];
        self.f.land_cities = 0;
        for c in 0..self.w.cities.len() {
            let at = self.city_at(c);
            if self.w.cities[c].city_id == 0 || !self.sites.inside(at.0, at.1) {
                continue;
            }
            if usize::from(self.w.cities[c].owner) == civ {
                self.own_city(c, at);
            } else {
                self.foreign_city(c, at);
            }
        }
    }

    /// `0x507794..0x507952`.
    fn own_city(&mut self, c: usize, at: (i32, i32)) {
        let civ = self.inputs.civ;
        let size = self.w.cities[c].size as u8;
        let building = self.w.cities[c].building;
        self.w.city_counts[civ] = self.w.city_counts[civ].wrapping_add(1);
        let population = &mut self.w.ai_state.population[civ];
        *population = population.wrapping_add(i16::from(size as i8));
        if let Some(n) = usize::try_from(building)
            .ok()
            .and_then(|item| self.t[civ].building.get_mut(item))
        {
            *n = n.wrapping_add(1);
        }
        if let Some(land) = self.landmass(at.0, at.1, 0) {
            let sizes = &mut self.t[civ].sizes[land];
            *sizes = sizes.wrapping_add(size);
            let count = &mut self.w.ai_state.city_landmasses[civ][land];
            *count = count.wrapping_add(1);
            if (1..255).contains(&land) {
                self.f.land_cities += 1;
            }
        }
        if self.empty(at) {
            self.note(at, 1, 5);
        }
    }

    /// `0x507552..0x50778f`.
    fn foreign_city(&mut self, c: usize, at: (i32, i32)) {
        let civ = self.inputs.civ;
        let city = &self.w.cities[c];
        let owner = usize::from(city.owner) & 7;
        // Early in the game a person's city counts only once the civ knows it.
        if i32::from(self.w.difficulty) * i32::from(self.w.turn) <= 200
            && city.known_to >> civ & 1 == 0
            && self.human(owner)
        {
            return;
        }
        let treaty = self.treaty(owner);
        let walls = city.has_building(CITY_WALLS);
        if (self.w.ai_hostile(civ, owner) || treaty & HOSTILE != 0 && treaty & ALLIED == 0)
            && (i32::from(self.w.turn) + c as i32) % 3 != 0
        {
            self.note(at, 0, if walls { 2 } else { 4 });
        }
        if self.empty(at) && treaty & (CEASE_FIRE_OR_PEACE | ALLIED) == 0 {
            self.note(at, 1, 2);
            self.note(at, 0, 3);
        }
    }

    /// Part 5, `0x507957..0x50840f`.
    fn lands(&mut self) {
        let civ = self.inputs.civ;
        self.t[civ].policy[0] = GROW;
        self.t[civ].policy[255] = GROW;
        let at_war = (1..8).any(|o| o != civ && self.treaty(o) & WAR != 0);
        let flags = &mut self.w.ai_state.civ_flags[civ];
        *flags = *flags & !2 | if at_war { 2 } else { 0 };
        // Tiles a city may take: tighter when a person leads the ranking, and with option 4.
        let first = usize::from(self.w.power_order[7]) & 7;
        let mut room = 6;
        if self.human(first) && self.w.city_counts[first] > 4 && self.w.turn > 150 {
            room += 1;
        }
        if self.w.research_settings.flags & 4 != 0 {
            room += 1;
        }
        for land in 1..255 {
            self.landmass_policy(land, room);
        }
        let islands = self.w.ai_state.city_landmasses[civ][255];
        if islands != 0 && i32::from(islands) >= self.f.land_cities {
            self.t[civ].policy[255] = EXPAND;
        }
    }

    /// `0x507a87..0x5083af`.
    fn landmass_policy(&mut self, land: usize, room: i32) {
        let civ = self.inputs.civ;
        let cities = |w: &WorldState, c: usize| i32::from(w.ai_state.city_landmasses[c][land]);
        let military: [i32; 8] = std::array::from_fn(|c| i32::from(self.t[c].military[land]));
        let strength: [i32; 8] = std::array::from_fn(|c| i32::from(self.t[c].strength[land]));
        let own_cities = cities(self.w, civ);
        let (mut threatened, mut target, mut outgunned) = (false, false, false);
        let (mut all_units, mut all_cities) = (0, 0);
        let mut marks = 0;
        for o in 1..8 {
            let their_cities = cities(self.w, o);
            if military[o] == 0 || strength[civ] >> 2 >= strength[o] && their_cities == 0 {
                continue;
            }
            all_units += military[o];
            all_cities += their_cities;
            if o == civ {
                continue;
            }
            let treaty = self.treaty(o);
            if self.w.ai_hostile(civ, o) || treaty & HOSTILE != 0 {
                if military[o] < strength[civ] || military[civ] > strength[o] || own_cities == 0 {
                    target = true;
                } else {
                    threatened = true;
                }
            }
            if self.human(o)
                && treaty & CEASE_FIRE_OR_PEACE != 0
                && (strength[civ] >> 1) + military[civ] < strength[o]
            {
                outgunned = true;
            }
            if treaty & ALLIED != 0 {
                // An ally's count twice and leave no mark.
                all_units += military[o];
                all_cities += their_cities;
                continue;
            }
            let peace = treaty & PEACE != 0;
            if their_cities != 0 {
                marks |= if peace { 2 } else { 1 };
            }
            marks |= if peace { 8 } else { 4 };
        }
        if cities(self.w, 0) != 0 {
            target = true;
        }
        marks |= self.w.ai_state.landmass_flags[civ][land];
        // The civ's own units and cities are in both sums already, so they count twice.
        let per_city = if marks != 0 {
            room
        } else {
            self.inputs.expansion + room + 1
        };
        let records = self.inputs.landmasses;
        let full = (military[civ] + all_units) * 2 > i32::from(records.size[land])
            || (own_cities + all_cities) * per_city + 2 > i32::from(records.open[land]);
        let sails = civ != 0 && self.w.techs[civ][MAP_MAKING >> 3] >> (MAP_MAKING & 7) & 1 != 0;
        let mut policy = if full && sails { EXPAND } else { GROW };
        if target {
            policy = ATTACK;
        }
        if threatened || outgunned {
            policy = DEFEND;
        }
        if threatened {
            marks |= 0x10;
        }
        if military[civ] == 0 && own_cities == 0 && marks & 0xC != 8 {
            policy = ATTACK;
        }
        self.w.ai_state.landmass_flags[civ][land] = marks;
        let old = std::mem::replace(&mut self.t[civ].policy[land], policy);
        if old != policy && !self.human(civ) {
            // `0x4357ec`: by the tile's landmass byte, ocean or not.
            for c in 0..self.w.cities.len() {
                let (x, y) = self.city_at(c);
                let city = &self.w.cities[c];
                if city.city_id != 0
                    && usize::from(city.owner) == civ
                    && self.sites.landmass(x, y, 0) == land
                {
                    self.report.asks.push((land, c));
                }
            }
        }
    }
}

impl WorldState {
    /// The tables part of the strategy pass for `inputs.civ`; see the module documentation.
    ///
    /// `tables` holds every civ's: the pass rewrites the civ's own and reads what the others' last passes left. `marks` has one entry
    /// per unit slot. In the world it writes the civ's units' orders, go-to and carrier; city flags; `city_counts`; and of `ai_state`
    /// the civ's `population`, `city_landmasses`, `landmass_flags` (the marks) and `civ_flags`.
    pub fn strategy_tables(
        &mut self,
        rules: &Rules,
        inputs: StrategyInputs,
        tables: &mut [CivTables; 8],
        marks: &mut [UnitMarks],
    ) -> StrategyReport {
        let mut pass = Pass::new(self, rules, inputs, tables, marks);
        pass.clear();
        pass.founders();
        pass.units();
        pass.cities();
        pass.lands();
        pass.report.settlers = pass.f.settlers;
        pass.report
    }
}

/// `0x473ac9`, at the start of each round: per group of seven wonders, the fewest (`0x6287e8`, 99 without a human civ) and the most
/// (`0x6287ec`) that a human civ has, by the counts of each one's last pass.
pub fn human_wonder_range(human_mask: u8, wonders: &[[u8; 4]; 8]) -> ([u8; 4], [u8; 4]) {
    let (mut fewest, mut most) = ([99u8; 4], [0u8; 4]);
    for civ in (1..8).filter(|c| human_mask >> c & 1 != 0) {
        for group in 0..4 {
            fewest[group] = fewest[group].min(wonders[civ][group]);
            most[group] = most[group].max(wonders[civ][group]);
        }
    }
    (fewest, most)
}

#[cfg(test)]
mod tests;
