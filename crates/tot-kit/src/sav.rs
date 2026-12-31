//! SAV/SCN decoding — the proven `0x32` base layout, ported from the
//! Python reference walker (`tools/totctl.py walk_save`).
//!
//! Every offset below is evidence-backed (`docs/evidence/README.md`
//! §T0-6, §T0-7, §RG-1); nothing here is folklore. Raw record bytes are
//! kept alongside typed views so a future byte-compatible writer (T1-8)
//! can round-trip fields we have not decoded yet.
//!
//! Layout (file offsets, little-endian):
//!
//! | offset | size | contents |
//! |---|---|---|
//! | 0 | 8 | magic `CIVILIZE` |
//! | 10 | 2 | version u16 (`0x32`; `0x31`, without the 168 B before the transporters; `0x33` = ToTPP-extended: front sections identical, maps 14 B/tile, in its older releases all but the last) |
//! | 12 | 640 | unit transport relationships (Rules.txt-derived settings) |
//! | 652 | 16 | menu |
//! | 668 | 38 | game block: turn i16, year i16, **difficulty u8@684**, seed word ×2 @685–688, **rivals u8@689** (§RG-1) |
//! | 706 | 200 | technologies: 100 "first discovered" + 100 bitmask |
//! | 906 | 56 | wonders, 28 × i16 (−1 unbuilt, −2 destroyed) |
//! | 962 | 288 | undecoded |
//! | 1250 | 7×242 | civ name blocks (8 NUL-terminated strings each) |
//! | 2944 | 8×3348 | civ property blocks |
//! | 29728 | 168+4+14N | transporters: fixed 168 B, count u32@+168, records ×14 (issue #49); with count 0 the next section starts at 29900 — which is why the map header reads "at 29900" on every count-0 file (standard games, ROMFALL) |
//! | 29728+172+14N | 16 | map header, 8 × i16 (see [`MapHeader`]) |
//!
//! The map blocks follow the header, then a `2*hdr[5]*hdr[6]` blob and a
//! 10240-byte blob; units (N × 40 B) and cities (M × 92 B, name at
//! +34, so blob end → first name = 40·N + 34) are located after that by
//! the name-chain scan with the anti-fabrication arithmetic gate (issues
//! #49/#58).

use std::fmt;

use crate::KnownAdvances;

pub const MAGIC: &[u8; 8] = b"CIVILIZE";

/// Walk error — no panics on malformed input, ever.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SavError {
    BadMagic,
    UnknownVersion(u16),
    /// a game of an older edition saved in the middle of its scenario's events
    OldEvents,
    Truncated(&'static str),
    /// map header invariant failed: no decodable embedded map
    NoMap,
    /// a city slot framed by the @698/@700 counts holds no valid name at
    /// +34 (#49/#58 anti-fabrication gate)
    NoCityChain,
    /// writer edit rejected (out-of-range index, oversize string, …)
    BadEdit(&'static str),
}

impl fmt::Display for SavError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SavError::BadMagic => write!(f, "not a Civ2 save/scenario (bad magic)"),
            SavError::UnknownVersion(v) => write!(f, "unknown save version 0x{v:04x}"),
            SavError::OldEvents => write!(
                f,
                "a saved game of an older edition with events under way; only its scenarios can be converted"
            ),
            SavError::Truncated(what) => write!(f, "truncated file while reading {what}"),
            SavError::NoMap => write!(f, "surface invariant failed; no decodable map"),
            SavError::NoCityChain => write!(
                f,
                "the unit/city counts (@698/@700) do not frame valid city records"
            ),
            SavError::BadEdit(why) => write!(f, "bad save edit: {why}"),
        }
    }
}

impl std::error::Error for SavError {}

fn u16le(d: &[u8], off: usize) -> Result<u16, SavError> {
    d.get(off..off + 2)
        .map(|b| u16::from_le_bytes([b[0], b[1]]))
        .ok_or(SavError::Truncated("u16"))
}

fn i16le(d: &[u8], off: usize) -> Result<i16, SavError> {
    d.get(off..off + 2)
        .map(|b| i16::from_le_bytes([b[0], b[1]]))
        .ok_or(SavError::Truncated("i16"))
}

fn u32le(d: &[u8], off: usize) -> Result<u32, SavError> {
    d.get(off..off + 4)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .ok_or(SavError::Truncated("u32"))
}

/// Map header: 8 × i16 at the map section start.
///
/// Proven reading (`walk_save`, §T0-6; dims three-size-confirmed §RG-1;
/// RAM mirror at `0x6705a0`, evidence §Map tile framing):
/// `raw[0]` = the logical x range (2 × stored width: diamond x is doubled),
/// `raw[1]` = height, `raw[2] = area` = the *stored* tile count
/// (`raw[0]/2 × raw[1]` dense tiles), `raw[4]` = the resource seed
/// (u16 `0x6705a8`; huts and resources derive from it), `raw[7]` = the
/// highest map index (u16 `0x6705ae`): the original's writer `0x56fa9d` and
/// loader `0x56fcb1` both loop maps `0..=raw[7]`, one `13 × raw[2] + 2` block
/// each (#331; Midgard `3` = four maps, every classic file `0`; ToTPP `0x33`
/// blocks are `14 × raw[2] + 2`). `raw[3]` is
/// not the map count (a `0` file can still carry its surface map — issue
/// #58). `raw[5]*raw[6]` sizes a following blob.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapHeader {
    pub raw: [i16; 8],
}

impl MapHeader {
    /// Stored terrain-grid width (= `raw[0] / 2`).
    pub fn stored_w(&self) -> usize {
        (self.raw[0] / 2) as usize
    }
    /// Stored terrain-grid height (= `raw[1]`).
    pub fn stored_h(&self) -> usize {
        self.raw[1] as usize
    }
    /// Stored tile count (must equal `stored_w * stored_h` to decode).
    pub fn surface(&self) -> usize {
        self.raw[2] as usize
    }
    /// Number of maps the original reads (`raw[7] + 1`, #331).
    pub fn map_count(&self) -> usize {
        self.raw[7].max(0) as usize + 1
    }
    /// The surface invariant — the test for a decodable embedded map —
    /// plus sign checks on every field the parser sizes sections with
    /// (reviewer finding #64: a negative `raw[5]` overflowed the blob size).
    pub fn decodable(&self) -> bool {
        self.raw[0] > 0
            && self.raw[1] > 0
            && self.raw[2] > 0
            && self.raw[3] >= 0
            && self.raw[5] >= 0
            && self.raw[6] >= 0
            && self.raw[7] >= 0
            && self.surface() == self.stored_w() * self.stored_h()
    }
    /// Logical (display) grid dims: `raw[0] × raw[1]` — the coordinate
    /// space of unit and city records.
    pub fn logical_dims(&self) -> (usize, usize) {
        (self.raw[0] as usize, self.raw[1] as usize)
    }
    /// Logical (x, y) → stored tile index: `y * stored_w + x / 2`, the
    /// game's own tile accessor (`0x56fff0`: `base + 6*(w*y) + 6*(x>>1)`;
    /// in-bounds test `0x4030f0`: `0 <= x < raw[0]`, `0 <= y < raw[1]`).
    /// Evidence §Map tile framing: 146/146 ROMFALL cities sit on their
    /// city-flag tile. (The earlier `(x - (y&1))/2 - 1` mapping was
    /// measured against the wrong terrain byte.)
    pub fn stored_index(&self, x: usize, y: usize) -> Option<usize> {
        if x >= self.raw[0].max(0) as usize || y >= self.stored_h() {
            return None;
        }
        Some(y * self.stored_w() + x / 2)
    }
}

/// One decoded map block: seven per-civ remembered-improvement arrays
/// (civs 1..7; visibility itself is tile byte +4) and the 6-B tile records. The
/// block starts right after the 16-B map header; a 2-B trailer (a copy of
/// the resource seed) follows the records. An earlier framing put those
/// 2 bytes in front, which shifted every record by 2: terrain still came
/// out right through `6t+4` plus a `-1` in the index, but the "road/rail"
/// bits it read at `6t+14` were the next tile's visibility byte.
///
/// Tile record, in the game's framing (evidence §Map tile framing: the
/// live tile array at `[0x5deaa8]` equals this block byte for byte, and
/// the accessors below are the game's own):
///
/// | byte | content | evidence |
/// |---|---|---|
/// | +0 | terrain `& 0x0F`; `0x40` special flag; `0x80` river | `0x5700ff`; ROMFALL: every city on land |
/// | +1 | `0x01` unit, `0x02` city, `0x10` road, `0x20` railroad; others improvements | ROMFALL: 423/423 unit tiles, 146/146 city tiles; road/rail by network shape |
/// | +2 | top 3 bits: a site value read by start placement (`0x57024c`) | meaning open |
/// | +3 | landmass id (index into the 10240-B landmass table) | `0x5701d1` |
/// | +4 | per-civ visibility bits | `0x489b66` tests it against the human mask |
/// | +5 | fertility `& 0x0F`; owner `>> 4` (`0xF` = none) | `0x570390`, `0x570169`; 146/146 city tiles carry the city's owner |
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapBlock {
    /// Seven remembered-improvement arrays, civ 1..7, each one byte per tile.
    /// File loop 0x56fbb6..0x56fc07; accessor 0x57008f.
    pub visibility: Vec<u8>,
    /// 6 B per stored tile, in stored order.
    pub tile_fields: Vec<u8>,
    /// The 2-B trailer: the seed of this map's villages and resources. Each map has its own (Midgard: 44, 28, 60, 38);
    /// the header repeats the first one's. ToTPP makes it negative where the map has resources of its own.
    pub seed: u16,
    /// ToTPP's custom resources, a byte for each tile: 0 none, 1 or 2. Only where the seed is negative.
    pub resources: Option<Vec<u8>>,
}

impl MapBlock {
    fn byte(&self, t: usize, k: usize) -> u8 {
        self.tile_fields[6 * t + k]
    }
    /// Terrain id (`& 0x0F`, 0–10 → Rules.txt @TERRAIN ids; 10 = ocean).
    pub fn terrain(&self, t: usize) -> u8 {
        self.byte(t, 0) & 0x0F
    }
    /// Bit `0x40` of the terrain byte: the same flag the `.MP` format
    /// carries as "special" (70 tiles on ROMFALL). Its game meaning is
    /// not oracle-checked.
    pub fn is_special(&self, t: usize) -> bool {
        self.byte(t, 0) & 0x40 != 0
    }
    /// River flag (bit `0x80` of the terrain byte).
    pub fn is_river(&self, t: usize) -> bool {
        self.byte(t, 0) & 0x80 != 0
    }
    /// The occupancy/improvement byte (+1), raw.
    pub fn improvements(&self, t: usize) -> u8 {
        self.byte(t, 1)
    }
    /// A unit stands on the tile (`+1 & 0x01`).
    pub fn has_unit(&self, t: usize) -> bool {
        self.byte(t, 1) & 0x01 != 0
    }
    /// A city stands on the tile (`+1 & 0x02`).
    pub fn has_city(&self, t: usize) -> bool {
        self.byte(t, 1) & 0x02 != 0
    }
    /// Road (`+1 & 0x10`): on ROMFALL 84 % of these tiles have one or two
    /// road neighbours (a network of lines), unlike the clustered
    /// `0x04`/`0x08` bits.
    pub fn has_road(&self, t: usize) -> bool {
        self.byte(t, 1) & 0x10 != 0
    }
    /// Railroad (`+1 & 0x20`): on Warring States all 297 such tiles also
    /// carry the road bit and 99 % have one or two rail neighbours (lines).
    /// Not oracle-checked.
    pub fn has_rail(&self, t: usize) -> bool {
        self.byte(t, 1) & 0x20 != 0
    }
    /// Top three bits of byte +2 (read by start placement, `0x57024c`).
    pub fn site_bits(&self, t: usize) -> u8 {
        self.byte(t, 2) >> 5
    }
    /// Landmass id (byte +3).
    pub fn landmass(&self, t: usize) -> u8 {
        self.byte(t, 3)
    }
    /// Per-civ visibility bits (byte +4, bit n = civ n).
    pub fn visible_to(&self, t: usize) -> u8 {
        self.byte(t, 4)
    }
    /// Fertility (byte +5 `& 0x0F`).
    pub fn fertility(&self, t: usize) -> u8 {
        self.byte(t, 5) & 0x0F
    }
    /// Owning civ (byte +5 `>> 4`; `0xF` = none).
    pub fn owner(&self, t: usize) -> Option<u8> {
        match self.byte(t, 5) >> 4 {
            0xF => None,
            o => Some(o),
        }
    }
    /// Histogram of terrain ids (index = id).
    pub fn terrain_histogram(&self) -> [usize; 64] {
        let mut h = [0usize; 64];
        for t in 0..self.tile_fields.len() / 6 {
            h[self.terrain(t) as usize] += 1;
        }
        h
    }
}

/// Names in saves are Latin-1 bytes (evidence §T0-6; ROMFALL city 35 is
/// "Arsinoë", byte 0xEB). Every byte maps to the code point of the same
/// value, so decoding never loses text (reviewer finding #69).
pub fn latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| b as char).collect()
}

/// A 40-byte unit record in the **game's own framing** (evidence §T1-6
/// combat, "record framing"): record `i` is the game's unit index `i` (the
/// active-unit field @674 and the stack links use these indices). Until
/// 2026-11-03 this crate framed records 6 bytes late (old offsets were
/// these plus 6, the index was the game index − 1, and the last "record"
/// was the first city's 34-byte head). Fields: x u16@0 / y u16@2 (logical grid), z @4, attr
/// u16@6, type u8@8 (Rules @UNITS index), owner u8@9 (0 = barbarians,
/// 1..7 = players, bit 0x10 = leader unit), moves spent @10, visibility
/// @11, damage @12, last direction @13, orders @17, home city @18, stack
/// links i16@26/@28, id u32@30 (re-assigned at load).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitRecord {
    pub raw: [u8; 40],
}

impl UnitRecord {
    pub fn x(&self) -> u16 {
        u16::from_le_bytes([self.raw[0], self.raw[1]])
    }
    pub fn y(&self) -> u16 {
        u16::from_le_bytes([self.raw[2], self.raw[3]])
    }
    pub fn type_id(&self) -> u8 {
        self.raw[8]
    }
    /// Map index u8@4 (#331): all 70 Midgard units stand on a unit-flagged
    /// tile of the map this names, and only the map-0 ones on map 0.
    pub fn map_id(&self) -> u8 {
        self.raw[4]
    }
    pub fn owner(&self) -> u8 {
        self.raw[9]
    }
    /// Leader-unit flag (bit 0x10 of owner — e.g. Pope Leo I in ROMFALL).
    pub fn is_leader(&self) -> bool {
        self.raw[9] & 0x10 != 0
    }
    /// Transient u32 identity at +30. The load loop reassigns alive IDs
    /// (`0x45f06e`); creation stores a full dword (`0x56a45c`).
    pub fn id(&self) -> u32 {
        u32::from_le_bytes(self.raw[30..34].try_into().unwrap())
    }
    /// Attribute word u16@6: bit `0x2000` = veteran (read by the
    /// attack/defence strength functions, set by promotion; oracle battle
    /// 6), bit `0x0100` set on fortified/sentried units.
    pub fn attr(&self) -> u16 {
        u16::from_le_bytes([self.raw[6], self.raw[7]])
    }
    pub fn is_veteran(&self) -> bool {
        self.attr() & 0x2000 != 0
    }
    /// Movement spent this turn, u8@10, in units of the game's one-move
    /// byte (15 in FallRome; panel "Moves: 0 12/15" for 3 spent).
    pub fn moves_spent(&self) -> u8 {
        self.raw[10]
    }
    /// Saved map visibility mask, +11; normal unit-map gate 0x466ae8.
    pub fn visibility(&self) -> u8 {
        self.raw[11]
    }
    /// Damage taken (hit points lost; HP = Rules `h` × 10), u8@12 —
    /// oracle battles: 0→5, 1→4, and 10 on the killed unit.
    pub fn damage(&self) -> u8 {
        self.raw[12]
    }
    /// Orders u8@17: 0xff none, 1 fortifying, 2 fortified (2 makes the
    /// defence ×1.5 — oracle battle 5).
    pub fn orders(&self) -> u8 {
        self.raw[17]
    }
    /// Home city u8@18: index into the city grid, 0xff = none. Every
    /// homed unit standing on a city tile in ROMFALL (349/349) is homed
    /// there — the check that fixed the record framing.
    pub fn home(&self) -> u8 {
        self.raw[18]
    }
    /// Tile-stack links i16@26 / i16@28 (game record +0x1a / +0x1c): the
    /// previous / next unit on the same tile, as unit indices, −1 = none.
    /// The game walks them to pick a defender (VA 0x56909a / 0x568fdf);
    /// ROMFALL (22,30): 689 → 510, and 510 defended first — the last unit
    /// in list order wins ties.
    pub fn stack_prev(&self) -> i16 {
        i16::from_le_bytes([self.raw[26], self.raw[27]])
    }
    pub fn stack_next(&self) -> i16 {
        i16::from_le_bytes([self.raw[28], self.raw[29]])
    }
}

/// A 92-byte city record in the **game's own framing**: it starts 34 bytes
/// before the name (evidence §T1-6 combat, "record framing"; until
/// 2026-11-03 this crate framed it at the name, so its x/y and boxes were
/// the NEXT city's). The layout is the classic Civ2 city record shifted by
/// two bytes: x u16@0 / y u16@2 (logical grid), owner u8@10, size u8@11,
/// original owner u8@12, food box u16@28, shield box u16@30, name 16 B
/// @34, net science u16@76, net taxes u16@78, gross trade u16@80, gross
/// food u8@82, gross shields u8@83, city id u32@86. Proof: units standing
/// on a city tile are homed there 349/349 (ROMFALL) and their owner equals
/// u8@10 116/116; sizes @11 equal the City Status report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CityRecord {
    pub raw: [u8; 92],
}

impl CityRecord {
    /// Map index, i16@4, tested by the capital connection code at 0x4c1857.
    pub fn map_id(&self) -> u16 {
        u16::from_le_bytes([self.raw[4], self.raw[5]])
    }
    pub fn name(&self) -> String {
        let n = &self.raw[34..50];
        let end = n.iter().position(|&b| b == 0).unwrap_or(16);
        latin1(&n[..end])
    }
    pub fn x(&self) -> u16 {
        u16::from_le_bytes([self.raw[0], self.raw[1]])
    }
    pub fn y(&self) -> u16 {
        u16::from_le_bytes([self.raw[2], self.raw[3]])
    }
    /// City size u8@11 (FallRome WRE 15,5,11,6,12,4,11,10 = City Status;
    /// also reads clean in standard games, where the old framing read 0).
    pub fn size(&self) -> u16 {
        self.raw[11] as u16
    }
    /// Gross food output — the City Status report's Food column (u8@82).
    pub fn gross_food(&self) -> u8 {
        self.raw[82]
    }
    /// Gross shield output — the City Status Shields column (u8@83).
    pub fn gross_shields(&self) -> u8 {
        self.raw[83]
    }
    /// Gross trade arrows — the City Status Trade column (u16@80).
    pub fn gross_trade(&self) -> u16 {
        u16::from_le_bytes([self.raw[80], self.raw[81]])
    }
    /// Net science after the civ's rate split and library bonuses (u16@76).
    pub fn net_science(&self) -> u16 {
        u16::from_le_bytes([self.raw[76], self.raw[77]])
    }
    /// Net taxes after the rate split and marketplace bonuses (u16@78).
    pub fn net_taxes(&self) -> u16 {
        u16::from_le_bytes([self.raw[78], self.raw[79]])
    }
    /// Owner civ u8@10 (0 = barbarians, 1..7). Equals the owner of every
    /// unit standing in the city (ROMFALL 116/116). The old "owner u16@50"
    /// (now @84) is NOT the owner: Roma reads 3 there.
    pub fn owner(&self) -> u16 {
        self.raw[10] as u16
    }
    /// Original owner u8@12 (equals @10 for 125/146 ROMFALL cities).
    pub fn original_owner(&self) -> u8 {
        self.raw[12]
    }
    /// Transient city identity, u32@86 (`0x45f0d7` reassigns it at load).
    pub fn city_id(&self) -> u32 {
        u32::from_le_bytes(self.raw[86..90].try_into().unwrap())
    }
    /// Saved city knowledge mask, +14 (0x4664f5; evidence §Native saved-map knowledge).
    pub fn known_to(&self) -> u8 {
        self.raw[14]
    }
    /// Raw remembered size, +15+civ, including slot 0; native drawing reads
    /// a signed byte. `None` outside the eight slots (0x53837d).
    pub fn known_size(&self, civ: u8) -> Option<u8> {
        (civ < 8).then(|| self.raw[15 + usize::from(civ)])
    }
    /// Food storage box (u16@28): ticks by food surplus each turn,
    /// consumed by growth (evidence §T1-4; the per-city sample citations
    /// predate the framing fix, see there).
    pub fn food_box(&self) -> u16 {
        u16::from_le_bytes([self.raw[28], self.raw[29]])
    }
    /// Shield/production box (u16@30): ticks by net shields, reset on
    /// production completion.
    pub fn shield_box(&self) -> u16 {
        u16::from_le_bytes([self.raw[30], self.raw[31]])
    }
    /// City flags u32@6 (RAM city table `0x5fd156`); bit `0x2` = the city
    /// celebrates (the tile-yield code skips the despotism penalty).
    pub fn flags(&self) -> u32 {
        u32::from_le_bytes([self.raw[6], self.raw[7], self.raw[8], self.raw[9]])
    }
    /// Worked tiles u32@50: bit k = radius tile k (offset tables `0x5d1620`
    /// / `0x5d1650`; bit 20 = the centre). `popcount = size + 1` in
    /// 144/146 ROMFALL cities (the rest have specialists, bits 26+).
    pub fn worked(&self) -> u32 {
        u32::from_le_bytes([self.raw[50], self.raw[51], self.raw[52], self.raw[53]])
    }
    /// Current build item i8@59 (RAM `0x5fd18b`): a unit type when ≥ 0,
    /// improvement `-v` when negative (−39 = Capitalization, which adds
    /// nothing to the box); evidence §T1-4 production.
    pub fn build_item(&self) -> i8 {
        self.raw[59] as i8
    }
    /// City improvements bitfield @54 (bit n = improvement n; `0x43002e`).
    pub fn buildings(&self) -> [u8; 5] {
        [
            self.raw[54],
            self.raw[55],
            self.raw[56],
            self.raw[57],
            self.raw[58],
        ]
    }
    /// Sixteen two-bit specialist slots: 0 unused, 1 entertainer,
    /// 2 tax collector, 3 scientist (u32@24; accessor `0x4c1002`).
    pub fn specialists(&self) -> u32 {
        u32::from_le_bytes(self.raw[24..28].try_into().unwrap())
    }
    /// Trade after corruption, before routes (i16@32, `0x4c46ab`).
    pub fn field32(&self) -> u16 {
        u16::from_le_bytes([self.raw[32], self.raw[33]])
    }
    /// Cached pre-route trade read by partner cities (`0x4c472b`).
    pub fn route_trade(&self) -> i16 {
        self.field32() as i16
    }
    /// Route count (signed byte @60); at most three slots are supported.
    pub fn route_count(&self) -> i8 {
        self.raw[60] as i8
    }
    /// The three commodities the city supplies (i8@61, `0x5fd18d`); a negative
    /// entry is the commodity's number negated (`0x4338a8`).
    pub fn route_supply(&self) -> [i8; 3] {
        [self.raw[61] as i8, self.raw[62] as i8, self.raw[63] as i8]
    }
    /// The three commodities the city demands (i8@64, `0x5fd190`).
    pub fn route_demand(&self) -> [i8; 3] {
        [self.raw[64] as i8, self.raw[65] as i8, self.raw[66] as i8]
    }
    /// Route commodity IDs (i8@67); negative entries contribute no arrows.
    pub fn route_commodities(&self) -> [i8; 3] {
        [self.raw[67] as i8, self.raw[68] as i8, self.raw[69] as i8]
    }
    /// Partner city indices (i16@70), parallel to the commodity slots.
    pub fn route_partners(&self) -> [i16; 3] {
        std::array::from_fn(|k| i16::from_le_bytes([self.raw[70 + 2 * k], self.raw[71 + 2 * k]]))
    }
}

/// NUL-separated printable strings found in one 242-byte civ-name block,
/// in file order. **Per-slot semantics are unproven**: ROMFALL's blocks
/// read `leader, plural, adjective, …` (e.g. block 1: "Valentianus III",
/// "West Romans", "West Roman") — same probe order as the Python walker's
/// `null_strings`; no offset→field mapping is claimed.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CivNames {
    pub strings: Vec<String>,
    /// Fixed 24-byte NUL-terminated slots: leader @2, plural @26,
    /// adjective @50 of the 242-byte block (file 1252/1276/1300 for civ 1;
    /// the block's first 2 bytes are not a name). All 7 ROMFALL blocks read clean there, and the
    /// plurals are the names FallRome's Events.txt matches — "West
    /// Romans", "Huns"; the stray strings `strings` picks up are stale
    /// bytes after a slot's NUL).
    pub leader: String,
    pub plural: String,
    pub adjective: String,
    /// What the leader is called under each of the seven governments, @74 and on (`civ2.bak` `0x47a063`); mostly empty.
    pub titles: [String; 7],
}

/// Port of the Python walker's `null_strings` (limit 8): collect runs of
/// printable ASCII terminated by NUL; non-printable bytes reset the run;
/// whitespace-only strings are dropped.
pub fn civ_names_from(block: &[u8]) -> CivNames {
    let mut strings = Vec::new();
    let mut cur: Vec<u8> = Vec::new();
    for &b in block {
        if b == 0 {
            if !cur.is_empty() {
                let s = latin1(&cur);
                if !s.trim().is_empty() {
                    strings.push(s);
                }
                cur.clear();
            }
        } else if (32..127).contains(&b) {
            cur.push(b);
        } else {
            cur.clear();
        }
        if strings.len() == 8 {
            break;
        }
    }
    let slot = |o: usize| -> String {
        let b = block.get(o..(o + 24).min(block.len())).unwrap_or(&[]);
        let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
        latin1(&b[..end])
    };
    CivNames {
        strings,
        leader: slot(2),
        plural: slot(26),
        adjective: slot(50),
        titles: std::array::from_fn(|g| slot(74 + 24 * g)),
    }
}

/// Per-civ research bookkeeping in the existing properties block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResearchState {
    /// Civ word @16, signed accumulator (`0x4a1ebf`).
    pub progress: i16,
    /// Civ word @18: -1 = no target, 89 = repeatable future technology.
    pub target: i16,
    /// Civ bytes @24/@25/@26. Costs use @24 + @26; @25 counts future techs.
    pub acquired: u8,
    pub future: u8,
    /// Preserved cost adjustment; its wider scenario meaning is not decoded.
    pub adjustment: u8,
}

impl Default for ResearchState {
    fn default() -> Self {
        Self {
            progress: 0,
            target: -1,
            acquired: 0,
            future: 0,
            adjustment: 0,
        }
    }
}

/// Inputs of the original's research-cost routine `0x4a1ae0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ResearchSettings {
    /// Raw game word @660; cost uses bits 0x80, 0x04 and 0x08.
    pub flags: u16,
    /// Enabled advance count, game word @702 (Rules loader 0x412f84/0x4132a3);
    /// cost scales by 67/value when value > 67.
    pub advance_count: i16,
    /// Raw game byte @964, used as the cost comparison civ slot.
    pub reference_civ: u8,
    /// Scenario parameters (paradigm, calendar increment), or None when
    /// the tail has not been proven/does not fit the file. The cost routine
    /// also uses increment !=0 to skip its catch-up adjustment.
    /// Non-scenario games ignore this and use @COSMIC row 11.
    pub scenario: Option<(i16, i16)>,
}

/// Original turn-to-year settings (`0x46da89`) and a scenario's last turn.
///
/// Two words were once taken for one (#875; `tools/scenario_deadline_check.py`):
///
/// - `launch_turn`, file i16@672 (RAM `0x60764c`), in every file: the turn the first spaceship
///   was launched (`0x551eb9`), -1 before. From then on a turn is one year. It ends nothing.
/// - `maximum_turns`, i16@88 of the scenario parameters (RAM `0x5f5ea8`), in files with flag
///   0x40 or 0x80 only: the editor's Maximum Turns. The scenario ends when the turn counter
///   reaches it; 0 means no limit. The loader clears it for any other file (`0x46d730`).
///
/// Increment and start are i16@84/@86 of the same parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalendarSettings {
    pub launch_turn: i16,
    pub increment: i16,
    pub start_year: i16,
    pub maximum_turns: i16,
}

impl Default for CalendarSettings {
    fn default() -> Self {
        Self {
            launch_turn: -1,
            increment: 0,
            start_year: 0,
            maximum_turns: 0,
        }
    }
}

/// Whom a scenario's objectives are counted for and what they decide (#888;
/// `tools/scenario_objectives_check.py`): the last five words of the 100-byte scenario
/// parameters (RAM `0x5f5e50`), kept as stored.
///
/// The original's score (`0x486a80`) takes the first of these that holds, for the protagonist's
/// objectives: at least `decisive_victory`; at least `marginal_victory`; at most
/// `decisive_defeat`; at most `marginal_defeat`; else a stalemate. Every civ but the protagonist
/// takes the opposite verdict. Without a protagonist each civ is measured by its own objectives.
/// It asks for this only with bit 2 of the option word ([`SavedAiState::scenario_flags`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScenarioObjectives {
    /// i16@90 (RAM `0x5f5eaa`) as stored; 0 is the editor's "none". See [`Self::protagonist`].
    pub protagonist_word: i16,
    /// i16@92 (RAM `0x5f5eac`).
    pub decisive_victory: i16,
    /// i16@94 (RAM `0x5f5eae`).
    pub marginal_victory: i16,
    /// i16@96 (RAM `0x5f5eb0`).
    pub marginal_defeat: i16,
    /// i16@98 (RAM `0x5f5eb2`).
    pub decisive_defeat: i16,
}

impl ScenarioObjectives {
    /// From the scenario parameters; `None` when the block is cut short.
    pub fn read(parameters: &[u8]) -> Option<Self> {
        Some(Self {
            protagonist_word: i16le(parameters, 90).ok()?,
            decisive_victory: i16le(parameters, 92).ok()?,
            marginal_victory: i16le(parameters, 94).ok()?,
            marginal_defeat: i16le(parameters, 96).ok()?,
            decisive_defeat: i16le(parameters, 98).ok()?,
        })
    }

    /// The civ whose objectives decide for everybody; `None` when the scenario names none.
    pub fn protagonist(&self) -> Option<i16> {
        (self.protagonist_word != 0).then_some(self.protagonist_word)
    }
}

/// Saved inputs used by hut dispatch and the original AI statistics pass.
/// Landmass flag meanings beyond the hut's low-seven-bit test remain open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedAiState {
    pub city_landmasses: [[u8; 256]; 8],
    pub landmass_flags: [[u8; 256]; 8],
    pub leader_ids: [i16; 8],
    /// Signed population cache, civ +116 (original 0x53ae5e).
    pub population: [i16; 8],
    pub alive_mask: u8,
    pub civ_flags: [u16; 8],
    pub reputation: [u8; 8],
    pub attitudes: [[u8; 8]; 8],
    /// Scenario parameters word +0; None when the block lies past the end.
    pub scenario_flags: Option<u16>,
    pub power_ranks: [u8; 8],
    pub power_reference: u8,
    /// Civ word +0x1c (save @36, RAM 0x5f68c4): the computer's Diplomat choice
    /// (`0x4a5a96`) reads it of the target civ at difficulty 3. Meaning not
    /// decoded.
    pub civ_word_1c: [i16; 8],
    /// The units each civ has lost in battle, by type (save @304 of its block, RAM `0x5f69d0`).
    pub casualties: [[u8; 80]; 8],
    pub ships: [SavedShip; 8],
}

/// A civ's spaceship (save @0xafe of its block, RAM `0x5f739e`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SavedShip {
    /// 1 begun, 2 launched, 8 its flight is shortened by Fusion Power, 16 its colonists stand in the citizens' place in
    /// the score.
    pub flags: u8,
    /// The date it arrives, and the date it was launched; before that what they would be.
    pub arrival: i16,
    pub launched: i16,
    pub colonists: i16,
    /// Structurals, propulsion, fuel, habitation, life support, solar panels.
    pub parts: [i16; 6],
}

impl SavedShip {
    /// `block` begins at the flags; the byte after them is not known to mean anything.
    fn read(block: &[u8]) -> Self {
        let word = |k: usize| i16::from_le_bytes([block[2 * k], block[2 * k + 1]]);
        Self {
            flags: block[0],
            arrival: word(1),
            launched: word(2),
            colonists: word(3),
            parts: std::array::from_fn(|k| word(4 + k)),
        }
    }
}

impl Default for SavedAiState {
    fn default() -> Self {
        Self {
            city_landmasses: [[0; 256]; 8],
            landmass_flags: [[0; 256]; 8],
            leader_ids: [0; 8],
            population: [0; 8],
            alive_mask: 0,
            civ_flags: [0; 8],
            reputation: [0; 8],
            casualties: [[0; 80]; 8],
            ships: [SavedShip::default(); 8],
            attitudes: [[0; 8]; 8],
            scenario_flags: Some(0),
            power_ranks: [0; 8],
            power_reference: 0,
            civ_word_1c: [0; 8],
        }
    }
}

/// The pollution and warming counters as the file holds them: pressure, times warmed, the
/// computer cities' tally and the polluted tiles (save @690..696 and @984..1008).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SavedWarming {
    /// The live copy @690. The original's loader drops it for map 0's row.
    pub live: (u8, u8, u16, u16),
    pub maps: [(u8, u8, u16, u16); 4],
}

/// By leader (the rows of `@LEADERS`) and group: 0 free, 1 not to be studied, 2 nor to be had in any way.
pub type LeaderGroups = [[u8; 8]; 21];

/// A parsed `0x32` (or `0x33`-front) save/scenario. See the module docs
/// for the layout and the evidence trail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveFile {
    /// Raw version word (0x0032 or 0x0033).
    pub version: u16,
    pub turn: i16,
    pub year: i16,
    /// Game-flags word u16@652 (the RAM copy at VA 0x607638 aligns byte for
    /// byte). Bit `0x10`: damage persists between battles — without it
    /// the hit-point helper (VA 0x568d3e) zeroes damage first (evidence
    /// §T1-6 combat). ROMFALL: `0x81bf`.
    pub game_flags: u16,
    /// Human-players bitmask u8@687 (bit n = civ n): the byte the combat
    /// and promotion code test as "is this civ human" (VA 0x60765b, which
    /// aligns with @687). ROMFALL `0x02` = WRE only. Note @685..688 are also
    /// read as `seed_word` below — that label is unproven for @687.
    pub human_mask: u8,
    /// Saved round position (#197; evidence §Saved round position): u8@678
    /// is the multiplayer type (RAM 0x607652, 0 = single player), u8@680 the
    /// player's civilization (0x607654, which the loader copies to the viewer
    /// civ 0x67a6e0) and u8@681 the civilization whose step was running
    /// (0x607655, written by the main loop at 0x4745e4).
    pub multiplayer: u8,
    pub player_civ: u8,
    pub active_civ: u8,
    /// The state of each leader's eight groups of advances (bytes @29728..29896, from version 0x32 on). The original's
    /// loader puts them over those of `@LEADERS2` (`0x45f285`).
    pub leader_groups: Option<LeaderGroups>,
    /// How each unit type goes from map to map, four masks as [`crate::Rules::set_unit_transports`] takes them. The
    /// original's loader puts them over those of `@UNITS_ADVANCED` (`0x461401..0x461485`).
    pub unit_transports: Vec<[u16; 4]>,
    /// Saved power ranking, weakest to strongest (bytes @974..982;
    /// RAM 0x60777a). The shield-row adjustment reads the final slot.
    pub power_order: [u8; 8],
    /// Game family (save @982, RAM 0x607782): 0 original/extended, 1 sci-fi, 2 fantasy.
    pub game_mode: u8,
    pub ai_state: SavedAiState,
    /// None when the scenario parameter block lies past the end of the file.
    pub calendar: Option<CalendarSettings>,
    /// `None` for a file that is no scenario (neither flag 0x40 nor 0x80), and when the
    /// parameter block lies past the end of the file; decoded zeros are `Some`.
    pub objectives: Option<ScenarioObjectives>,
    /// What a scenario calls itself: the words @2 of its parameters (RAM `0x5f5e52`), up to the first zero.
    /// The original shows them as `%STRING0` of the box `@SCENARIO`.
    pub scenario_name: Option<String>,
    /// The events the file carries itself, in the order of the scenario's event file.
    pub events: Option<Vec<crate::saved_events::SavedEvent>>,
    /// Saved civ city counts (i16@112, RAM 0x5f6910). Founding increments
    /// this field at 0x4329ee; city removal decrements it at 0x434750.
    pub city_counts: [i16; 8],
    /// Game block @684 — §RG-1 (0 = Chieftain … 5 = Deity).
    pub difficulty: u8,
    /// u16 @685: barbarian level | civs-in-play mask << 8. Historically
    /// read as a "seed word"; it is two settings bytes (evidence §RG-2
    /// reproducible starts). Kept because the engine checksum covers it.
    pub seed_word: u16,
    /// Game block @685: barbarian activity level (RAM `0x607659`).
    pub barbarian_level: u8,
    /// Game block @686: civs in play, bit n = civ n (RAM `0x60765a`; bit 0
    /// = barbarians). Start placement places exactly these civs.
    pub civs_mask: u8,
    /// Game block @689 — rivals count (§RG-1).
    pub rivals: u8,
    /// Pollution and warming counters of the four map slots (RAM 0x607784, 0x607788, 0x60778c,
    /// 0x607794; `tools/pollution_turn_check.py`, kind `load`).
    pub warming: SavedWarming,
    /// 28 wonders: −1 unbuilt, −2 destroyed, else the **city index** that
    /// holds it (ROMFALL: 33 = Memphis, 0 = Roma; evidence §T1-6; the
    /// combat and tile-yield code index cities with it).
    pub wonders: [i16; 28],
    /// 7 name blocks (players are `owner 1..7`; block n-1 matches).
    pub civ_names: Vec<CivNames>,
    /// The city style of each civ as the file has it, the first byte of its block of names. The original goes by it for a
    /// person's civ only (`0x5381ce`); for the others it is the one of the leader's row in the Rules.
    pub city_styles: [u8; 8],
    /// Treasury per civ, index = owner (0 = barbarians): i32@10 of the
    /// 3348-B civ-properties blocks @2944 (8 blocks end exactly at the
    /// transporter section @29728). Oracle patch-and-prove: RAM copy at
    /// VA 0x5F68A0 (same stride), WRE 9919 → patched 12345 → the status
    /// panel read "12345 Gold" (evidence §T1-7 treasury).
    pub treasury: [i32; 8],
    /// Government per civ: byte @29 of each civ-properties block (RAM
    /// `0x5f68bd`; 0 anarchy, 1 despotism, … as `0x4c22a7` compares).
    pub governments: [u8; 8],
    /// Civ-properties bytes @27/@28: science and tax rates in tenths
    /// (`0x4c3f0c`); luxuries use the remainder out of ten.
    pub science_rates: [u8; 8],
    pub tax_rates: [u8; 8],
    /// Civ-properties u32@40+4*other; connection code tests bit 0x08
    /// before crossing another civ's city or unit (`0x471a13`).
    pub diplomacy: [[u32; 8]; 8],
    pub research: [ResearchState; 8],
    pub research_settings: ResearchSettings,
    /// How many cities each of the 21 leaders has named: the place in the tribe's list of `City.txt`
    /// (RAM `0x606f4d + 60 * leader`, loader `0x46013c`).
    pub name_counters: [u8; 21],
    /// Known advances per civ: the bitfield @96 of each civ block (RAM
    /// `0x5f6900`, `0x49c820`), bit n = advance n.
    ///
    /// In a file of ToTPP's with more than 100 advances they are those of its section `TECH`.
    pub techs: [KnownAdvances; 8],
    pub transporter_count: u32,
    /// The transporters' records, 14 bytes each (issue #49).
    pub transporters: Vec<[u8; 14]>,
    pub map_header: MapHeader,
    pub maps: Vec<MapBlock>,
    /// The 10240-B block after the maps: the landmass table, 256 × 40 B
    /// indexed by tile byte +3 (RAM `0x61bca8`; evidence §Map tile
    /// framing). Entry +0 = the landmass's tile count; start placement
    /// reads the i16 at +2.
    pub landmass_table: Vec<u8>,
    pub units: Vec<UnitRecord>,
    pub cities: Vec<CityRecord>,
    /// Byte range of the unit records (40*N; ends where city record 0
    /// starts), for diff tooling.
    pub unit_region: (usize, usize),
    /// Offset of city record 0 (its name sits at +34).
    pub city_offset: usize,
}

/// The eighty types of the original, and in a file of ToTPP's with more of them all: its section `UNIT` behind everything
/// else has its length, the name, a byte with the number of types and first of all the same four words for each (written at
/// `0x1001e769` of `TOTPP.dll` 0.18.4; 48 more bytes for each type follow).
fn unit_transports(data: &[u8]) -> Vec<[u16; 4]> {
    let read = |bytes: &[u8]| -> Vec<[u16; 4]> {
        let word = |row: &[u8; 8], i: usize| u16::from_le_bytes([row[2 * i], row[2 * i + 1]]);
        let rows = bytes.as_chunks::<8>().0.iter();
        rows.map(|row| std::array::from_fn(|i| word(row, i)))
            .collect()
    };
    let table = &data[OFF_TRANSPORT_REL..OFF_MENU];
    let tail = data.get(OFF_TRANSPORTERS..).unwrap_or_default();
    let section = |at: usize| {
        let length = u32::from_le_bytes(tail.get(at.checked_sub(4)?..at)?.try_into().ok()?);
        let types = usize::from(*tail.get(at + 4)?);
        let rows = tail.get(at + 5..at + 5 + 8 * types)?;
        // The name alone may stand anywhere.
        let whole = types > 80 && length as usize == 1 + 56 * types && rows.starts_with(table);
        whole.then_some(rows)
    };
    let named = (tail.windows(4).enumerate()).filter(|(_, name)| name == b"UNIT");
    let all = (data.get(10) == Some(&0x33))
        .then(|| named.filter_map(|(at, _)| section(at)).next_back())
        .flatten();
    read(all.unwrap_or(table))
}

/// The known advances in ToTPP's section `TECH`, framed as `UNIT` is and written only with more than 100 advances: their
/// number, 32 bytes a civ, and two bytes an advance, who found it first and who knows it (`0x1001b088` of `TOTPP.dll`
/// 0.18.4). It takes the place of the 13 bytes a civ in the old part of the file (`0x1001afc8`).
fn further_advances(data: &[u8]) -> Option<[KnownAdvances; 8]> {
    if data.get(10) != Some(&0x33) {
        return None;
    }
    let tail = data.get(OFF_TRANSPORTERS..)?;
    let word = |at: usize| Some(u32::from_le_bytes(tail.get(at..at + 4)?.try_into().ok()?));
    let section = |at: usize| {
        let (length, count) = (word(at.checked_sub(4)?)?, word(at + 4)?);
        let whole =
            (101..=crate::MOST_ADVANCES as u32).contains(&count) && length == 260 + 2 * count;
        let known = tail
            .get(at + 8..at + 8 + length as usize - 4)?
            .as_chunks::<32>()
            .0;
        whole.then(|| std::array::from_fn(|civ| known[civ]))
    };
    let named = (tail.windows(4).enumerate()).filter(|(_, name)| name == b"TECH");
    named.filter_map(|(at, _)| section(at)).next_back()
}

/// Fixed offsets proven by the walker arithmetic (`assert pos == 12+1238`).
pub const OFF_TRANSPORT_REL: usize = 12;
pub const OFF_MENU: usize = 652;
pub const OFF_GAME: usize = 668;
pub const OFF_TECH: usize = 706;
pub const OFF_WONDERS: usize = 906;
pub const OFF_UNKNOWN_288: usize = 962;
pub const OFF_CIV_NAMES: usize = 1250;
pub const OFF_CIV_PROPS: usize = 2944;
/// Civ-properties block size: 8 blocks (barbarians + 7) fill
/// 2944..29728 exactly.
pub const CIV_PROPS_STRIDE: usize = 3348;
pub const OFF_TRANSPORTERS: usize = 29728;

/// A byte of a name: ASCII that prints, or anything above it. 0x80 to 0x9F are letters of Windows-1252, such as
/// the apostrophe 0x92 and the ligature 0x8C, and names in French have them.
fn letter(byte: u8) -> bool {
    (32..127).contains(&byte) || byte >= 0x80
}

/// Where the maps, units and cities of a file lie.
struct Frame {
    /// The first byte of each map, and of what follows the last.
    maps: Vec<usize>,
    blobs_end: usize,
    cities: usize,
}

impl Frame {
    /// Anti-fabrication (#49/#58): every city slot must hold a 2..15-byte printable name, NUL-padded
    /// to +15, at +34. A name may be empty (its first byte cleared) in a slot without a city, and for a
    /// city that stands on a tile marked as a city's; then another slot must have a proper name. The
    /// framing of a file of an older edition is checked by its conversion, and any name may be empty.
    fn check(&self, data: &[u8], hdr: &MapHeader, count: usize) -> Result<(), SavError> {
        let converted = crate::old_save::old_number(data).is_some();
        let (w, h) = (hdr.stored_w(), hdr.stored_h());
        let mut named = 0;
        for slot in 0..count {
            let city = &data[self.cities + 92 * slot..self.cities + 92 * (slot + 1)];
            let name = &city[34..50];
            let len = name.iter().position(|&b| b == 0).unwrap_or(16);
            let printable = name[..len].iter().all(|&ch| letter(ch));
            let word = |at: usize| usize::from(u16::from_le_bytes([city[at], city[at + 1]]));
            let there = || {
                let (x, y, map) = (word(0), word(2), word(4));
                let tile = y * w + x / 2;
                x / 2 < w
                    && y < h
                    && (x + y) % 2 == 0
                    && map < hdr.map_count()
                    && data[self.maps[map] + 7 * w * h + 6 * tile + 1] & 0x02 != 0
            };
            let empty = city[86..90] == [0; 4];
            match len {
                2..=15 if printable && name[15] == 0 => named += 1,
                0 if name[15] == 0 && (empty || converted || there()) => {}
                _ => return Err(SavError::NoCityChain),
            }
        }
        if named == 0 && count > 0 && !converted {
            return Err(SavError::NoCityChain);
        }
        Ok(())
    }
}

/// Parse a `0x31`, `0x32` or `0x33` SAV or SCN. For `0x33` (ToTPP-extended) this
/// decodes the same sections with up to 14 B/tile; the extra tile byte and the
/// ToTPP tail after the cities (Lua state etc.) are out of scope here.
///
/// A file of an older edition is converted first ([`crate::old_save`]).
pub fn parse_sav(data: &[u8]) -> Result<SaveFile, SavError> {
    let data = &*crate::old_save::modern_save(data)?;
    if data.len() < 12 || &data[..8] != MAGIC {
        return Err(SavError::BadMagic);
    }
    let version = u16le(data, 10)?;
    if !matches!(version, 0x0031..=0x0033) {
        return Err(SavError::UnknownVersion(version));
    }
    if data.len() < OFF_CIV_NAMES + 7 * 242 {
        return Err(SavError::Truncated("civ name blocks"));
    }

    let turn = i16le(data, OFF_GAME)?;
    let year = i16le(data, OFF_GAME + 2)?;
    // §RG-1: 684 difficulty | 685..688 seed word ×2 | 689 rivals. The two
    // copies must agree on every file observed; keep the first.
    let game_flags = u16le(data, 652)?;
    let human_mask = data[687];
    let (multiplayer, player_civ, active_civ) = (data[678], data[680], data[681]);
    let power_order = data[974..982].try_into().unwrap();
    let game_mode = data[982];
    let difficulty = data[684];
    let seed_word = u16le(data, 685)?;
    let barbarian_level = data[685];
    let civs_mask = data[686];
    let rivals = data[689];

    let mut warming = SavedWarming {
        live: (data[690], data[691], u16le(data, 692)?, u16le(data, 694)?),
        maps: [(0, 0, 0, 0); 4],
    };
    for (k, m) in warming.maps.iter_mut().enumerate() {
        *m = (
            data[984 + k],
            data[988 + k],
            u16le(data, 992 + 2 * k)?,
            u16le(data, 1000 + 2 * k)?,
        );
    }

    let mut wonders = [0i16; 28];
    for (k, w) in wonders.iter_mut().enumerate() {
        *w = i16le(data, OFF_WONDERS + 2 * k)?;
    }

    let mut civ_names = Vec::with_capacity(7);
    for i in 0..7 {
        let block = data
            .get(OFF_CIV_NAMES + i * 242..OFF_CIV_NAMES + (i + 1) * 242)
            .ok_or(SavError::Truncated("civ name block"))?;
        civ_names.push(civ_names_from(block));
    }

    let mut ai_state = SavedAiState {
        power_ranks: data[966..974].try_into().unwrap(),
        power_reference: data[965],
        alive_mask: data[686],
        ..SavedAiState::default()
    };
    let mut governments = [0u8; 8];
    let mut city_counts = [0i16; 8];
    let mut science_rates = [0u8; 8];
    let mut tax_rates = [0u8; 8];
    let mut diplomacy = [[0u32; 8]; 8];
    let mut techs = [[0u8; 32]; 8];
    let mut research = [ResearchState::default(); 8];
    for c in 0..8 {
        let b = OFF_CIV_PROPS + CIV_PROPS_STRIDE * c;
        let block = data
            .get(b..b + CIV_PROPS_STRIDE)
            .ok_or(SavError::Truncated("civ properties"))?;
        ai_state.civ_flags[c] = u16::from_le_bytes([block[0], block[1]]);
        ai_state.reputation[c] = block[38];
        ai_state.casualties[c].copy_from_slice(&block[304..384]);
        ai_state.ships[c] = SavedShip::read(&block[0xafe..0xb12]);
        ai_state.attitudes[c].copy_from_slice(&block[72..80]);
        ai_state.population[c] = i16::from_le_bytes([block[116], block[117]]);
        ai_state.leader_ids[c] = i16::from_le_bytes([block[14], block[15]]);
        ai_state.civ_word_1c[c] = i16::from_le_bytes([block[36], block[37]]);
        ai_state.city_landmasses[c].copy_from_slice(&block[0x5d0..0x6d0]);
        ai_state.landmass_flags[c].copy_from_slice(&block[0x8d0..0x9d0]);
        governments[c] = block[29];
        city_counts[c] = i16::from_le_bytes([block[112], block[113]]);
        science_rates[c] = block[27];
        tax_rates[c] = block[28];
        for (other, flags) in diplomacy[c].iter_mut().enumerate() {
            *flags = u32le(block, 40 + 4 * other)?;
        }
        research[c] = ResearchState {
            progress: i16::from_le_bytes([block[16], block[17]]),
            target: i16::from_le_bytes([block[18], block[19]]),
            acquired: block[24],
            future: block[25],
            adjustment: block[26],
        };
        techs[c][..13].copy_from_slice(&block[96..109]);
    }
    if let Some(more) = further_advances(data) {
        techs = more;
    }
    let mut treasury = [0i32; 8];
    for (c, t) in treasury.iter_mut().enumerate() {
        let o = OFF_CIV_PROPS + CIV_PROPS_STRIDE * c + 10;
        *t = i32::from_le_bytes(
            data.get(o..o + 4)
                .ok_or(SavError::Truncated("civ properties"))?
                .try_into()
                .unwrap(),
        );
    }

    // transporters: fixed 168 B, then u32 count, then count × 14 B (#49)
    // Version 0x31 has the count at once, without the 168 bytes (evidence §Version 0x31).
    let fixed = if version == 0x0031 { 0 } else { 168 };
    let transporter_count = u32le(data, OFF_TRANSPORTERS + fixed)?;
    let mut pos = (transporter_count as usize)
        .checked_mul(14)
        .and_then(|n| n.checked_add(OFF_TRANSPORTERS + fixed + 4))
        .ok_or(SavError::Truncated("transporters"))?;
    let first = OFF_TRANSPORTERS + fixed + 4;
    let transporters = (data.get(first..pos))
        .ok_or(SavError::Truncated("transporters"))?
        .as_chunks::<14>()
        .0
        .to_vec();
    if data.len() < pos.saturating_add(16) {
        return Err(SavError::Truncated("map header"));
    }
    let mut raw = [0i16; 8];
    for (k, v) in raw.iter_mut().enumerate() {
        *v = i16le(data, pos + 2 * k)?;
    }
    let hdr = MapHeader { raw };
    pos += 16;
    if !hdr.decodable() {
        return Err(SavError::NoMap);
    }

    // map blocks: 13 B/tile + 2 per map (a 7 B/tile block, the 6-B tile
    // records, then a 2-B trailer = a copy of the resource seed;
    // evidence §Map tile framing),
    // then the 2*hdr5*hdr6 blob and the 10240-byte blob
    // all sizes are checked: header fields are untrusted (#64)
    let surface = hdr.surface();
    // ToTPP's 0x33 adds one byte per tile after a map's tile records and its trailer: its resource, for a map whose
    // seed is negative (static, `TOTPP.dll` 0.18.4 `0x100175ab`; #331). Blobs, units and cities are as in 0x32.
    //
    // units and cities: the game block's own counts frame them. i16@698 =
    // unit count (RAM 0x607666, the loop bound of start placement and the
    // unit loops), i16@700 = city count; both match every save whose
    // tables were located by the old name-chain scan (ROMFALL 710/146,
    // the std-lab series), and they also frame fresh games with fewer
    // cities than the chain scan could anchor on (evidence §Record counts).
    // Units are 40 B each from the end of the 10240 blob, then 92-B cities.
    let n_blocks = hdr.map_count();
    let blob = (hdr.raw[5] as usize)
        .checked_mul(hdr.raw[6] as usize)
        .and_then(|n| n.checked_mul(2));
    let unit_count = u16le(data, 698)? as usize;
    let n_cities = u16le(data, 700)? as usize;
    let own_resources = |base: usize| {
        let seed = surface.checked_mul(13).and_then(|n| base.checked_add(n));
        seed.is_some_and(|at| i16le(data, at).is_ok_and(|seed| seed < 0))
    };
    let frame = |extended: &dyn Fn(usize, usize) -> bool| {
        let mut bases = Some(vec![pos]);
        for m in 0..n_blocks {
            bases = bases.and_then(|mut bases| {
                let base = *bases.last()?;
                let extra = usize::from(extended(m, base));
                let tiles = surface.checked_mul(13 + extra)?;
                bases.push(base.checked_add(tiles)?.checked_add(2)?);
                Some(bases)
            });
        }
        let (maps, blobs_end) = bases
            .zip(blob)
            .and_then(|(b, blob)| {
                let end = b.last()?.checked_add(blob)?.checked_add(10240)?;
                Some((b, end))
            })
            .filter(|&(_, end)| end <= data.len())
            .ok_or(SavError::Truncated("map section"))?;
        let cities = blobs_end + 40 * unit_count;
        if cities + 92 * n_cities > data.len() {
            return Err(SavError::Truncated("unit/city tables"));
        }
        let frame = Frame {
            maps,
            blobs_end,
            cities,
        };
        frame.check(data, &hdr, n_cities).map(|()| frame)
    };
    let framed = match version {
        // A file whose seeds do not say it is read by what fits: a byte for every map, or for all but the last.
        0x0033 => frame(&|_, base| own_resources(base))
            .or_else(|_| frame(&|_, _| true))
            .or_else(|why| frame(&|m, _| m + 1 < n_blocks).map_err(|_| why)),
        _ => frame(&|_, _| false),
    }?;
    let (blob10240_end, city_offset) = (framed.blobs_end, framed.cities);
    let tables_end = city_offset + 92 * n_cities;
    let maps = (framed.maps[..n_blocks].iter())
        .map(|&base| MapBlock {
            visibility: data[base..base + 7 * surface].to_vec(),
            tile_fields: data[base + 7 * surface..base + 13 * surface].to_vec(),
            seed: u16::from_le_bytes([data[base + 13 * surface], data[base + 13 * surface + 1]]),
            resources: (version == 0x0033 && own_resources(base))
                .then(|| data.get(base + 13 * surface + 2..base + 14 * surface + 2))
                .flatten()
                .map(<[u8]>::to_vec),
        })
        .collect();
    let mut units = Vec::with_capacity(unit_count);
    for u in 0..unit_count {
        let start = blob10240_end + 40 * u;
        let mut raw = [0u8; 40];
        raw.copy_from_slice(
            data.get(start..start + 40)
                .ok_or(SavError::Truncated("unit record"))?,
        );
        units.push(UnitRecord { raw });
    }
    let mut cities = Vec::with_capacity(n_cities);
    for c in 0..n_cities {
        let start = city_offset + 92 * c;
        let mut raw = [0u8; 92];
        raw.copy_from_slice(
            data.get(start..start + 92)
                .ok_or(SavError::Truncated("city record"))?,
        );
        cities.push(CityRecord { raw });
    }

    let flags = u16le(data, 660)?;
    // Original writer 0x4600ba..0x46053a: three bytes for each of the 21 leaders
    // (taken, name counter, gender: the leader row's +3, +5, +4),
    // cursor 4 B, 60 B per human leader (one in single-player), 1200 B,
    // 106 B, 8*10 B, then the scenario's 100-B parameters block. ToTPP 0x33
    // files keep this offset (Warring States' four files carry the same
    // block there; evidence §ToTPP 0x33 framing, #331).
    let name_counters =
        std::array::from_fn(|l| data.get(tables_end + 3 * l + 1).copied().unwrap_or(0));
    let mut calendar = Some(CalendarSettings {
        launch_turn: i16le(data, 672)?,
        ..CalendarSettings::default()
    });
    let leaders = if data[678] == 0 {
        1
    } else {
        human_mask.count_ones() as usize
    };
    let pos = tables_end + 1453 + 60 * leaders;
    let events = crate::saved_events::read(data, pos, flags & 0xc0 != 0);
    let mut objectives = None;
    let mut scenario_name = None;
    let scenario = if flags & 0xc0 != 0 {
        let parameters = data.get(pos..pos + 100);
        objectives = parameters.and_then(ScenarioObjectives::read);
        scenario_name = parameters.and_then(|b| {
            let name = b[2..82].split(|&c| c == 0).next()?;
            let name: String = name.iter().map(|&c| c as char).collect();
            let name = name.replace(char::is_control, " ").trim().to_string();
            (!name.is_empty()).then_some(name)
        });
        ai_state.scenario_flags = parameters.map(|b| u16::from_le_bytes([b[0], b[1]]));
        calendar = parameters.map(|b| CalendarSettings {
            launch_turn: i16::from_le_bytes([data[672], data[673]]),
            increment: i16::from_le_bytes([b[84], b[85]]),
            start_year: i16::from_le_bytes([b[86], b[87]]),
            maximum_turns: i16::from_le_bytes([b[88], b[89]]),
        });
        parameters.map(|b| {
            (
                i16::from_le_bytes([b[82], b[83]]),
                i16::from_le_bytes([b[84], b[85]]),
            )
        })
    } else {
        None
    };
    let research_settings = ResearchSettings {
        flags,
        advance_count: i16le(data, 702)?,
        reference_civ: data[964],
        scenario,
    };
    let leader_groups = (version != 0x0031).then(|| {
        std::array::from_fn(|l| std::array::from_fn(|g| data[OFF_TRANSPORTERS + 8 * l + g]))
    });
    Ok(SaveFile {
        leader_groups,
        unit_transports: unit_transports(data),
        name_counters,
        version,
        turn,
        year,
        game_flags,
        human_mask,
        warming,
        multiplayer,
        player_civ,
        active_civ,
        power_order,
        game_mode,
        ai_state,
        calendar,
        objectives,
        scenario_name,
        events,
        city_counts,
        barbarian_level,
        civs_mask,
        difficulty,
        seed_word,
        rivals,
        wonders,
        civ_names,
        city_styles: std::array::from_fn(|c| data[OFF_CIV_NAMES - 242 + 242 * c]),
        treasury,
        governments,
        science_rates,
        tax_rates,
        diplomacy,
        research,
        research_settings,
        techs,
        transporter_count,
        transporters,
        map_header: hdr,
        maps,
        landmass_table: data[blob10240_end - 10240..blob10240_end].to_vec(),
        units,
        cities,
        unit_region: (blob10240_end, city_offset),
        city_offset,
    })
}

/// Read a save/scenario from disk.
pub fn parse_sav_file(path: &std::path::Path) -> Result<SaveFile, SavError> {
    parse_sav(&std::fs::read(path).map_err(|_| SavError::Truncated("file read"))?)
}

// ---------------------------------------------------------------- writer
//
// Surgical `0x32` writer (T1-8). The editor starts from an existing file
// and applies typed edits to the proven field offsets, leaving every
// other byte untouched — a no-edit round trip is byte-identical by
// construction. Full generation from scratch is T1-8's later increment;
// this is the increment the oracle can already accept (write → load in
// the original → field-explained diffs).

/// Byte offsets the editor writes (all proven; see module docs).
pub const OFF_TURN: usize = OFF_GAME;
pub const OFF_YEAR: usize = OFF_GAME + 2;

/// A mutable view over one save file for typed field edits.
#[derive(Debug, Clone)]
pub struct SavEditor {
    buf: Vec<u8>,
    /// first byte of unit record 0
    unit_base: usize,
    /// first byte of city record 0 (name at +34)
    city_base: usize,
    n_units: usize,
    n_cities: usize,
}

impl SavEditor {
    /// Open a file for editing; validates the layout first (the same
    /// gates as [`parse_sav`], so we never edit a misaligned file).
    pub fn new(raw: &[u8]) -> Result<Self, SavError> {
        let sav = parse_sav(raw)?;
        Ok(SavEditor {
            buf: crate::old_save::modern_save(raw)?.into_owned(),
            unit_base: sav.unit_region.0,
            city_base: sav.city_offset,
            n_units: sav.units.len(),
            n_cities: sav.cities.len(),
        })
    }

    pub fn set_turn(&mut self, turn: i16) {
        self.buf[OFF_TURN..OFF_TURN + 2].copy_from_slice(&turn.to_le_bytes());
    }

    pub fn set_year(&mut self, year: i16) {
        self.buf[OFF_YEAR..OFF_YEAR + 2].copy_from_slice(&year.to_le_bytes());
    }

    /// Game block @684 (0 = Chieftain … 5 = Deity).
    pub fn set_difficulty(&mut self, difficulty: u8) {
        self.buf[684] = difficulty;
    }

    /// Game block @689 (number of rival civs).
    pub fn set_rivals(&mut self, rivals: u8) {
        self.buf[689] = rivals;
    }

    /// Move a unit on the logical grid (x u16@0, y u16@2 of its record).
    pub fn set_unit_pos(&mut self, idx: usize, x: u16, y: u16) -> Result<(), SavError> {
        if idx >= self.n_units {
            return Err(SavError::BadEdit("unit index out of range"));
        }
        let base = self.unit_base + 40 * idx;
        self.buf[base..base + 2].copy_from_slice(&x.to_le_bytes());
        self.buf[base + 2..base + 4].copy_from_slice(&y.to_le_bytes());
        Ok(())
    }

    /// Change a unit's type id (Rules @UNITS index) or owner byte.
    pub fn set_unit_type(&mut self, idx: usize, type_id: u8) -> Result<(), SavError> {
        if idx >= self.n_units {
            return Err(SavError::BadEdit("unit index out of range"));
        }
        self.buf[self.unit_base + 40 * idx + 8] = type_id;
        Ok(())
    }

    /// Rename a city (≤15 bytes; the 16-byte slot is NUL-padded).
    pub fn set_city_name(&mut self, idx: usize, name: &str) -> Result<(), SavError> {
        if idx >= self.n_cities {
            return Err(SavError::BadEdit("city index out of range"));
        }
        // encode as Latin-1, the file's encoding (#69): chars above U+00FF
        // have no byte to go to
        let Some(bytes) = name
            .chars()
            .map(|c| u8::try_from(c as u32).ok())
            .collect::<Option<Vec<u8>>>()
        else {
            return Err(SavError::BadEdit("city name is not Latin-1"));
        };
        let bytes = &bytes[..];
        if bytes.len() > 15 {
            return Err(SavError::BadEdit("city name longer than 15 bytes"));
        }
        // Reviewer finding #65: only names the city locator can read back
        // (the parser's scan: 2..15 bytes, printable ASCII or 0x80..0xFF).
        if bytes.len() < 2 {
            return Err(SavError::BadEdit("city name shorter than 2 bytes"));
        }
        if !bytes.iter().all(|&c| letter(c)) {
            return Err(SavError::BadEdit("city name has non-printable bytes"));
        }
        let base = self.city_base + 92 * idx + 34;
        let old: [u8; 16] = self.buf[base..base + 16].try_into().unwrap();
        for b in &mut self.buf[base..base + 16] {
            *b = 0;
        }
        self.buf[base..base + bytes.len()].copy_from_slice(bytes);
        // belt and braces: the edited file must still parse to the same
        // layout, or the edit is rolled back
        let same = parse_sav(&self.buf)
            .is_ok_and(|s| s.cities.len() == self.n_cities && s.city_offset == self.city_base);
        if !same {
            self.buf[base..base + 16].copy_from_slice(&old);
            return Err(SavError::BadEdit("rename would break the city layout"));
        }
        Ok(())
    }

    /// Move a city (x u16@0, y u16@2 of its record).
    pub fn set_city_pos(&mut self, idx: usize, x: u16, y: u16) -> Result<(), SavError> {
        if idx >= self.n_cities {
            return Err(SavError::BadEdit("city index out of range"));
        }
        let base = self.city_base + 92 * idx;
        self.buf[base..base + 2].copy_from_slice(&x.to_le_bytes());
        self.buf[base + 2..base + 4].copy_from_slice(&y.to_le_bytes());
        Ok(())
    }

    pub fn bytes(&self) -> &[u8] {
        &self.buf
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.buf
    }
}

/// Convenience: parse, unmodified re-emit (must equal the input bytes).
pub fn emit_sav(raw: &[u8]) -> Result<Vec<u8>, SavError> {
    Ok(SavEditor::new(raw)?.into_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Minimal synthetic 0x32 file exercising every section the parser
    /// decodes: fixed front blocks, a 4x4-stored map (hdr = (8, 4, 16)),
    /// one unit, and a 8-slot city grid (the scan requires >= 8).
    fn synthetic() -> Vec<u8> {
        let stored_w = 4usize; // hdr[0] = 8
        let stored_h = 4usize; // hdr[1] = 4
        let surface = stored_w * stored_h; // 16
        let n_cities = 8;
        let mut d = vec![0u8; OFF_TRANSPORTERS + 172];
        d[..8].copy_from_slice(MAGIC);
        d[10..12].copy_from_slice(&0x0032u16.to_le_bytes());
        d[OFF_GAME..OFF_GAME + 2].copy_from_slice(&1i16.to_le_bytes()); // turn
        d[OFF_GAME + 2..OFF_GAME + 4].copy_from_slice(&(-4000i16).to_le_bytes());
        d[684] = 4; // Emperor
        d[685..687].copy_from_slice(&0x02dbu16.to_le_bytes()); // seed ×2
        d[687..689].copy_from_slice(&0x02dbu16.to_le_bytes());
        d[689] = 4; // rivals
        d[698..700].copy_from_slice(&2u16.to_le_bytes()); // unit count
        d[700..702].copy_from_slice(&8u16.to_le_bytes()); // city count
        let mut wonders = [-1i16; 28];
        wonders[3] = 2;
        for (w, v) in d[OFF_WONDERS..OFF_WONDERS + 56].chunks_mut(2).zip(wonders) {
            w.copy_from_slice(&v.to_le_bytes());
        }
        // civ names block 1: two printable runs "Romans", "Caesar"
        let b1 = OFF_CIV_NAMES + 242;
        d[b1..b1 + 6].copy_from_slice(b"Romans");
        d[b1 + 7..b1 + 7 + 6].copy_from_slice(b"Caesar");

        let transporters_end = OFF_TRANSPORTERS + 172; // count u32 = 0
        let mut out = d;
        out.truncate(transporters_end);
        // map header: (2*h, w, area, blocks, ?, blob5, blob6, ?)
        let hdr: [i16; 8] = [
            (2 * stored_w) as i16,
            stored_h as i16,
            surface as i16,
            1,
            0,
            0,
            0,
            0,
        ];
        for v in hdr {
            out.extend_from_slice(&v.to_le_bytes());
        }
        // one map block: 7*surface + 6*surface + 2-B trailer
        out.extend(std::iter::repeat_n(0u8, 7 * surface)); // 7 B/tile block
        for t in 0..surface {
            // tile record: terrain byte at +0 (grasslands=1, river on t=2),
            // no owner (+5 high nibble 0xF)
            let mut f = [0u8; 6];
            f[0] = if t == 2 { 1 | 0x80 } else { 1 };
            f[5] = 0xF0;
            out.extend_from_slice(&f);
        }
        out.extend_from_slice(&[0, 0]); // trailer (resource-seed copy)
        out.extend(std::iter::repeat_n(0u8, 10240)); // blob 10240
                                                     // units: 2 × 40 B
        let unit_specs: [(u16, u16, u8, u8); 2] = [(3, 4, 0, 1), (5, 6, 1, 2)];
        for (i, &(x, y, typ, owner)) in unit_specs.iter().enumerate() {
            let mut r = [0u8; 40];
            r[0..2].copy_from_slice(&x.to_le_bytes());
            r[2..4].copy_from_slice(&y.to_le_bytes());
            r[8] = typ;
            r[9] = owner;
            r[30..32].copy_from_slice(&(i as u16 + 1).to_le_bytes());
            out.extend_from_slice(&r);
        }
        // city grid: 8 × 92 with names at +34, NUL padding to +50
        for i in 0..n_cities {
            let mut r = [0u8; 92];
            let name = format!("City{i}");
            r[34..34 + name.len()].copy_from_slice(name.as_bytes());
            r[0..2].copy_from_slice(&((i + 1) as u16).to_le_bytes());
            r[2..4].copy_from_slice(&((i + 2) as u16).to_le_bytes());
            r[32..34].copy_from_slice(&((i + 3) as u16).to_le_bytes());
            out.extend_from_slice(&r);
        }
        out
    }

    #[test]
    fn synthetic_round_trips() {
        let sav = parse_sav(&synthetic()).expect("synthetic parses");
        assert_eq!(sav.version, 0x0032);
        assert_eq!(sav.turn, 1);
        assert_eq!(sav.year, -4000);
        assert_eq!(sav.difficulty, 4);
        assert_eq!(sav.seed_word, 0x02db);
        assert_eq!(sav.rivals, 4);
        assert_eq!(sav.wonders[3], 2);
        assert_eq!(sav.civ_names[1].strings, vec!["Romans", "Caesar"]);
        assert_eq!(sav.transporter_count, 0);
        assert_eq!(sav.maps.len(), 1);
        assert_eq!(sav.map_header.surface(), 16);
        assert_eq!(sav.units.len(), 2);
        assert_eq!(sav.units[0].x(), 3);
        assert_eq!(sav.units[1].owner(), 2);
        assert_eq!(sav.units[1].id(), 2);
        assert_eq!(sav.cities.len(), 8);
        assert_eq!(sav.cities[0].name(), "City0");
        assert_eq!(sav.cities[7].x(), 8);
        // terrain decode: 15 grasslands(1), 1 river flag
        let m = &sav.maps[0];
        assert_eq!(m.terrain_histogram()[1], 16);
        assert!(m.is_river(2));
        assert!(!m.is_special(2));
        assert_eq!(m.owner(2), None);
        // logical→stored mapping: y*w + x/2, x < raw[0]
        let h = &sav.map_header;
        assert_eq!(h.stored_index(0, 0), Some(0));
        assert_eq!(h.stored_index(3, 1), Some(h.stored_w() + 1));
        assert!(h.stored_index(h.raw[0] as usize, 0).is_none());
    }

    /// A file of `version` with maps of 8 by 4, `extra` of them with ToTPP's byte a tile, transporters,
    /// one unit, and a city on each map; every map's terrain is its number and one.
    fn framed(version: u16, maps: usize, extra: usize, transporters: usize) -> Vec<u8> {
        const SURFACE: usize = 16;
        let mut d = synthetic();
        let fixed = if version == 0x31 { 0 } else { 168 };
        d.truncate(OFF_TRANSPORTERS + fixed);
        d[10..12].copy_from_slice(&version.to_le_bytes());
        d[698..702].copy_from_slice(&[1, 0, maps as u8, 0]);
        d.extend((transporters as u32).to_le_bytes());
        d.extend(vec![7; 14 * transporters]);
        for v in [8, 4, SURFACE as i16, 1, 0, 0, 0, maps as i16 - 1] {
            d.extend(v.to_le_bytes());
        }
        for map in 0..maps {
            d.extend([0; 7 * SURFACE]);
            for tile in 0..SURFACE {
                d.extend([
                    map as u8 + 1,
                    if tile == map { 2 } else { 0 },
                    0,
                    0,
                    0,
                    0xF0,
                ]);
            }
            d.extend([0; 2]);
            d.extend(vec![0x55; if map < extra { SURFACE } else { 0 }]);
        }
        d.extend([0; 10240]);
        let mut unit = [0; 40];
        (unit[0], unit[8], unit[30]) = (2, 9, 1);
        d.extend(unit);
        for map in 0..maps {
            let mut city = [0; 92];
            (city[0], city[4], city[86]) = (2 * map as u8, map as u8, 1);
            city[34..38].copy_from_slice(b"City");
            d.extend(city);
        }
        d
    }

    /// Eighty types stand at the front. ToTPP writes all of them once more behind everything, if there are more.
    #[test]
    fn the_transport_masks_of_all_types_are_read() {
        let mut d = framed(0x33, 1, 0, 0);
        let row = |id: usize| [id as u16, 1, 2, 0x8001];
        let bytes = |id| row(id).into_iter().flat_map(u16::to_le_bytes);
        let front: Vec<u8> = (0..80).flat_map(bytes).collect();
        d[OFF_TRANSPORT_REL..OFF_MENU].copy_from_slice(&front);
        let read = |d: &[u8]| parse_sav(d).unwrap().unit_transports;
        let some: Vec<_> = (0..80).map(row).collect();
        assert_eq!(read(&d), some);
        let section = |types: u8, length: u32| {
            let mut all = length.to_le_bytes().to_vec();
            all.extend(b"UNIT");
            all.push(types);
            all.extend((0..usize::from(types)).flat_map(bytes));
            all.extend(vec![9; 48 * usize::from(types)]);
            all
        };
        let with = |section: Vec<u8>| [&d[..], b"UNITED", &section, b"UNIT"].concat();
        let whole = with(section(90, 1 + 56 * 90));
        assert_eq!(read(&whole), (0..90).map(row).collect::<Vec<_>>());
        // Another length, a torn section, other first types, the original's version: what stands at the front holds.
        assert_eq!(read(&with(section(90, 56 * 90))), some);
        assert_eq!(read(&whole[..d.len() + 100]), some);
        let mut other = whole.clone();
        other[d.len() + 6 + 9] ^= 1;
        assert_eq!(read(&other), some);
        let mut older = whole;
        older[10] = 0x32;
        assert_eq!(read(&older), some);
    }

    /// The section is the library's own (`tools/totpp_techs_check.py`): civ 2 knows 7, 35, 99, 104, 159, 200 and 252.
    #[test]
    fn the_further_advances_are_read() {
        let native = include_str!("../../../docs/evidence/totpp-techs.json");
        let hex = native
            .split("\"section\": \"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap();
        let body: Vec<u8> = (0..hex.len() / 2)
            .map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap())
            .collect();
        assert_eq!(body.len(), 260 + 2 * 160);
        let mut d = framed(0x33, 1, 0, 0);
        d[OFF_CIV_PROPS + 2 * CIV_PROPS_STRIDE + 96] = 0xff;
        let read = |d: &[u8]| {
            let known = parse_sav(d).unwrap().techs;
            let bits = |c: usize| (0..256).filter(move |a| known[c][a / 8] >> (a % 8) & 1 != 0);
            (bits(1).count(), bits(2).collect::<Vec<_>>())
        };
        let old = (0, (0..8).collect::<Vec<_>>());
        assert_eq!(read(&d), old);
        let with = |length: u32, name: &[u8], body: &[u8]| {
            [&d[..], b"TECHNICS", &length.to_le_bytes(), name, body].concat()
        };
        let whole = with(580, b"TECH", &body);
        assert_eq!(read(&whole), (0, vec![7, 35, 99, 104, 159, 200, 252]));
        for length in [0, 3, 579, u32::MAX] {
            assert_eq!(read(&with(length, b"TECH", &body)), old);
        }
        assert_eq!(read(&whole[..whole.len() - 1]), old);
        let mut older = whole;
        older[10] = 0x32;
        assert_eq!(read(&older), old);
    }

    /// Where the first map begins in a file of [`framed`] without transporters.
    fn synthetic_maps() -> usize {
        OFF_TRANSPORTERS + 168 + 4 + 16
    }

    /// Where the first city's record begins in a file of [`framed`].
    fn first_city(d: &[u8], maps: usize) -> usize {
        d.len() - 92 * maps
    }

    #[test]
    fn every_framing_of_the_maps_is_read() {
        for (version, maps, extra, transporters) in [
            (0x31, 1, 0, 0),
            (0x31, 4, 0, 3),
            (0x32, 1, 0, 2),
            (0x32, 4, 0, 0),
            (0x33, 1, 1, 0),
            (0x33, 1, 0, 5),
            (0x33, 3, 3, 0),
            (0x33, 3, 2, 9),
        ] {
            let what = format!("{version:#x}, {maps} maps, {extra} longer");
            let sav = parse_sav(&framed(version, maps, extra, transporters)).expect(&what);
            assert_eq!(sav.transporter_count as usize, transporters, "{what}");
            assert_eq!((sav.maps.len(), sav.cities.len()), (maps, maps), "{what}");
            assert_eq!((sav.units[0].x(), sav.units[0].id()), (2, 1), "{what}");
            for (m, map) in sav.maps.iter().enumerate() {
                assert_eq!(map.terrain_histogram()[m + 1], 16, "{what}, map {m}");
                assert!(map.has_city(m), "{what}, map {m}");
                assert_eq!(sav.cities[m].name(), "City", "{what}");
            }
        }
        // A map with a negative seed has resources of its own, whichever map it is.
        for own in 0..3 {
            let (mut bytes, start) = (framed(0x33, 3, 0, 0), synthetic_maps());
            let trailer = start + own * (13 * 16 + 2) + 13 * 16;
            bytes[trailer..trailer + 2].copy_from_slice(&(-5i16).to_le_bytes());
            let resources: Vec<u8> = (0..16).map(|i| i % 3).collect();
            bytes.splice(trailer + 2..trailer + 2, resources.clone());
            let sav = parse_sav(&bytes).unwrap();
            for (m, map) in sav.maps.iter().enumerate() {
                assert_eq!(map.terrain_histogram()[m + 1], 16);
                assert_eq!(map.resources.as_ref(), (m == own).then_some(&resources));
            }
            assert_eq!(sav.cities.len(), 3);
        }
        // Another number of longer maps is no framing the game writes.
        assert!(parse_sav(&framed(0x33, 3, 1, 0)).is_err());
        assert_eq!(
            parse_sav(&framed(0x30, 1, 0, 0)),
            Err(SavError::UnknownVersion(0x30))
        );
    }

    #[test]
    fn a_city_may_have_the_letters_of_windows() {
        let named = |bytes: &[u8]| {
            let mut d = framed(0x32, 2, 0, 0);
            let at = first_city(&d, 2) + 92 + 34;
            d[at..at + 16].fill(0);
            d[at..at + bytes.len()].copy_from_slice(bytes);
            parse_sav(&d).map(|s| s.cities[1].name().to_string())
        };
        assert_eq!(named(b"L\x92Ile"), Ok("L\u{92}Ile".into()));
        assert_eq!(named(b"\x8Cuvre"), Ok("\u{8c}uvre".into()));
        assert_eq!(named(b"L\x7FIle"), Err(SavError::NoCityChain));
        assert_eq!(named(b"L\nIle"), Err(SavError::NoCityChain));
    }

    #[test]
    fn a_city_without_a_name_stands_on_its_tile() {
        // The first byte of the second city's name is cleared, as the original leaves it.
        let nameless = |change: &dyn Fn(&mut [u8])| {
            let mut d = framed(0x32, 2, 0, 0);
            let at = first_city(&d, 2) + 92;
            d[at + 34] = 0;
            change(&mut d[at..]);
            parse_sav(&d).map(|s| s.cities.len())
        };
        let refused = Err(SavError::NoCityChain);
        assert_eq!(nameless(&|_| {}), Ok(2));
        assert_eq!(nameless(&|c| c[4] = 0), refused, "no city there on map 0");
        assert_eq!(nameless(&|c| c[4] = 2), refused, "there are two maps");
        assert_eq!(nameless(&|c| c[0] = 4), refused, "no city on that tile");
        assert_eq!(nameless(&|c| c[0] = 3), refused, "no such place");
        assert_eq!(nameless(&|c| c[2] = 200), refused, "off the map");
        assert_eq!(nameless(&|c| c[49] = 1), refused, "the name's last byte");
        // A slot without a city may hold anything but a wrong name.
        assert_eq!(nameless(&|c| (c[0], c[86]) = (4, 0)), Ok(2));
        // What lies behind the maps is no map, whatever it holds.
        let mut d = framed(0x32, 2, 0, 0);
        let city = first_city(&d, 2) + 92;
        let behind = first_city(&d, 2) - 40 - 10240;
        (d[city], d[city + 4], d[city + 34]) = (2, 2, 0);
        d[behind + 7 * 16 + 6 + 1] = 2;
        assert_eq!(parse_sav(&d).err(), Some(SavError::NoCityChain));
        // Some slot has a name.
        let mut d = framed(0x32, 1, 0, 0);
        let at = first_city(&d, 1);
        d[at + 34] = 0;
        assert_eq!(parse_sav(&d).err(), Some(SavError::NoCityChain));
    }

    #[test]
    fn rejects_bad_magic_and_version() {
        assert_eq!(parse_sav(&[0u8; 64]), Err(SavError::BadMagic));
        let mut d = vec![0u8; 30000];
        d[..8].copy_from_slice(MAGIC);
        d[10..12].copy_from_slice(&0x0021u16.to_le_bytes());
        assert_eq!(parse_sav(&d), Err(SavError::UnknownVersion(0x0021)));
    }

    #[test]
    fn rejects_unit_region_misalignment() {
        let mut d = synthetic();
        // shift the city grid by one byte: the count-framed name slots no
        // longer hold names
        let end = d.len();
        d.insert(end - 8 * 92, 0);
        d.pop();
        assert_eq!(parse_sav(&d), Err(SavError::NoCityChain));
        // a unit count that runs past the file is truncation, not a panic
        let mut d = synthetic();
        d[698..700].copy_from_slice(&0x7fffu16.to_le_bytes());
        assert!(matches!(parse_sav(&d), Err(SavError::Truncated(_))));
    }

    /// Reviewer finding #64: untrusted header fields and truncation give
    /// errors, never a panic.
    #[test]
    fn malformed_headers_and_truncation_never_panic() {
        let good = synthetic();
        let hdr = OFF_TRANSPORTERS + 172; // transporter count is 0
        for field in 0..8 {
            for v in [-1i16, i16::MIN, i16::MAX, 0] {
                let mut d = good.clone();
                d[hdr + 2 * field..hdr + 2 * field + 2].copy_from_slice(&v.to_le_bytes());
                let r = std::panic::catch_unwind(|| parse_sav(&d));
                assert!(r.is_ok(), "panic: header field {field} = {v}");
            }
        }
        // the exact reviewer reproduction: raw[5] = -1 is refused
        let mut d = good.clone();
        d[hdr + 10..hdr + 12].copy_from_slice(&(-1i16).to_le_bytes());
        assert_eq!(parse_sav(&d), Err(SavError::NoMap));
        // a huge transporter count
        let mut d = good.clone();
        d[OFF_TRANSPORTERS + 168..OFF_TRANSPORTERS + 172].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(parse_sav(&d).is_err());
        // every truncation length
        for n in 0..good.len() {
            let r = std::panic::catch_unwind(|| parse_sav(&good[..n]));
            assert!(r.is_ok(), "panic at length {n}");
        }
    }

    /// Reviewer finding #69: names are Latin-1 both ways.
    #[test]
    fn city_names_are_latin1() {
        let mut d = synthetic();
        let ed_probe = SavEditor::new(&d).unwrap();
        let base = ed_probe.city_base + 34;
        d[base..base + 8].copy_from_slice(b"Arsino\xeb\0");
        let sav = parse_sav(&d).unwrap();
        assert_eq!(sav.cities[0].name(), "Arsinoë");
        let mut ed = SavEditor::new(&d).unwrap();
        ed.set_city_name(1, "Lutèce").unwrap();
        assert_eq!(&ed.bytes()[base + 92..base + 92 + 7], b"Lut\xe8ce\0");
        assert_eq!(parse_sav(ed.bytes()).unwrap().cities[1].name(), "Lutèce");
        assert!(ed.set_city_name(1, "Αθήνα").is_err(), "not Latin-1");
    }
}
