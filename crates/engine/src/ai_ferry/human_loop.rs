//! The human player's turn at the units (#114): the unit loop `0x473127`, the wait loop `0x4734b9` and their caller, the turn `0x47355b`, from the unpatched `civ2.bak` routines executed
//! by `tools/ai_human_loop_check.py` and `tools/ai_human_turn_check.py` (evidence README §The human player's unit loop).
//!
//! **The unit loop** serves the active unit (`0x60764e`) for as long as it is waiting for orders. With the tutorial on (`0x60763b & 1`) it first gives its advice for an idle unit that is not
//! automated: the settler advice `0x472ce8` for a role-5 unit that can move, else the box "DAMAGE" for an attacker with five or more points of damage, once below and once from a
//! third of its hit points (bits `0x80` and `0x40` of `0x607644`), when `0x6031b8` is clear and the type has no range. Then, while the unit test `0x56c960` holds for the active unit, the
//! waiting flag `0x5d1574` is set or a resume is asked for (`0x5dd1c4` is 2), the turn and the game run (`0x5f5a6c`, `0x5d156c`), the unit count is what it was and the player's civ
//! (`0x67a6e0`) is present (`0x60765b`), a round is run: an automated unit (bit `0x8000` of `+6`) runs the unit AI's dispatcher `0x51b2bf`, and from the **twenty-first** run on its movement is spent
//! after the run; any other unit runs the order pass `0x4a399a`, and when that finds nothing to do (answer 0) the message pump `0x40bf70` gives the player the keyboard. A resume sets the waiting
//! flag again, and the round clears it unless the unit is on go-to orders (`0x0c`), so a unit on its way moves one round per resume. The loop answers 1 when the player was given
//! the keyboard, and leaves no active unit when no round was run.
//!
//! Native quirk: the automated test, the order pass and the spending use the unit that was active when the loop began; the unit test and the go-to test use the unit that is active now.
//!
//! **The wait loop** pumps messages while no unit is active: until the waiting flag clears, the turn or the game ends, the cursor mode `0x67a6e8` leaves 0 or the unit count changes.
//!
//! **The turn** alternates the two: it picks the next unit (`0x4728c3`) unless the active one can go on, centres the map on it, runs the unit loop for an active unit and the wait loop for none,
//! and repeats until the turn or the game ends or the player's civ is gone. A player with nothing left to order ends the turn at once when they were given the keyboard earlier in it and the
//! option `0x40` (wait at the turn's end) is off. When `0x607652` is not 0 the end spends the movement of every unit of the civ.
//!
//! **Not wired.** What a game runs of these is the automated units' part, [`crate::native_ai`]'s `automated`, which has probes of its own
//! (`tools/automate_visit_check.py`). Everything outside these three routines is a [`Call`]; the ones with an effect on this state change it through [`HumanCallees::call`]. The movement allowance `0x568da2` of each unit is an input.

/// One unit record, as far as these routines read it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HumanUnit {
    pub alive: bool,
    pub x: i32,
    pub y: i32,
    pub map: i32,
    /// The word `+6`: `0x8000` automated, `2` left out of the unit test.
    pub flags: u16,
    pub type_id: u8,
    pub owner: i32,
    /// Spent movement `+0xa`, damage `+0xc`, orders `+0x11`.
    pub spent: u8,
    pub damage: u8,
    pub orders: u8,
    /// The whole movement allowance `0x568da2`.
    pub allowance: i32,
}

/// What the tutorial reads of a unit type: `+0xb`, `+0xc`, `+0xe` (hit points, times ten) and `+0x12`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HumanType {
    pub range: i8,
    pub attack: i8,
    pub hit_points: i8,
    pub role: i8,
}

/// The game state the three routines read and write.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HumanState {
    pub units: Vec<HumanUnit>,
    pub types: Vec<HumanType>,
    /// The map's width and height.
    pub size: (i32, i32),
    /// `0x60763b` (1 tutorial, `0x40` wait at the turn's end), `0x607652`, `0x607655`, `0x67a6e0`, `0x6031b8`, `0x6762f8`.
    pub options: u8,
    pub net: u8,
    pub civ: i32,
    pub player: i32,
    pub hush: i32,
    pub map: i32,
    /// `0x60764e` (-1 for none), `0x607666`.
    pub active: i32,
    pub count: i32,
    /// `0x5d1574`, `0x5dd1c4`, `0x5f5a6c`, `0x5d156c`, `0x60765b`, `0x607644`, `0x67a6e8`.
    pub waiting: u8,
    pub resume: u8,
    pub on: u8,
    pub game: u8,
    pub present: u8,
    pub tutorial: u16,
    pub mode: i32,
    /// `0x60765a`, `0x65b857`, `0x602d80`, `0x5dc360`, `0x5dc364`, `0x676310`, `0x5d157c`, `0x659250`: inputs of the turn.
    pub humans: u8,
    pub hold: i8,
    pub limit: i32,
    pub paused: i32,
    pub deadline: i32,
    pub shown: i32,
    pub blink: u8,
    pub window: i32,
    /// `0x60763e`, `0x6287f4`, `0x5d50d8` and the centred tile `0x5f46fc`, `0x5f46f8`: written by the turn.
    pub view: u16,
    pub centred: u8,
    pub advised: i32,
    pub centre: (i32, i32),
    /// The eight postponed network calls: the mark `0x5d4f80` and the arguments `0x6287c8`, `0x6287a8`, `0x628748`, `0x628768`, `0x628788`.
    pub pending: [i32; 8],
    pub pending_args: [[i32; 5]; 8],
}

/// A routine the three call. The names `X…` are addresses whose purpose is not decoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call {
    /// `0x472ce8(unit)`: the tutorial's settler advice.
    Advice(i32),
    /// `0x477090("TUTORIAL", "DAMAGE", unit)`.
    DamageBox(i32),
    /// `0x51b2bf()`: the unit AI for the active unit ([`super::dispatch`]).
    Dispatch,
    /// `0x4a399a(unit)`: the unit's orders; answers 0 when there are none to carry out.
    Job(i32),
    /// `0x40bf70()`: the message pump, where the player acts.
    Idle,
    /// `0x56cddc(unit)`: the unit's movement was spent (already applied to the state).
    Spend(i32),
    /// `0x45abc1()`, `0x40d510()`.
    Timer,
    Flush,
    /// `0x490851(255, 2, 0, 0, 0)`, `0x468ade(1, 0)` and `0x5b0a5c(5000)`, in a network game.
    Message,
    Poll,
    X5b0a5c,
    /// `0x472ada(0)`: the cursor mode of a unit's turn.
    Activate,
    /// `0x450421` with a postponed call's arguments (the fifth is 0).
    X450421([i32; 5]),
    /// `0x4728c3(0)`: choose the next unit.
    Next,
    /// `0x5346be(1)`, `0x40d7e7(x, y, owner)`, `0x4bf9b6()`: show the active unit.
    X5346be,
    X40d7e7(i32, i32, i32),
    X4bf9b6,
    /// The log line "Timer seems to be stuck" `0x58fa3b` and `0x524466(0)`.
    TimerLog,
    X524466,
    /// `0x45a4b0(100, 1, 0, 0)`.
    X45a4b0,
    /// `0x472864(1)`: the cursor mode of a turn without a unit.
    ViewMode,
    /// `0x56e2c3(map, 0, 0)`: select a map.
    Map(i32),
    /// `0x411c50()` of the city window: the open city, or -1.
    OpenCity,
    /// `0x4eb017()`: close the city window.
    CloseCity,
    /// `0x41af00()`.
    X41af00,
}

/// The world outside the three routines: runs one call, changes the state as the original's callee would and returns its answer.
pub trait HumanCallees {
    fn call(&mut self, state: &mut HumanState, call: Call) -> i32;
    /// The owner byte of a city, read for the open city (and, as the original does, for "-1").
    fn city_owner(&self, city: i32) -> i32;
}

impl HumanState {
    fn unit(&self, slot: i32) -> HumanUnit {
        usize::try_from(slot)
            .ok()
            .and_then(|s| self.units.get(s))
            .cloned()
            .unwrap_or_default()
    }

    /// The unit test `0x56c960`: a live unit of the current civ on the map, orders not 2 or 3, with movement left.
    pub fn awaits_orders(&self, slot: i32) -> bool {
        let u = self.unit(slot);
        slot >= 0
            && slot < self.count
            && u.alive
            && (0..self.size.0).contains(&u.x)
            && (0..self.size.1).contains(&u.y)
            && u.owner == self.civ
            && u.orders != 3
            && u.orders != 2
            && u.allowance > i32::from(u.spent)
            && u.flags & 2 == 0
    }

    /// Whether the player's civ is among the present ones (the shift count is taken modulo 32, as the processor does).
    fn player_present(&self) -> bool {
        u32::from(self.present) & 1u32.wrapping_shl(self.player as u32) != 0
    }

    fn spend(&mut self, callees: &mut dyn HumanCallees, slot: i32) {
        if let Some(u) = self.units.get_mut(slot as usize) {
            u.spent = u.allowance as u8;
        }
        callees.call(self, Call::Spend(slot));
    }

    /// The tutorial's advice at the head of `0x473127`.
    fn tutorial_advice(&mut self, callees: &mut dyn HumanCallees) {
        let slot = self.active;
        let u = self.unit(slot);
        if self.options & 1 == 0 || u.flags & 0x8000 != 0 || u.orders != 0xff {
            return;
        }
        let t = self
            .types
            .get(usize::from(u.type_id))
            .copied()
            .unwrap_or_default();
        if t.role == 5 && self.awaits_orders(slot) {
            callees.call(self, Call::Advice(slot));
            return;
        }
        if t.attack == 0 || u.damage < 5 {
            return;
        }
        let (seen, sets) = if i32::from(u.damage) >= i32::from(t.hit_points) / 3 {
            (0x40, 0xc0)
        } else {
            (0x80, 0x80)
        };
        if self.tutorial & seen != 0 {
            return;
        }
        self.tutorial |= sets;
        if self.hush == 0 && t.range == 0 {
            callees.call(self, Call::DamageBox(slot));
        }
    }

    /// The unit loop `0x473127`; see the module documentation. Answers whether the player was given the keyboard.
    pub fn human_unit_loop(&mut self, callees: &mut dyn HumanCallees) -> bool {
        self.waiting = 1;
        let count = self.count;
        self.tutorial_advice(callees);
        let slot = self.active;
        let (mut idled, mut ran, mut resumed) = (false, false, false);
        let mut runs = 0;
        while self.awaits_orders(self.active)
            && (self.waiting != 0 || self.resume == 2)
            && self.on != 0
            && self.game != 0
            && self.count == count
            && self.player_present()
        {
            if self.net >= 3 {
                callees.call(self, Call::Message);
                callees.call(self, Call::Poll);
            }
            if self.resume == 2 {
                self.waiting = 1;
                self.resume = 0;
                resumed = true;
            }
            if resumed && self.unit(self.active).orders != 0x0c {
                self.waiting = 0;
                resumed = false;
            }
            ran = true;
            callees.call(self, Call::Timer);
            if self.unit(slot).flags & 0x8000 != 0 {
                callees.call(self, Call::Dispatch);
                runs += 1;
                if runs > 0x14 {
                    self.spend(callees, slot);
                }
            } else if callees.call(self, Call::Job(slot)) == 0 {
                idled = true;
                callees.call(self, Call::Idle);
            }
        }
        callees.call(self, Call::Flush);
        self.waiting = 0;
        if !ran {
            self.active = -1;
        }
        idled
    }

    /// The wait loop `0x4734b9`; see the module documentation.
    pub fn human_wait_loop(&mut self, callees: &mut dyn HumanCallees) {
        self.waiting = 1;
        let count = self.count;
        while self.waiting != 0
            && self.on != 0
            && self.game != 0
            && self.mode == 0
            && self.count == count
        {
            callees.call(self, Call::Timer);
            callees.call(self, Call::Idle);
            if self.net >= 3 {
                callees.call(self, Call::Poll);
            }
        }
        self.waiting = 0;
    }

    /// The network calls postponed until the player's turn. The original clears a call's mark before it takes the mark's value as the civ to test, so it always tests civ 0.
    fn postponed_calls(&mut self, callees: &mut dyn HumanCallees) {
        if self.net < 3 || self.hold != 0 {
            return;
        }
        for i in 0..self.pending.len() {
            if self.pending[i] == 0 {
                continue;
            }
            self.pending[i] = 0;
            if self.humans & 1 != 0 && self.present & 1 == 0 {
                callees.call(self, Call::X450421(self.pending_args[i]));
            }
        }
    }

    /// The choice and the display of the active unit at the head of a round of the turn. `count` is the unit count at the last round.
    fn choose_unit(&mut self, callees: &mut dyn HumanCallees, count: i32) {
        let u = self.unit(self.active);
        if !self.awaits_orders(self.active) || self.count != count || u.map != self.map {
            callees.call(self, Call::Next);
            return;
        }
        if self.centred != 0 {
            return;
        }
        self.centre = (u.x, u.y);
        if self.resume == 0 || u.orders != 0x0c {
            callees.call(self, Call::X5346be);
            callees.call(self, Call::X40d7e7(u.x, u.y, u.owner));
            callees.call(self, Call::X4bf9b6);
        }
    }

    /// The human player's turn `0x47355b`; see the module documentation.
    pub fn human_turn(&mut self, callees: &mut dyn HumanCallees) {
        let mut idled = false;
        let mut count = -1;
        self.active = -1;
        callees.call(self, Call::Activate);
        self.on = 1;
        self.advised = 0;
        self.postponed_calls(callees);
        loop {
            if self.net >= 3 {
                callees.call(self, Call::Message);
                callees.call(self, Call::X5b0a5c);
                callees.call(self, Call::Poll);
            }
            if self.mode == 1 {
                self.choose_unit(callees, count);
            }
            if self.net >= 3 && self.limit != 0 && self.paused == 0 && self.deadline > 0 {
                callees.call(self, Call::TimerLog);
                callees.call(self, Call::X524466);
            }
            self.resume = 0;
            count = self.count;
            self.centred = 0;
            let mut finished = false;
            if self.active < 0 {
                self.view |= 1;
                if self.mode == 1 {
                    callees.call(self, Call::X45a4b0);
                }
                callees.call(self, Call::ViewMode);
                finished = idled && self.options & 0x40 == 0 && self.view & 2 == 0;
            }
            if finished {
                self.on = 0;
            } else {
                self.waiting = 1;
                self.view &= !2;
                if self.active >= 0 {
                    self.view &= !1;
                    idled |= self.human_unit_loop(callees);
                } else {
                    if self.shown != self.map {
                        callees.call(self, Call::Map(self.shown));
                    }
                    self.human_wait_loop(callees);
                }
                if callees.call(self, Call::OpenCity) == -1 {
                    self.view &= !2;
                }
                if self.game == 0 {
                    return;
                }
                if self.view & 2 != 0 {
                    idled = false;
                }
                if self.blink != 0 {
                    callees.call(self, Call::Flush);
                }
                self.waiting = 0;
            }
            if self.game == 0 || self.on == 0 || !self.player_present() {
                break;
            }
        }
        if self.window == 0 {
            let city = callees.call(self, Call::OpenCity);
            if callees.city_owner(city) != self.player {
                callees.call(self, Call::CloseCity);
            }
        }
        callees.call(self, Call::X41af00);
        self.on = 0;
        if self.net != 0 {
            for slot in 0..self.count {
                let u = self.unit(slot);
                if u.alive && u.owner == self.civ {
                    self.spend(callees, slot);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    //! The replays of `docs/evidence/ai-human-loop-vectors.txt` and `docs/evidence/ai-human-turn-vectors.txt`.
    use super::*;
    use std::collections::BTreeMap;

    /// The case's callees: every call is recorded as the probe writes it, and the scripted ones take the script's next step.
    #[derive(Default)]
    struct Script<'a> {
        steps: std::collections::VecDeque<(i32, &'a str, i32)>,
        cities: Vec<i32>,
        asked: usize,
        owners: Vec<i32>,
        log: Vec<String>,
    }

    impl HumanCallees for Script<'_> {
        fn call(&mut self, s: &mut HumanState, call: Call) -> i32 {
            let (name, scripted) = match call {
                Call::Advice(u) => (format!("advice:{u}"), true),
                Call::DamageBox(u) => (format!("box:TUTORIAL:DAMAGE:{u}"), true),
                Call::Dispatch => ("dispatch".into(), true),
                Call::Job(u) => (format!("job:{u}"), true),
                Call::Idle => ("idle".into(), true),
                Call::Activate => ("activate:0".into(), true),
                Call::Next => ("next:0".into(), true),
                Call::ViewMode => ("viewmode:1".into(), true),
                Call::Spend(u) => (format!("spend:{u}"), false),
                Call::Timer => ("timer".into(), false),
                Call::Flush => ("flush".into(), false),
                Call::Message => ("message:255:2:0:0:0".into(), false),
                Call::Poll => ("poll:1:0".into(), false),
                Call::X5b0a5c => ("x5b0a5c:5000".into(), false),
                Call::X450421([a, b, c, d, f]) => (format!("x450421:{a}:{b}:{c}:{d}:0:{f}"), false),
                Call::X5346be => ("x5346be:1".into(), false),
                Call::X40d7e7(x, y, owner) => (format!("x40d7e7:{x}:{y}:{owner}"), false),
                Call::X4bf9b6 => ("x4bf9b6".into(), false),
                Call::TimerLog => ("log".into(), false),
                Call::X524466 => ("x524466:0".into(), false),
                Call::X45a4b0 => ("x45a4b0:100:1:0:0".into(), false),
                Call::Map(map) => (format!("x56e2c3:{map}:0:0"), false),
                Call::OpenCity => ("city".into(), false),
                Call::CloseCity => ("x4eb017".into(), false),
                Call::X41af00 => ("x41af00".into(), false),
            };
            self.log.push(name);
            assert!(
                self.log.len() < 10_000,
                "the routine does not end with its script"
            );
            if call == Call::OpenCity {
                self.asked += 1;
                return self.cities[(self.asked - 1) % self.cities.len()];
            }
            if !scripted {
                return 0;
            }
            let Some((answer, effect, v)) = self.steps.pop_front() else {
                s.on = 0;
                return 0;
            };
            let unit = usize::try_from(s.active)
                .ok()
                .and_then(|i| s.units.get_mut(i));
            match (effect, unit) {
                ("active", _) => s.active = v,
                ("add", _) => s.count += v,
                ("waiting", _) => s.waiting = v as u8,
                ("resume", _) => s.resume = v as u8,
                ("on", _) => s.on = v as u8,
                ("game", _) => s.game = v as u8,
                ("present", _) => s.present = v as u8,
                ("mode", _) => s.mode = v,
                ("view", _) => s.view = v as u16,
                ("centred", _) => s.centred = v as u8,
                ("spend", Some(u)) => u.spent = 255,
                ("orders", Some(u)) => u.orders = v as u8,
                ("flags", Some(u)) => u.flags = v as u16,
                ("dead", Some(u)) => u.alive = false,
                ("none", _) | (_, None) => {}
                other => panic!("{other:?}"),
            }
            answer
        }

        fn city_owner(&self, city: i32) -> i32 {
            self.owners[(city + 1) as usize]
        }
    }

    fn numbers(field: &str, by: char) -> Vec<i32> {
        field.split(by).map(|v| v.parse().unwrap()).collect()
    }

    /// The globals, types, units and script fields both probes write.
    fn state<'a>(f: &[&'a str]) -> (HumanState, Script<'a>) {
        let g = numbers(f[0], ',');
        let types = f[1]
            .split('/')
            .map(|t| {
                let v = numbers(t, ':');
                HumanType {
                    range: v[0] as i8,
                    attack: v[1] as i8,
                    hit_points: v[2] as i8,
                    role: v[3] as i8,
                }
            })
            .collect();
        let units = f[2]
            .split('/')
            .map(|u| {
                let v = numbers(u, ':');
                HumanUnit {
                    alive: v[0] != 0,
                    x: v[1],
                    y: v[2],
                    map: v[3],
                    flags: v[4] as u16,
                    type_id: v[5] as u8,
                    owner: v[6],
                    spent: v[7] as u8,
                    damage: v[8] as u8,
                    orders: v[9] as u8,
                    allowance: v[10],
                }
            })
            .collect();
        let steps = f[3]
            .split('/')
            .map(|s| {
                let v: Vec<&str> = s.split(':').collect();
                (v[0].parse().unwrap(), v[1], v[2].parse().unwrap())
            })
            .collect();
        let state = HumanState {
            units,
            types,
            size: (20, 20),
            options: g[0] as u8,
            net: g[1] as u8,
            civ: g[2],
            player: g[3],
            hush: g[4],
            map: g[5],
            active: g[6],
            count: g[7],
            waiting: g[8] as u8,
            resume: g[9] as u8,
            on: g[10] as u8,
            game: g[11] as u8,
            present: g[12] as u8,
            tutorial: g[13] as u16,
            mode: g[14],
            ..HumanState::default()
        };
        let script = Script {
            steps,
            ..Script::default()
        };
        (state, script)
    }

    /// The outcome fields both probes write: the globals, the units' spent movement and orders, the calls.
    fn outcome(s: &HumanState, script: &Script) -> String {
        let units: Vec<String> = s
            .units
            .iter()
            .map(|u| format!("{}:{}", u.spent, u.orders))
            .collect();
        let calls = if script.log.is_empty() {
            "-".to_string()
        } else {
            script.log.join("+")
        };
        format!(
            "{},{},{},{},{},{},{},{},{} {} {calls}",
            s.active,
            s.count,
            s.waiting,
            s.resume,
            s.on,
            s.game,
            s.present,
            s.tutorial,
            s.mode,
            units.join("/")
        )
    }

    fn tally(script: &Script, seen: &mut BTreeMap<String, usize>) {
        for call in &script.log {
            let key = call.split(':').next().unwrap();
            *seen.entry(key.to_string()).or_default() += 1;
        }
    }

    fn counts(seen: &BTreeMap<String, usize>, keys: &[&str]) -> Vec<usize> {
        keys.iter()
            .map(|k| seen.get(*k).copied().unwrap_or(0))
            .collect()
    }

    #[test]
    fn native_human_loop_vectors() {
        let mut seen = BTreeMap::new();
        for line in include_str!("../../../../docs/evidence/ai-human-loop-vectors.txt").lines() {
            let (case, want) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split(' ').collect();
            assert_eq!(f.len(), 5, "{case}");
            let (mut s, mut script) = state(&f[1..]);
            let answer = if f[0] == "loop" {
                i32::from(s.human_unit_loop(&mut script)).to_string()
            } else {
                s.human_wait_loop(&mut script);
                "-".to_string()
            };
            assert_eq!(
                format!("{answer} {}", outcome(&s, &script)),
                want,
                "\n{case}"
            );
            tally(&script, &mut seen);
        }
        assert_eq!(
            counts(
                &seen,
                &["dispatch", "job", "idle", "spend", "advice", "box"]
            ),
            [2166, 1048, 1811, 147, 232, 36]
        );
    }

    #[test]
    fn native_human_turn_vectors() {
        let mut seen = BTreeMap::new();
        for line in include_str!("../../../../docs/evidence/ai-human-turn-vectors.txt").lines() {
            let (case, want) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split(' ').collect();
            assert_eq!(f.len(), 8, "{case}");
            let (mut s, mut script) = state(&f);
            let g = numbers(f[4], ',');
            s.humans = g[0] as u8;
            s.hold = g[1] as i8;
            (s.limit, s.paused, s.deadline, s.shown) = (g[2], g[3], g[4], g[5]);
            s.blink = g[6] as u8;
            s.window = g[7];
            s.view = g[8] as u16;
            s.centred = g[9] as u8;
            s.advised = g[10];
            s.centre = (g[11], g[12]);
            let columns: Vec<Vec<i32>> = f[5].split('/').map(|c| numbers(c, ':')).collect();
            for i in 0..8 {
                s.pending[i] = columns[0][i];
                for k in 0..5 {
                    s.pending_args[i][k] = columns[k + 1][i];
                }
            }
            script.cities = numbers(f[6], ',');
            script.owners = numbers(f[7], ',');
            s.human_turn(&mut script);
            let pending: Vec<String> = s.pending.iter().map(i32::to_string).collect();
            let got = format!(
                "{},{},{},{},{} {} {}",
                s.view,
                s.centred,
                s.advised,
                s.centre.0,
                s.centre.1,
                pending.join(":"),
                outcome(&s, &script)
            );
            assert_eq!(got, want, "\n{case}");
            tally(&script, &mut seen);
        }
        assert_eq!(
            counts(
                &seen,
                &["next", "x40d7e7", "x450421", "log", "x4eb017", "spend", "idle", "dispatch"]
            ),
            [4315, 76, 2286, 1100, 580, 12175, 4288, 1677]
        );
    }
}
