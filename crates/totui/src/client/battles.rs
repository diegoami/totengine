//! A battle that the person fights or sees, and the way of an own unit to the next square, shown while playing (owner,
//! 2026-12-31: "I am not even sure what happened").
//!
//! The original draws at the square of whoever is hit in a round (`0x5400a0`, called from the loop of its battle `0x541425`
//! at `0x543d28` and `0x543f05`; *static*). The rounds are those that the engine fought ([`engine::fights`]). The lengths,
//! the way to the enemy, the flash behind the explosion and the plate that says what happened are ours.
//!
//! The adapters play it by themselves: a frame carries the pictures with the time of each ([`Play`]), the game waits for
//! none of them in the person's turn, and no input is needed to go on. What a key or click does meanwhile is
//! [`Play::press`], which `play.js` does the same way.

use super::watch::{color, edge};
use super::*;
use engine::fights::{Fight, Side};
use engine::several_maps::split;
use std::sync::Arc;
use std::time::Instant;

/// The way to the enemy, all rounds together at most, and the end of the beaten one. The sound of the end comes 1200 ms
/// after the first ([`super::sound`]).
const APPROACH: u32 = 220;
const BLOWS: u32 = 980;
const BLOW: u32 = 130;
const FALL: u32 = 360;
/// What happened stays for so long: a battle of the person's own, and one between others.
const TOLD: u32 = 2800;
const TOLD_OF_OTHERS: u32 = 1800;
/// Under the pointer what happened stays for so much longer at most; `play.js` has the same.
pub(super) const LINGER: u32 = 8000;
const CLOUD: u32 = 1300;
/// More rounds than this are drawn two and more to a picture.
const MOST_BLOWS: usize = 20;
const STEP: u32 = 160;
const FAST_STEP: u32 = 48;
/// So long lasts one picture of something that moves.
const PICTURE: u32 = 20;
/// The pictures of the explosion in `Icons` and those of the cloud.
pub(super) const BLASTS: u32 = 8;
pub(super) const CLOUDS: u32 = crate::resources::backdrops::CLOUDS;
/// So many battles of one moment are shown, the last ones.
const MOST: usize = 4;
const WORDS: u32 = 17;

/// What is drawn for so many milliseconds.
#[derive(Clone, Serialize)]
pub struct Picture {
    pub ms: u32,
    pub draws: Vec<Draw>,
    /// Words that stay as long as the pointer rests here, [`LINGER`] at most: left, top, width and height.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub held: Option<(f64, f64, f64, f64)>,
}

/// The whole screen as it is meanwhile, and what changes on it.
#[derive(Clone, Serialize)]
pub struct Scene {
    pub draws: Vec<Draw>,
    pub pictures: Vec<Picture>,
}

#[derive(Clone, Serialize)]
pub struct Play {
    pub serial: u64,
    /// The pictures show only here.
    pub clip: (f64, f64, f64, f64),
    /// How far the hand had moved the map ([`hand::Hand::moved`]) when they were made: `after` goes along with it.
    pub moved: (f64, f64),
    pub scenes: Vec<Scene>,
    /// Over the frame's own draws, when the scenes are over.
    pub after: Vec<Picture>,
    /// Where a key takes it: to the first of these that is still to come.
    pub stops: Vec<u32>,
    /// A battle: a click skips it, as Esc, Enter and the space bar do, and is no order.
    pub holds: bool,
    /// Something waits behind it that the person has not seen: no key is an answer to that.
    pub boxed: bool,
}

/// What a key or click does while a play goes on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Press {
    /// It is meant for the frame.
    Passes,
    /// The play goes on from here, and nothing else happens.
    Skips(u32),
    /// The play is over, and the key does what it always does.
    Ends,
}

fn length(pictures: &[Picture]) -> u32 {
    pictures.iter().map(|p| p.ms).sum()
}

impl Play {
    pub fn scenes_ms(&self) -> u32 {
        self.scenes.iter().map(|s| length(&s.pictures)).sum()
    }

    pub fn whole_ms(&self) -> u32 {
        self.scenes_ms() + length(&self.after)
    }

    /// The screen under the picture, unless it is the frame's own, and the picture.
    pub fn at(&self, mut ms: u32) -> Option<(Option<&[Draw]>, &[Draw])> {
        let scenes = self.scenes.iter();
        let parts = scenes.map(|s| (Some(&s.draws[..]), &s.pictures));
        for (under, pictures) in parts.chain([(None, &self.after)]) {
            for picture in pictures {
                if ms < picture.ms {
                    return Some((under, &picture.draws));
                }
                ms -= picture.ms;
            }
        }
        None
    }

    /// Whether the picture stays for the pointer at (`x`, `y`).
    pub fn is_held(&self, mut ms: u32, (x, y): (f64, f64)) -> bool {
        let scenes = self.scenes.iter().flat_map(|s| &s.pictures);
        for picture in scenes.chain(&self.after) {
            if ms < picture.ms {
                return picture.held.is_some_and(|(left, top, w, h)| {
                    (left..left + w).contains(&x) && (top..top + h).contains(&y)
                });
            }
            ms -= picture.ms;
        }
        false
    }

    /// `key` is `None` for a click.
    pub fn press(&self, ms: u32, key: Option<&str>) -> Press {
        if ms >= self.scenes_ms() {
            return Press::Passes;
        }
        let skips = key.is_none_or(|k| matches!(k, "Escape" | "Enter" | " "));
        if self.boxed || self.holds && skips {
            let next = self.stops.iter().copied().find(|&stop| stop > ms);
            return Press::Skips(next.unwrap_or(self.whole_ms()));
        }
        Press::Ends
    }
}

struct Shown {
    play: Arc<Play>,
    begun: Instant,
    /// To draw it anew for a window of another size.
    fights: Vec<Fight>,
    look: Look,
}

/// Where the map stood before an input.
#[derive(Clone, Copy)]
pub(super) struct Look {
    pan: (f64, f64),
    map: usize,
    /// So much had been told in the list of events.
    told: u64,
}

/// A unit's place in the list, where it stood and where it stands.
type Step = (usize, (u16, u16), (u16, u16));

#[derive(Default)]
pub(super) struct Battles {
    serial: u64,
    shown: Option<Shown>,
    /// Set while a scene is drawn: the units in these places are drawn by the play.
    staging: Option<Vec<usize>>,
    /// The step of an own unit that the last order was.
    step: Option<Step>,
}

/// A unit in a picture: its middle on the ground, and what is left of it.
struct Fighter<'a> {
    side: &'a Side,
    at: (f64, f64),
    left: i32,
}

fn capital(words: &str) -> String {
    let mut letters = words.chars();
    let first = letters.next().map(|c| c.to_uppercase().to_string());
    first.unwrap_or_default() + letters.as_str()
}

/// "Settlers, 2 Archers", those of one kind together.
fn counted(names: &[String]) -> String {
    let mut kinds: Vec<(&String, usize)> = Vec::new();
    for name in names {
        match kinds.iter_mut().find(|k| k.0 == name) {
            Some(kind) => kind.1 += 1,
            None => kinds.push((name, 1)),
        }
    }
    let one = |&(name, n): &(&String, usize)| match n {
        1 => name.clone(),
        n => format!("{n} {name}"),
    };
    kinds.iter().map(one).collect::<Vec<_>>().join(", ")
}

impl Client {
    /// Before an input: what was on the screen is over, and the game keeps note of the battles to come.
    pub(super) fn look_before(&mut self) -> Look {
        let tell = !self.watching();
        if let Some(l) = &mut self.loaded {
            l.session.tell_fights(tell);
        }
        self.battles.step = None;
        Look {
            pan: self.pan,
            map: self.map_shown,
            told: self.chronicle.told(),
        }
    }

    pub(super) fn end_the_play(&mut self) {
        self.battles.shown = None;
    }

    /// The units that a scene leaves to its pictures.
    pub(super) fn staging(&self) -> Option<&[usize]> {
        self.battles.staging.as_deref()
    }

    /// Where an own unit stands, before an order to it.
    pub(super) fn stands_at(&self, slot: usize) -> Option<(u16, u16)> {
        let v = self.whole_view()?;
        let mut units = v.observation.units.iter();
        units.find(|u| u.index == slot).map(|u| (u.x, u.y))
    }

    /// The order brought the unit in `slot` from `from` to where it is now.
    pub(super) fn has_stepped(&mut self, slot: usize, from: Option<(u16, u16)>) {
        let to = self.stands_at(slot);
        if let (Some(from), Some(to)) = (from, to) {
            if from != to && self.slides(from, to) {
                self.battles.step = Some((slot, from, to));
            }
        }
    }

    /// An order of this input has moved a unit, and that is to be seen.
    pub(super) fn has_a_step_to_show(&self) -> bool {
        self.battles.step.is_some()
    }

    /// What has just been done is not shown.
    pub(super) fn show_nothing_of_it(&mut self) {
        (self.battles.step, self.shown_move) = (None, None);
        if let Some(l) = &mut self.loaded {
            l.session.take_fights();
        }
    }

    /// After an input: takes up the battles it brought, or the step.
    pub(super) fn show_battles(&mut self, look: Look) {
        let step = self.battles.step.take();
        if self.watching() {
            return;
        }
        let Some(l) = &mut self.loaded else { return };
        let mut fights = l.session.take_fights();
        if fights.is_empty() {
            if let Some(step) = step.filter(|_| !self.shows_no_steps()) {
                self.show_own_step(step);
            }
            return;
        }
        if self.shows_no_steps() {
            return self.log_battles(&fights);
        }
        let all = fights.clone();
        fights.drain(..fights.len().saturating_sub(MOST));
        self.show_fights(fights, look, Instant::now());
        // After the pictures are drawn, whose list of events must not tell the end before it.
        self.log_battles(&all);
    }

    /// The window has another size.
    pub(super) fn stage_anew(&mut self) {
        if let Some(shown) = self.battles.shown.take() {
            if !shown.fights.is_empty() {
                self.battles.serial -= 1;
                self.show_fights(shown.fights, shown.look, shown.begun);
            }
        }
    }

    /// Words of one's own battles for the messages of the turn; those of the others' turn are told there already.
    fn log_battles(&mut self, fights: &[Fight]) {
        let Some(v) = self.whole_view() else { return };
        for f in fights {
            if f.attacker.owner != v.observation.civ && self.own_list() {
                continue;
            }
            let words = self.battle_words(&v, f).join(" ");
            self.notice_log.push((v.observation.turn, words.clone()));
            if f.attacker.owner == v.observation.civ {
                self.list_event_at(&v, &words, f.at);
            }
        }
        let excess = self.notice_log.len().saturating_sub(MESSAGE_LOG_CAP);
        self.notice_log.drain(..excess);
    }

    /// Who won, what is left of the winner, what fell with the loser, and a promotion.
    pub(super) fn battle_words(&self, v: &HumanView, f: &Fight) -> Vec<String> {
        let me = v.observation.civ;
        let name = |kind: u8| self.item_name(kind as i8);
        let who = |side: &Side| match side.owner == me {
            true => format!("our {}", name(side.kind)),
            false => {
                let of = self.civ_words(side.owner).1;
                let of = if of.is_empty() { of } else { of + " " };
                format!("the {of}{}", name(side.kind))
            }
        };
        let city = v.observation.cities.iter().find(|c| (c.x, c.y) == f.at);
        let place = city.map_or_else(String::new, |c| format!(" at {}", c.name));
        let attacker = who(&f.attacker);
        if let Some(worked) = f.nuclear {
            if !worked {
                return vec![format!(
                    "{} does not reach its target{place}.",
                    capital(&attacker)
                )];
            }
            let mut lines = vec![format!("{} strikes{place}.", capital(&attacker))];
            // Of the others only what the person's own missile did.
            let told = f
                .fell
                .iter()
                .filter(|u| u.1 == me || f.attacker.owner == me);
            let fell: Vec<_> = told.map(|u| name(u.0)).collect();
            if !fell.is_empty() {
                lines.push(format!("Destroyed: {}.", counted(&fell)));
            }
            return lines;
        }
        let Some(defender) = &f.defender else {
            return vec![format!("{} attacks{place}.", capital(&attacker))];
        };
        let other = who(defender);
        let Some(won) = f.attacker_won else {
            let line = format!(
                "{} and {other} fight{place}: both still stand.",
                capital(&attacker)
            );
            return vec![line];
        };
        let (winner, loser) = match won {
            true => (&f.attacker, defender),
            false => (defender, &f.attacker),
        };
        let does = match (loser.owner == me, won) {
            (true, _) => format!("{} falls to {}{place}.", capital(&who(loser)), who(winner)),
            (false, true) => format!("{} beats {}{place}.", capital(&who(winner)), who(loser)),
            (false, false) => {
                format!(
                    "{} beats back {}{place}.",
                    capital(&who(winner)),
                    who(loser)
                )
            }
        };
        let mut lines = vec![does];
        let too = f.fell.iter().skip(1).any(|u| u.1 == winner.owner);
        lines.push(if too {
            format!("{} falls too.", capital(&who(winner)))
        } else if !winner.stands {
            format!("{} is used up.", capital(&who(winner)))
        } else {
            let (left, all) = (f.left, winner.hit_points);
            format!(
                "{} has {left} of {all} hit points left.",
                capital(&who(winner))
            )
        });
        let with: Vec<_> = (f.fell.iter().skip(1))
            .filter(|u| u.1 != winner.owner)
            .map(|u| name(u.0))
            .collect();
        if !with.is_empty() {
            lines.push(format!(
                "With it falls the whole stack: {}.",
                counted(&with)
            ));
        }
        if f.promoted {
            lines.push(format!(
                "{} is a veteran from now on.",
                capital(&who(winner))
            ));
        }
        lines
    }

    fn show_fights(&mut self, fights: Vec<Fight>, look: Look, begun: Instant) {
        // In the others' turn the next move waits; and what the order has opened stays behind the battle.
        let others = self.whole_view().is_none_or(|v| v.phase != Phase::Human);
        let boxed = self.modal.is_some() || self.city_open || others;
        let ends = (self.pan, self.map_shown);
        let kept = (self.inspect, self.pending_city_click);
        let (mut scenes, mut after, mut stops) = (Vec::new(), Vec::new(), Vec::new());
        let (mut at, last) = (0, fights.len() - 1);
        for (i, f) in fights.iter().enumerate() {
            // Where the order has left the map, or where it was before, if that will do.
            (self.pan, self.map_shown) = ends;
            if !self.comfortably_in_view(f.at, true) {
                (self.pan, self.map_shown) = (look.pan, look.map);
            }
            if !self.comfortably_in_view(f.at, true) {
                let (x, y) = self.show_map_of(f.at);
                self.center_on(x, y);
            }
            let elsewhere = (self.pan, self.map_shown) != ends;
            let mut pictures = match self.options.battles {
                true => self.fight_pictures(f),
                false => Vec::new(),
            };
            at += length(&pictures);
            stops.push(at);
            let me = self.whole_view().map(|v| v.observation.civ);
            let own = |s: &Side| Some(s.owner) == me;
            let mine = own(&f.attacker) || f.defender.as_ref().is_some_and(own);
            // Its frame is the first thing drawn.
            let draws = self.told_draws(f);
            let told = Picture {
                ms: if mine { TOLD } else { TOLD_OF_OTHERS },
                held: draws.first().and_then(|d| match *d {
                    Draw::Rect { x, y, w, h, .. } => Some((x, y, w, h)),
                    _ => None,
                }),
                draws,
            };
            if i == last && !boxed && !elsewhere {
                after.push(told);
            } else {
                let mut told = told;
                let mut draws = self.survivors(f);
                draws.append(&mut told.draws);
                at += told.ms;
                stops.push(at);
                pictures.push(Picture { draws, ..told });
            }
            if !pictures.is_empty() {
                let slots = [Some(f.attacker.slot), f.defender.as_ref().map(|d| d.slot)];
                scenes.push(Scene {
                    draws: self.screen_without(slots.into_iter().flatten().collect(), look.told),
                    pictures,
                });
            }
        }
        (self.pan, self.map_shown) = ends;
        (self.inspect, self.pending_city_click) = kept;
        stops.retain(|&stop| stop > 0);
        self.begin_play(scenes, after, stops, (true, boxed));
        if let Some(shown) = &mut self.battles.shown {
            (shown.fights, shown.look, shown.begun) = (fights, look, begun);
        }
    }

    fn begin_play(
        &mut self,
        scenes: Vec<Scene>,
        after: Vec<Picture>,
        stops: Vec<u32>,
        (holds, boxed): (bool, bool),
    ) {
        // While a program plays on every key and click is for that: it stops it, or is a key of its card.
        let waits = !self.program_plays_on();
        let (holds, boxed) = (holds && waits, boxed && waits);
        self.battles.serial += 1;
        let play = Play {
            serial: self.battles.serial,
            clip: self.map_rect(),
            moved: self.hand_moved(),
            scenes,
            after,
            stops,
            holds,
            boxed,
        };
        self.battles.shown = Some(Shown {
            play: Arc::new(play),
            begun: Instant::now(),
            fights: Vec::new(),
            look: Look {
                pan: self.pan,
                map: self.map_shown,
                told: self.chronicle.told(),
            },
        });
    }

    /// What goes on, and how long it has.
    pub(super) fn playing(&self) -> Option<(Arc<Play>, u32)> {
        let shown = self.battles.shown.as_ref()?;
        if self.battles.staging.is_some() {
            return None;
        }
        let gone = u32::try_from(shown.begun.elapsed().as_millis()).unwrap_or(u32::MAX);
        // The adapters may still show it under the pointer.
        let last = shown.play.whole_ms() + if shown.play.holds { LINGER } else { 0 };
        (gone < last).then(|| (shown.play.clone(), gone))
    }

    /// The screen without a box, and without the units in these places.
    /// The list has what it had after its first `told` entries: a promotion tells who won.
    fn screen_without(&mut self, slots: Vec<usize>, told: u64) -> Vec<Draw> {
        let held = self.chronicle.without_the_newest(told);
        let modal = self.modal.take();
        let open = std::mem::replace(&mut self.city_open, false);
        // The line at the foot tells the end as well.
        let status = std::mem::take(&mut self.status);
        self.battles.staging = Some(slots);
        let mut draws = self.frame().draws;
        // The next unit does not ask for its order meanwhile.
        for d in &mut draws {
            if let Draw::UnitSprite { blink, .. } | Draw::Cursor { blink, .. } = d {
                *blink = false;
            }
        }
        self.battles.staging = None;
        self.chronicle.put_back(held);
        (self.modal, self.city_open, self.status) = (modal, open, status);
        draws
    }

    /// The middle of a square on the ground, in the copy of the map nearest to the window's middle.
    pub(super) fn middle(&self, at: (u16, u16)) -> (f64, f64) {
        let (_, (x, y)) = split(at);
        let px = self.pan.0 + f64::from(x) * 32. * self.zoom;
        let py = self.pan.1 + f64::from(y) * 16. * self.zoom;
        let (mx, _, mw, _) = self.map_rect();
        let middle = mx + mw / 2.;
        let copies = self.view().map(|v| self.copies(&v.observation, px));
        let near = copies.unwrap_or_default().into_iter();
        let near = near.min_by(|a, b| (a - middle).abs().total_cmp(&(b - middle).abs()));
        (near.unwrap_or(px), py)
    }

    /// Where the attacker comes from, beside the square it attacks.
    fn way(&self, f: &Fight) -> ((f64, f64), (f64, f64)) {
        let there = self.middle(f.at);
        let across = self.across(f.attacker.at, f.at).clamp(-2., 2.);
        let down = f64::from(split(f.attacker.at).1 .1) - f64::from(split(f.at).1 .1);
        let from = (
            there.0 + across * 32. * self.zoom,
            there.1 + down.clamp(-2., 2.) * 16. * self.zoom,
        );
        (from, there)
    }

    fn fighters_draw(&self, draws: &mut Vec<Draw>, v: &HumanView, fighters: &[Fighter]) {
        // The nearer one over the other.
        let mut order: Vec<_> = fighters.iter().filter(|f| f.left > 0).collect();
        order.sort_by(|a, b| a.at.1.total_cmp(&b.at.1));
        for f in order {
            let share = f64::from(f.left) / f64::from(f.side.hit_points.max(1));
            let own = f.side.owner == v.observation.civ;
            self.fighter_draw(draws, f.side.kind, f.side.owner, own, share, f.at);
        }
    }

    /// An explosion, by its number from 0 on.
    fn blast_draw(&self, draws: &mut Vec<Draw>, (x, y): (f64, f64), n: u32) {
        let z = self.zoom;
        let y = y - 16. * z;
        // The game's own pictures are dark specks that hardly show on a unit: a flash lies behind them.
        let n = n.min(BLASTS - 1);
        let r = z * (5. + 1.2 * f64::from(n));
        let glow = ["e8", "e8", "d8", "c0", "a0", "70", "40", "20"][n as usize];
        for (r, color) in [(r, "#ff7a24"), (r * 0.6, "#ffe27a")] {
            let color = format!("{color}{glow}");
            draws.push(rect(x - r, y - r * 0.4, r * 2., r * 0.8, &color));
            draws.push(rect(x - r * 0.4, y - r, r * 0.8, r * 2., &color));
            draws.push(rect(x - r * 0.7, y - r * 0.7, r * 1.4, r * 1.4, &color));
        }
        let name = format!("blast-{n}");
        if self.atlas().is_some_and(|a| a.sprites.contains_key(&name)) {
            draws.push(Draw::Sprite {
                x: x - 16. * z,
                y: y - 16. * z,
                w: 32. * z,
                h: 32. * z,
                sprite: name,
            });
        }
    }

    fn cloud_draw(&self, draws: &mut Vec<Draw>, (x, y): (f64, f64), n: u32) {
        let z = self.zoom * 2.;
        if self.atlas().is_some_and(|a| a.has_clouds()) {
            draws.push(Draw::Sprite {
                x: x - 45.5 * z,
                y: y - 50. * z,
                w: 91. * z,
                h: 72. * z,
                sprite: format!("cloud-{n}"),
            });
            return;
        }
        let r = 16. * z * f64::from(n + 2) / f64::from(CLOUDS);
        let cap = y - r * 1.8;
        draws.push(rect(x - r * 0.25, cap, r * 0.5, r * 1.8, "#b8a58a"));
        draws.push(rect(x - r, cap - r * 0.4, r * 2., r * 0.8, "#e8c06a"));
        draws.push(rect(
            x - r * 0.6,
            cap - r * 0.7,
            r * 1.2,
            r * 1.4,
            "#ffe9a8",
        ));
    }

    fn fight_pictures(&self, f: &Fight) -> Vec<Picture> {
        let Some(v) = self.whole_view() else {
            return Vec::new();
        };
        let pace = if self.slides_fast() { 2 } else { 1 };
        let (from, there) = self.way(f);
        let on_the_way = |part: f64| {
            (
                from.0 + (there.0 - from.0) * part,
                from.1 + (there.1 - from.1) * part,
            )
        };
        let mut out = Vec::new();
        let attacker = |at, left| Fighter {
            side: &f.attacker,
            at,
            left,
        };
        let health = |s: &Side| s.hit_points - s.damage;
        if let Some(worked) = f.nuclear {
            let steps = APPROACH / PICTURE;
            for i in 1..=steps {
                let mut draws = Vec::new();
                let at = on_the_way(f64::from(i) / f64::from(steps));
                self.fighters_draw(&mut draws, &v, &[attacker(at, health(&f.attacker))]);
                let ms = PICTURE / pace;
                out.push(Picture {
                    ms,
                    draws,
                    held: None,
                });
            }
            let (all, whole) = if worked {
                (CLOUDS, CLOUD)
            } else {
                (BLASTS, FALL)
            };
            for n in 0..all {
                let mut draws = Vec::new();
                match worked {
                    true => self.cloud_draw(&mut draws, there, n),
                    false => self.blast_draw(&mut draws, there, n),
                }
                let ms = whole / all / pace;
                out.push(Picture {
                    ms,
                    draws,
                    held: None,
                });
            }
            return out;
        }
        let Some(defender) = &f.defender else {
            return out;
        };
        let (mut a, mut d) = (health(&f.attacker), health(defender));
        let both = |draws: &mut Vec<Draw>, at, a: i32, d: i32| {
            let fighters = [
                Fighter {
                    side: defender,
                    at: there,
                    left: d,
                },
                attacker(at, a),
            ];
            self.fighters_draw(draws, &v, &fighters);
        };
        // An attacker out of the dark is not told before it strikes.
        const CLOSE: f64 = 0.42;
        let steps = if f.hidden { 0 } else { APPROACH / PICTURE };
        for i in 1..=steps {
            let mut draws = Vec::new();
            let at = on_the_way(CLOSE * f64::from(i) / f64::from(steps));
            both(&mut draws, at, a, d);
            let ms = PICTURE / pace;
            out.push(Picture {
                ms,
                draws,
                held: None,
            });
        }
        let close = on_the_way(CLOSE);
        let together = f.blows.len().div_ceil(MOST_BLOWS).max(1);
        let groups = f.blows.chunks(together);
        let each = (BLOWS / (groups.len() as u32).max(1)).min(BLOW) / pace;
        for group in groups {
            let (mut on_a, mut on_d) = (false, false);
            for blow in group {
                match blow.attacker_hits {
                    true => (d, on_d) = (d - blow.damage, true),
                    false => (a, on_a) = (a - blow.damage, true),
                }
            }
            // Who falls does so after the last round.
            let (left_a, left_d) = (a.max(1), d.max(1));
            for (n, ms) in [(2, each / 2), (5, each - each / 2)] {
                let mut draws = Vec::new();
                both(&mut draws, close, left_a, left_d);
                for (hit, at) in [(on_a, close), (on_d, there)] {
                    if hit {
                        self.blast_draw(&mut draws, at, n);
                    }
                }
                out.push(Picture {
                    ms,
                    draws,
                    held: None,
                });
            }
        }
        let a_falls = f.fell.contains(&(f.attacker.kind, f.attacker.owner));
        let a_falls = a_falls || f.attacker_won == Some(true) && !f.attacker.stands;
        let d_falls = f.attacker_won == Some(true);
        for n in 0..BLASTS {
            if !a_falls && !d_falls {
                break;
            }
            let mut draws = Vec::new();
            let gone = |falls: bool, left: i32| match falls {
                true if n >= BLASTS / 2 => 0,
                _ => left.max(1),
            };
            both(&mut draws, close, gone(a_falls, a), gone(d_falls, d));
            for (falls, at) in [(a_falls, close), (d_falls, there)] {
                if falls {
                    self.blast_draw(&mut draws, at, n);
                }
            }
            let ms = FALL / BLASTS / pace;
            out.push(Picture {
                ms,
                draws,
                held: None,
            });
        }
        out
    }

    /// Who is still there, on its own square.
    fn survivors(&self, f: &Fight) -> Vec<Draw> {
        let mut draws = Vec::new();
        let Some(v) = self.whole_view() else {
            return draws;
        };
        let (from, there) = self.way(f);
        let hurt = |by_attacker: bool| -> i32 {
            let hits = f.blows.iter().filter(|b| b.attacker_hits == by_attacker);
            hits.map(|b| b.damage).sum()
        };
        let mut fighters = Vec::new();
        let sides = [
            (Some(&f.attacker), from, false),
            (f.defender.as_ref(), there, true),
        ];
        for (side, at, by) in sides {
            if let Some(side) = side.filter(|s| s.stands) {
                let left = side.hit_points - side.damage - hurt(by);
                fighters.push(Fighter { side, at, left });
            }
        }
        self.fighters_draw(&mut draws, &v, &fighters);
        draws
    }

    /// The plate at the square that says what happened.
    fn told_draws(&self, f: &Fight) -> Vec<Draw> {
        let mut draws = Vec::new();
        let Some(v) = self.whole_view() else {
            return draws;
        };
        let (mx, my, mw, mh) = self.map_rect();
        let room = 380f64.min(mw - 24.);
        let mut lines = Vec::new();
        for (i, line) in self.battle_words(&v, f).into_iter().enumerate() {
            let shade = if i == 0 {
                style::TEXT_BRIGHT
            } else {
                style::TEXT
            };
            let part = Part {
                bold: i == 0,
                ..Part::new(line, shade)
            };
            lines.extend(style::wrap_parts(&[part], WORDS, room));
        }
        let words = |line: &Vec<Part>| line.iter().map(|p| p.text.as_str()).collect::<String>();
        let widths = lines
            .iter()
            .map(|l| style::letters_width(&words(l), WORDS) * 1.06);
        let w = widths.fold(0., f64::max) + 28.;
        let step = f64::from(WORDS) + 5.;
        let h = lines.len() as f64 * step + 14.;
        let (px, py) = self.middle(f.at);
        let z = self.zoom;
        // Below both squares, or above their units where the map ends.
        let below = py + 38. * z;
        let y = match below + h + 6. <= my + mh {
            true => below,
            false => py - 74. * z - h,
        };
        let y = y.clamp(my + 6., (my + mh - h - 6.).max(my + 6.));
        let x = (px - w / 2.).clamp(mx + 6., (mx + mw - w - 6.).max(mx + 6.));
        let winner = match (f.attacker_won, &f.defender) {
            (Some(false), Some(d)) => d.owner,
            _ => f.attacker.owner,
        };
        draws.push(rect(x - 2., y - 2., w + 4., h + 4., edge(winner)));
        draws.push(rect(x, y, w, h, color(winner)));
        draws.push(rect(x + 5., y, w - 5., h, style::STATUS_BG));
        for (i, parts) in lines.into_iter().enumerate() {
            draws.push(Draw::Words {
                x: x + 15.,
                y: y + 8. + i as f64 * step,
                w: w - 20.,
                size: WORDS,
                edge: false,
                parts,
            });
        }
        draws
    }

    fn show_own_step(&mut self, (slot, from, to): Step) {
        // What the step has met is told at once.
        if self.modal.is_some() || self.city_open || split(to).0 != self.map_shown {
            return;
        }
        let Some(v) = self.view() else { return };
        let to = split(to).1;
        let at = |u: &&engine::player::UnitView| u.index == slot && (u.x, u.y) == to;
        let (Some(u), Phase::Human) = (v.observation.units.iter().find(at), v.phase) else {
            return;
        };
        let there = self.middle(to);
        if !self.in_view(there.0, there.1) {
            return;
        }
        let (w, h) = (32. * self.zoom, 16. * self.zoom);
        let dx = self.across(from, to) * w;
        let dy = (f64::from(split(from).1 .1) - f64::from(to.1)) * h;
        let whole = if self.slides_fast() { FAST_STEP } else { STEP };
        let steps = whole / PICTURE.min(whole / 3);
        let pictures = (0..steps).map(|i| {
            let left = 1. - f64::from(i) / f64::from(steps);
            let mut draws = Vec::new();
            let at = (there.0 + dx * left, there.1 + dy * left);
            self.unit_draw(&mut draws, &v, u, at, self.zoom.min(1.));
            for d in &mut draws {
                if let Draw::UnitSprite { blink, .. } = d {
                    *blink = false;
                }
            }
            Picture {
                ms: whole / steps,
                draws,
                held: None,
            }
        });
        let pictures = pictures.collect();
        let draws = self.screen_without(vec![slot], self.chronicle.told());
        let scene = Scene { draws, pictures };
        self.begin_play(vec![scene], Vec::new(), Vec::new(), (false, false));
    }

    #[cfg(test)]
    pub(super) fn show_fights_for_tests(&mut self, fights: Vec<Fight>, look: Look) {
        self.show_fights(fights, look, Instant::now());
    }

    #[cfg(test)]
    pub(super) fn play_for_tests(&self) -> Option<Arc<Play>> {
        self.battles.shown.as_ref().map(|s| s.play.clone())
    }
}
