//! The top bar of a game that a person plays (owner, 2026-12-31): the realm, the unit in hand with the strength it has where
//! it stands, the ground, all units of the square and the end of the turn. The figures are the engine's
//! ([`engine::human::Stance`], [`engine::human::GroundLook`]). A low bar keeps the first lines of every panel, which matter
//! most; a high one has room for more of them. What is cut is told whole where the pointer rests.
use super::chrome::{civ_color, MENU_H};
use super::*;
use engine::forecast::Modifier;
use engine::human::Stance;

type Area = (f64, f64, f64, f64);

const PAD: f64 = 9.;
/// From one line to the next.
const LINE: f64 = 15.;
/// The same in larger letters, which a panel has whose lines have more than this height.
const LARGE_LINE: f64 = 19.;
const HIGH: f64 = 100.;
const PAGE: &str = "A click on the name opens its page of the Civilopedia.";
const SMALL: u32 = style::TYPE_SMALL;
const FINE: u32 = style::TYPE_FINE;
/// A unit's place in the panel of the square: the largest that all have room in.
const CELLS: [(f64, f64); 3] = [(65., 68.), (49., 52.), (34., 37.)];
/// The key of the turn is under the units from this height on, else beside them.
const KEY_BELOW: f64 = 78.;
/// Height of the key that ends the turn.
const KEY: f64 = 24.;
/// The words stand on both sides of this line and none on it: the city window's upper edge.
const TOP: f64 = MENU_H + 8.;

#[derive(Debug, Clone, Copy)]
pub(super) struct Panels {
    pub realm: Area,
    pub unit: Area,
    pub ground: Area,
    pub crowd: Area,
}

/// A figure of the unit with its name over it.
pub(super) struct Figure {
    label: &'static str,
    value: String,
    color: &'static str,
    /// What it is made of.
    parts: Vec<String>,
}

/// What the panel of a unit says.
pub(super) struct UnitTold {
    kind: u8,
    owner: u8,
    /// What is left of it, from 0 to 1.
    health: f64,
    title: String,
    figures: Vec<Figure>,
    /// The first matter most.
    lines: Vec<String>,
}

/// What a type can do, by the bits of its flags; the Civilopedia says it in whole sentences.
const ABILITIES: [&str; 15] = [
    "sees two squares",
    "ignores zones of control",
    "attacks from ships",
    "hidden under water",
    "attacks aircraft",
    "stays near the coast",
    "ignores city walls",
    "carries aircraft",
    "can parachute",
    "all ground as road",
    "strong against riders",
    "fanatics",
    "used up by its attack",
    "strong against aircraft",
    "finds submarines",
];

/// A strength in eighths of the Rules' figures: "4", "4.5".
fn strength(eighths: i32) -> String {
    let value = f64::from(eighths) / 8.;
    match eighths % 8 {
        0 => format!("{value:.0}"),
        _ => format!("{value:.1}"),
    }
}

fn compared(now: i32, plain: i32) -> &'static str {
    match now.cmp(&plain) {
        std::cmp::Ordering::Greater => style::better(),
        std::cmp::Ordering::Less => style::worse(),
        std::cmp::Ordering::Equal => style::text_bright(),
    }
}

/// Side of the unit's picture in a panel of this size.
fn portrait(w: f64, h: f64) -> f64 {
    (h - 22.).min((w * 0.24).floor()).min(120.)
}

/// "+50 % terrain", never broken in two.
fn reasons(all: &[Modifier]) -> Vec<String> {
    let one = |m| odds::signed(m).replace(' ', "\u{a0}");
    all.iter().map(one).collect()
}

fn joined(parts: impl IntoIterator<Item = String>) -> String {
    let parts = parts.into_iter().filter(|p| !p.is_empty());
    parts.collect::<Vec<_>>().join(" · ")
}

/// In the largest of these sizes that fits, else cut.
fn put(
    draws: &mut Vec<Draw>,
    (x, y): (f64, f64),
    room: f64,
    words: &str,
    sizes: &[u32],
    color: &str,
) {
    let fits = sizes.iter().find(|&&s| ledger::width(words, s) <= room);
    let least = sizes.last().copied().unwrap_or(FINE);
    let size = fits.copied().unwrap_or(least);
    // On the same middle, whatever the size.
    let first = sizes.first().copied().unwrap_or(size);
    let y = y + (f64::from(first) - f64::from(size)) / 2.;
    draws.push(text(x, y, &ledger::cut(words, size, room), size, color));
}

/// The words in lines of this width, broken between its parts where that is possible.
fn broken(words: &str, size: u32, room: f64) -> Vec<String> {
    broken_in(words, size, &|_| room)
}

/// The same where every line has its own width.
fn broken_in(words: &str, size: u32, room: &dyn Fn(usize) -> f64) -> Vec<String> {
    let plain = |words: &str| words.replace('\u{a0}', " ");
    let mut out: Vec<String> = Vec::new();
    for word in words.split(' ') {
        let n = out.len().saturating_sub(1);
        match out.last_mut() {
            Some(line) if ledger::width(&plain(&format!("{line} {word}")), size) <= room(n) => {
                *line = format!("{line} {word}");
            }
            _ => out.push(word.into()),
        }
    }
    // A mark between two parts neither begins nor ends a line.
    for line in &mut out {
        *line = plain(line).trim_matches([' ', '·']).to_string();
    }
    out.retain(|l| !l.is_empty());
    out
}

/// A line of the realm in fewer words where it is too long, or else in two; nothing of it is cut.
fn shorter(line: &str, room: f64) -> Vec<String> {
    let fits = |l: &str| ledger::width(l, SMALL) <= room;
    if fits(line) {
        return vec![line.into()];
    }
    let less = match line.starts_with("Tax ") {
        true => {
            let bare = line.replace(" %", "");
            bare.replace("luxury", "lux").replace("science", "sci") + " %"
        }
        false => line.replace(" turns left", " turns"),
    };
    match fits(&less) {
        true => vec![less],
        false => broken(&line.replace(" · ", "\u{a0}· "), SMALL, room),
    }
}

fn bar(draws: &mut Vec<Draw>, (x, y, w, h): Area, part: f64, color: &str) {
    draws.push(rect(x, y, w, h, style::inset()));
    let full = ((w - 2.) * part.clamp(0., 1.)).round();
    if full > 0. {
        draws.push(rect(x + 1., y + 1., full, h - 2., color));
    }
}

fn health_color(part: f64) -> &'static str {
    match part {
        p if p > 0.6 => style::move_ok(),
        p if p > 0.3 => style::move_some(),
        _ => style::move_none(),
    }
}

impl Client {
    pub(super) fn panels(&self) -> Panels {
        let h = self.band() - 8.;
        let (left, gap) = (8., 6.);
        // Up to the small map: in the column beside the bar, or at the bar's right end.
        let end = self.band_end().min(self.overview_rect().0) - gap;
        let room = end - left - 3. * gap;
        // Beside the small map there is less room, and the lines of the realm and the key of the turn need theirs.
        let parts: [f64; 3] = match self.band_end() < self.stage_w {
            // In a low bar the key stands beside the units and takes of their room.
            true if h - 10. < KEY_BELOW => [0.25, 0.33, 0.175],
            true => [0.255, 0.375, 0.185],
            false => [0.225, 0.38, 0.2],
        };
        let wide = parts.map(|part| (room * part).floor());
        let (y, h) = (TOP, h - 10.);
        let realm = (left, y, wide[0], h);
        let unit = (realm.0 + realm.2 + gap, y, wide[1], h);
        let ground = (unit.0 + unit.2 + gap, y, wide[2], h);
        let x = ground.0 + ground.2 + gap;
        Panels {
            realm,
            unit,
            ground,
            crowd: (x, y, end - x, h),
        }
    }

    /// The square that the bar tells of: that of the unit in hand, or in Viewing Pieces the marked one.
    pub(super) fn told_square(&self, v: &HumanView) -> Option<(u16, u16)> {
        // What a proposal or a row of the plan is about, unless the person looks at another square.
        let spoken_of = self.spoken_of().and_then(|about| about.1);
        let (map, at) = engine::several_maps::split(spoken_of.unwrap_or_default());
        if spoken_of.is_some() && self.inspect.is_none() && map == self.map_shown {
            return Some(at);
        }
        let units = || v.observation.units.iter();
        let own = self
            .active
            .and_then(|a| units().find(|u| u.index == a.slot));
        let own = own.map(|u| (u.x, u.y));
        match self.moving {
            true => own.or(self.inspect),
            false => self.inspect.or(own),
        }
        .or_else(|| {
            let mut mine = units().filter(|u| u.owner == v.observation.civ);
            mine.next().map(|u| (u.x, u.y))
        })
    }

    /// The units of a square from the uppermost down, and the one in hand before them all.
    pub(super) fn crowd(&self, v: &HumanView, at: (u16, u16)) -> Vec<engine::player::UnitView> {
        let place = |slot: usize| {
            let found = v.unit_stack.iter().find(|s| s.0 == slot);
            found.map_or(u16::MAX, |s| s.1)
        };
        let mut units: Vec<_> = (v.observation.units.iter())
            .filter(|u| (u.x, u.y) == at)
            .cloned()
            .collect();
        let spoken_of = self.spoken_of().and_then(|about| about.0);
        let active = spoken_of.or(self.active.map(|a| a.slot));
        units.sort_by_key(|u| (Some(u.index) != active, place(u.index), u.index));
        units
    }

    pub(super) fn unit_told(
        &self,
        v: &HumanView,
        u: &engine::player::UnitView,
    ) -> Option<UnitTold> {
        let session = &self.loaded.as_ref()?.session;
        let stance = session.stance(v, u.index)?;
        let name = format!(
            "{}{}",
            chrome::auto(v, u.index),
            self.item_name(u.type_id as i8).trim()
        );
        let own = u.owner == v.observation.civ;
        let title = if u.veteran {
            format!("{name} · veteran")
        } else {
            name
        };
        Some(UnitTold {
            kind: u.type_id,
            owner: u.owner,
            health: f64::from(stance.left) / f64::from(stance.hit_points.max(1)),
            title,
            figures: self.figures(v, u, &stance),
            lines: self.unit_lines(v, u, &stance, own),
        })
    }

    fn figures(&self, v: &HumanView, u: &engine::player::UnitView, s: &Stance) -> Vec<Figure> {
        let parts = v.observation.movement_parts;
        let with = |what: &str, plain: i32, now: i32, why: &[Modifier]| {
            let mut lines = vec![format!("{what}: {} by the rules", strength(plain))];
            lines.extend(reasons(why));
            if !why.is_empty() {
                lines.push(format!("comes to {} here and now", strength(now)));
            }
            lines
        };
        let mut defense = with("Defence", s.plain_defense, s.defense, &s.modifiers.defense);
        defense.push("against units that come by land".into());
        if s.guessed {
            defense.push("more if it is fortified, which we cannot see".into());
        }
        let all = tips::moves_text(s.moves, parts);
        let moves = match s.guessed {
            true => all.clone(),
            // "1/3 of 1", not "1/3/1".
            false => match tips::moves_text(u.moves_left, parts) {
                left if left.contains('/') || all.contains('/') => format!("{left} of {all}"),
                left => format!("{left}/{all}"),
            },
        };
        let spent = !s.guessed && u.moves_left == 0;
        vec![
            Figure {
                label: "Attack",
                value: strength(s.attack),
                color: compared(s.attack, s.plain_attack),
                parts: with("Attack", s.plain_attack, s.attack, &s.modifiers.attack),
            },
            Figure {
                label: "Defence",
                value: strength(s.defense),
                color: compared(s.defense, s.plain_defense),
                parts: defense,
            },
            Figure {
                label: "Moves",
                value: moves,
                color: if spent {
                    style::worse()
                } else {
                    style::text_bright()
                },
                parts: vec![match s.guessed {
                    true => format!("{all} moves in a turn"),
                    false => format!(
                        "{} of {all} moves left in this turn",
                        tips::moves_text(u.moves_left, parts)
                    ),
                }],
            },
            Figure {
                label: "Health",
                value: format!("{}/{}", s.left, s.hit_points),
                color: compared(s.left, s.hit_points),
                parts: vec![format!("{} of {} hit points left", s.left, s.hit_points)],
            },
            Figure {
                label: "Firepower",
                value: s.firepower.to_string(),
                color: style::text_bright(),
                parts: vec![format!("Each hit takes {} hit points", s.firepower)],
            },
        ]
    }

    fn unit_lines(
        &self,
        v: &HumanView,
        u: &engine::player::UnitView,
        s: &Stance,
        own: bool,
    ) -> Vec<String> {
        let mut lines = Vec::new();
        let why = |what: &str, plain: i32, all: &[Modifier]| match all {
            [] => String::new(),
            all => format!("{what} {}: {}", strength(plain), reasons(all).join(", ")),
        };
        if own {
            let order = self.unit_words(v, u.index).unwrap_or_default();
            let goal = self.goal_words(v, u);
            let fuel = v.unit_fuel.iter().find(|f| f.0 == u.index);
            let fuel = match fuel.map(|f| f.1) {
                None => String::new(),
                Some(1) => "fuel for 1 move".into(),
                Some(n) => format!("fuel for {n} moves"),
            };
            if goal.is_empty() {
                lines.push(capital(&joined([order.order.clone(), fuel, order.from()])));
            } else {
                lines.push(joined([goal, fuel]));
                lines.push(capital(&order.from()));
            }
            lines.push(self.cargo_words(v, u.index));
        } else {
            lines.push(capital(&self.people(v, u.owner)));
        }
        lines.push(why("Defence", s.plain_defense, &s.modifiers.defense));
        lines.push(why("Attack", s.plain_attack, &s.modifiers.attack));
        lines.push(self.ability_words(u.type_id));
        if s.guessed {
            lines.push("Whether it is fortified cannot be seen.".into());
        }
        lines.retain(|l| !l.is_empty());
        lines
    }

    fn ability_words(&self, kind: u8) -> String {
        let Some(rules) = self.rules_here() else {
            return String::new();
        };
        let kind = usize::from(kind);
        let role = match rules.unit_role(kind) {
            Some(5) => "founds cities and works the ground",
            Some(6) => "envoy and spy",
            Some(7) => "opens trade routes",
            _ => "",
        };
        let way = match rules.unit_domain(kind) {
            Some(1) => "flies",
            Some(2) => "goes by sea",
            _ => "",
        };
        let hold = match rules.unit_hold(kind).unwrap_or(0) {
            0 => String::new(),
            1 => "carries one unit".into(),
            n => format!("carries {n} units"),
        };
        let flags = rules.unit_flags(kind).unwrap_or(0);
        let able = (0..15).filter(|bit| flags >> bit & 1 != 0);
        let able = able.map(|bit| ABILITIES[bit].to_string());
        let first = [role.to_string(), way.into(), hold];
        capital(&joined(first.into_iter().chain(able)))
    }

    /// "Go To Roma, 5 turns".
    fn goal_words(&self, v: &HumanView, u: &engine::player::UnitView) -> String {
        let session = self.loaded.as_ref().map(|l| &l.session);
        let Some(goal) = session.and_then(|s| s.goal(u.index)) else {
            return String::new();
        };
        let (map, at) = engine::several_maps::split(goal);
        if map != self.map_shown {
            return format!("Go To: {}", self.map_name(map));
        }
        let o = &v.observation;
        let city = o.cities.iter().find(|c| (c.x, c.y) == at);
        let place = city.map_or_else(|| format!("({}, {})", at.0, at.1), |c| c.name.clone());
        let plan = self.rules_here().map(|rules| paths::plan(rules, o, u));
        let reach = plan.and_then(|p| p.reach.get(paths::stored(o, at.0, at.1)).copied()?);
        match reach.map(|r| r.turns) {
            None => format!("Go To {place}"),
            Some(0) => format!("Go To {place}, this turn"),
            Some(1) => format!("Go To {place}, 1 more turn"),
            Some(n) => format!("Go To {place}, about {n} more turns"),
        }
    }

    fn cargo_words(&self, v: &HumanView, slot: usize) -> String {
        let Some(l) = &self.loaded else {
            return String::new();
        };
        let (cargo, ship) = l.session.aboard(slot);
        let name = |slot: usize| {
            let u = v.observation.units.iter().find(|u| u.index == slot);
            u.map(|u| self.item_name(u.type_id as i8).trim().to_string())
        };
        if let Some(ship) = ship.and_then(name) {
            return format!("Aboard: {ship}");
        }
        let names: Vec<_> = cargo.into_iter().filter_map(name).collect();
        match names.len() {
            0 => String::new(),
            n => format!("Carries {n}: {}", names.join(", ")),
        }
    }

    /// The realm's lines, the first matter most; the second has the bar of the advance under it.
    pub(super) fn realm_lines(&self, v: &HumanView) -> (Vec<String>, f64) {
        let whole = self.all_of(v);
        let o = &whole.observation;
        let (_, totals) = engine::human::trade(&whole);
        let gain = totals.net();
        let mut lines = vec![format!(
            "{} gold · {}{} a turn",
            chrome::group_digits(o.treasury.max(0) as u64),
            if gain < 0 { "−" } else { "+" },
            gain.abs()
        )];
        let cost = o.research.cost.filter(|c| *c > 0);
        let done = i32::from(o.research.progress);
        let science = Some(totals.science).filter(|s| *s > 0);
        lines.push(match (o.research.target, cost) {
            (None, _) => "No research".into(),
            (Some(t), Some(cost)) => {
                let turns = science.map(|s| ((cost - done).max(0) + s - 1) / s);
                let turns = turns.map_or_else(
                    || "no science".into(),
                    |n| match n {
                        0 | 1 => "next turn".to_string(),
                        n => format!("{n} turns"),
                    },
                );
                format!("{} · {turns}", self.tech_name(t))
            }
            (Some(t), None) => self.tech_name(t),
        });
        lines.extend(v.rates.map(|r| {
            format!(
                "Tax {} % · luxury {} % · science {} %",
                r.tax * 10,
                r.luxury * 10,
                r.science * 10
            )
        }));
        lines.extend(self.objective_state());
        let own = |owner: u8| owner == o.civ;
        let cities: Vec<_> = o.cities.iter().filter(|c| own(c.owner)).collect();
        let units = o.units.iter().filter(|u| own(u.owner)).count();
        let many =
            |n: usize, one: &str, all: &str| format!("{n} {}", if n == 1 { one } else { all });
        lines.push(format!(
            "{} · {} · {}",
            self.date_label(o).unwrap_or_default(),
            many(cities.len(), "city", "cities"),
            many(units, "unit", "units")
        ));
        let people: u64 = cities.iter().map(|c| style::city_population(c.size)).sum();
        lines.push(format!("{} People", chrome::group_digits(people)));
        lines.push(joined([
            o.civ_names[usize::from(o.civ)].clone(),
            self.government_word(o.government),
        ]));
        lines.retain(|l| !l.is_empty());
        let part = cost.map_or(0., |c| f64::from(done) / f64::from(c));
        (lines, part)
    }

    /// In a scenario that objectives decide: how many are held of all, what the next better end asks for, and how long there
    /// is; in another with an end, how long.
    fn objective_state(&self) -> Vec<String> {
        let mut out = Vec::new();
        let Some(l) = self.loaded.as_ref() else {
            return out;
        };
        let turn = l.session.view().observation.turn;
        let left = self.last_turn().map(|last| (last - turn).max(0));
        let left = left.map(|n| match n {
            // The limit is the turn whose coming ends the scenario: nobody gives orders in it.
            0 | 1 => "last turn".to_string(),
            n => format!("{n} turns left"),
        });
        if l.scenario_snapshot.is_none() {
            return out;
        }
        let standing = l.session.standing(self.counting_rule());
        if let Some(o) = &standing.objectives {
            let ours = o.deciding_civ() == i16::from(o.seat);
            let t = &o.thresholds;
            // From the worst to the best end of whoever decides.
            let ends = [
                ("Marginal Defeat", 438, t.marginal_defeat),
                ("Marginal Victory", 436, t.marginal_victory),
                ("Decisive Victory", 435, t.decisive_victory),
            ];
            let mut better: Vec<String> = Vec::new();
            if ours {
                let next = ends.iter().find(|e| o.deciding < i32::from(e.2));
                better.extend(next.map(|e| format!("{} for {}", e.2, self.label(e.1, e.0))));
                out.push(format!("Objectives: {} of {}", o.deciding, o.total));
            } else {
                // What is worse for them is better for us.
                let next = ends.iter().rev().find(|e| o.deciding >= i32::from(e.2));
                let whose = u8::try_from(o.deciding_civ()).ok();
                let whose = whose.map_or_else(String::new, |c| l.session.names_of(c).plural);
                better.extend(next.map(|e| format!("below {} is better for us", e.2)));
                let who = if whose.is_empty() {
                    "Theirs".into()
                } else {
                    whose
                };
                out.push(format!("Objectives: {who} {} of {}", o.deciding, o.total));
            }
            better.extend(left);
            out.push(capital(&joined(better)));
        } else {
            out.extend(left.map(|l| capital(&l)));
        }
        out.retain(|l| !l.is_empty());
        out
    }

    pub(super) fn ground_lines(&self, v: &HumanView, at: (u16, u16)) -> (bool, Vec<String>) {
        let o = &v.observation;
        let i = paths::stored(o, at.0, at.1);
        let Some(tile) = o.seen.get(i).copied().flatten() else {
            return (false, vec![format!("Unknown ({}, {})", at.0, at.1)]);
        };
        let words = self.ground_words(tile.terrain, at);
        let mut lines = vec![capital(&words)];
        let look = self.loaded.as_ref().and_then(|l| {
            let session = &l.session;
            session.ground_look(v, self.map_shown, at)
        });
        if let Some(c) = o.cities.iter().find(|c| (c.x, c.y) == at) {
            // An own one stands on what is told as our own land.
            let whose = match c.owner == o.civ {
                true => String::new(),
                false => self.people(v, c.owner),
            };
            lines.push(joined([
                c.name.clone(),
                format!("size {}", c.size),
                self.objective_words(v, c.index).unwrap_or_default(),
                whose,
            ]));
        }
        if let Some(look) = look {
            let [food, shields, trade] = look.yields;
            let word = if shields == 1 { "shield" } else { "shields" };
            lines.push(format!("{food} food · {shields} {word} · {trade} trade"));
            lines.push(match look.defense {
                0 => "No help to the defence".into(),
                n if n < 0 => format!("Defence −{} %", -n),
                n => format!("Defence +{n} %"),
            });
        }
        let mut built = vec![
            if tile.river { "river" } else { "" }.to_string(),
            match (tile.rail, tile.road) {
                (true, _) => "railroad".into(),
                (_, true) => "road".into(),
                _ => String::new(),
            },
        ];
        let more = improvement_words(o.improvements.get(i).copied().unwrap_or(0));
        built.push(more.trim_start_matches(" · ").to_string());
        lines.push(capital(&joined(built)));
        if let Some(owner) = look.and_then(|l| l.owner) {
            lines.push(match owner == o.civ {
                true => "Our own land".into(),
                false => format!("Land of the {}", self.people(v, owner)),
            });
        }
        lines.push(format!("At ({}, {})", at.0, at.1));
        lines.retain(|l| !l.is_empty());
        (true, lines)
    }

    /// Lines below each other, broken where one is too long, as far as there is room; in larger letters where all have room.
    /// Beside a picture in the corner below, from this height on, they are shorter by so much.
    fn lines_draw(
        draws: &mut Vec<Draw>,
        lines: &[String],
        (x, y, w): (f64, f64, f64),
        end: f64,
        corner: Option<(f64, f64)>,
    ) {
        // The rows, and whether everything is in them.
        let laid = |size: u32, line: f64| -> (Vec<String>, bool) {
            let rows = ((end - y) / line + 0.2).floor().max(0.) as usize;
            let room = |n: usize| match corner {
                Some((from, less)) if y + line * (n + 1) as f64 > from => w - less,
                _ => w,
            };
            let (mut out, mut whole) = (Vec::new(), true);
            for (i, words) in lines.iter().enumerate() {
                if out.len() >= rows {
                    return (out, false);
                }
                // Every line has its first part before any has its second.
                let others = lines.len() - i - 1;
                let may = (rows - out.len()).saturating_sub(others).max(1);
                let first = out.len();
                let mut parts = broken_in(words, size, &|n| room(first + n));
                if parts.len() > may {
                    let rest = parts.split_off(may - 1).join(" ");
                    parts.push(ledger::cut(&rest, size, room(first + may - 1)));
                    whole = false;
                }
                out.extend(parts);
            }
            (out, whole)
        };
        let large = laid(style::TYPE_BODY, LARGE_LINE);
        let (size, line, rows) = match large.1 && end - y > HIGH {
            true => (style::TYPE_BODY, LARGE_LINE, large.0),
            false => match laid(SMALL, LINE) {
                (rows, true) => (SMALL, LINE, rows),
                // Finer letters before anything is cut, on the same lines: the city window covers the band from one of them on.
                (rows, false) => match laid(FINE, LINE) {
                    (fine, true) => (FINE, LINE, fine),
                    _ => (SMALL, LINE, rows),
                },
            },
        };
        for (n, words) in rows.iter().enumerate() {
            draws.push(text(x, y + line * n as f64, words, size, style::text()));
        }
    }

    pub(super) fn panels_draw(&self, draws: &mut Vec<Draw>, v: &HumanView) {
        let p = self.panels();
        for (n, (x, y, w, h)) in [p.realm, p.unit, p.ground, p.crowd].into_iter().enumerate() {
            style::panel_frame(draws, x, y, w, h, n == 0);
        }
        self.realm_draw(draws, v, p.realm);
        let at = self.told_square(v);
        let crowd = at.map(|at| self.crowd(v, at)).unwrap_or_default();
        self.unit_panel_draw(draws, v, p.unit, crowd.first());
        if let Some(at) = at {
            self.ground_draw(draws, v, p.ground, at);
        }
        self.crowd_draw(draws, v, p.crowd, &crowd);
    }

    fn realm_draw(&self, draws: &mut Vec<Draw>, v: &HumanView, (x, y, w, h): Area) {
        let (lines, part) = self.realm_lines(v);
        let (x, room, end) = (x + PAD, w - 2. * PAD, y + h - 5.);
        let sizes = [style::TYPE_BODY, SMALL, FINE];
        put(draws, (x, y + 5.), room, &lines[0], &sizes, style::gold());
        let icon = 18.;
        let flask = self.has_picture("resource-science");
        draws.extend(flask.then(|| Draw::Sprite {
            x: x - 2.,
            y: y + 20.,
            w: icon,
            h: icon,
            sprite: "resource-science".into(),
        }));
        let (tx, wide) = (x + icon, room - icon);
        put(
            draws,
            (tx, y + 21.),
            wide,
            &lines[1],
            &[SMALL, FINE],
            style::text_bright(),
        );
        bar(draws, (tx, y + 36., wide, 5.), part, style::science());
        let lines: Vec<_> = lines[2..].iter().flat_map(|l| shorter(l, room)).collect();
        Self::lines_draw(draws, &lines, (x, y + 43., room), end, None);
    }

    fn unit_panel_draw(
        &self,
        draws: &mut Vec<Draw>,
        v: &HumanView,
        (x, y, w, h): Area,
        first: Option<&engine::player::UnitView>,
    ) {
        let Some(told) = first.and_then(|u| self.unit_told(v, u)) else {
            let words = "No unit is seen here";
            put(
                draws,
                (x + PAD, y + 5.),
                w - 2. * PAD,
                words,
                &[style::TYPE_BODY, SMALL],
                style::text_dim(),
            );
            let waits = self.ready_units(v).len();
            let more = match waits {
                0 => "All units have had their orders.".to_string(),
                1 => "One unit waits for its order: V takes it in hand.".into(),
                n => format!("{n} units wait for their orders: V takes one in hand."),
            };
            Self::lines_draw(
                draws,
                &[more],
                (x + PAD, y + 30., w - 2. * PAD),
                y + h - 4.,
                None,
            );
            return;
        };
        let size = portrait(w, h);
        draws.push(rect(x + PAD, y + 7., size, size, style::inset()));
        draws.push(rect(x + PAD, y + 7., size, 2., civ_color(told.owner)));
        draws.push(Draw::Sprite {
            x: x + PAD,
            y: y + 8.,
            w: size,
            h: size,
            sprite: format!("unit-{}", told.kind),
        });
        let health = (x + PAD, y + size + 9., size, 6.);
        bar(draws, health, told.health, health_color(told.health));
        let left = x + PAD + size + 8.;
        let room = x + w - PAD - left;
        let sizes = [style::TYPE_BODY, SMALL, FINE];
        put(
            draws,
            (left, y + 5.),
            room,
            &told.title,
            &sizes,
            style::text_bright(),
        );
        for (place, f) in self.figure_places((x, y, w, h)).iter().zip(&told.figures) {
            let (fx, fy, fw, _) = *place;
            let sizes = [FINE, FINE - 1, FINE - 2];
            put(draws, (fx, fy), fw - 3., f.label, &sizes, style::text_dim());
            let sizes = [18, style::TYPE_BODY, SMALL, FINE];
            put(draws, (fx, fy + 12.), fw - 3., &f.value, &sizes, f.color);
        }
        Self::lines_draw(draws, &told.lines, (left, y + 58., room), y + h - 4., None);
    }

    /// Where the five figures stand in the unit's panel.
    fn figure_places(&self, (x, y, w, h): Area) -> [Area; 5] {
        let size = portrait(w, h);
        let left = x + PAD + size + 8.;
        let room = x + w - PAD - left;
        // As wide as their names are.
        let mut from = left;
        [0.18, 0.2, 0.19, 0.205, 0.225].map(|part: f64| {
            let place = (from.floor(), y + 25., room * part, 32.);
            from += room * part;
            place
        })
    }

    fn ground_draw(
        &self,
        draws: &mut Vec<Draw>,
        v: &HumanView,
        (x, y, w, h): Area,
        at: (u16, u16),
    ) {
        let (known, lines) = self.ground_lines(v, at);
        let (left, room) = (x + PAD, w - 2. * PAD);
        let sizes = [style::TYPE_BODY, SMALL, FINE];
        put(
            draws,
            (left, y + 5.),
            room,
            &lines[0],
            &sizes,
            style::text_bright(),
        );
        // The square's picture always stands in the corner below, except in a low bar.
        let corner = (known && h >= 80.).then_some((y + h - 42., 70.));
        if let Some((from, _)) = corner {
            let i = paths::stored(&v.observation, at.0, at.1);
            let ground = ground::Ground::of(self, v, (1., 1.), false, false);
            let place = (left + room - 32., from + 20.);
            self.tile_draw(draws, &ground, (i, at.0, at.1), place);
        }
        Self::lines_draw(
            draws,
            &lines[1..],
            (left, y + 28., room),
            y + h - 4.,
            corner,
        );
    }

    /// Where the pictures of the square's units stand, and how many there is room for.
    fn crowd_places(&self, count: usize) -> Vec<Area> {
        let sizes = CELLS.iter().map(|cell| self.cells(*cell));
        let mut all: Vec<_> = sizes.collect();
        let fits = all.iter().position(|p| p.len() >= count.max(1));
        all.swap_remove(fits.unwrap_or(CELLS.len() - 1))
    }

    fn cells(&self, cell: (f64, f64)) -> Vec<Area> {
        let (x, y, w, h) = self.panels().crowd;
        let top = y + if h >= 100. { 24. } else { 3. };
        let below = h >= KEY_BELOW;
        let end = if below { y + h - KEY - 9. } else { y + h };
        let wide = if below { w - 2. * PAD } else { w * 0.45 - PAD };
        let across = (wide / cell.0).floor().max(1.) as usize;
        let down = ((end - top) / cell.1 + 0.1).floor().max(0.) as usize;
        let place = |n: usize| {
            let (column, row) = (n % across, n / across);
            (
                x + PAD + column as f64 * cell.0,
                top + row as f64 * cell.1,
                cell.0 - 2.,
                cell.1 - 2.,
            )
        };
        (0..across * down).map(place).collect()
    }

    /// The key at the foot of the bar, which is always there: what it says and does.
    fn turn_key(&self, v: &HumanView) -> (String, Action, bool) {
        let waits = self.ready_units(&self.all_of(v)).len();
        match v.phase {
            Phase::Human if v.decision.is_some() => {
                ("A choice waits for you".into(), Action::Choice, true)
            }
            Phase::Human if waits == 0 => ("End turn [Ctrl+N]".into(), Action::End, true),
            Phase::Human if waits == 1 => ("End turn · 1 waits".into(), Action::End, false),
            Phase::Human => (format!("End turn · {waits} wait"), Action::End, false),
            Phase::Opponents if self.advancing => ("Pause opponents".into(), Action::Work, false),
            Phase::Opponents => ("Continue opponents".into(), Action::Work, true),
            _ => ("Save, load or a new game".into(), Action::Menu(0), true),
        }
    }

    fn turn_key_place(&self) -> Area {
        let (x, y, w, h) = self.panels().crowd;
        match h >= KEY_BELOW {
            true => (x + PAD, y + h - KEY - 6., w - 2. * PAD, KEY),
            false => (x + w * 0.45, y + (h - KEY) / 2., w * 0.55 - PAD, KEY),
        }
    }

    fn mode_words(&self, v: &HumanView) -> String {
        match v.phase {
            Phase::Human if v.decision.is_some() => "Choice Required".into(),
            Phase::Human if self.moving => "Moving Units".into(),
            Phase::Human if self.ready_units(&self.all_of(v)).is_empty() => "End of Turn".into(),
            Phase::Human => "Viewing Pieces".into(),
            Phase::Opponents => "Opponents Playing".into(),
            Phase::Eliminated => "Civilization Eliminated".into(),
            Phase::TurnLimit => "Turn Limit Reached".into(),
            Phase::GameOver => self.how_it_ended(v),
        }
    }

    fn crowd_draw(
        &self,
        draws: &mut Vec<Draw>,
        v: &HumanView,
        (x, y, w, h): Area,
        units: &[engine::player::UnitView],
    ) {
        let room = w - 2. * PAD;
        if h >= 100. {
            let mode = self.mode_words(v);
            put(
                draws,
                (x + PAD, y + 5.),
                room,
                &mode,
                &[style::TYPE_BODY, SMALL, FINE],
                style::gold(),
            );
        }
        let places = self.crowd_places(units.len());
        let more = units.len() > places.len();
        let shown = if more {
            places.len().saturating_sub(1)
        } else {
            units.len()
        };
        for (u, &(cx, cy, cw, ch)) in units.iter().take(shown).zip(&places) {
            let hand = self.active.is_some_and(|a| a.slot == u.index);
            let ground = if hand {
                style::select()
            } else {
                style::inset()
            };
            draws.push(rect(cx, cy, cw, ch, ground));
            draws.push(Draw::Sprite {
                x: cx + 1.,
                y: cy,
                w: cw - 2.,
                h: cw - 2.,
                sprite: format!("unit-{}", u.type_id),
            });
            draws.push(rect(cx, cy, 3., ch, civ_color(u.owner)));
            let health = v.unit_health.iter().find(|p| p.0 == u.index);
            let part = health.map_or(1., |p| f64::from(p.1) / f64::from(p.2.max(1)));
            bar(
                draws,
                (cx + 3., cy + ch - 5., cw - 3., 5.),
                part,
                health_color(part),
            );
        }
        if let (true, Some(&(cx, cy, cw, ch))) = (more, places.last()) {
            draws.push(rect(cx, cy, cw, ch, style::quiet_key()));
            let words = format!("+{}", units.len() - shown);
            let wide = ledger::width(&words, SMALL);
            draws.push(text(
                cx + (cw - wide) / 2.,
                cy + 10.,
                &words,
                SMALL,
                style::text_bright(),
            ));
        }
        let (kx, ky, kw, kh) = self.turn_key_place();
        let (words, _, calls) = self.turn_key(v);
        draws.push(rect(kx, ky, kw, kh, style::inset()));
        let ground = if calls {
            style::primary()
        } else {
            style::band_key()
        };
        draws.push(rect(kx + 1., ky + 1., kw - 2., kh - 2., ground));
        draws.push(rect(kx + 1., ky + 1., kw - 2., 1., style::band_light()));
        let fits = |size: &u32| ledger::width(&words, *size) <= kw - 8.;
        let size = [SMALL, FINE].into_iter().find(fits).unwrap_or(FINE);
        let words = ledger::cut(&words, size, kw - 8.);
        let wide = ledger::width(&words, size);
        draws.push(text(
            kx + (kw - wide) / 2.,
            ky + 5. + f64::from(SMALL - size) / 2.,
            &words,
            size,
            if calls {
                style::on_turn()
            } else {
                style::menu_text()
            },
        ));
    }

    /// The names of the unit and the ground lead to their pages of the Civilopedia.
    fn page_links(
        &self,
        v: &HumanView,
        at: (u16, u16),
        unit: Option<&engine::player::UnitView>,
    ) -> Vec<Button> {
        let p = self.panels();
        let link = |x: f64, y: f64, room: f64, name: &str, part: &str, id: usize| {
            let section = pedia::SECTIONS.iter().position(|s| s.0 == part)?;
            Some(Button {
                x: x - 2.,
                y: y + 4.,
                w: ledger::width(name, style::TYPE_BODY).min(room) + 4.,
                h: 19.,
                label: format!("Civilopedia: {name}"),
                action: Action::PediaLink(section, id),
            })
        };
        let unit = unit.and_then(|u| {
            let left = PAD + portrait(p.unit.2, p.unit.3) + 8.;
            let name = self.item_name(u.type_id as i8);
            let (x, room) = (p.unit.0 + left, p.unit.2 - PAD - left);
            link(
                x,
                p.unit.1,
                room,
                name.trim(),
                facts::UNIT,
                usize::from(u.type_id),
            )
        });
        let o = &v.observation;
        let tile = o.seen.get(paths::stored(o, at.0, at.1)).copied().flatten();
        let ground = tile.and_then(|t| {
            let id = usize::from(t.terrain);
            let rules = self.rules_here().filter(|_| id < facts::GROUNDS)?;
            let name = tips::ground_name(rules, t.terrain);
            let (x, room) = (p.ground.0 + PAD, p.ground.2 - 2. * PAD);
            link(x, p.ground.1, room, &name, facts::GROUND, id)
        });
        unit.into_iter().chain(ground).collect()
    }

    /// The names with a page of the Civilopedia, the units on the square, and the key of the turn, as they stand in the bar.
    pub(super) fn panel_buttons(&self, v: &HumanView) -> Vec<Button> {
        let at = self.told_square(v);
        let units = at.map(|at| self.crowd(v, at)).unwrap_or_default();
        let mut out = Vec::new();
        let places = self.crowd_places(units.len());
        let more = units.len() > places.len();
        let shown = if more {
            places.len().saturating_sub(1)
        } else {
            units.len()
        };
        for (u, &(x, y, w, h)) in units.iter().take(shown).zip(&places) {
            // A foreign one is only to be seen.
            let Some(own) = v.units.iter().find(|e| e.slot == u.index) else {
                continue;
            };
            let words = self.unit_words(v, u.index).unwrap_or_default();
            out.push(Button {
                x,
                y,
                w,
                h,
                label: joined([words.title(), words.order]),
                action: Action::Unit(*own),
            });
        }
        if let (true, Some(at), Some(&(x, y, w, h))) = (more, at, places.last()) {
            out.push(Button {
                x,
                y,
                w,
                h,
                label: format!("All {} units here…", units.len()),
                action: Action::SquareAt(at),
            });
        }
        let (x, y, w, h) = self.turn_key_place();
        let (label, action, _) = self.turn_key(v);
        out.push(Button {
            x,
            y,
            w,
            h,
            label,
            action,
        });
        // The last, so that Enter does not begin with one of them.
        out.extend(
            at.map(|at| self.page_links(v, at, units.first()))
                .unwrap_or_default(),
        );
        out
    }

    /// What the panels say whole, and what the unit's figures are made of, where the pointer rests.
    pub(super) fn panel_tips(&self, v: &HumanView) -> Vec<Tip> {
        let watched = self.watching() || self.alone();
        if watched || self.modal.is_some() || self.city_open || self.menu.is_some() {
            return Vec::new();
        }
        let p = self.panels();
        let mut tips = Vec::new();
        let tip = |(x, y, w, h): Area, lines: Vec<String>| Tip {
            x,
            y,
            hw: w / 2.,
            hh: h / 2.,
            diamond: false,
            brief: false,
            draws: self.told_below(&lines, x),
            route: None,
        };
        let at = self.told_square(v);
        let units = at.map(|at| self.crowd(v, at)).unwrap_or_default();
        if let Some(told) = units.first().and_then(|u| self.unit_told(v, u)) {
            for (place, f) in self.figure_places(p.unit).into_iter().zip(told.figures) {
                tips.push(tip(place, f.parts));
            }
            let mut lines = vec![told.title];
            lines.extend(told.lines);
            lines.push(PAGE.into());
            tips.push(tip(p.unit, lines));
        }
        tips.push(tip(p.realm, self.realm_lines(v).0));
        if let Some(at) = at {
            let mut lines = self.ground_lines(v, at).1;
            lines.push(PAGE.into());
            tips.push(tip(p.ground, lines));
        }
        for (u, place) in units.iter().zip(self.crowd_places(units.len())) {
            if let Some(told) = self.unit_told(v, u) {
                let figures = told
                    .figures
                    .iter()
                    .map(|f| format!("{} {}", f.label, f.value));
                let mut lines = vec![told.title, joined(figures)];
                lines.extend(told.lines.into_iter().take(1));
                tips.push(tip(place, lines));
            }
        }
        tips
    }

    /// A box with these lines under the bar, as near below `x` as there is room.
    fn told_below(&self, lines: &[String], x: f64) -> Vec<Draw> {
        let lines: Vec<String> = lines.iter().flat_map(|l| broken(l, SMALL, 420.)).collect();
        let wide = lines.iter().map(|l| ledger::width(l, SMALL));
        let w = wide.fold(0., f64::max).ceil() + 2. * PAD;
        let h = LINE * lines.len() as f64 + 12.;
        let y = self.frame_top() + 2.;
        let x = x.min(self.stage_w - w - 6.).max(6.);
        let mut draws = vec![
            rect(x - 1., y - 1., w + 2., h + 2., style::gold()),
            rect(x, y, w, h, style::tip()),
        ];
        for (i, line) in lines.iter().enumerate() {
            let color = if i == 0 {
                style::text_bright()
            } else {
                style::text()
            };
            draws.push(text(x + PAD, y + 6. + LINE * i as f64, line, SMALL, color));
        }
        draws
    }
}

fn capital(words: &str) -> String {
    let mut letters = words.chars();
    let first = letters.next().map(|c| c.to_uppercase().to_string());
    first.unwrap_or_default() + letters.as_str()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn figures_in_words() {
        assert_eq!((strength(32), strength(36)), ("4".into(), "4.5".into()));
        assert_eq!(joined(["a".into(), String::new(), "b".into()]), "a · b");
        let lines = broken(
            "sees two squares · attacks from ships · can parachute",
            SMALL,
            130.,
        );
        assert!(
            lines.len() > 1
                && lines
                    .iter()
                    .all(|l| !l.starts_with('·') && !l.ends_with('·'))
        );
    }
}
