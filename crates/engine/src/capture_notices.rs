//! The third part of the capture dispatcher `0x53c765(city, captor, mode)` (#566), from `0x53dee9`
//! to `0x53e6db`: the announcements. It writes nothing; it is checked from the unpatched `civ2.bak`
//! (`tools/capture_notices_check.py`, 2,000 native contexts entering the routine at `0x53dee9` with a
//! fabricated frame, evidence §Capture notices) as the ordered list of the callees it reaches, none
//! of which is ported (text, pictures, dialogs and the network messages):
//!
//! * When the captor or the victim is human and no battle is on, the capture is announced (captor's
//!   name, the loot), the map is centred and a box shown for the human on screen, and each human
//!   that is not on the screen gets the network messages (`0x93`, `0x94`, `0x7b`, `0x7c`, `0x1b`) in a
//!   network game. Nothing else follows.
//! * Otherwise, with no battle, every living human civ other than the barbarians is told, by its
//!   treaty words `0x5f68c8 + 3348 * a + 4 * b` (bit `0x8` is the alliance, `0x80` the embassy; bits
//!   `0x800` and `0x100000` are read as the original reads them), in this order: the civ is allied
//!   with the captor, or the captor holds `0x100000` towards it and `0x800` towards the victim (message
//!   `0x1c`, the captor's and the victim's names); the same with the victim (`0x1d`); or the civ has an
//!   embassy with the captor or the victim, or owns wonder 24 or 9 (the wonder tests `0x444a61`)
//!   (`0x1e`). The civ on the screen gets a box, another a network message in a network game; the
//!   screen's civ also gets its map centred first, another the message `0x7c`.
//!
/// What this part reads.
#[derive(Debug, Clone)]
pub struct NoticeInputs {
    pub city: i32,
    pub captor: usize,
    pub victim: usize,
    pub x: i32,
    pub y: i32,
    pub humans: u8,
    pub alive: u8,
    pub current: i32,
    pub net: u8,
    pub battle: bool,
    /// The treaty words `0x5f68c8 + 3348 * a + 4 * b`, as `treaty[a][b]`.
    pub treaty: [[u32; 8]; 8],
    /// The wonder tests `0x444a61(civ, 0x18)` and `0x444a61(civ, 9)`.
    pub wonder_18: [bool; 8],
    pub wonder_9: [bool; 8],
}

/// The callees reached, in order (`ui:ADDR`, `msg:`, `net:`).
pub fn capture_notices(i: &NoticeInputs) -> Vec<String> {
    let (k, v) = (i.captor, i.victim);
    let human = |civ: usize| i.humans & (1u8 << civ) != 0;
    let mut calls: Vec<String> = Vec::new();
    let ui = |calls: &mut Vec<String>, a: &str| calls.push(format!("ui:{a}"));
    let net3 = i.net >= 3;
    if (human(k) || human(v)) && !i.battle {
        for a in ["47a074", "40cef0", "41b080"] {
            ui(&mut calls, a);
        }
        if i.current == k as i32 || i.current == v as i32 {
            for a in ["40d7e7", "467d19", "4c558f"] {
                ui(&mut calls, a);
            }
        }
        for civ in [v, k] {
            if human(civ) && net3 && i.current != civ as i32 {
                calls.push(format!("msg:93:{}:0:0", i.city));
                calls.push("msg:94:0:0:0".to_string());
                calls.push(format!("msg:7b:{}:{}:{k}", i.x, i.y));
                calls.push(format!("msg:7c:{}:{}:0", i.x, i.y));
                calls.push(format!("net:1b:4:1:{k}:{}", i.city));
            }
        }
        return calls;
    }
    if i.battle {
        return calls;
    }
    let t = |a: usize, b: usize| i.treaty[a][b];
    for civ in 1..8usize {
        if i.alive & (1u8 << civ) == 0 || !human(civ) {
            continue;
        }
        if i.current == civ as i32 {
            ui(&mut calls, "467d19");
        } else if net3 {
            calls.push(format!("msg:7c:{}:{}:0", i.x, i.y));
        }
        // 1. The civ is at war with the captor, or allied with it while the captor is allied with the victim.
        let first = t(civ, k) & 0x8 != 0 || (t(k, civ) & 0x100000 != 0 && t(k, v) & 0x800 != 0);
        // 2. Likewise with the victim.
        let second = t(civ, v) & 0x8 != 0 || (t(v, civ) & 0x100000 != 0 && t(v, k) & 0x800 != 0);
        let third =
            t(civ, k) & 0x80 != 0 || i.wonder_18[civ] || i.wonder_9[civ] || t(civ, v) & 0x80 != 0;
        let (code, extra) = if first {
            ("1c", 5)
        } else if second {
            ("1d", 4)
        } else if third {
            ("1e", 4)
        } else {
            continue;
        };
        ui(&mut calls, "47a074");
        ui(&mut calls, "40cef0");
        ui(
            &mut calls,
            if first {
                "40cfc0"
            } else if second {
                "47a074"
            } else {
                "40cfc0"
            },
        );
        ui(&mut calls, "40cef0");
        if i.current == civ as i32 {
            ui(&mut calls, "4c558f");
        } else if net3 {
            calls.push(format!("net:{code}:{extra}:1:{k}:{}", i.city));
        }
    }
    calls
}

#[cfg(test)]
mod tests {
    use super::*;

    const VECTORS: &str = include_str!("../../../docs/evidence/capture-notices-vectors.txt");

    /// The case generator of `tools/capture_notices_check.py` (`Lcg`, `random_case`), draw for draw.
    struct Lcg(u32);

    impl Lcg {
        fn below(&mut self, n: u32) -> u32 {
            self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
            (self.0 >> 16) % n
        }
    }

    fn word(g: &mut Lcg) -> u32 {
        let mut w = 0;
        for b in [0x8u32, 0x80, 0x800, 0x100000, 0x2000, 0x1, 0x10] {
            if g.below(3) == 0 {
                w |= b;
            }
        }
        w
    }

    fn case(seed: u32) -> NoticeInputs {
        let mut g = Lcg(seed);
        let victim = 1 + g.below(7) as usize;
        let mut captor = g.below(8) as usize;
        if captor == victim {
            captor = (captor + 1) % 8;
        }
        let city = if g.below(8) != 0 {
            g.below(8) as i32
        } else {
            -1
        };
        let x = g.below(10) as i32;
        let y = g.below(8) as i32;
        let _loot = g.below(4);
        let humans = match g.below(4) {
            0 => 1u8 << g.below(8),
            1 => g.below(256) as u8,
            _ => {
                let a = g.below(256);
                (a & g.below(256)) as u8
            }
        };
        let a = g.below(256);
        let alive = (a | g.below(256)) as u8;
        let current = g.below(8) as i32;
        let net = [0u8, 0, 3, 4][g.below(4) as usize];
        let battle = g.below(10) == 0;
        let mut treaty = [[0u32; 8]; 8];
        for row in &mut treaty {
            for w in row.iter_mut() {
                *w = word(&mut g);
            }
        }
        let mut wonder_18 = [false; 8];
        for w in &mut wonder_18 {
            *w = g.below(4) == 0;
        }
        let mut wonder_9 = [false; 8];
        for w in &mut wonder_9 {
            *w = g.below(4) == 0;
        }
        NoticeInputs {
            city,
            captor,
            victim,
            x,
            y,
            humans,
            alive,
            current,
            net,
            battle,
            treaty,
            wonder_18,
            wonder_9,
        }
    }

    /// `tools/capture_notices_check.py`: the third part on 2,000 seeded contexts, every callee compared.
    #[test]
    fn native_capture_notice_vectors() {
        let (mut n, mut humans_notice, mut allies, mut network) = (0, 0, 0, 0);
        for l in VECTORS.lines().filter(|l| !l.starts_with('#')) {
            let (input, output) = l.split_once(" -> ").unwrap();
            let seed: u32 = input.parse().unwrap();
            let i = case(seed);
            let calls = capture_notices(&i);
            let got = if calls.is_empty() {
                "-".to_string()
            } else {
                calls.join(",")
            };
            assert_eq!(got, output, "{l}");
            n += 1;
            humans_notice += usize::from(calls.iter().any(|c| c == "ui:41b080"));
            allies += usize::from(calls.iter().any(|c| c == "ui:40cfc0"));
            network += usize::from(calls.iter().any(|c| c.starts_with("net:1")));
        }
        assert_eq!(n, 2000);
        assert!(humans_notice > 500 && allies > 200 && network > 100);
    }
}
