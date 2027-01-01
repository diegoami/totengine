//! Great news has a box of its own with a picture from the installation: a city lost or taken, a wonder finished, a civil war,
//! a people destroyed. The original has such a box, "City captured", with picture 70 or 71 of `Tiles.dll` as the person's
//! people know Electricity or not (`0x4f12fb`, `0x53dfae` and `0x4c571f`, static); for the others the pictures are chosen by
//! us. Everything else stays in the list of events, and the list has these too.
//!
//! What has happened is told from what the person's view had before and has now, for every kind of opponent alike: nothing
//! that the view or the reports F7 and F9 do not show.
use super::*;
use engine::human::{Dispatch, Report, Work};
use std::collections::BTreeSet;

const ELECTRICITY: usize = 37;
/// A box that goes by itself is there for so long at least.
const MOMENT: std::time::Duration = std::time::Duration::from_secs(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Lost,
    Taken,
    CivilWar,
    Destroyed,
    Wonder,
}

/// The words of the first dispatch that a test picks out.
type FirstWords<'a> = dyn Fn(&dyn Fn(&Dispatch) -> bool) -> Option<String> + 'a;

impl Kind {
    fn title(self) -> &'static str {
        match self {
            Self::Lost => "We have lost a city",
            Self::Taken => "A city is ours",
            Self::CivilWar => "Civil war",
            Self::Destroyed => "The end of a people",
            Self::Wonder => "A Wonder of the World",
        }
    }

    /// Its picture in `Tiles.dll`: the siege, the riot, the fireworks.
    fn picture(self) -> u32 {
        match self {
            Self::Lost | Self::Taken | Self::Destroyed => 70,
            Self::CivilWar => 72,
            Self::Wonder => 74,
        }
    }
}

/// One box: all news of one kind that came at once.
#[derive(Debug, Clone)]
pub(super) struct News {
    kind: Kind,
    pub(super) title: String,
    pub(super) lines: Vec<String>,
    /// Where it happened, with its map.
    at: Option<(u16, u16)>,
}

/// What one knew when the view was looked at last.
#[derive(Debug, Clone, Default)]
struct Known {
    /// Own cities by slot and id: name and place.
    own: BTreeMap<(usize, u32), (String, (u16, u16))>,
    /// The others' as far as they are known: whose.
    foreign: BTreeMap<(usize, u32), u8>,
    wonders: BTreeSet<u8>,
    contacts: BTreeMap<u8, String>,
    alive: BTreeSet<u8>,
}

#[derive(Debug, Clone, Default)]
pub(super) struct Watcher {
    known: Option<Known>,
    revision: u64,
    dispatches: u64,
    waiting: std::collections::VecDeque<News>,
    /// The box that is to go by itself, by its number, and since when it is there.
    shown: Option<(u64, std::time::Instant)>,
}

#[cfg(test)]
impl News {
    pub(super) fn for_tests(title: &str) -> Self {
        Self {
            kind: Kind::Taken,
            title: title.into(),
            lines: vec!["It is so.".into()],
            at: None,
        }
    }
}

#[cfg(test)]
impl Watcher {
    pub(super) fn a_moment_later(&mut self) {
        let (id, since) = self.shown.expect("a box");
        self.shown = Some((id, since - std::time::Duration::from_secs(20)));
    }

    /// A test changes the world without an order.
    pub(super) fn look_again(&mut self) {
        self.revision = u64::MAX;
    }
}

impl Client {
    /// The picture of a box, where the installation has it.
    pub(super) fn great_picture(&self, news: &News) -> Option<String> {
        let atlas = self.atlas()?;
        let techs = self.view()?.observation.techs;
        let modern = techs[ELECTRICITY / 8] >> (ELECTRICITY % 8) & 1;
        let number = news.kind.picture() + u32::from(modern);
        let there = atlas.backdrops.contains_key(&number);
        there.then(|| format!("{}{number}", atlas::NEWS))
    }

    fn known_now(&self, v: &HumanView) -> Known {
        let me = v.observation.civ;
        let cities = || v.known_cities.iter().zip(&v.observation.cities);
        let own = cities().filter(|(_, c)| c.owner == me);
        let foreign = cities().filter(|(_, c)| c.owner != me);
        let session = self.loaded.as_ref().map(|l| &l.session);
        let wonders = session.map(|s| s.any_report(ReportFamily::Wonders));
        let wonders = match wonders {
            Some(Report::WorldWonders(rows)) => rows.iter().map(|r| r.wonder).collect(),
            _ => BTreeSet::new(),
        };
        let alive = session.map(|s| s.any_report(ReportFamily::Score));
        let alive = match alive {
            Some(Report::Score { rows, .. }) => rows.iter().map(|r| r.civ).collect(),
            _ => BTreeSet::new(),
        };
        let name = |civ: u8| session.map_or_else(String::new, |s| s.names_of(civ).plural);
        let met = v.contacts.iter().map(|c| c.civilization);
        Known {
            own: own
                .map(|(e, c)| ((e.slot, e.id), (c.name.clone(), (c.x, c.y))))
                .collect(),
            foreign: foreign.map(|(e, c)| ((e.slot, e.id), c.owner)).collect(),
            wonders,
            contacts: met.map(|civ| (civ, name(civ))).collect(),
            alive,
        }
    }

    /// Looks whether something great has happened since the last look, and opens the next box when nothing else is open.
    pub(super) fn hear_great_news(&mut self, v: &HumanView) {
        // While the others move, also where one of them waits for an answer, all is told at the end of their turn.
        let in_between = matches!(
            v.decision,
            Some(
                Decision::Ransom { .. }
                    | Decision::Emissary { .. }
                    | Decision::Audience { .. }
                    | Decision::Script { .. }
            )
        );
        if self.watching() || v.phase == Phase::Opponents || in_between {
            return;
        }
        if self.great.known.is_none() || self.great.revision != v.revision {
            let now = self.known_now(v);
            let fresh = v.dispatch_serial.saturating_sub(self.great.dispatches);
            let fresh = usize::try_from(fresh).unwrap_or(0).min(v.dispatches.len());
            let before = self.great.known.take();
            if let Some(before) = before.filter(|_| self.options.great_news) {
                let told = &v.dispatches[v.dispatches.len() - fresh..];
                let news = self.what_happened(v, &before, &now, told);
                self.great.waiting.extend(news);
            }
            self.great.known = Some(now);
            (self.great.revision, self.great.dispatches) = (v.revision, v.dispatch_serial);
        }
        let quiet = self.modal.is_none() && !self.city_open && self.menu.is_none();
        if quiet {
            if let Some(news) = self.great.waiting.pop_front() {
                self.open(Modal::Great(news));
            }
        }
    }

    fn what_happened(
        &self,
        v: &HumanView,
        before: &Known,
        now: &Known,
        told: &[Dispatch],
    ) -> Vec<News> {
        type Line = (Kind, String, Option<(u16, u16)>);
        let mut found: Vec<Line> = Vec::new();
        let people = |civ: u8| {
            let name = self.loaded.as_ref().map(|l| l.session.names_of(civ).plural);
            name.unwrap_or_default()
        };
        // The original's own words, where its players told of it.
        let words = |fits: &dyn Fn(&Dispatch) -> bool| {
            let d = told.iter().find(|d| fits(d))?;
            Some(self.dispatch_text(v, d).1)
        };
        for (key, (name, at)) in &before.own {
            if now.own.contains_key(key) {
                continue;
            }
            let ours = match now.foreign.get(key) {
                Some(&civ) => format!("The {} have taken {name}.", people(civ)),
                None => format!("{name} is no more."),
            };
            let same =
                |d: &Dispatch| matches!(d, Dispatch::CityLost { at: there, .. } if there == at);
            found.push((Kind::Lost, words(&same).unwrap_or(ours), Some(*at)));
        }
        for (key, (name, at)) in &now.own {
            if let Some(&civ) = before.foreign.get(key) {
                let line = format!("{name} is ours. It belonged to the {}.", people(civ));
                found.push((Kind::Taken, line, Some(*at)));
            }
        }
        // A people that was not there has cities of another now.
        for &rebels in now.alive.difference(&before.alive) {
            let from = now.foreign.iter().find_map(|(key, &civ)| {
                let old = before.foreign.get(key).copied();
                old.filter(|&old| civ == rebels && old != rebels)
            });
            let same =
                |d: &Dispatch| matches!(d, Dispatch::CivilWar { rebels: r, .. } if *r == rebels);
            let ours = from.map(|old| {
                format!(
                    "The {} are divided: the {} go their own way from now on.",
                    people(old),
                    people(rebels)
                )
            });
            if let Some(line) = words(&same).or(ours) {
                found.push((Kind::CivilWar, line, None));
            }
        }
        for (civ, name) in &before.contacts {
            if !now.alive.contains(civ) || people(*civ) != *name {
                let same =
                    |d: &Dispatch| matches!(d, Dispatch::CivDestroyed { civ: c, .. } if c == civ);
                let line = words(&same).unwrap_or_else(|| format!("The {name} are no more."));
                found.push((Kind::Destroyed, line, None));
            }
        }
        for line in self.new_wonders(v, before, &words) {
            found.push((Kind::Wonder, line.0, line.1));
        }
        let mut news: Vec<News> = Vec::new();
        for (kind, line, at) in found {
            match news.iter_mut().find(|n| n.kind == kind) {
                Some(one) => one.lines.push(line),
                None => news.push(News {
                    kind,
                    title: kind.title().into(),
                    lines: vec![line],
                    at,
                }),
            }
        }
        for one in &mut news {
            // The place is shown of one alone.
            let many = one.lines.len();
            if many > 1 {
                one.at = None;
                match one.kind {
                    Kind::Lost => one.title = format!("We have lost {many} cities"),
                    Kind::Taken => one.title = format!("{many} cities are ours"),
                    _ => (),
                }
            }
            const MOST: usize = 5;
            let more = one.lines.len().saturating_sub(MOST);
            if more > 0 {
                one.lines.truncate(MOST);
                one.lines
                    .push(format!("And {more} more: see the list of events."));
            }
        }
        news
    }

    /// Wonders that nobody had: F7 tells everybody where they stand.
    fn new_wonders(
        &self,
        v: &HumanView,
        before: &Known,
        words: &FirstWords,
    ) -> Vec<(String, Option<(u16, u16)>)> {
        let Some(l) = &self.loaded else {
            return Vec::new();
        };
        let Report::WorldWonders(rows) = l.session.any_report(ReportFamily::Wonders) else {
            return Vec::new();
        };
        let me = v.observation.civ;
        let fresh = rows
            .into_iter()
            .filter(|r| !before.wonders.contains(&r.wonder));
        let one = |r: engine::human::WorldWonderRow| {
            let (slot, city, civ) = r.city?;
            let wonder = self.item_name(-(r.wonder as i8 + 40));
            let known = v.observation.cities.iter().find(|c| c.index == slot);
            let at = known.map(|c| (c.x, c.y));
            if civ == me {
                return Some((format!("{city} has finished a great work: {wonder}."), at));
            }
            let same = |d: &Dispatch| matches!(d, Dispatch::Wonder { wonder: w, work: Work::Built, .. } if *w == r.wonder);
            let people = l.session.names_of(civ).plural;
            let ours = format!("The {people} have finished {wonder} in {city}.");
            Some((words(&same).unwrap_or(ours), at))
        };
        fresh.filter_map(one).collect()
    }

    /// The keys of the box: on, and to the place.
    pub(super) fn great_buttons(&self, news: &News) -> Vec<Button> {
        let place = news.at.map(|_| Button {
            x: 0.,
            y: 0.,
            w: 0.,
            h: 0.,
            label: "Show the place".into(),
            action: Action::GreatPlace,
        });
        place.into_iter().collect()
    }

    /// No such box comes any more; the list in the panel goes on telling.
    pub(super) fn show_no_great_news(&mut self) -> Result<(), String> {
        self.modal = None;
        self.great.waiting.clear();
        self.options.set_great(options::GreatNews::Not);
        self.status = "Great news has no box any more, only the list. \"Configure autoplay\" or Game Options brings it back.".into();
        self.options.save(&self.saves)
    }

    /// A box that is to be seen for a moment only is open.
    pub(super) fn great_news_passes(&self) -> bool {
        let moment = self.options.great() == options::GreatNews::Moment;
        moment && matches!(self.modal, Some(Modal::Great(_))) && !self.program_plays_on()
    }

    pub(super) fn let_great_news_pass(&mut self) {
        let since = match self.great.shown {
            Some((id, since)) if id == self.modal_id => since,
            _ => {
                let now = std::time::Instant::now();
                self.great.shown = Some((self.modal_id, now));
                now
            }
        };
        if since.elapsed() >= teller::reading(self.stops.pace).max(MOMENT) {
            self.modal = None;
        }
    }

    pub(super) fn show_great_place(&mut self) {
        let Some(Modal::Great(news)) = &self.modal else {
            return;
        };
        let at = news.at;
        self.modal = None;
        if let Some((map, (x, y))) = at.map(engine::several_maps::split) {
            self.show_map(map);
            self.center_on(x, y);
            self.inspect = Some((x, y));
        }
    }
}
