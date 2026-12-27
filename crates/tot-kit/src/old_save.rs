//! Saves and scenarios of the older editions (numbers `0x27`, `0x28` and `0x2c`), put into the form of `0x32`.
//!
//! **This conversion is ToTEngine's own.** The original refuses these files (`0x45f0f8`, message `LOADOLDSAVE`;
//! `docs/evidence/old-saves.json`) and converts nothing. What it takes over, decides and leaves empty is listed in
//! `docs/tracks/fragments/row35-old-scenarios.md`; `tools/old_save_check.py` has civ2.bak's own loader read every result.
//!
//! The old layout is known from its description in OpenCiv2 Cleanroom (F06, F02 appendix A; no code taken) and holds on all
//! 42 installed files: each ends at its last byte, and the units counted by type and civ are those on the map. `0x2c`, of
//! the last version of Multiplayer Gold, was measured on 14 scenarios of that edition: it is `0x28` but for a unit's and a
//! city's own number behind each record, 0 for one that is gone.
use crate::rules::{emit_rules, parse_rules, Rules, Section};
use crate::sav::{SavError, MAGIC, OFF_CIV_PROPS, OFF_MENU, OFF_TRANSPORTERS};
use std::borrow::Cow;

const COMPACT: u16 = 0x27;
const WIDE: u16 = 0x28;
const NUMBERED: u16 = 0x2c;
const MODERN: u16 = 0x32;
/// The original's writer puts `0x1a` behind the first word and its loader does not look at it (`0x47d4f3`): a converted
/// file keeps its old number there.
const MARK: usize = 9;

const GAME: usize = 0x14a;
const NAMES: usize = 8 * 242;
const CIV: usize = 0x594;
const NEW_CIV: usize = 3348;
/// What the game block of today has besides: the kind of game, and the warming of each of four maps.
const WARMING: usize = 984;
/// "Transporter" came in as building 35; the spaceship's parts, the wonders and all behind it moved up.
const TRANSPORTER: u32 = 35;
/// The upper half of the options a new game starts with (`0x4877f9`): the old files' has other meanings.
const OPTIONS: u16 = 0x03cd;
/// What creation leaves in a unit's last six bytes, in every installed file that was not played on.
const UNIT_TAIL: [u8; 6] = [2, 0, 2, 0, 0, 0];

/// The number of an older edition that this file has, or had before it was converted.
pub fn old_number(data: &[u8]) -> Option<u16> {
    if data.get(..8)? != MAGIC {
        return None;
    }
    let old = |n: u16| matches!(n, COMPACT | WIDE | NUMBERED).then_some(n);
    match u16::from_le_bytes([*data.get(10)?, *data.get(11)?]) {
        MODERN => old(u16::from(data[MARK])),
        number => old(number),
    }
}

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], SavError> {
        let end = self.at.checked_add(n);
        let part = end.and_then(|end| self.data.get(self.at..end));
        self.at += n;
        part.ok_or(SavError::Truncated("a file of an older edition"))
    }
}

fn word(data: &[u8], at: usize) -> i16 {
    i16::from_le_bytes([data[at], data[at + 1]])
}

fn copy(to: &mut [u8], at: usize, from: &[u8]) {
    to[at..at + from.len()].copy_from_slice(from);
}

/// The game block, the names and the civs.
type Front = (Vec<u8>, Vec<u8>, Vec<Vec<u8>>);

/// The game block and the eight civs as `0x28` and `0x2c` have them. `0x27` has 93 advances and 54 kinds of unit; the rest is zero.
fn front(r: &mut Reader, number: u16) -> Result<Front, SavError> {
    let parts = |r: &mut Reader, size, parts: &[(usize, usize)]| -> Result<Vec<u8>, SavError> {
        let mut block = vec![0; size];
        for &(at, n) in parts {
            copy(&mut block, at, r.take(n)?);
        }
        Ok(block)
    };
    if number != COMPACT {
        let game = r.take(GAME)?.to_vec();
        let names = r.take(NAMES)?.to_vec();
        let civs: Result<_, _> = (0..8).map(|_| Ok(r.take(CIV)?.to_vec())).collect();
        return Ok((game, names, civs?));
    }
    let game = parts(r, GAME, &[(0, 0x36), (0x36, 93), (0x9a, 93), (0xfe, 0x4c)])?;
    let names = r.take(NAMES)?.to_vec();
    let mut civs = Vec::new();
    for _ in 0..8 {
        let mut civ = parts(
            r,
            CIV,
            &[
                (0, 0x58),
                (0x58, 12),
                (0x66, 14),
                (0x74, 93),
                (0xd8, 54),
                (0x116, 54),
                (0x154, 54),
            ],
        )?;
        r.take(1)?;
        copy(&mut civ, 0x192, r.take(0x402)?);
        civs.push(civ);
    }
    Ok((game, names, civs))
}

/// A civ's record. From its treasury on everything lies eight bytes further; a table by kind of unit has 80 places instead
/// of 62, one by region 256 instead of 64, and a goal names its map.
fn civ(old: &[u8]) -> Vec<u8> {
    let mut new = vec![0; NEW_CIV];
    copy(&mut new, 0, &old[..2]);
    copy(&mut new, 10, &old[2..0xd8]);
    for (k, from) in [0xd8, 0x116, 0x154].into_iter().enumerate() {
        copy(&mut new, 224 + 80 * k, &old[from..from + 62]);
    }
    let mut at = 464;
    for (from, wide) in [
        (0x192, 2),
        (0x212, 2),
        (0x292, 1),
        (0x2d2, 1),
        (0x312, 1),
        (0x352, 1),
        (0x392, 1),
    ] {
        copy(&mut new, at, &old[from..from + 64 * wide]);
        at += 256 * wide;
    }
    copy(&mut new, at, &old[0x3d2..0x414]);
    at += 0x42;
    for goal in old[0x414..].as_chunks::<6>().0 {
        copy(&mut new, at, &goal[..4]);
        copy(&mut new, at + 6, &goal[4..]);
        at += 8;
    }
    new
}

/// "Build Transporter" came in before "Go to": 11 is 12, and the AI's own "go to" 27 is 28 (`0x0c`, `0x1c`).
fn orders(old: u8) -> u8 {
    match old {
        11 | 27 => old + 1,
        _ => old,
    }
}

fn unit(old: &[u8], id: u32) -> [u8; 40] {
    let mut new = [0; 40];
    copy(&mut new, 0, &old[..4]);
    copy(&mut new, 6, &old[4..22]);
    new[17] = orders(new[17]);
    copy(&mut new, 26, &old[22..26]);
    copy(&mut new, 30, &id.to_le_bytes());
    copy(&mut new, 34, &UNIT_TAIL);
    new
}

fn city(old: &[u8], id: u32) -> [u8; 92] {
    let mut new = [0; 92];
    copy(&mut new, 0, &old[..4]);
    copy(&mut new, 6, &old[4..84]);
    let mut five = [0; 8];
    five[..5].copy_from_slice(&new[54..59]);
    let built = u64::from_le_bytes(five);
    let before = built & ((1 << TRANSPORTER) - 1);
    let moved = before | (built - before) << 1;
    copy(&mut new, 54, &moved.to_le_bytes()[..5]);
    let making = new[59] as i8;
    if making <= -(TRANSPORTER as i8) {
        new[59] = making.wrapping_sub(1) as u8;
    }
    copy(&mut new, 86, &id.to_le_bytes());
    new
}

/// The file in the form of `0x32`; a file of today as it is.
pub fn modern_save(data: &[u8]) -> Result<Cow<'_, [u8]>, SavError> {
    let number = match old_number(data) {
        Some(n) if data[10] != MODERN as u8 => n,
        _ => return Ok(Cow::Borrowed(data)),
    };
    let mut r = Reader { data, at: 12 };
    let (mut game, names, civs) = front(&mut r, number)?;
    copy(&mut game, 4, &OPTIONS.to_le_bytes());
    let head = r.take(14)?;
    let (width, height, area) = (word(head, 0), word(head, 2), word(head, 4));
    let (across, down) = (word(head, 10), word(head, 12));
    if width <= 0 || height <= 0 || across < 0 || down < 0 {
        return Err(SavError::NoMap);
    }
    let tiles = i32::from(width) / 2 * i32::from(height);
    if tiles != i32::from(area) {
        return Err(SavError::NoMap);
    }
    let map = r.take(13 * tiles as usize)?;
    let work = r.take(2 * across as usize * down as usize)?;
    let regions = r.take(64 * 16)?;
    let count = |at| usize::try_from(word(&game, at)).map_err(|_| SavError::Truncated("counts"));
    // Behind the record of `0x2c` stands its number, and behind a unit's one word more, 0 in every file seen.
    let (unit_size, city_size) = if number == NUMBERED {
        (32, 88)
    } else {
        (26, 84)
    };
    let units = r.take(unit_size * count(0x2e)?)?;
    let cities = r.take(city_size * count(0x30)?)?;
    let numbered = |record: &[u8], end: usize, nth: u32| match record.get(end..end + 4) {
        Some(own) => u32::from_le_bytes([own[0], own[1], own[2], own[3]]),
        None => nth,
    };
    let leaders = match game[0x1a] {
        0 => 1,
        _ => game[0x23].count_ones() as usize,
    };
    let turns = r.take(63 + 4)?;
    let rows = r.take(48 * leaders)?;
    let past = r.take(1200 + 106 + 80)?;
    let scenario = word(&game, 8) & 0xc0 != 0;
    let parameters = r.take(if scenario { 100 } else { 0 })?;
    let fallen = r.take(0x152)?;
    let seats = r.take(if game[0x1a] == 0 { 0 } else { 0x494 })?;
    // What a game of several people looks like in `0x2c` nobody has seen here.
    if number == NUMBERED && game[0x1a] != 0 {
        return Err(SavError::UnknownVersion(number));
    }
    if r.data[r.at..].starts_with(b"EVNT") {
        return Err(SavError::OldEvents);
    }

    let mut new = vec![0; OFF_MENU];
    copy(&mut new, 0, MAGIC);
    new[MARK] = number as u8;
    copy(&mut new, 10, &MODERN.to_le_bytes());
    new.extend_from_slice(&game);
    new.resize(WARMING, 0);
    // The one map there is has the warming that the game has: two counters, then two words.
    new.extend_from_slice(&[game[0x26], 0, 0, 0, game[0x27], 0, 0, 0]);
    for at in [0x28, 0x2a] {
        new.extend_from_slice(&game[at..at + 2]);
        new.extend_from_slice(&[0; 6]);
    }
    new.extend_from_slice(&names);
    debug_assert_eq!(new.len(), OFF_CIV_PROPS);
    for old in &civs {
        new.extend(civ(old));
    }
    debug_assert_eq!(new.len(), OFF_TRANSPORTERS);
    // The leaders' own words, all zero in the original's classic games, and no transporter.
    new.resize(OFF_TRANSPORTERS + 172, 0);
    new.extend_from_slice(head);
    // The highest map is the first. Behind each map stands its seed once more.
    new.extend_from_slice(&[0, 0]);
    new.extend_from_slice(map);
    new.extend_from_slice(&head[8..10]);
    new.extend_from_slice(work);
    // A region's bits, one for each other region, are 32 bytes instead of 8; there are 256 regions.
    let start = new.len();
    for region in regions.as_chunks::<16>().0 {
        new.extend_from_slice(&region[..15]);
        new.extend_from_slice(&[0; 24]);
        new.push(region[15]);
    }
    new.resize(start + 256 * 40, 0);
    for (old, nth) in units.chunks_exact(unit_size).zip(1..) {
        new.extend(unit(old, numbered(old, 26, nth)));
    }
    for (old, nth) in cities.chunks_exact(city_size).zip(1..) {
        new.extend(city(old, numbered(old, 84, nth)));
    }
    new.extend_from_slice(turns);
    // Of a leader's row the original uses which names are the author's own (`0x462301`); its new end is a leader's own words.
    for old in rows.as_chunks::<48>().0 {
        new.extend_from_slice(old);
        new.extend_from_slice(&[0; 12]);
    }
    new.extend_from_slice(past);
    new.extend_from_slice(parameters);
    new.extend_from_slice(fallen);
    new.extend_from_slice(&[0, 0]);
    new.extend_from_slice(seats);
    Ok(Cow::Owned(new))
}

/// The rows that count: neither empty nor a remark.
fn row(line: &str) -> bool {
    let line = line.trim();
    !line.is_empty() && !line.starts_with(';')
}

/// Puts the standard's data rows `from..to` before the section's row `from`, or behind its last one.
fn add_rows(section: &mut Section, standard: &Section, from: usize, to: usize) {
    let rows = |s: &Section| -> Vec<usize> {
        let lines = s.raw_lines.iter().enumerate();
        lines.filter(|(_, l)| row(l)).map(|(i, _)| i).collect()
    };
    let have = rows(section);
    let at = match have.get(from) {
        Some(&line) => line,
        None => have.last().map_or(0, |line| line + 1),
    };
    let wanted = rows(standard);
    let wanted = wanted.get(from..to.min(wanted.len())).unwrap_or(&[]);
    let lines = wanted.iter().map(|&i| standard.raw_lines[i].clone());
    section.raw_lines.splice(at..at, lines);
}

/// The Rules of an old scenario, with what today's have besides taken from `standard`, Test of Time's own `Original/Rules.txt`:
/// the building "Transporter" and its order in their places, the missing last rows of `@COSMIC` and `@CIVILIZE`, and
/// every section that the old ones do not have. Nothing the scenario says itself is changed.
pub fn modern_rules(old: &Rules, standard: &Rules) -> Rules {
    let mut rules = old.clone();
    let rows = |name: &str| old.section(name).map_or(0, |s| s.rows.len());
    let mut add = |name: &str, from, to| {
        if let (Some(s), Some(standard)) = (rules.sections.get_mut(name), standard.section(name)) {
            add_rows(s, standard, from, to);
        }
    };
    if rows("IMPROVE") == 67 {
        add("IMPROVE", TRANSPORTER as usize, TRANSPORTER as usize + 1);
    }
    if rows("ORDERS") == 11 {
        add("ORDERS", 10, 11);
    }
    for name in ["COSMIC", "CIVILIZE"] {
        add(name, rows(name), usize::MAX);
    }
    // The original reads a hundred advances and no more (`0x412f9c`); two of the old files have one behind them.
    if let Some(advances) = rules.sections.get_mut("CIVILIZE") {
        let mut n = 0;
        advances.raw_lines.retain(|line| {
            n += usize::from(row(line));
            !row(line) || n <= 100
        });
    }
    for name in &standard.order {
        if old.section(name).is_none() {
            let section = standard.sections[name].clone();
            rules.sections.insert(name.clone(), section);
            rules.order.push(name.clone());
        }
    }
    // Through the text, so that rows and lines say the same.
    let city_lists = rules.city_lists.take();
    Rules {
        city_lists,
        ..parse_rules(&emit_rules(&rules))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file of number `number`: every byte of its blocks tells where it comes from, and the counts fit.
    fn old(number: u16) -> Vec<u8> {
        let compact = number == COMPACT;
        let mut d = b"CIVILIZE\0\x1a".to_vec();
        d.extend(number.to_le_bytes());
        let advances = if compact { 93 } else { 100 };
        let mut game = vec![0; 0x36];
        copy(&mut game, 8, &0x40i16.to_le_bytes());
        copy(&mut game, 0x26, &[3, 4, 5, 0, 6, 0]);
        copy(&mut game, 0x2e, &[1, 0, 1, 0]);
        game.extend(vec![7; advances]);
        game.extend(vec![8; advances]);
        game.extend(vec![9; 0x4c]);
        d.extend(game);
        d.extend(vec![10; NAMES]);
        let kinds = if compact { 54 } else { 62 };
        for c in 0..8 {
            d.extend([1, 0, 100 + c, 0, 0, 0]);
            d.extend(vec![11; 0x52]);
            d.extend(vec![12; if compact { 12 } else { 14 }]);
            d.extend(vec![13; 14]);
            d.extend(vec![14; advances]);
            for table in 15..18 {
                d.extend(vec![table; kinds]);
            }
            if compact {
                d.push(99);
            }
            for (table, size) in (18..).zip([128, 128, 64, 64, 64, 64, 64, 66]) {
                d.extend(vec![table; size]);
            }
            for goal in 0..64 {
                d.extend([goal, 0, 2, 0, 3, 4]);
            }
        }
        // A map of 4 x 2: four tiles, one square of work.
        for v in [4i16, 2, 4, 1, 77, 1, 1] {
            d.extend(v.to_le_bytes());
        }
        d.extend(vec![30; 28]);
        d.extend(vec![31; 24]);
        d.extend([32, 33]);
        for region in 0..64 {
            d.extend(vec![region; 15]);
            d.push(200);
        }
        d.extend([1, 0, 1, 0, 0, 0x20, 5, 2, 0, 0, 0, 0, 0, 0, 0, 11]);
        d.extend([0, 40, 3, 0, 1, 0, 0xff, 0xff, 0xfe, 0xff]);
        if number == NUMBERED {
            d.extend([70, 1, 0, 0, 0, 0]);
        }
        let mut city = vec![41; 84];
        copy(&mut city, 0, &[1, 0, 1, 0]);
        copy(&mut city, 32, b"Old Town\0\0\0\0\0\0\0\0");
        copy(&mut city, 52, &[2, 0, 0, 0, 0x7c, -39i8 as u8]);
        d.extend(city);
        if number == NUMBERED {
            d.extend([80, 1, 0, 0]);
        }
        d.extend(vec![50; 67]);
        d.extend(vec![51; 48]);
        d.extend(vec![52; 1386]);
        d.extend(vec![53; 100]);
        d.extend(vec![54; 0x152]);
        d
    }

    #[test]
    fn every_block_goes_to_its_place() {
        for number in [COMPACT, WIDE, NUMBERED] {
            let source = old(number);
            let new = modern_save(&source).unwrap();
            let at = |from: usize, n: usize| &new[from..from + n];
            assert_eq!(
                at(0, 12),
                [b"CIVILIZE\0", &[number as u8, 0x32, 0][..]].concat()
            );
            assert_eq!(old_number(&new), Some(number));
            assert!(at(12, 640).iter().all(|&b| b == 0));
            assert_eq!(at(656, 2), OPTIONS.to_le_bytes());
            let few = if number == COMPACT { [0, 0] } else { [7, 8] };
            assert_eq!((new[706 + 92], new[706 + 99]), (7, few[0]));
            assert_eq!((new[806 + 92], new[806 + 99]), (8, few[1]));
            assert_eq!(at(906, 0x4c), [9; 0x4c]);
            let warming = [
                0, 0, 3, 0, 0, 0, 4, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0,
            ];
            assert_eq!(at(982, 26), warming);
            assert_eq!(at(1008, NAMES), [10; NAMES]);

            let civ = &new[2944 + 3348..][..3348];
            assert_eq!(
                civ[..16],
                [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 101, 0, 0, 0, 11, 11]
            );
            assert_eq!(
                (civ[95], civ[96], civ[107], civ[110], civ[123], civ[124]),
                (11, 12, 12, 13, 13, 14)
            );
            // The byte behind the advances is the file's in 0x28 and none in 0x27.
            assert_eq!(civ[109], if number == COMPACT { 0 } else { 12 });
            for (k, from) in [224, 304, 384].into_iter().enumerate() {
                let kinds = if number == COMPACT { 54 } else { 62 };
                assert!(civ[from..from + kinds].iter().all(|&b| b == 15 + k as u8));
                assert!(civ[from + kinds..from + 80].iter().all(|&b| b == 0));
            }
            let mut from = 464;
            for (table, (old, size)) in (18..).zip([
                (128, 512),
                (128, 512),
                (64, 256),
                (64, 256),
                (64, 256),
                (64, 256),
                (64, 256),
            ]) {
                assert!(civ[from..from + old].iter().all(|&b| b == table), "{table}");
                assert!(
                    civ[from + old..from + size].iter().all(|&b| b == 0),
                    "{table}"
                );
                from += size;
            }
            assert_eq!((from, &civ[from..from + 66]), (2768, &[25; 66][..]));
            assert_eq!(civ[2834 + 8 * 63..], [63, 0, 2, 0, 0, 0, 3, 4, 0, 0]);

            let map = 29728;
            assert!(at(map, 172).iter().all(|&b| b == 0));
            let map = map + 172;
            assert_eq!(
                at(map, 16),
                [4, 0, 2, 0, 4, 0, 1, 0, 77, 0, 1, 0, 1, 0, 0, 0]
            );
            assert_eq!(
                (new[map + 16], new[map + 16 + 28], at(map + 68, 4)),
                (30, 31, &[77, 0, 32, 33][..])
            );
            let regions = map + 72;
            assert_eq!(at(regions + 80, 15), [2; 15]);
            assert_eq!(
                (at(regions + 95, 24), new[regions + 119]),
                (&[0; 24][..], 200)
            );
            assert!(at(regions + 64 * 40, 192 * 40).iter().all(|&b| b == 0));

            let units = regions + 10240;
            let own = if number == NUMBERED {
                [70, 80, 1]
            } else {
                [1, 1, 0]
            };
            let unit = [
                1, 0, 1, 0, 0, 0, 0, 0x20, 5, 2, 0, 0, 0, 0, 0, 0, 0, 12, 0, 40, 3, 0, 1, 0, 0, 0,
                0xff, 0xff, 0xfe, 0xff, own[0], own[2], 0, 0, 2, 0, 2, 0, 0, 0,
            ];
            assert_eq!(at(units, 40), unit);
            let city = units + 40;
            assert_eq!(at(city, 8), [1, 0, 1, 0, 0, 0, 41, 41]);
            assert_eq!(at(city + 34, 9), b"Old Town\0");
            // Buildings 34 to 38 of the old list are 34 and 36 to 39; a wonder is one further.
            assert_eq!(at(city + 54, 6), [2, 0, 0, 0, 0xf4, -40i8 as u8]);
            assert_eq!(at(city + 85, 7), [41, own[1], own[2], 0, 0, 0, 0]);
            let rest = city + 92;
            assert_eq!(
                (new[rest + 66], at(rest + 114, 14)),
                (50, &[51, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 52][..])
            );
            let rest = rest + 127 + 1386;
            assert_eq!(
                (new[rest - 1], new[rest], new[rest + 99], new[rest + 100]),
                (52, 53, 53, 54)
            );
            assert_eq!(
                (at(rest + 437, 3), new.len()),
                (&[54, 0, 0][..], rest + 440)
            );
            assert_eq!(
                crate::parse_sav(&source).unwrap().cities[0].name(),
                "Old Town"
            );
        }
    }

    #[test]
    fn what_is_not_whole_is_refused() {
        let good = old(WIDE);
        for n in [11, 12, 400, 14000, good.len() - 1] {
            assert!(modern_save(&good[..n]).is_err() || n == 11, "{n}");
        }
        let mut events = good.clone();
        events.extend(b"EVNT");
        assert_eq!(modern_save(&events), Err(SavError::OldEvents));
        let mut flat = good.clone();
        let map = 12 + GAME + NAMES + 8 * CIV;
        flat[map + 4] = 5;
        assert_eq!(modern_save(&flat), Err(SavError::NoMap));
        flat[map] = 0;
        assert_eq!(modern_save(&flat), Err(SavError::NoMap));
        // Other numbers are not this module's.
        for number in [0x26u8, 0x2b, 0x30, 0x32, 0x33] {
            let mut other = good.clone();
            other[10] = number;
            assert_eq!(old_number(&other), None);
            assert_eq!(modern_save(&other).unwrap(), other);
        }
        assert_eq!(old_number(b"SOMETHING ELSE"), None);
        // A unit or city that is gone stays so, and a game of several people is refused where nobody knows its form.
        let mut numbered = old(NUMBERED);
        let units = map + 14 + 13 * 4 + 2 + 1024;
        assert_eq!(numbered[units + 26..][..2], [70, 1]);
        numbered[units + 26..][..4].fill(0);
        numbered[units + 32 + 84..][..4].fill(0);
        let new = modern_save(&numbered).unwrap();
        let at = 29728 + 172 + 72 + 10240;
        assert_eq!(new[at + 30..][..4], [0; 4]);
        assert_eq!(new[at + 40 + 86..][..4], [0; 4]);
        numbered[12 + 0x1a] = 3;
        numbered[12 + 0x23] = 1;
        numbered.extend(vec![0; 0x494]);
        assert_eq!(modern_save(&numbered), Err(SavError::UnknownVersion(0x2c)));
    }

    #[test]
    fn orders_and_production_keep_their_meaning() {
        let old_orders = [0, 1, 10, 11, 12, 16, 26, 27, 28, 255];
        assert_eq!(
            old_orders.map(orders),
            [0, 1, 10, 12, 12, 16, 26, 28, 28, 255]
        );
        let made = |m: i8| {
            let mut c = [0; 84];
            c[57] = m as u8;
            city(&c, 1)[59] as i8
        };
        assert_eq!(
            [61, 0, -1, -34, -35, -66].map(made),
            [61, 0, -1, -34, -36, -67]
        );
    }

    #[test]
    fn old_rules_get_what_is_missing_and_keep_the_rest() {
        let list = |name: &str, n: usize, word: &str| {
            let rows: String = (0..n).map(|i| format!("{word} {i}, 1 ; r{i}\n")).collect();
            format!("; about {name}\n@{name}\n{rows}\n")
        };
        let standard = [
            ("IMPROVE", 68),
            ("ORDERS", 12),
            ("COSMIC", 32),
            ("CIVILIZE", 100),
            ("RIVERS", 4),
        ];
        let standard: String = standard.iter().map(|&(n, k)| list(n, k, "New")).collect();
        let standard = parse_rules(&standard);
        let text: String = [
            ("IMPROVE", 67),
            ("ORDERS", 11),
            ("COSMIC", 22),
            ("CIVILIZE", 93),
            ("UNITS", 54),
        ]
        .iter()
        .map(|&(n, k)| list(n, k, "Old"))
        .collect();
        let mut old = parse_rules(&text);
        old.city_lists = Some("towns".into());
        let new = modern_rules(&old, &standard);
        let row = |s: &str, i: usize| new.section(s).unwrap().rows[i][0].as_str();
        let count = |s: &str| new.section(s).unwrap().rows.len();
        assert_eq!(
            ["IMPROVE", "ORDERS", "COSMIC", "CIVILIZE", "UNITS", "RIVERS"].map(count),
            [68, 12, 32, 100, 54, 4]
        );
        assert_eq!(
            [34, 35, 36, 67].map(|i| row("IMPROVE", i)),
            ["Old 34", "New 35", "Old 35", "Old 66"]
        );
        assert_eq!(
            [9, 10, 11].map(|i| row("ORDERS", i)),
            ["Old 9", "New 10", "Old 10"]
        );
        assert_eq!(
            [21, 22, 31].map(|i| row("COSMIC", i)),
            ["Old 21", "New 22", "New 31"]
        );
        assert_eq!(
            [92, 93, 99].map(|i| row("CIVILIZE", i)),
            ["Old 92", "New 93", "New 99"]
        );
        assert_eq!(new.city_lists.as_deref(), Some("towns"));
        // A hundred advances are read, whatever stands behind them.
        let many = parse_rules(&list("CIVILIZE", 101, "Old"));
        let many = modern_rules(&many, &standard);
        let rows = &many.section("CIVILIZE").unwrap().rows;
        assert_eq!((rows.len(), rows[99][0].as_str()), (100, "Old 99"));
        // Today's own, and what is completed already, stay as they are.
        assert_eq!(modern_rules(&new, &standard), new);
        assert_eq!(modern_rules(&standard, &standard), standard);
    }
}
