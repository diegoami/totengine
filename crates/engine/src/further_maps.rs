//! The further maps of a new game: what the original makes of a copy of the first map, by the rows of `@SECONDARY_MAPS`
//! (`0x405cf6`). Each row names one of six routines: 1 undersea (`0x407443`), 2 underground (`0x407a4f`), 3 floating
//! (`0x405e74`), 4 mostly land (`0x408a0d`), 5 a gas giant (`0x406746`) and 6 an ordinary map, which is not made here: it
//! comes from [`crate::worldgen`], as the first one does.
//!
//! Evidence: `docs/evidence/further-maps.json`, by `tools/further_maps_check.py`: whole worlds of four maps made by the
//! original, tile for tile and draw for draw the same. Native quirks are kept: a river's look at the woods around it
//! draws numbers and changes nothing, and the walk that widens an underground hall goes off the map without notice.

use crate::combat::CrtRand;
use crate::yields::{special, RADIUS_DX, RADIUS_DY};

const SEA: u8 = 10;
/// The eight neighbours and the tile itself (`0x5d1600`, `0x5d1610`); the four across the edges (`0x5d15ec`).
const DX8: [i32; 9] = [1, 2, 1, 0, -1, -2, -1, 0, 0];
const DY8: [i32; 9] = [-1, 0, 1, 2, 1, 0, -1, -2, 0];
/// Two routines look at twenty squares by these tables of eight (`0x407293`, `0x4073b8`): they read on, past zeros into
/// the next table.
const DX_ON: [i32; 20] = [
    1, 2, 1, 0, -1, -2, -1, 0, 0, 0, 0, 0, 0, 0, 0, 0, -1, 0, 1, 2,
];
const DY_ON: [i32; 20] = [
    -1, 0, 1, 2, 1, 0, -1, -2, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 1, 0,
];
const DX4: [i32; 4] = [1, 1, -1, -1];
const DY4: [i32; 4] = [-1, 1, 1, -1];
/// The guarded place under the ground and its surroundings (`0x40868c..0x408731`).
const HALL: [(i32, i32); 4] = [(1, -1), (2, 0), (1, 1), (0, 0)];
const AROUND: [(i32, i32); 16] = [
    (1, -1),
    (2, 0),
    (1, 1),
    (0, 2),
    (-1, 1),
    (-2, 0),
    (-1, -1),
    (0, -2),
    (2, -2),
    (2, 2),
    (1, -3),
    (3, -1),
    (3, 1),
    (1, 3),
    (4, 0),
    (0, 0),
];
/// So often a place is looked for before a world is given up that has none. The original would look for ever.
const PATIENCE: usize = 2_000_000;
const NO_PLACE: &str = "the further maps found no place; change the settings or the seed";

/// A row of `@SECONDARY_MAPS`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Recipe {
    pub kind: i32,
    /// Size and number of the blobs, length and chance of the bridges, blue rooms, ice rooms, fire chambers, storms.
    numbers: [i32; 8],
    /// Three ranges: the length that is wanted, the shortest that holds, how many.
    ranges: [[i32; 3]; 3],
}

/// The rows of `@SECONDARY_MAPS`, at most three, up to the first without a kind (`0x414079`).
pub fn recipes(rules: &tot_kit::Rules) -> Vec<Recipe> {
    let rows = rules.section("SECONDARY_MAPS").map_or(&[][..], |s| &s.rows);
    let read = |row: &Vec<String>| {
        let at = |n: usize| {
            let word = row.get(n).map_or("", |w| w.trim());
            i32::from(word.parse::<i32>().unwrap_or(0) as i8)
        };
        Recipe {
            kind: at(0),
            numbers: std::array::from_fn(|n| at(1 + n)),
            ranges: std::array::from_fn(|r| std::array::from_fn(|n| at(9 + 3 * r + n))),
        }
    };
    let made = rows.iter().take(3).map(read);
    made.take_while(|r| (1..=6).contains(&r.kind)).collect()
}

/// What the original's routines read beside the first map.
#[derive(Debug, Clone, Copy)]
pub struct Setting<'a> {
    pub width: i32,
    pub height: i32,
    pub flat: bool,
    pub resource_seed: u16,
    /// Land mass, climate, temperature and age, each -1 to 1 (`0x5ceaa8`, `0x5ceab0`, `0x5ceab4`, `0x5ceab8`).
    pub mass: i32,
    pub climate: i32,
    pub temperature: i32,
    pub age: i32,
    /// The rows that stay free above, else those below (`0x5e45a8`, `0x5e45b4`): the making of the first map draws it.
    pub free_above: bool,
    /// The game family `0x607782`: 1 science fiction, 2 fantasy.
    pub family: u8,
    /// The closed terrains of each map, bit for bit.
    pub closed: &'a [u16],
}

/// A way between two maps that is there from the start: its place and its kind (`0x572ba9`). It leads to the first map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Passage {
    pub at: (i32, i32),
    pub map: usize,
    pub kind: u8,
}

/// The sizes of the landmasses of one map, 64 to a map (`0x494515`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lands {
    /// Byte +3 of each tile.
    pub of: Vec<u8>,
    /// Word +0 of the map's 64 records: land; and word +4: sea.
    pub land: Vec<i32>,
    pub sea: Vec<i32>,
}

/// The labelling of one map (`0x494515`): first the seas, of which those of eight tiles and fewer share the last number,
/// then the lands, by the order in which they are met.
pub fn lands(width: i32, height: i32, flat: bool, map: usize, terrain: &[u8]) -> Lands {
    const LAST: usize = 0x3f;
    let base = 64 * map;
    let stride = (width / 2) as usize;
    let mut out = Lands {
        of: vec![base as u8; terrain.len()],
        land: Vec::new(),
        sea: Vec::new(),
    };
    for sea in [true, false] {
        let mut size = vec![0i32; 0x20000];
        let mut label = vec![base; terrain.len()];
        let (mut fresh, mut here, mut begun) = (base, base, false);
        for y in 0..height {
            if flat {
                (here, begun) = (base, false);
            }
            for column in 0..stride {
                let i = y as usize * stride + column;
                if (terrain[i] & 15 == SEA) != sea {
                    (here, begun) = (base, false);
                    continue;
                }
                let x = 2 * column as i32 + (y & 1);
                for d in [6, 7, 0].into_iter().filter(|_| y != 0) {
                    let mut nx = x + DX8[d];
                    if !flat {
                        nx = nx.rem_euclid(width);
                    }
                    let ny = y + DY8[d];
                    if ny < 0 || !(0..width).contains(&nx) {
                        continue;
                    }
                    let there = label[ny as usize * stride + nx as usize / 2];
                    if there & LAST == 0 {
                        continue;
                    }
                    let mut one = there;
                    if here & LAST != 0 && there != here {
                        let other = there.max(here);
                        one = there.min(here);
                        size[one] += size[other];
                        size[other] = 0;
                        let met = &mut label[..(y as usize + 1) * stride];
                        met.iter_mut()
                            .filter(|l| **l == other)
                            .for_each(|l| *l = one);
                    }
                    here = one;
                }
                if here & LAST == 0 {
                    if !begun {
                        fresh = base + 1;
                        while size[fresh] != 0 {
                            fresh += 1;
                        }
                    }
                    here = fresh;
                }
                label[i] = here;
                size[here] += 1;
                begun = true;
            }
        }
        if sea {
            for id in base..base + LAST {
                if size[id] <= 8 {
                    size[base + LAST] += size[id];
                    size[id] = -1;
                }
            }
            for l in label.iter_mut().filter(|l| size[**l] < 0) {
                *l = base + LAST;
            }
            for s in size[base..base + LAST].iter_mut().filter(|s| **s < 0) {
                *s = 0;
            }
        }
        for (l, of) in label.iter_mut().zip(&mut out.of) {
            if *l & LAST == 0 {
                continue;
            }
            if *l > base + LAST {
                if size[*l] <= 0 {
                    *l = -size[*l] as usize;
                } else {
                    let free = (base + 1..).find(|&id| size[id] == 0).unwrap_or(usize::MAX);
                    if free > base + LAST || sea && size[*l] <= 16 {
                        *l = base + LAST;
                    } else {
                        size[free] = size[*l];
                        size[*l] = -(free as i32);
                        *l = free;
                    }
                }
            }
            *of = *l as u8;
        }
        let sizes = size[base..base + 64].to_vec();
        match sea {
            true => out.sea = sizes,
            false => out.land = sizes,
        }
    }
    out
}

/// One map while it is made.
struct Map<'a> {
    s: &'a Setting<'a>,
    r: &'a Recipe,
    number: usize,
    /// The terrains of the first map.
    first: &'a [u8],
    /// Bytes +0, +1 and +5 of the tiles.
    t: Vec<u8>,
    b: Vec<u8>,
    m: Vec<u8>,
    rng: &'a mut CrtRand,
}

impl Map<'_> {
    fn wrap(&self, x: i32) -> i32 {
        match self.s.flat {
            true => x,
            false if x < 0 => x + self.s.width,
            false if x >= self.s.width => x - self.s.width,
            false => x,
        }
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        let there = (0..self.s.width).contains(&x) && (0..self.s.height).contains(&y);
        there.then(|| (y * (self.s.width / 2) + x / 2) as usize)
    }

    fn get(&self, x: i32, y: i32) -> Option<u8> {
        self.index(x, y).map(|i| self.t[i])
    }

    fn set(&mut self, x: i32, y: i32, terrain: u8) {
        if let Some(i) = self.index(x, y) {
            self.t[i] = terrain;
        }
    }

    fn places(&self) -> impl Iterator<Item = (usize, i32, i32)> {
        let row = self.s.width / 2;
        let count = self.t.len();
        (0..count).map(move |i| {
            let y = i as i32 / row;
            (i, 2 * (i as i32 % row) + (y & 1), y)
        })
    }

    fn sea(&self, x: i32, y: i32) -> bool {
        self.get(x, y).is_some_and(|t| t & 15 == SEA)
    }

    /// `0x57012c` with the first map's number.
    fn sea_on_first(&self, x: i32, y: i32) -> bool {
        self.index(x, y).is_some_and(|i| self.first[i] & 15 == SEA)
    }

    /// `0x405376`.
    fn inside(&self, x: i32, y: i32) -> bool {
        let across = !self.s.flat || (3..=self.s.width - 3).contains(&x);
        let (low, high) = match self.s.free_above {
            true => (4, self.s.height - 1),
            false => (0, self.s.height - 5),
        };
        across && (low..=high).contains(&y)
    }

    fn has_resource(&self, i: usize, x: i32, y: i32) -> bool {
        special(self.s.resource_seed, self.t[i], x, y) != 0
    }

    /// A place by lot, its row first.
    fn anywhere(&mut self) -> (i32, i32) {
        let y = self.rng.roll(self.s.height);
        let x = self.rng.roll(self.s.width);
        ((x & !1) + (y & 1), y)
    }

    /// `0x407108` and, with four of them, `0x40709c`.
    fn paint(&mut self, x: i32, y: i32, terrain: u8) {
        let x = self.wrap(x);
        if self.inside(x, y) {
            if let Some(i) = self.index(x, y) {
                self.m[i] = u8::from(terrain != SEA);
                self.t[i] = terrain;
            }
        }
    }

    fn paint_four(&mut self, x: i32, y: i32, terrain: u8) {
        for (dx, dy) in [(0, 0), (1, -1), (2, 0), (1, 1)] {
            self.paint(x + dx, y + dy, terrain);
        }
    }

    /// `0x406eec`.
    fn blob(&mut self, (mut x, mut y): (i32, i32), size: i32, terrain: u8) {
        let size = size >> 1;
        let mut left = size + self.rng.roll(size);
        if self.index(x, y).is_some_and(|i| self.b[i] != 0) {
            left >>= 1;
        }
        for _ in 0..=left {
            if !self.inside(x, y) {
                break;
            }
            self.paint_four(x, y, terrain);
            for (dx, dy) in [(2, 0), (-2, 0), (0, 2), (0, -2)] {
                if self.rng.rand() & 3 == 0 {
                    self.paint_four(x + dx, y + dy, terrain);
                }
            }
            let d = 2 * (self.rng.rand() & 3) as usize + 1;
            (x, y) = (x + DX8[d], y + DY8[d]);
        }
    }

    /// `0x40542c`.
    fn mark(&mut self, x: i32, y: i32) {
        let x = self.wrap(x);
        if self.inside(x, y) {
            if let Some(i) = self.index(x, y) {
                self.m[i] = 1;
            }
        }
    }

    /// `0x40719d`; with `banks` the sea beside the bridge becomes that terrain.
    fn bridges(&mut self, terrain: u8, at: (i32, i32), banks: Option<u8>) {
        let [_, _, length, chance, ..] = self.r.numbers;
        let length = length >> 1;
        for d in 0..4 {
            let (mut x, mut y) = at;
            if (self.rng.rand() & 3) as i32 + 2 <= chance {
                continue;
            }
            let steps = (length >> 1) + self.rng.roll(length);
            for _ in 0..steps {
                if !self.inside(x, y) {
                    break;
                }
                self.mark(x, y);
                self.set(x, y, terrain);
                if let Some(bank) = banks {
                    for k in 0..20 {
                        let (nx, ny) = (self.wrap(x + DX_ON[k]), y + DY_ON[k]);
                        if self.get(nx, ny) == Some(SEA) {
                            self.mark(nx, ny);
                            self.set(nx, ny, bank);
                        }
                    }
                }
                (x, y) = (x + DX4[d], y + DY4[d]);
            }
        }
    }

    /// `0x40695f`: so many centres apart from each other, and a blob around each.
    fn blobs(&mut self, terrain: u8, bridged: bool) {
        let [size, count, ..] = self.r.numbers;
        let (mut size, mut count) = (size, count.min(100));
        match self.t.len() {
            0..2500 => (size, count) = ((3 * size) >> 3, count - (count >> 2)),
            2500..7500 => (size, count) = (size - (size >> 2), count - (count >> 3)),
            _ => {}
        }
        let apart = count.max(2) >> 1;
        let last = (apart + self.rng.roll(apart)) as usize;
        let (w, h) = (self.s.width, self.s.height);
        let mut centres: [Option<(i32, i32)>; 101] = [None; 101];
        for n in (0..=last).rev() {
            let mut tries = 100;
            let mut at;
            loop {
                let x = self.rng.roll(w);
                let y = (h >> 3) + self.rng.roll((h >> 1) + (h >> 2));
                at = (x, (y & !1) | (x & 1));
                let near =
                    |c: &(i32, i32)| (at.0 - c.0).abs() < apart && (at.1 - c.1).abs() < apart;
                let others = centres[n + 1..100.max(n + 1)].iter();
                if !others.map_while(|c| *c).any(|c| near(&c)) {
                    break;
                }
                tries -= 1;
                if tries < 0 {
                    break;
                }
            }
            if tries == 0 {
                at = (-2, -2);
            }
            centres[n] = Some(at);
            if self.index(at.0, at.1).is_some() {
                self.set(at.0, at.1, 4);
                if bridged {
                    self.bridges(3, at, None);
                }
            }
        }
        for at in centres[..100].iter().map_while(|c| *c) {
            if self.index(at.0, at.1).is_some() {
                self.blob(at, size.max(5), terrain);
            }
        }
    }

    /// `0x408ed2`: ranges of `terrain`, which end at the sea, at closed ground and at `border`.
    fn ranges(&mut self, terrain: u8, range: usize, border: u8) -> Result<(), &'static str> {
        let [length, least, count] = self.r.ranges[range];
        let half = length >> 1;
        let base = (half >> 1) + half;
        let wanted = count + 2 * self.s.climate + 2 + if self.s.age == 0 { 4 } else { 0 }
            - (3 * self.s.mass + 3);
        let closed = self.s.closed.get(self.number).copied().unwrap_or(0);
        let (mut made, mut tries) = (0, 0);
        loop {
            tries += 1;
            let (mut x, mut y);
            let mut patience = PATIENCE;
            loop {
                (x, y) = self.anywhere();
                let t = self.get(x, y).unwrap_or(SEA);
                if t != SEA && t != border {
                    break;
                }
                patience = patience.checked_sub(1).ok_or(NO_PLACE)?;
            }
            self.m.copy_from_slice(&self.t);
            let mut way = (self.rng.rand() & 3) as i32;
            let long = base + self.rng.roll(half);
            let mut done = 0;
            loop {
                self.set(x, y, terrain);
                done += 1;
                let mut ends = false;
                for d in 0..4 {
                    let Some(t) = self.get(self.wrap(x + DX4[d]), y + DY4[d]) else {
                        continue;
                    };
                    let t = t & 15;
                    if t == SEA || t == border || closed >> t & 1 != 0 {
                        ends = true;
                        break;
                    }
                }
                ends |= long - tries / 800 < done;
                way = (way + (self.rng.rand() & 1) as i32 - (done & 1)) & 3;
                x = self.wrap(x + DX4[way as usize]);
                y += DY4[way as usize];
                if ends || self.index(x, y).is_none() {
                    break;
                }
            }
            match least <= done {
                true => made += 1,
                false => self.t.copy_from_slice(&self.m),
            }
            if tries >= 0x400 || wanted <= made {
                return Ok(());
            }
        }
    }

    /// `0x4057d5`.
    fn rivers(&mut self) -> Result<(), &'static str> {
        let wanted = 2 * self.s.mass + 2 * self.s.temperature + 12;
        let (mut made, mut tries) = (0, 0);
        loop {
            self.m.copy_from_slice(&self.t);
            tries += 1;
            let (mut x, mut y, mut t);
            let mut patience = PATIENCE;
            loop {
                y = self.rng.roll(self.s.height);
                x = 2 * self.rng.roll(self.s.width >> 1) + (y & 1);
                t = self.get(x, y).unwrap_or(SEA);
                if t != 5 && t != SEA {
                    break;
                }
                patience = patience.checked_sub(1).ok_or(NO_PLACE)?;
            }
            let spring = (x, y);
            let mut way = (self.rng.rand() & 3) as i32;
            let (mut done, mut mouth) = (0, false);
            loop {
                let mut in_ten = || self.rng.rand() % 10;
                t = match t {
                    0 if in_ten() >= 2 || done > 3 => 2,
                    0 => 1,
                    1 if in_ten() >= 4 => 2,
                    3 if in_ten() >= 3 => 2,
                    4 | 5 => 2,
                    6 => 1,
                    7 => 6,
                    8 if in_ten() >= 4 => 9,
                    t => t,
                } | 0x80;
                self.set(x, y, t);
                done += 1;
                for d in 0..4 {
                    mouth |= self.sea(self.wrap(x + DX4[d]), y + DY4[d]);
                }
                way = (way + (self.rng.rand() & 1) as i32 - (done & 1)) & 3;
                x = self.wrap(x + DX4[way as usize]);
                y += DY4[way as usize];
                let next = self.index(x, y);
                if let Some(i) = next {
                    t = self.m[i];
                }
                if mouth || next.is_none() || t & 0x80 != 0 {
                    break;
                }
            }
            if (mouth || t & 0x80 != 0) && 5 - tries / 800 <= done {
                made += 1;
                for k in 0..20 {
                    let (nx, ny) = (self.wrap(spring.0 + RADIUS_DX[k]), spring.1 + RADIUS_DY[k]);
                    let Some(t) = self.get(nx, ny) else {
                        continue;
                    };
                    let middle = ((self.s.height >> 1) - ny).abs();
                    if t & 15 == 3 && 3 * self.s.height / 10 > middle {
                        // What is drawn here the original writes nowhere.
                        self.rng.rand();
                    }
                }
            } else {
                self.t.copy_from_slice(&self.m);
            }
            if tries >= 0x400 || wanted <= made {
                return Ok(());
            }
        }
    }

    /// `0x406346`: the sea far from land shows no resources.
    fn bare_sea(&mut self) {
        for (i, x, y) in self.places() {
            if self.t[i] & 15 != SEA || !self.has_resource(i, x, y) {
                continue;
            }
            let land = (0..20).any(|k| {
                let at = self.get(self.wrap(x + RADIUS_DX[k]), y + RADIUS_DY[k]);
                at.is_some_and(|t| t & 15 != SEA)
            });
            if !land {
                self.t[i] |= 0x40;
            }
        }
    }

    /// The band of latitude of a row, each time by another lot (`0x407829`, `0x408b2b`).
    fn band(&mut self, y: i32) -> i32 {
        let middle = (self.s.height >> 1) + 8;
        let mut off = || middle - (y + (self.rng.rand() & 15) as i32 + 1);
        let far = match off() > 0 {
            true => off(),
            false => -off(),
        };
        let (turn, rows) = match self.s.flat {
            true => (-6 * self.s.climate, 8),
            false => (-3 * self.s.climate, 12),
        };
        (far + turn).max(0) / (self.s.height / rows).max(2)
    }

    /// `0x407443`.
    fn undersea(&mut self) -> Result<(), &'static str> {
        for (i, x, y) in self.places() {
            if self.t[i] & 15 == SEA {
                self.t[i] = 1 - (self.rng.rand() & 1) as u8;
                continue;
            }
            let coast = (0..8).any(|d| self.sea_on_first(self.wrap(x + DX8[d]), y + DY8[d]));
            self.t[i] = if coast { 5 } else { 6 };
            if self.has_resource(i, x, y) {
                self.t[i] |= 0x40;
            }
        }
        self.blobs(SEA, false);
        self.ranges(3, 0, 4)?;
        self.ranges(4, 1, 3)?;
        let vents = 16 - 4 * (self.s.climate + self.s.age);
        let weeds = (2 - self.s.climate) << 4;
        for (i, x, y) in self.places() {
            if self.t[i] & 15 > 1 {
                continue;
            }
            let band = self.band(y);
            if band == 0 && self.rng.roll(weeds) == 0
                || matches!(band, 1 | 2) && self.rng.roll(2 * weeds) == 0
            {
                self.t[i] = 8;
            }
            if (1..=5).contains(&band) && self.rng.roll(vents << (band - 2).max(0)) == 0 {
                let near =
                    (0..20).any(|k| self.get(self.wrap(x + DX_ON[k]), y + DY_ON[k]) == Some(4));
                if near && self.t[i] != 4 {
                    self.t[i] = 9;
                }
            }
        }
        self.bare_sea();
        Ok(())
    }

    /// `0x407c1c`: a hall, unless the sea or the edge is at its upper side.
    fn hall(&mut self, x: i32, y: i32, terrain: u8) -> bool {
        let mut count = 8;
        for d in 0..8 {
            let at = self.get(self.wrap(x + DX8[d]), y + DY8[d]);
            if at.is_none_or(|t| t & 15 == SEA) {
                if d < 3 {
                    return false;
                }
                count = 3;
            }
        }
        self.paint(x, y, terrain);
        for d in 0..count {
            self.paint(x + DX8[d], y + DY8[d], terrain);
        }
        true
    }

    /// `0x407d6f`; `sizes` are those of the first map's landmasses, `of` their numbers.
    fn halls(&mut self, terrain: u8, bridged: bool, count: i32, lands: &Lands) {
        let count = match self.t.len() {
            0..2500 => count - (count >> 1),
            2500..7500 => count - (count >> 2),
            _ => count,
        };
        let count = count.max(5) >> 1;
        let last = (count + self.rng.roll(count)) as usize;
        let mut centres: [Option<(i32, i32)>; 101] = [None; 101];
        for n in (0..=last.min(100)).rev() {
            let mut tries = 100;
            let mut at;
            loop {
                at = self.anywhere();
                if !self.sea(at.0, at.1) {
                    break;
                }
                tries -= 1;
                if tries < 0 {
                    break;
                }
            }
            if tries == 0 {
                at = (-2, -2);
            }
            centres[n] = Some(at);
            if self.index(at.0, at.1).is_some() {
                self.set(at.0, at.1, terrain);
                if bridged {
                    self.bridges(4, at, Some(0));
                }
            }
        }
        for at in centres[..100].iter().map_while(|c| *c) {
            let (mut x, mut y) = at;
            let Some(i) = self.index(x, y) else {
                continue;
            };
            if !self.hall(x, y, terrain) {
                self.set(x, y, 0);
                continue;
            }
            let size = lands.land[usize::from(lands.of[i] & 63)] as i16;
            for _ in 0..size >> 4 {
                let d = (self.rng.rand() & 7) as usize;
                x = self.wrap(x + DX8[d]);
                y += DY8[d];
                if self.index(x, y).is_some() {
                    self.hall(x, y, terrain);
                }
            }
        }
    }

    /// `0x4084cd`: a way up where nine tiles are open, under land of the first map.
    fn way_up(&mut self) -> Option<Passage> {
        for left in (0..999).rev() {
            let (x, y) = self.anywhere();
            let open = (0..9).all(|d| {
                let at = self.get(self.wrap(x + DX8[d]), y + DY8[d]);
                matches!(at, Some(3 | 5))
            });
            if open && !self.sea_on_first(x, y) {
                return (left > 0).then_some(Passage {
                    at: (x, y),
                    map: self.number,
                    kind: 2,
                });
            }
        }
        None
    }

    /// `0x408689`: a closed place of four tiles in solid ground.
    fn hidden_hall(&mut self, terrain: u8) {
        for left in (0..999).rev() {
            let (x, y) = self.anywhere();
            let solid = AROUND.iter().all(|(dx, dy)| {
                let at = self.get(self.wrap(x + dx), y + dy);
                at.is_some_and(|t| !matches!(t, 1 | 3 | 4 | 5))
            });
            if !solid {
                continue;
            }
            if left > 0 {
                for (dx, dy) in AROUND {
                    self.set(x + dx, y + dy, 0);
                }
                for (dx, dy) in HALL {
                    self.set(x + dx, y + dy, terrain);
                }
            }
            return;
        }
    }

    /// `0x408251` and `0x4064ca`: a walk from a place inside `within` that leaves `terrain` where all around is fit.
    fn walk(
        &mut self,
        (mut x, mut y): (i32, i32),
        terrain: u8,
        most: i32,
        fit: impl Fn(u8) -> bool,
    ) {
        let (mut done, mut steps) = (0, 0);
        let mut last = (x, y);
        loop {
            let good = (0..8).all(|d| {
                let at = self.get(self.wrap(x + DX8[d]), y + DY8[d]);
                at.is_none_or(|t| fit(t & 15))
            });
            let mut ends = false;
            if good {
                done += 1;
                self.set(x, y, terrain);
                last = (x, y);
            } else if done == 0 {
                ends = true;
            } else {
                (x, y) = last;
            }
            let d = (self.rng.rand() & 3) as usize;
            x = self.wrap(x + DX4[d]);
            y += DY4[d];
            ends |= done > most;
            if done <= most {
                ends |= steps > 10;
                steps += 1;
            }
            if ends {
                return;
            }
        }
    }

    /// `0x407a4f`.
    fn underground(&mut self, lands: &Lands) -> Result<Option<Passage>, &'static str> {
        for t in self.t.iter_mut().filter(|t| **t & 15 != SEA) {
            *t = 0x40;
        }
        let [_, _, bridge, _, blue, ice, fire, _] = self.r.numbers;
        self.halls(3, bridge != 0, blue, lands);
        self.halls(5, false, ice, lands);
        let way = self.way_up();
        self.hidden_hall(2);
        for _ in 0..fire {
            let mut patience = PATIENCE;
            let (at, room) = loop {
                let at = self.anywhere();
                let room = self.get(at.0, at.1).unwrap_or(0) & 15;
                if matches!(room, 3 | 5) {
                    break (at, room);
                }
                patience = patience.checked_sub(1).ok_or(NO_PLACE)?;
            };
            self.walk(at, 1, 20, |t| t == room || t == 1);
        }
        self.bare_sea();
        Ok(way)
    }

    fn empty(&mut self) {
        self.t.fill(SEA);
        self.b.fill(0);
        self.m.fill(0);
    }

    /// `0x405e74`.
    fn floating(&mut self) -> Result<(), &'static str> {
        let grounds: [u8; 64] = std::array::from_fn(|_| match self.s.family {
            2 => match self.rng.rand() % 5 {
                0 => 4,
                1 | 2 => 5,
                _ => 3,
            },
            _ => 0,
        });
        self.empty();
        self.blobs(1, self.r.numbers[2] != 0);
        let lands = self.lands();
        for (i, x, y) in self.places() {
            if self.m[i] == 0 {
                continue;
            }
            if self.s.family == 2 {
                self.t[i] = grounds[usize::from(lands.of[i] & 63)];
            } else if self.s.family == 1 {
                let banks = (0..4)
                    .filter(|&d| self.sea(self.wrap(x + DX4[d]), y + DY4[d]))
                    .count();
                if self.t[i] & 15 == 3 && banks > 1 {
                    continue;
                }
                self.t[i] = loop {
                    let t = self.rng.rand() % 9;
                    if t != 4 && t != 5 {
                        break t as u8;
                    }
                };
            }
        }
        if self.s.family == 1 {
            self.ranges(5, 0, 3)?;
            self.ranges(4, 1, 3)?;
            self.rivers()?;
        }
        self.bare_sea();
        Ok(())
    }

    /// `0x408a0d`.
    fn mostly_land(&mut self) -> Result<(), &'static str> {
        let middle = self.s.height >> 1;
        let dry = 5 << (1 - self.s.age);
        for (i, _, y) in self.places() {
            self.m[i] = 1;
            let band = self.band(y);
            let (climate, age) = (self.s.climate, self.s.age);
            self.t[i] = match band {
                0 => 6,
                1 if age < 0 => 2,
                1 => 6,
                2 if age == 1 => 6,
                2 => 2,
                3 if self.rng.roll(3 - climate) == 0 => 1,
                3 => 2,
                4 if climate == 1 => 2,
                4 => 1,
                5 if self.rng.rand() & 1 != 0 => 1,
                _ => 7,
            };
            let away = (middle - y).abs();
            if self.rng.roll(dry + dry * away / middle) == 0 {
                self.t[i] = 0;
            }
        }
        self.blobs(SEA, false);
        self.ranges(3, 0, 5)?;
        self.ranges(5, 1, 4)?;
        self.ranges(4, 2, 3)?;
        self.rivers()
    }

    /// `0x406746`, with the storms of `0x4064ca`.
    fn gas_giant(&mut self) -> Result<(), &'static str> {
        self.empty();
        self.blobs(1, self.r.numbers[2] != 0);
        for i in 0..self.t.len() {
            if self.m[i] == 0 || self.t[i] & 15 == 3 {
                continue;
            }
            self.t[i] = match self.rng.rand() & 1 {
                0 => 9,
                _ => (self.rng.rand() % 3) as u8,
            };
        }
        self.ranges(4, 0, 3)?;
        for _ in 0..self.r.numbers[7] {
            let mut patience = PATIENCE;
            let at = loop {
                let at = self.anywhere();
                if self.sea(at.0, at.1) {
                    break at;
                }
                patience = patience.checked_sub(1).ok_or(NO_PLACE)?;
            };
            self.walk(at, 5, 12, |t| t == SEA || t == 5);
        }
        self.rivers()?;
        self.bare_sea();
        Ok(())
    }

    fn lands(&self) -> Lands {
        let s = self.s;
        lands(s.width, s.height, s.flat, self.number, &self.t)
    }
}

/// A map that was made: its terrain bytes, and the way up from it if there is one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Made {
    pub terrain: Vec<u8>,
    pub way: Option<Passage>,
}

/// Map `number`, which `recipe` makes of the first map; `None` for an ordinary map, kind 6.
pub fn make(
    setting: &Setting,
    recipe: &Recipe,
    number: usize,
    first: &[u8],
    first_lands: &Lands,
    rng: &mut CrtRand,
) -> Result<Option<Made>, &'static str> {
    let mut map = Map {
        s: setting,
        r: recipe,
        number,
        first,
        t: first.to_vec(),
        b: vec![0; first.len()],
        m: vec![0; first.len()],
        rng,
    };
    let mut way = None;
    match recipe.kind {
        1 => map.undersea()?,
        2 => way = map.underground(first_lands)?,
        3 => map.floating()?,
        4 => map.mostly_land()?,
        5 => map.gas_giant()?,
        _ => return Ok(None),
    }
    Ok(Some(Made {
        terrain: map.t,
        way,
    }))
}

#[cfg(test)]
mod tests;
