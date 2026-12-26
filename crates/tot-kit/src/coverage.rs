//! What a save holds beyond the first map, and the sections ToTPP appends to
//! its `0x33` files (#864; evidence §Warring States: cities on the second map).
//!
//! Nothing here is decoded further than its frame. Callers use it to say by
//! name what they leave out instead of reporting zero.

use crate::sav::SaveFile;

/// From the end of the city table to the end of the classic `0x32` tail with
/// one human leader: 1453 B, the leader's 60 B, the scenario's 100 B and
/// 340 B more. Classic saves have their `EVNT` block there (Midgard); ToTPP's
/// section list starts there.
const CLASSIC_TAIL: usize = 1453 + 60 + 100 + 340;

/// The live records standing on one map of the file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MapRecords {
    /// Units with an id; dead slots carry fill in their map byte.
    pub units: usize,
    pub cities: usize,
    /// Cities whose tile on this map carries the city bit.
    pub cities_on_city_tiles: usize,
    /// Cities whose tile belongs to the city's owner.
    pub cities_on_own_tiles: usize,
}

/// One section of ToTPP's list: `u32` length, four capitals, the bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TotppSection {
    pub name: String,
    pub len: usize,
}

impl SaveFile {
    /// Live units and cities per map, in map order. A live record that names
    /// a map the file does not have is counted nowhere.
    pub fn records_by_map(&self) -> Vec<MapRecords> {
        let mut out = vec![MapRecords::default(); self.maps.len()];
        for u in self.units.iter().filter(|u| u.id() != 0) {
            if let Some(map) = out.get_mut(usize::from(u.map_id())) {
                map.units += 1;
            }
        }
        for c in self.cities.iter().filter(|c| c.city_id() != 0) {
            let m = usize::from(c.map_id());
            let Some(map) = out.get_mut(m) else { continue };
            map.cities += 1;
            let (x, y) = (usize::from(c.x()), usize::from(c.y()));
            let (w, h) = (self.map_header.stored_w(), self.map_header.stored_h());
            if x / 2 >= w || y >= h {
                continue;
            }
            let t = y * w + x / 2;
            map.cities_on_city_tiles += usize::from(self.maps[m].has_city(t));
            map.cities_on_own_tiles +=
                usize::from(self.maps[m].owner(t).map(u16::from) == Some(c.owner() & 15));
        }
        out
    }

    /// ToTPP's section list of a `0x33` file, whose bytes are `data`. `None`
    /// when the bytes after the cities do not frame as one.
    pub fn totpp_sections(&self, data: &[u8]) -> Option<Vec<TotppSection>> {
        if self.version != 0x33 {
            return None;
        }
        let start = self.city_offset + 92 * self.cities.len() + CLASSIC_TAIL;
        sections(data.get(start..)?)
    }
}

/// `u32` count, then that many sections; after them the file ends or the
/// classic `EVNT` block follows.
fn sections(data: &[u8]) -> Option<Vec<TotppSection>> {
    let word = |at: usize| {
        let bytes = data.get(at..at.checked_add(4)?)?;
        usize::try_from(u32::from_le_bytes(bytes.try_into().ok()?)).ok()
    };
    let count = word(0)?;
    let mut at = 4usize;
    let mut out = Vec::new();
    for _ in 0..count {
        let len = word(at)?;
        let name = data.get(at + 4..at + 8)?;
        if !name.iter().all(u8::is_ascii_uppercase) {
            return None;
        }
        at = (at + 8).checked_add(len).filter(|&end| end <= data.len())?;
        out.push(TotppSection {
            name: crate::latin1(name),
            len,
        });
    }
    let rest = &data[at..];
    (rest.is_empty() || rest.starts_with(b"EVNT")).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(count: u32, parts: &[(&[u8; 4], &[u8])], rest: &[u8]) -> Vec<u8> {
        let mut out = count.to_le_bytes().to_vec();
        for (name, bytes) in parts {
            out.extend((bytes.len() as u32).to_le_bytes());
            out.extend(*name);
            out.extend(*bytes);
        }
        out.extend(rest);
        out
    }

    #[test]
    fn boot_maps_a_section_list_frames_exactly_or_not_at_all() {
        let parts: &[(&[u8; 4], &[u8])] = &[(b"UNIT", &[1, 2, 3]), (b"LUAE", b"return {}")];
        let named = |data: &[u8]| {
            sections(data).map(|s| s.into_iter().map(|s| (s.name, s.len)).collect::<Vec<_>>())
        };
        let both = Some(vec![("UNIT".to_string(), 3), ("LUAE".to_string(), 9)]);
        assert_eq!(named(&list(2, parts, b"")), both);
        assert_eq!(named(&list(2, parts, b"EVNT\0\0\0\0")), both);
        assert_eq!(named(&list(0, &[], b"")), Some(vec![]));
        assert_eq!(named(&list(1, parts, b"")), None, "a section too many");
        assert_eq!(named(&list(3, parts, b"")), None, "a section too few");
        assert_eq!(named(&list(2, parts, b"XYZW")), None, "bytes left over");
        assert_eq!(named(&list(1, &[(b"unit", &[])], b"")), None, "no name");
        let mut long = list(1, &[(b"UNIT", &[1])], b"");
        long[4..8].fill(0xFF);
        assert_eq!(named(&long), None, "longer than the file");
        let one_short = list(2, parts, b"");
        assert_eq!(named(&one_short[..one_short.len() - 1]), None, "cut off");
        assert_eq!(named(&[1, 0]), None, "no count");
    }
}
