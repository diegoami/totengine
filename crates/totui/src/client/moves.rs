//! "Show enemy moves", "No pause after enemy moves" and "Fast piece slide" (`@GAMEOPTIONS`): while the others play, the map
//! goes to each unit of theirs that moves in the person's sight, the unit slides there, and the game rests a moment.
//!
//! The original shows a move only with the first option (`0x60763b`, bit `0x10`, tested at `0x54f326`), or where it goes for
//! something of the person's; it rests (`0x550177`, `0x572658`) unless the second is on or Shift is held, and leaves out the
//! waits between the steps of the slide with the third (`0x537f7c`). The lengths here are ours. What is shown is what the
//! view has anyway: nothing out of sight is told.

use super::*;
use std::collections::HashMap;
use std::time::{Duration, Instant};

const SLIDE: Duration = Duration::from_millis(240);
const FAST: Duration = Duration::from_millis(60);
const REST: Duration = Duration::from_millis(250);
/// A sliding unit is drawn anew after so long.
const PICTURE: u32 = 30;

/// Where the others' units in sight stand, by their place in the game's list.
type Stands = HashMap<usize, (u8, (u16, u16))>;

/// A unit's place in the list, where it stood if that was seen, and where it stands.
type Step = (usize, Option<(u16, u16)>, (u16, u16));

/// One move that is on the screen.
#[derive(Debug, Clone)]
pub(super) struct Shown {
    slot: usize,
    /// None where the unit came out of the dark.
    from: Option<(u16, u16)>,
    to: (u16, u16),
    begun: Instant,
    slide: Duration,
    rest: Duration,
}

fn stands(session: &HumanSession) -> Stands {
    let o = session.view().observation;
    let others = o.units.iter().filter(|u| u.owner != o.civ);
    others.map(|u| (u.index, (u.owner, (u.x, u.y)))).collect()
}

/// The unit that is somewhere else now, or in sight for the first time.
fn moved(before: &Stands, after: &Stands) -> Option<Step> {
    let mut slots: Vec<_> = after.keys().copied().collect();
    slots.sort_unstable();
    slots.into_iter().find_map(|slot| {
        let (owner, to) = after[&slot];
        match before.get(&slot) {
            Some(&(was, from)) if was == owner => (from != to).then_some((slot, Some(from), to)),
            _ => Some((slot, None, to)),
        }
    })
}

/// So long the others play before the screen has its turn.
pub(super) const AT_ONCE: Duration = Duration::from_millis(40);

impl Client {
    /// Whether the last move is still on the screen; then the game waits.
    pub(super) fn shows_a_move(&mut self) -> bool {
        let Some(shown) = &self.shown_move else {
            return false;
        };
        if shown.begun.elapsed() < shown.slide + shown.rest {
            return true;
        }
        self.shown_move = None;
        false
    }

    /// Lets the others play `items` of their work, but no further than a move that is to be shown.
    pub(super) fn advance_to_a_move(&mut self, items: usize) {
        let shows = self.options.show_enemies && !self.shows_no_steps();
        let Some(l) = self.loaded.as_mut() else {
            return;
        };
        let look = |s: &HumanSession| match shows {
            true => stands(s),
            false => Stands::new(),
        };
        let mut before = look(&l.session);
        let mut seen = None;
        let begun = Instant::now();
        for done in 0..items {
            // That takes long: first the screen says so ([`Client::feedback`]).
            if done > 0 && l.session.scripts_are_next() {
                break;
            }
            if l.session.advance(1) == 0 || l.session.phase() != Phase::Opponents {
                break;
            }
            // A battle has its own pictures ([`super::battles`]).
            if l.session.has_fights() {
                return;
            }
            let after = look(&l.session);
            seen = moved(&before, &after);
            before = after;
            // In a large scenario an item can take ten milliseconds. How many are done at once changes nothing in the
            // game, and in between the window answers.
            if seen.is_some() || begun.elapsed() >= self.at_once {
                break;
            }
        }
        let Some((slot, from, to)) = seen else {
            return;
        };
        self.show_move(slot, from, to);
    }

    fn show_move(&mut self, slot: usize, from: Option<(u16, u16)>, to: (u16, u16)) {
        if !self.held() && !self.looks_around() && !self.comfortably_in_view(to, true) {
            let (x, y) = self.show_map_of(to);
            self.center_on(x, y);
        }
        let slide = if self.slides_fast() { FAST } else { SLIDE };
        let near = from.filter(|&from| self.slides(from, to));
        self.shown_move = Some(Shown {
            slot,
            from: near,
            to,
            begun: Instant::now(),
            slide: near.map_or(Duration::ZERO, |_| slide),
            rest: match self.options.no_pause || self.pace() == Some(watch::Speed::Fast) {
                true => Duration::ZERO,
                false => REST,
            },
        });
    }

    /// A step on the map, not a flight or a way to another map.
    pub(super) fn slides(&self, from: (u16, u16), to: (u16, u16)) -> bool {
        let ((a, (_, y)), (b, (_, y2))) = (
            engine::several_maps::split(from),
            engine::several_maps::split(to),
        );
        a == b && self.across(from, to).abs() <= 2. && y.abs_diff(y2) <= 2
    }

    /// How far `from` lies beside `to`, the shorter way round.
    pub(super) fn across(&self, from: (u16, u16), to: (u16, u16)) -> f64 {
        let dx = f64::from(from.0) - f64::from(to.0);
        let Some(o) = self.view().map(|v| v.observation) else {
            return dx;
        };
        let wide = f64::from(o.w2);
        match o.wraps && dx.abs() > wide / 2. {
            true => dx - wide * dx.signum(),
            false => dx,
        }
    }

    pub(super) fn shown_unit(&self) -> Option<usize> {
        self.shown_move.as_ref().map(|s| s.slot)
    }

    /// The unit that slides, and how far it is from its place, in pixels.
    pub(super) fn sliding(&self) -> Option<(usize, (f64, f64))> {
        let shown = self.shown_move.as_ref()?;
        let from = shown.from?;
        let gone = shown.begun.elapsed().as_secs_f64() / shown.slide.as_secs_f64().max(0.001);
        let left = 1. - gone.min(1.);
        let dy = f64::from(from.1) - f64::from(shown.to.1);
        let dx = self.across(from, shown.to);
        let (w, h) = (32. * self.zoom, 16. * self.zoom);
        Some((shown.slot, (dx * w * left, dy * h * left)))
    }

    /// How long the adapters wait before the next tick of the others' turn.
    pub(super) fn move_wait(&self) -> u32 {
        let Some(shown) = &self.shown_move else {
            return 0;
        };
        let gone = shown.begun.elapsed();
        if gone < shown.slide {
            return PICTURE;
        }
        (shown.slide + shown.rest).saturating_sub(gone).as_millis() as u32
    }

    #[cfg(test)]
    pub(super) fn show_a_move_for_tests(&mut self, slot: usize, from: (u16, u16), to: (u16, u16)) {
        self.show_move(slot, Some(from), to);
    }

    /// How long it slides and rests.
    #[cfg(test)]
    pub(super) fn shown_lengths_for_tests(&self) -> (Duration, Duration) {
        self.shown_move.as_ref().map(|s| (s.slide, s.rest)).unwrap()
    }

    /// The move on the screen has been there long enough.
    #[cfg(test)]
    pub(super) fn hurry_move(&mut self) -> Option<(usize, (u16, u16))> {
        let shown = self.shown_move.as_mut()?;
        shown.begun -= Duration::from_secs(5);
        Some((shown.slot, shown.to))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_move_is_a_place_that_is_another() {
        let at = |list: &[(usize, u8, u16)]| -> Stands {
            let one = |&(slot, owner, x): &(usize, u8, u16)| (slot, (owner, (x, 4)));
            list.iter().map(one).collect()
        };
        let before = at(&[(3, 2, 10), (7, 1, 20)]);
        assert_eq!(moved(&before, &before), None);
        assert_eq!(moved(&before, &at(&[(3, 2, 10)])), None, "gone from sight");
        let went = at(&[(3, 2, 10), (7, 1, 22)]);
        assert_eq!(moved(&before, &went), Some((7, Some((20, 4)), (22, 4))));
        let came = at(&[(3, 2, 10), (5, 2, 12), (7, 1, 20)]);
        assert_eq!(moved(&before, &came), Some((5, None, (12, 4))));
        // Another civ's unit in the place of a lost one is a new one.
        let new = at(&[(3, 4, 30), (7, 1, 20)]);
        assert_eq!(moved(&before, &new), Some((3, None, (30, 4))));
    }
}
