//! The nuclear detonation `0x540a13(attacker, x, y, missile)` with its tile effects `0x570b62`
//! (`tools/nuclear_check.py`: 2,000 native contexts on a wrapping 20 x 20 map, evidence
//! §Nuclear detonation).
//!
//! 1. **The missile's check** (only for a missile attack, `missile` set): the first city, in slot
//!    order, of another civ than the attacker's, on the current map, with the Defense improvement
//!    (SDI, id `0x11`) within 3 tiles (`0x566c40`, [`WorldState::air_distance`]) of the target turns
//!    the missile back: nothing changes and the blast returns 0.
//! 2. **The blast** (`0x540633` is the animation): on the nine tiles around the target (the eight
//!    neighbours in the table order of `0x5d1600`/`0x5d1610`, then the target), the stack's head
//!    decides: when its owner is not the attacker, the owner's treaty word toward the attacker
//!    gets `0x110`, the attacker's toward the owner `0x20000`, and the owner's attitude towards the
//!    attacker goes to 100 (`0x447160`); then **the whole stack dies**, the attacker's own units
//!    too (`0x56ad46`).
//! 3. **The tile effects** `0x570b62`, tile after tile in the same order: a city loses half its
//!    size (the signed byte minus its half) and nothing else happens to its tile; a land tile loses
//!    a fortress (`& 0x42 == 0x40`), then `rand() & 1` clears the railroad (`0x20`); when mine (8)
//!    and irrigation (4) are both there (farmland) one draw clears the mine, else one draw clears
//!    the mine and one the irrigation; the road (`0x10`) always stays; all seven civs remember the
//!    tile and it gets fallout (`0x80`, unless a polluted tile that is not `0x02` already has it)
//!    and the global fallout counter `0x607662` grows. The ocean is skipped whole, and land the
//!    rules close to all units (the per-map landing table `0x66f8c6`, asked at `0x570e21`) gets no
//!    fallout (`tools/nuclear_impassable_check.py`: 1,000 native contexts, #800).
//!
//! Not ported: the notices (`0x4f0910`, `0x4a9a60`, `0x45711a`), the animation, the tile redraws,
//! and the per-type unit counts. The blast's fallout goes to [`WorldState::warming`]
//! and is reported in [`Blast::fallout`].
use crate::diplomat::{Answers, Detail, Outcome, PLANT_NUCLEAR};
use crate::pollution::impassable_land;
use crate::WorldState;
use tot_kit::Rules;

/// The improvement that turns a missile back (`0x43002e(city, 0x11)`: SDI Defense).
pub const SDI_DEFENSE: usize = 0x11;
/// How far from the target an SDI city reaches (`0x540bc8`).
const SDI_RANGE: i32 = 3;
/// Treaty bits the blast adds: the victim's toward the attacker, and the attacker's.
const VICTIM_BITS: u32 = 0x110;
const ATTACKER_BITS: u32 = 0x2_0000;

/// The government byte for which Plant Nuclear makes no enemies (`0x4a7400`).
const NO_REPRISAL_GOVERNMENT: u8 = 4;
/// The war word `0x4545d2(thief, civ, 0x2000)` sets.
const WAR: u32 = 0x2000;

/// What a detonation did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Blast {
    /// The city whose SDI turned a missile back; the blast did nothing.
    pub intercepted_by: Option<usize>,
    /// A script of the scenario would not have it; the blast did nothing.
    pub refused: bool,
    /// The units that died, in the order of their tiles and stacks.
    pub killed: Vec<crate::Unit>,
    /// Cities that lost half their size.
    pub cities_hit: Vec<usize>,
    /// How many tiles got fallout (the counter `0x607662` grew by this much).
    pub fallout: u16,
}

impl WorldState {
    /// The SDI city that turns a missile aimed at `(x, y)` back, if any (`0x540ae9..0x540bd1`).
    pub fn nuclear_interceptor(&self, attacker: u8, x: u16, y: u16) -> Option<usize> {
        self.cities.iter().position(|c| {
            c.city_id != 0
                && c.map_id == 0
                && (c.owner as u8) != attacker
                && c.buildings[SDI_DEFENSE / 8] & (1 << (SDI_DEFENSE % 8)) != 0
                && self.air_distance((c.x, c.y), (x, y)) <= SDI_RANGE
        })
    }

    /// The handler `0x4a7247` of Plant Nuclear Device (a Spy's mission, human only: its menu item
    /// needs the nuclear advances and the Manhattan Project), with the CRT `rand()` supplied.
    ///
    /// The yes/no box (`answers.nuke`) comes first; then the escape pre-check `0x4a4bda`
    /// ([`WorldState::spy_escape`] with mode -1) three times, a fourth when the city holds the
    /// Palace, and any of them that catches the thief ends the mission. The blast is at the
    /// city's tile as the thief's civ (not a missile). Unless the thief civ's government byte is
    /// 4, one draw `rand() % n` (n = 2, 4 for a veteran) of 0 sets every other civ's attitude
    /// towards the thief to 100 and makes the thief's civ war on it.
    pub(crate) fn plant_nuclear(
        &mut self,
        rules: &Rules,
        unit: usize,
        city: usize,
        answers: Answers,
        rand: &mut dyn FnMut() -> u32,
    ) -> Result<Outcome, &'static str> {
        let civ = self.units[unit].owner;
        let owner = (self.cities[city].owner & 0x0f) as u8;
        let done = |detail: Detail, used_up: bool| Outcome {
            mission: PLANT_NUCLEAR,
            used_up,
            owner_told: false,
            detail,
            incident: None,
        };
        if !answers.nuke {
            return Ok(done(Detail::Declined, false));
        }
        let palace = self.cities[city].buildings[crate::founding::PALACE / 8]
            & (1 << (crate::founding::PALACE % 8))
            != 0;
        for _ in 0..3 + usize::from(palace) {
            if self.spy_escape(rules, unit, -1, owner, rand).lost {
                return Ok(done(Detail::Caught, true));
            }
        }
        let (x, y) = (self.cities[city].x, self.cities[city].y);
        if !self.scripts_allow(crate::scripts::Hook::UseNuclearWeapon { unit, at: (x, y) }) {
            // The mission ends as if the box had been declined (*static*, `0x100123d1`).
            return Ok(done(Detail::Declined, false));
        }
        let blast = self.detonate(rules, civ, x, y, false);
        let mut war = false;
        if self.governments[usize::from(civ & 7)] != NO_REPRISAL_GOVERNMENT {
            let n = if self.units[unit].veteran { 4 } else { 2 };
            if rand().is_multiple_of(n) {
                war = true;
                for other in (1..8u8).filter(|&c| c != civ) {
                    self.ai_state.attitudes[usize::from(other)][usize::from(civ & 7)] = 100;
                    self.treaty_set(civ, other, WAR);
                }
            }
        }
        Ok(done(
            Detail::Planted {
                killed: blast.killed.len() as u16,
                cities: blast.cities_hit.len() as u16,
                war,
            },
            self.units[unit].id == 0,
        ))
    }

    /// The nine tiles of a blast in the original's order, those on the map.
    fn blast_tiles(&self, x: u16, y: u16) -> Vec<(u16, u16)> {
        crate::movement::NEIGHBOURS
            .iter()
            .chain(&[(0, 0)])
            .filter_map(|&(dx, dy)| self.offset_tile(x, y, dx, dy))
            .collect()
    }

    /// `0x540a13`: detonate at `(x, y)`; `missile` is the last argument (a missile's attack).
    /// The tile effects are [`WorldState::blast_tiles_around`]'s, shared with the meltdown.
    pub fn detonate(
        &mut self,
        rules: &Rules,
        attacker: u8,
        x: u16,
        y: u16,
        missile: bool,
    ) -> Blast {
        let mut out = Blast::default();
        if missile {
            if let Some(city) = self.nuclear_interceptor(attacker, x, y) {
                out.intercepted_by = Some(city);
                return out;
            }
        }
        let tiles = self.blast_tiles(x, y);
        for &(tx, ty) in &tiles {
            let stack = self.tile_stack(tx, ty);
            let Some(&head) = stack.first() else { continue };
            let owner = self.units[head].owner;
            if owner != attacker {
                self.diplomacy[usize::from(owner & 7)][usize::from(attacker & 7)] |= VICTIM_BITS;
                self.diplomacy[usize::from(attacker & 7)][usize::from(owner & 7)] |= ATTACKER_BITS;
                // 0x447160(owner, attacker, 100): the attitude is clamped to 0..=100.
                self.ai_state.attitudes[usize::from(owner & 7)][usize::from(attacker & 7)] = 100;
            }
            out.killed.extend(self.kill_units(&stack));
        }
        (out.cities_hit, out.fallout) = self.blast_tiles_around(x, y, impassable_land(rules, y));
        self.count_pollution(out.fallout, y);
        out
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::combat::CrtRand;

    pub(super) fn num(text: &str) -> i64 {
        text.strip_prefix("0x").map_or_else(
            || text.parse().unwrap(),
            |h| i64::from_str_radix(h, 16).unwrap(),
        )
    }

    pub(super) fn list(field: &str) -> Vec<&str> {
        if field == "-" {
            Vec::new()
        } else {
            field.split('+').collect()
        }
    }

    pub(super) fn nums(text: &str) -> Vec<i64> {
        text.split(',').map(num).collect()
    }

    fn index(x: u16, y: u16) -> usize {
        usize::from(y) * 10 + usize::from(x) / 2
    }

    /// The engine world of one native context (inputs: fields 0..=11 of a vector line).
    pub(super) fn world(base: &WorldState, f: &[&str]) -> WorldState {
        let n = 200;
        let head = nums(f[0]);
        let mut improvements = vec![0u8; n];
        let mut terrain = vec![10u8; n];
        let mut owner = vec![15u8; n];
        let mut w = base.clone();
        for t in list(f[9]) {
            let (at, flag) = t.split_once(':').unwrap();
            let p = nums(at);
            improvements[index(p[0] as u16, p[1] as u16)] |= num(flag) as u8;
        }
        let (x, y) = (head[1] as u16, head[2] as i32);
        let table = [
            (1, -1),
            (2, 0),
            (1, 1),
            (0, 2),
            (-1, 1),
            (-2, 0),
            (-1, -1),
            (0, -2),
            (0, 0),
        ];
        let ids = nums(&f[10].replace('+', ","));
        let mut k = 0;
        for (dx, dy) in table {
            let ty = y + dy;
            if (0..20).contains(&ty) {
                let tx = (i32::from(x) + dx).rem_euclid(20) as u16;
                terrain[index(tx, ty as u16)] = ids[k] as u8;
                k += 1;
            }
        }
        let cities: Vec<Vec<i64>> = list(f[3]).iter().map(|c| nums(c)).collect();
        for c in &cities {
            improvements[index(c[0] as u16, c[1] as u16)] |= 2;
            owner[index(c[0] as u16, c[1] as u16)] = c[2] as u8;
        }
        // The probe's target tile has no owner nibble (15), cities or not.
        owner[index(head[1] as u16, head[2] as u16)] = 15;
        let units: Vec<Vec<i64>> = list(f[4]).iter().map(|c| nums(c)).collect();
        for u in &units {
            let i = index(u[1] as u16, u[2] as u16);
            improvements[i] |= 1;
            owner[i] = u[4] as u8;
        }
        let memory: Vec<u8> = list(f[8]).iter().map(|v| num(v) as u8).collect();
        let known: [Vec<u8>; 7] = std::array::from_fn(|c| vec![memory[c + 1]; n]);
        w.map = crate::MapState {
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
            road: improvements.iter().map(|b| b & 0x10 != 0).collect(),
            rail: improvements.iter().map(|b| b & 0x20 != 0).collect(),
            improvements,
            visible: vec![0; n],
            known_improvements: known,
            owner,
            resource_seed: 0,
            huts_enabled: false,
            other_seeds: Vec::new(),
        };
        (w.human_mask, w.game_flags) = (num(f[2]) as u8, 0x10);
        w.diplomacy = [[0; 8]; 8];
        for t in list(f[5]) {
            let (pair, word) = t.split_once(':').unwrap();
            let (a, b) = pair.split_once('>').unwrap();
            w.diplomacy[a.parse::<usize>().unwrap()][b.parse::<usize>().unwrap()] =
                num(word) as u32;
        }
        w.ai_state.attitudes = [[0; 8]; 8];
        for (k, v) in list(f[6]).iter().enumerate() {
            w.ai_state.attitudes[1 + k / 3][1 + k % 3] = num(v) as u8;
        }
        let template = w.cities[0].clone();
        w.cities.clear();
        w.wonders.iter_mut().for_each(|c| *c = -1);
        let mut dead = template.clone();
        dead.city_id = 0;
        w.cities.push(dead);
        for (i, c) in cities.iter().enumerate() {
            let mut city = template.clone();
            (city.x, city.y, city.owner, city.map_id, city.city_id) =
                (c[0] as u16, c[1] as u16, c[2] as u16, 0, 901 + i as u32);
            city.size = c[3] as u16;
            city.buildings = [0; 5];
            if c[4] != 0 {
                city.buildings[SDI_DEFENSE / 8] |= 1 << (SDI_DEFENSE % 8);
            }
            w.cities.push(city);
        }
        let mut unit = w.units[0].clone();
        unit.id = 0;
        w.units = vec![unit; 16].into();
        let stacks: Vec<(Vec<i64>, Vec<usize>)> = list(f[11])
            .iter()
            .map(|s| {
                let (at, order) = s.split_once(':').unwrap();
                (
                    nums(at),
                    order.split('/').map(|v| v.parse().unwrap()).collect(),
                )
            })
            .collect();
        for u in &units {
            let slot = u[0] as usize;
            let t = &mut w.units[slot];
            (t.type_id, t.owner, t.id) = (u[3] as u8, u[4] as u8, 100 + slot as u32);
            (t.x, t.y, t.orders, t.goto, t.carrier) = (u[1] as u16, u[2] as u16, 0xFF, None, None);
            let order = &stacks
                .iter()
                .find(|(at, _)| at[0] == u[1] && at[1] == u[2])
                .unwrap()
                .1;
            t.stack_pos = order.iter().position(|&s| s == slot).unwrap() as u16;
        }
        w.combat_rng = CrtRand::new(num(f[1]) as u32);
        w
    }

    /// The probe's 2,000 contexts: the missile's SDI check, the blast and the tile effects, with
    /// the CRT's next draw proving the count of coin flips.
    #[test]
    fn native_nuclear_vectors() {
        let lines = include_str!("../../../docs/evidence/nuclear-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
            .map(|l| (0, l));
        let (blasted, turned, killed, fallout) = replay(lines);
        assert!(blasted > 1000 && turned > 100 && killed > 1000 && fallout > 800);
    }

    /// Rules whose terrains in `closed` (bit `t`: terrain `t`) are impassable.
    pub(crate) fn rules_closing(closed: u16) -> Rules {
        let rows: String = (0..11)
            .map(|t| {
                let shut = if closed >> t & 1 != 0 { "yes" } else { "no" };
                format!("T{t}, 1, 2, 0, 1, 1, yes, 1, 0, no, 1, 0, no, 0, 0, {shut}\n")
            })
            .collect();
        tot_kit::parse_rules(&format!("@TERRAIN\n{rows}"))
    }

    fn battle_missile_cases() -> impl Iterator<Item = &'static str> {
        include_str!("../../../docs/evidence/battle-missile-vectors.txt")
            .lines()
            .filter(|line| !line.starts_with('#') && !line.is_empty())
    }

    fn battle_missile_input(base: &WorldState, input: &[&str]) -> (WorldState, Rules, (u16, u16)) {
        let mut w = world(base, input);
        w.units[0].moves_left = 12;
        w.warming.live.polluted = num(input[7]) as i16;
        let mut rules = crate::air::tests::rules();
        let ty = &mut rules.sections.get_mut("UNITS").unwrap().rows[46];
        ty[2] = input[13].into();
        ty[3] = "4".into();
        ty[4] = input[14].into();
        ty[5] = format!("{}a", input[12]);
        ty[6] = "2d".into();
        ty[13] = format!("{:015b}", num(input[15]));
        let head = nums(input[0]);
        (w, rules, (head[1] as u16, head[2] as u16))
    }

    /// The original move reaches the real blast or SDI interception on a
    /// defended tile; the controls reach ordinary combat or refuse the move.
    #[test]
    fn native_battle_missile_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut counts = [0; 4];
        for line in battle_missile_cases() {
            let (input, output) = line.split_once(" -> ").unwrap();
            let f: Vec<_> = input.split_whitespace().collect();
            let o: Vec<_> = output.split_whitespace().collect();
            let (mut w, rules, (x, y)) = battle_missile_input(&base, &f);
            let out = w.step_unit(&rules, 0, x, y);
            let native = num(o[0]);
            counts[(native + 2) as usize] += 1;
            if native < 0 {
                assert!(out.strike.is_none(), "non-strike: {line}");
                assert_eq!(out.battle.is_some(), native == -1, "battle gate: {line}");
                if native == -2 {
                    assert!(!out.moved, "refusal: {line}");
                }
                continue;
            }
            assert!(!out.moved && out.battle.is_none(), "{line}");
            let blast = out
                .strike
                .unwrap_or_else(|| panic!("expected a strike: {line}"));
            assert_eq!(blast.intercepted_by.is_some(), native == 0, "SDI: {line}");
            assert_eq!(
                o[1].split('+').any(|p| p == "SDI"),
                native == 0 && w.is_human(1),
                "native SDI notice: {line}"
            );
            let mut slots: Vec<_> = list(f[4]).iter().map(|u| nums(u)[0] as usize).collect();
            slots.sort_unstable();
            let alive: String = slots
                .iter()
                .map(|&s| if w.units[s].id != 0 { '1' } else { '0' })
                .collect();
            assert_eq!(alive, o[7], "surviving units: {line}");
            let mut killed: Vec<_> = blast.killed.iter().map(|u| u.id as usize - 100).collect();
            if native == 0 {
                // The caller's intercepted missile is outside the blast's casualties.
                killed.push(0);
            }
            killed.sort_unstable();
            let mut native_killed: Vec<_> = list(o[13]).iter().map(|s| num(s) as usize).collect();
            native_killed.sort_unstable();
            assert_eq!(killed, native_killed, "unit removals: {line}");
            let sizes: Vec<_> = list(o[6]).iter().map(|s| num(s) as u16).collect();
            assert_eq!(
                w.cities[1..].iter().map(|c| c.size).collect::<Vec<_>>(),
                sizes,
                "city sizes: {line}"
            );
            let bytes: String = blast_tiles_of(&w, x, y)
                .iter()
                .map(|&(tx, ty)| format!("{:02x}", w.map.improvements[index(tx, ty)]))
                .collect();
            assert_eq!(bytes, o[2], "tile effects: {line}");
            assert_eq!(
                i64::from(w.warming.live.polluted),
                num(o[8]),
                "fallout: {line}"
            );
            assert_eq!(
                w.combat_rng.draws(),
                num(o[12]) as u64,
                "draw count: {line}"
            );
            assert_eq!(
                i64::from(w.combat_rng.rand()),
                num(o[9]),
                "next draw: {line}"
            );
        }
        assert_eq!(counts, [2, 59, 19, 41]);
    }

    #[test]
    fn battle_missile_orders_commit_the_blast_or_interception() {
        use crate::player::{Game, Order, OrderResult};
        let save = crate::tests_support::synthetic_save_bytes();
        let mut seen = [false; 2];
        for line in battle_missile_cases() {
            let (input, output) = line.split_once(" -> ").unwrap();
            let f: Vec<_> = input.split_whitespace().collect();
            let o: Vec<_> = output.split_whitespace().collect();
            if f[2] != "2" || f[16] != "city" || !matches!(o[0], "0" | "1") {
                continue;
            }
            let intercepted = o[0] == "0";
            if seen[usize::from(intercepted)] {
                continue;
            }
            seen[usize::from(intercepted)] = true;
            let events = crate::events::EventEngine::new(
                tot_kit::parse_events(
                    "@IF\nUNITKILLED\nunit=Unit20\nattacker=ANYBODY\ndefender=ANYBODY\n\
                     @THEN\nTEXT\nOrdinary battle casualty\nENDTEXT\n@ENDIF\n",
                )
                .unwrap(),
            );
            let mut game = Game::new(
                "battle-missile.sav",
                &save,
                1,
                Rules::default(),
                Some(events),
            )
            .unwrap();
            let (world, rules, to) = battle_missile_input(&game.world, &f);
            (game.world, game.rules) = (world, rules);
            assert_eq!(
                game.submit_checked(1, Order::Move { unit: 0, to }),
                Ok(OrderResult::MissileStrike { intercepted })
            );
            assert_eq!(game.world.units[0].id, 0);
            assert_eq!(game.world.units[1].id != 0, intercepted);
            assert!(game.events.as_ref().unwrap().log.is_empty());
        }
        assert_eq!(seen, [true; 2]);
    }

    /// Notes who asks, and refuses if told to.
    pub(super) struct Refuses(pub bool, pub std::sync::Mutex<Vec<String>>);

    impl crate::scripts::ScriptHost for Refuses {
        fn call(
            &self,
            _: crate::scripts::Board<'_>,
            hook: crate::scripts::Hook<'_>,
        ) -> crate::scripts::Answer {
            if !matches!(hook, crate::scripts::Hook::UseNuclearWeapon { .. }) {
                return crate::scripts::Answer::None;
            }
            self.1.lock().unwrap().push(format!("{hook:?}"));
            crate::scripts::Answer::Yes(!self.0)
        }
        fn set_rules(&self, _: &Rules) {}
        fn new_rules(&self) -> Option<Rules> {
            None
        }
        fn news(&self) -> Vec<crate::scripts::ScriptNews> {
            Vec::new()
        }
    }

    /// A script that refuses a missile's blast: the missile is spent and nothing else is touched. One that an SDI city turns
    /// back is not asked about.
    #[test]
    fn a_script_can_refuse_a_missile() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut seen = [0; 2];
        for line in battle_missile_cases() {
            let (input, output) = line.split_once(" -> ").unwrap();
            let f: Vec<_> = input.split_whitespace().collect();
            let blast = match output.split_whitespace().next() {
                Some("0") => false,
                Some("1") => true,
                _ => continue,
            };
            let (w, rules, to) = battle_missile_input(&base, &f);
            if !w.missile_strike_applies(&rules, 0, to.0, to.1) {
                continue;
            }
            let strike = |refuses: bool| {
                let host = std::sync::Arc::new(Refuses(refuses, Default::default()));
                let mut w = w.clone();
                w.give_scripts(host.clone());
                let blast = w.missile_strike(&rules, 0, to.0, to.1);
                let asked = host.1.lock().unwrap().len();
                (blast, asked, w)
            };
            let mut plain = w.clone();
            let as_ever = plain.missile_strike(&rules, 0, to.0, to.1);
            let (allowed, asked, after) = strike(false);
            assert_eq!((allowed, asked), (as_ever, usize::from(blast)), "{line}");
            assert_eq!(after.checksum(), plain.checksum());
            let (refused, _, after) = strike(true);
            assert_eq!(refused.refused, blast);
            let mut gone = w.clone();
            gone.remove_land_unit(0);
            assert_eq!(after.checksum(), gone.checksum(), "{line}");
            seen[usize::from(blast)] += 1;
        }
        assert!(seen[0] > 0 && seen[1] > 0, "{seen:?}");
    }

    #[test]
    fn battle_missile_strikes_land_units_alone_at_sea() {
        let line = battle_missile_cases()
            .find(|line| line.contains(" 99 1 1 4096 sea none -> 1 "))
            .unwrap();
        let input: Vec<_> = line
            .split_once(" -> ")
            .unwrap()
            .0
            .split_whitespace()
            .collect();
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut w, rules, (x, y)) = battle_missile_input(&base, &input);
        // Ground units that lost their ship at sea: the head of the stack defends (`0x53fa43`), so the
        // missile has its target.
        w.units[1].type_id = 20;
        w.units[5].type_id = 20;
        let out = w.step_unit(&rules, 0, x, y);
        assert!(out.strike.is_some(), "{out:?}");
        assert_eq!(w.units[0].id, 0);
    }

    /// `tools/nuclear_impassable_check.py`: the same, 1,000 contexts with closed land (#800).
    #[test]
    fn native_nuclear_impassable_vectors() {
        let lines = include_str!("../../../docs/evidence/nuclear-impassable-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
            .map(|l| {
                let (closed, line) = l.split_once(' ').unwrap();
                (num(closed) as u16, line)
            });
        let (blasted, turned, killed, fallout) = replay(lines);
        assert!(blasted > 500 && turned > 50 && killed > 500 && fallout > 400);
    }

    /// Replay contexts (closed land, vector line); returns how many blew up, how many missiles
    /// were turned back, the units killed and the blasts that left fallout.
    fn replay<'a>(lines: impl Iterator<Item = (u16, &'a str)>) -> (usize, usize, usize, usize) {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut blasted, mut turned, mut killed, mut flips) = (0, 0, 0, 0);
        let (mut roads, mut rails) = (0, 0);
        for (closed, line) in lines {
            let rules = rules_closing(closed);
            let (input, output) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = input.split(' ').collect();
            let o: Vec<&str> = output.split(' ').collect();
            let mut w = world(&base, &f);
            let head = nums(f[0]);
            let (attacker, x, y, missile) =
                (head[0] as u8, head[1] as u16, head[2] as u16, head[3]);
            w.warming.live.polluted = num(f[7]) as i16;
            let out = w.detonate(&rules, attacker, x, y, missile != 0);
            assert_eq!(i64::from(out.intercepted_by.is_none()), num(o[0]), "{line}");
            if out.intercepted_by.is_some() {
                turned += 1;
            } else {
                blasted += 1;
            }
            let tiles = blast_tiles_of(&w, x, y);
            let want: String = o[2].to_string();
            let got: String = tiles
                .iter()
                .map(|&(tx, ty)| format!("{:02x}", w.map.improvements[index(tx, ty)]))
                .collect();
            assert_eq!(got, want, "improvements: {line}");
            // The mirrors movement reads follow the road bit 0x10 and the railroad bit 0x20 (#800).
            if out.intercepted_by.is_none() {
                for &(tx, ty) in &tiles {
                    let i = index(tx, ty);
                    let byte = w.map.improvements[i];
                    assert_eq!(w.map.road[i], byte & 0x10 != 0, "road at {tx},{ty}: {line}");
                    assert_eq!(w.map.rail[i], byte & 0x20 != 0, "rail at {tx},{ty}: {line}");
                    roads += usize::from(w.map.road[i]);
                    rails += usize::from(w.map.rail[i]);
                }
            }
            for (civ, bytes) in o[3].split(',').enumerate().skip(1) {
                let got: String = tiles
                    .iter()
                    .map(|&(tx, ty)| {
                        format!("{:02x}", w.map.known_improvements[civ - 1][index(tx, ty)])
                    })
                    .collect();
                assert_eq!(got, bytes, "civ {civ} memory: {line}");
            }
            for pair in o[4].split(',') {
                let (key, word) = pair.split_once(':').unwrap();
                let (a, b) = key.split_once('>').unwrap();
                assert_eq!(
                    i64::from(
                        w.diplomacy[a.parse::<usize>().unwrap()][b.parse::<usize>().unwrap()]
                    ),
                    num(word),
                    "word {key}: {line}"
                );
            }
            let attitudes: Vec<String> = (0..9)
                .map(|k| w.ai_state.attitudes[1 + k / 3][1 + k % 3].to_string())
                .collect();
            assert_eq!(attitudes.join("+"), o[5], "attitudes: {line}");
            let sizes: Vec<String> = (0..list(f[3]).len())
                .map(|i| (w.cities[1 + i].size as u8).to_string())
                .collect();
            assert_eq!(
                if sizes.is_empty() {
                    "-".into()
                } else {
                    sizes.join("+")
                },
                o[6],
                "{line}"
            );
            let mut slots: Vec<usize> = list(f[4]).iter().map(|u| nums(u)[0] as usize).collect();
            slots.sort_unstable();
            let alive: String = slots
                .iter()
                .map(|&s| if w.units[s].id != 0 { '1' } else { '0' })
                .collect();
            assert_eq!(
                if alive.is_empty() {
                    "-".into()
                } else {
                    alive.clone()
                },
                o[7],
                "{line}"
            );
            killed += alive.chars().filter(|&c| c == '0').count();
            assert_eq!(i64::from(w.warming.live.polluted), num(o[8]), "{line}");
            assert_eq!(
                i64::from(out.fallout) + num(f[7]),
                num(o[8]),
                "fallout: {line}"
            );
            assert_eq!(i64::from(w.combat_rng.rand()), num(o[9]), "draws: {line}");
            flips += usize::from(out.fallout > 0);
        }
        assert!(roads > 500 && rails > 500, "{roads} {rails}");
        (blasted, turned, killed, flips)
    }

    /// #800: the same native tile bytes when the blast comes from a missile's strike and from
    /// Plant Nuclear Device, whose callers hand the rules over.
    #[test]
    fn native_impassable_land_through_the_missile_and_the_spy() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut struck, mut planted, mut spared) = (0, 0, [0, 0]);
        for line in include_str!("../../../docs/evidence/nuclear-impassable-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (closed, rest) = line.split_once(' ').unwrap();
            let closed = num(closed) as u16;
            let rules = rules_closing(closed);
            let (input, output) = rest.split_once(" -> ").unwrap();
            let f: Vec<&str> = input.split(' ').collect();
            let o: Vec<&str> = output.split(' ').collect();
            let head = nums(f[0]);
            let (x, y) = (head[1] as u16, head[2] as u16);
            let mut w = world(&base, &f);
            // Slot 0 is free in every context: it carries the weapon from outside the map.
            (w.units[0].owner, w.units[0].type_id) = (head[0] as u8, crate::diplomat::SPY_TYPE);
            let missile = head[3] != 0;
            if missile {
                let blast = w.missile_strike(&rules, 0, x, y);
                assert_eq!(blast.intercepted_by.is_none(), o[0] == "1", "{line}");
                if blast.intercepted_by.is_some() {
                    continue;
                }
                assert_eq!(i64::from(blast.fallout) + num(f[7]), num(o[8]), "{line}");
                struck += 1;
            } else {
                let Some(city) = w.city_at(x, y) else {
                    continue;
                };
                let out = w
                    .plant_nuclear(&rules, 0, city, Answers::SURE, &mut || 1)
                    .unwrap();
                if !matches!(out.detail, Detail::Planted { .. }) {
                    continue;
                }
                planted += 1;
            }
            for (k, (tx, ty)) in blast_tiles_of(&w, x, y).into_iter().enumerate() {
                let i = index(tx, ty);
                let byte = w.map.improvements[i];
                assert_eq!(format!("{byte:02x}"), o[2][2 * k..2 * k + 2], "{line}");
                if closed >> w.map.terrain[i] & 1 != 0 && byte & 0x80 == 0 {
                    spared[usize::from(missile)] += 1;
                }
            }
        }
        assert!(
            struck > 200 && planted > 20 && spared[0] > 20 && spared[1] > 200,
            "{struck} {planted} {spared:?}"
        );
    }

    /// #800: a blast over roads with irrigation (`0x14`), railroads with a mine (`0x38`), and
    /// irrigation or a mine alone leaves the two mirrors equal to the bits `0x10` and `0x20`.
    #[test]
    fn a_blast_keeps_the_road_and_rail_maps_with_their_bits() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        for (seed, before) in (0..64).flat_map(|s| [0x14, 0x38, 0x04, 0x08, 0x3C].map(|b| (s, b))) {
            let mut w = base.clone();
            w.units.clear();
            w.cities.iter_mut().for_each(|c| c.city_id = 0);
            w.map.improvements.fill(before);
            w.map.road.fill(before & 0x10 != 0);
            w.map.rail.fill(before & 0x20 != 0);
            w.combat_rng = CrtRand::new(seed);
            let hit = w.detonate(&Rules::default(), 1, 3, 1, false).fallout;
            assert!(hit > 0);
            for (i, &byte) in w.map.improvements.iter().enumerate() {
                // The road itself never burns: the native routine has no write of bit 0x10.
                assert_eq!(byte & 0x10, before & 0x10, "{seed} {before:#x} tile {i}");
                assert_eq!(w.map.road[i], byte & 0x10 != 0, "{seed} {before:#x} {i}");
                assert_eq!(w.map.rail[i], byte & 0x20 != 0, "{seed} {before:#x} {i}");
            }
        }
    }

    /// A razed city's slot keeps its buildings; the scan `0x540ae9` skips it by its zero id.
    #[test]
    fn a_razed_sdi_city_turns_nothing_back() {
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        w.cities.truncate(1);
        let city = &mut w.cities[0];
        (city.city_id, city.map_id, city.owner) = (7, 0, 2);
        (city.x, city.y) = (3, 1);
        city.buildings = [0; 5];
        city.buildings[SDI_DEFENSE / 8] |= 1 << (SDI_DEFENSE % 8);
        assert_eq!(w.nuclear_interceptor(1, 3, 1), Some(0));
        w.cities[0].city_id = 0;
        assert_eq!(w.nuclear_interceptor(1, 3, 1), None);
    }

    fn blast_tiles_of(w: &WorldState, x: u16, y: u16) -> Vec<(u16, u16)> {
        w.blast_tiles(x, y)
    }
}

#[cfg(test)]
mod plant_tests {
    use crate::steal::tests::{hex, list, num, rules_of, world_of};

    use super::*;
    use crate::diplomat::{ChoiceInputs, SPY_TYPE};

    /// The probe's contexts of the whole mission routine (`tools/plant_nuclear_check.py`): the
    /// yes/no box, the escape pre-checks (three, four at a Palace), the blast call, the
    /// government test, the one draw and the war with every other civ, with the recorded
    /// `rand()` draws.
    #[test]
    fn native_plant_nuclear_vectors() {
        let text = include_str!("../../../docs/evidence/plant-nuclear-vectors.txt");
        let mut worlds = std::collections::HashMap::new();
        for line in text.lines().filter(|l| l.starts_with("# world ")) {
            let f: Vec<&str> = line.split(' ').collect();
            worlds.insert(
                num(f[2]) as usize,
                (
                    f[3].chars().map(|c| c == '1').collect::<Vec<_>>(),
                    f[4].split(',').map(num).collect::<Vec<_>>(),
                    f[5].split(',').map(str::to_string).collect::<Vec<_>>(),
                ),
            );
        }
        let (mut ran, mut declined, mut caught, mut blasted, mut war, mut palace) =
            (0, 0, 0, 0, 0, 0);
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let (input, output) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = input.split(' ').collect();
            let o: Vec<&str> = output.split(' ').collect();
            let (civ, owner) = (num(f[0]) as u8, num(f[1]) as u8);
            let human = num(f[2]) as u8;
            let exempt: Vec<i64> = f[18].split('+').map(num).collect();
            let rules = rules_of(&worlds[&(num(f[19]) as usize)], &exempt);
            let draws: Vec<u32> = f[31].split('+').map(|d| d.parse().unwrap()).collect();
            let items = list(o[0], num);
            let dispatched = list(o[1], num);
            let mut feed = draws.iter().copied().cycle();
            let mut used = 0;
            let mut rand = || {
                used += 1;
                feed.next().unwrap()
            };
            let treaty = hex(f[7]);
            // A battle in progress (the word `0x6031b8`) sends even the screen's civ down the computer's
            // road; the menu, and so this handler, is never reached then.
            let at_screen = human & (1 << civ) != 0 && num(f[3]) == i64::from(civ) && f[38] == "0";
            let flags = hex(f[23]);
            let first = if at_screen {
                if !items.contains(&num(f[32])) {
                    assert!(dispatched.is_empty(), "{line}");
                    continue;
                }
                num(f[32]) as u8
            } else {
                crate::diplomat::computer_choice(
                    &ChoiceInputs {
                        spy: num(f[4]) == i64::from(SPY_TYPE),
                        treaty: treaty | 1,
                        difficulty: num(f[11]) as u8,
                        owner_word: num(f[13]) as i16,
                        owner_government: num(f[14]) as u8,
                        stolen: flags & crate::diplomat::CITY_STOLEN != 0,
                    },
                    &mut rand,
                )
            };
            assert_eq!(i64::from(first), dispatched[0], "{line}");
            if dispatched.last() != Some(&i64::from(PLANT_NUCLEAR)) {
                continue;
            }
            let mut w = world_of(&f, line);
            w.cities[0].buildings = [0; 5];
            if f[25] == "1" {
                w.cities[0].buildings[0] |= 2;
            }
            w.governments[usize::from(civ)] = num(f[39]) as u8;
            if f[40] != "-" {
                for t in f[40].split('+') {
                    let p: Vec<&str> = t.split(':').collect();
                    let i = p[0].parse::<usize>().unwrap();
                    w.diplomacy[usize::from(civ)][i] = hex(p[1]);
                    w.diplomacy[i][usize::from(civ)] = hex(p[2]);
                }
            }
            for t in f[41].split('+') {
                let (i, v) = t.split_once(':').unwrap();
                w.ai_state.attitudes[i.parse::<usize>().unwrap()][usize::from(civ)] =
                    v.parse().unwrap();
            }
            let answers = Answers {
                run_incident: false,
                incident: f[33] == "1",
                hard: f[34] == "1",
                specific: num(f[35]) as i32,
                incite: 1,
                nuke: f[37] == "1",
                pick: -1,
            };
            w.treaty_set(civ, owner, 1);
            // The probe records the blast instead of running it: take the city's defenders out
            // so that the engine's blast adds no treaty bits of its own.
            for defender in w.units.iter_mut().skip(1) {
                defender.id = 0;
            }
            // An SDI city does not stop this blast (its flag is 0, not a missile's): the probe's
            // one record is the target city.
            if ran % 3 == 0 {
                w.cities[0].buildings[SDI_DEFENSE / 8] |= 1 << (SDI_DEFENSE % 8);
            }
            let palace_here = w.cities[0].buildings[0] & 2 != 0;
            let result = w.run_mission(&rules, 0, 0, first, answers, &mut rand);
            ran += 1;
            let calls = o[11];
            let out = result.expect(line);
            assert_eq!(used, num(o[3]), "draws {line}");
            let nuked = calls.contains("nuke:");
            match out.detail {
                Detail::Declined => {
                    assert!(!nuked && f[37] != "1", "{line}");
                    declined += 1;
                }
                Detail::Caught => {
                    assert!(!nuked && out.used_up, "{line}");
                    caught += 1;
                }
                Detail::Planted { war: w2, .. } => {
                    assert!(nuked, "{line}");
                    let (x, y) = (w.cities[0].x, w.cities[0].y);
                    assert!(calls.contains(&format!("nuke:{civ}:{x}:{y}:0")), "{line}");
                    blasted += 1;
                    war += usize::from(w2);
                    palace += usize::from(palace_here);
                }
                other => panic!("{other:?} {line}"),
            }
            assert_eq!(w.diplomacy[usize::from(civ)][usize::from(civ)], 0, "{line}");
            assert_eq!(
                w.ai_state.attitudes[usize::from(civ)][usize::from(civ)],
                0,
                "{line}"
            );
            let tail = o[12];
            for part in tail.split('+') {
                let p: Vec<&str> = part.split(':').collect();
                let i = p[0].parse::<usize>().unwrap();
                assert_eq!(
                    w.diplomacy[usize::from(civ)][i],
                    hex(p[1]),
                    "out {i} {line}"
                );
                assert_eq!(
                    w.diplomacy[i][usize::from(civ)],
                    hex(p[2]),
                    "back {i} {line}"
                );
                assert_eq!(
                    i64::from(w.ai_state.attitudes[i][usize::from(civ)]),
                    num(p[3]),
                    "attitude {i} {line}"
                );
            }
            assert_eq!(
                (i64::from(w.units[0].x), i64::from(w.units[0].y)),
                (num(o[7]), num(o[8])),
                "{line}"
            );
        }
        assert!(
            ran > 600 && declined > 100 && caught > 200 && blasted > 100 && war > 30 && palace > 5,
            "{ran} {declined} {caught} {blasted} {war} {palace}"
        );
    }

    /// Plant Nuclear's blast is not a missile attack: an SDI city of the victim does not turn it
    /// back (the probe records the call `0x540a13(civ, x, y, 0)`, here the engine runs it).
    #[test]
    fn an_sdi_city_does_not_stop_the_planted_blast() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let mut checked = 0;
        for line in include_str!("../../../docs/evidence/nuclear-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (input, _) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = input.split(' ').collect();
            let cities = super::tests::list(f[3]).len();
            let units = super::tests::list(f[4]);
            if cities < 2 || units.is_empty() {
                continue;
            }
            let run = |sdi: bool| {
                let mut w = super::tests::world(&base, &f);
                let slot = super::tests::nums(units[0])[0] as usize;
                w.units[slot].type_id = SPY_TYPE;
                w.units[slot].owner = 1;
                w.units[slot].veteran = false;
                w.cities[1].owner = 1;
                w.cities[2].owner = 2;
                w.cities[2].buildings = [0; 5];
                if sdi {
                    w.cities[2].buildings[SDI_DEFENSE / 8] |= 1 << (SDI_DEFENSE % 8);
                }
                w.governments[1] = NO_REPRISAL_GOVERNMENT;
                let mut same = w.clone();
                let host = super::tests::Refuses(true, Default::default());
                let host = std::sync::Arc::new(host);
                same.give_scripts(host.clone());
                // What a blast touches; the Spy's escape is thrown for before it.
                let touched = |w: &WorldState| {
                    let sizes: Vec<_> = w.cities.iter().map(|c| c.size).collect();
                    let units: Vec<_> = w.units.iter().map(|u| u.id).collect();
                    (sizes, units, w.map.improvements.clone(), w.diplomacy)
                };
                let (before, plant) = (touched(&same), &mut || 1);
                let planted = w.plant_nuclear(&Rules::default(), slot, 2, Answers::SURE, plant);
                // A script that refuses leaves the world as it is, and is asked only of what would go off.
                let refused = same.plant_nuclear(&Rules::default(), slot, 2, Answers::SURE, plant);
                if let Ok(Outcome {
                    detail: Detail::Planted { .. },
                    ..
                }) = planted
                {
                    let refused = refused.unwrap();
                    assert_eq!((refused.detail, refused.used_up), (Detail::Declined, false));
                    assert_eq!(host.1.lock().unwrap().len(), 1);
                    assert!(touched(&same) == before, "{line}");
                } else {
                    assert!(host.1.lock().unwrap().is_empty());
                }
                planted
            };
            let (with, without) = (run(true), run(false));
            assert_eq!(with.is_ok(), without.is_ok(), "{line}");
            if let (Ok(a), Ok(b)) = (with, without) {
                assert_eq!(a, b, "{line}");
                if matches!(a.detail, Detail::Planted { killed, cities, .. } if killed + cities > 0)
                {
                    checked += 1;
                }
            }
        }
        assert!(checked > 100, "{checked}");
    }
}
