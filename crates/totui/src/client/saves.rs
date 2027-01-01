//! Saving and loading, and the game that was played last. The lists name a game by its scenario, side and date, which
//! stand beside the saved game ([`storage::About`]); older ones show what their first lines tell.

use super::storage::{About, LastGame, Saved};
use super::*;

/// From one saved game to the next in the list to load from.
const ROW_STEP: f64 = 41.;
const ROW_Y: f64 = 192.;
/// The same in the list beside the name of a new one, where they are only shown.
const SHOWN_Y: f64 = 318.;
const SHOWN_STEP: f64 = 25.;
const SHOWN: usize = 8;
const MOST_NAME: usize = 58;

/// As much of `words` as `room` holds, in any of the clients' faces.
pub(super) fn fit(words: &str, size: u32, room: f64) -> String {
    let wide = |w: &str| style::letters_width(w, size) * style::WIDEST;
    if wide(words) <= room {
        return words.into();
    }
    let mut out = String::new();
    for c in words.chars() {
        out.push(c);
        if wide(&format!("{out}…")) > room {
            out.pop();
            break;
        }
    }
    format!("{}…", out.trim_end())
}

/// How long ago something was, in words.
pub(super) fn ago(when: u64, now: u64) -> String {
    let counted = |n: u64, what: &str| match n {
        1 => format!("1 {what} ago"),
        n => format!("{n} {what}s ago"),
    };
    match now.saturating_sub(when) / 60 {
        0 => "just now".into(),
        m @ 1..=59 => counted(m, "minute"),
        m @ 60..=1439 => counted(m / 60, "hour"),
        m @ 1440..=2879 if m < 2880 => "yesterday".into(),
        m if m < 1440 * 60 => counted(m / 1440, "day"),
        m if m < 1440 * 730 => counted(m / (1440 * 30), "month"),
        m => counted(m / (1440 * 365), "year"),
    }
}

pub(super) fn now() -> u64 {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    since.map_or(0, |d| d.as_secs())
}

/// Words as a name for a file.
fn plain(words: &str) -> String {
    let letter = |c: char| if c.is_ascii_alphanumeric() { c } else { ' ' };
    let flat: String = (words.chars())
        .map(|c| {
            let small = crate::resources::gallery::folded(&c.to_string());
            match small.chars().next() {
                Some(s) if !c.is_ascii() && c.is_uppercase() => s.to_ascii_uppercase(),
                Some(s) if !c.is_ascii() => s,
                _ => c,
            }
        })
        .map(letter)
        .collect();
    flat.split_whitespace().collect::<Vec<_>>().join("-")
}

impl About {
    /// Its scenario, side and date in one line.
    pub(super) fn line(&self) -> String {
        let parts = [&self.title, &self.side, &self.date];
        let parts = parts.into_iter().filter(|p| !p.is_empty());
        parts.cloned().collect::<Vec<_>>().join(" · ")
    }
}

impl Client {
    /// The scenario's file that is played, within the installation.
    pub(super) fn scenario_path(&self) -> Option<String> {
        let origin = self.loaded.as_ref()?.session.scenario_origin()?;
        Some(origin.path.clone())
    }

    /// What the lists will say of the game that is played.
    pub(super) fn about_this_game(&self) -> Option<About> {
        let v = self.view()?;
        let l = self.loaded.as_ref()?;
        let scenario = self.scenario_path();
        let title = match &scenario {
            Some(path) => self.scenario_title(path),
            None => "A world of its own".into(),
        };
        let mut date = self.date_label(&v.observation);
        // Outside the game the era is said too, unless a script has words of its own.
        if let Some(d) = v.observation.date {
            let labels = l.resources.labels.as_ref();
            if date.as_ref() == Some(&engine::calendar::date_text(d.0, d.1, labels)) {
                date = Some(crate::resources::dates::told(d, labels));
            }
        }
        let standing = scenario.as_ref().map(|_| {
            let rule = result::installed_rule(&self.home);
            l.session.standing(rule).objectives
        });
        let held = standing.flatten().filter(|o| o.total > 0);
        Some(About {
            title,
            side: l.session.names_of(v.observation.civ).plural,
            date: date.unwrap_or_else(|| format!("turn {}", v.observation.turn)),
            held: held.map(|o| (o.own, o.total)),
            scenario,
            opponents: l.session.seats().to_string(),
            bytes: 0,
        })
    }

    /// Notes the game as the one played last; `save` is its saved game and how large that is. Without one it can only be
    /// begun anew. Best-effort: nothing in a game hangs on it.
    pub(super) fn remember_game(&mut self, save: Option<(&str, usize)>) {
        if self.watching() {
            return;
        }
        let Some(mut about) = self.about_this_game() else {
            return;
        };
        if let Some((name, bytes)) = save {
            about.bytes = bytes as u64;
            let _ = storage::save_about(&self.saves, name, &about);
        }
        let name = save.map(|s| s.0.to_string());
        if let Ok(last) = storage::remember_game(&self.saves, about, name) {
            self.last = Some(last);
        }
    }

    /// The saved game with which the last one goes on; `Err` says why it does not.
    pub(super) fn last_save(&self, last: &LastGame) -> Result<Option<Saved>, String> {
        let Some(name) = &last.save else {
            return Ok(None);
        };
        match storage::saved(&self.saves, name) {
            Some(save) if save.is_ours() => Ok(Some(save)),
            Some(save) => Err(format!(
                "It was saved by version {} and cannot go on in this one.",
                save.version
            )),
            None => Ok(None),
        }
    }

    /// A name that nobody has taken yet: the side and the date.
    pub(super) fn proposed_name(&self) -> String {
        let about = self.about_this_game().unwrap_or_default();
        let name = plain(&format!("{} {}", about.side, about.date));
        let name = name.get(..name.len().min(MOST_NAME)).unwrap_or_default();
        let name = match name.trim_matches('-') {
            "" => "game",
            name => name,
        };
        let taken = storage::list(&self.saves);
        let free = |n: &String| !taken.iter().any(|t| t.eq_ignore_ascii_case(n));
        let more = (2..10_000).map(|n| format!("{name}-{n}"));
        let mut names = std::iter::once(name.to_string()).chain(more);
        names.find(free).unwrap_or_else(|| name.into())
    }

    pub(super) fn open_save(&mut self) -> Result<(), String> {
        if self.watching() {
            return Err("A watched game is not saved; the same seed plays it again.".into());
        }
        if self.loaded.is_none() {
            return Err("Start a game first".into());
        }
        let name = self.proposed_name();
        self.save_list = storage::all_saved(&self.saves);
        self.open(Modal::Save);
        self.entry = name;
        Ok(())
    }

    /// The newest one that can go on is the choice beforehand.
    pub(super) fn open_load(&mut self) {
        self.save_list = storage::all_saved(&self.saves);
        self.open(Modal::Load);
        let first = self.save_list.iter().find(|s| s.is_ours());
        self.entry = first.map(|s| s.name.clone()).unwrap_or_default();
        self.focus_button = self
            .buttons()
            .iter()
            .position(|b| matches!(b.action, Action::Accept))
            .unwrap_or(0);
    }

    pub(super) fn save_game(&mut self) -> Result<(), String> {
        let l = self.loaded.as_ref().ok_or("Start a game first")?;
        if let Some(why) = l.session.gave_up() {
            return Err(why.into());
        }
        let text = l.session.checkpoint(&l.identity);
        let name = self.entry.clone();
        if let Some(snapshot) = &l.scenario_snapshot {
            storage::save_scenario(&self.saves, &name, &text, snapshot)?;
        } else {
            storage::save(&self.saves, &name, &text)?;
        }
        self.remember_game(Some((&name, text.len())));
        self.status = format!("Game saved: {name}");
        Ok(())
    }

    /// Opens the saved game `name` in the place of the one that is played.
    pub(super) fn load_game(&mut self, name: &str) -> Result<(), String> {
        let text = storage::load(&self.saves, name)?;
        if let Some(s) = storage::saved(&self.saves, name).filter(|s| !s.is_ours()) {
            // Those against the original's AI are refused with a box of their own.
            let original = text.lines().take(6).any(|l| l == "policy original-units-1");
            if !s.version.is_empty() && !original {
                return Err(format!(
                    "{name} was saved by version {} of ToTEngine and cannot go on in this one, {}.",
                    s.version,
                    env!("CARGO_PKG_VERSION")
                ));
            }
        }
        self.write_the_record();
        let scenario = HumanSession::checkpoint_scenario(&text);
        let kind = HumanSession::checkpoint_kind(&text);
        let pack = HumanSession::checkpoint_pack(&text);
        let mut without = None;
        let mut focus = None;
        if let Some(origin) = &scenario {
            focus = self.restore_scenario(origin, &text)?;
        } else if let Some(l) = self
            .loaded
            .as_mut()
            .filter(|l| l.session.scenario_origin().is_none())
            .filter(|l| l.session.kind() == kind && l.session.pack() == pack)
        {
            let files = Some((&[][..], l.resources.kind_events()));
            let rules = l.resources.rules.clone();
            let restored = HumanSession::restore_with(rules, &l.identity, &text, files)?;
            l.session = restored;
            self.reset_notices();
            self.hearing.a_save_is_loaded();
        } else {
            let packed = match pack {
                Some(pack) => self.modpack_of_a_save(pack, kind)?,
                None => None,
            };
            let (resources, atlas) = match packed {
                Some(packed) => packed,
                None => {
                    without = pack;
                    self.load_kind(kind)?
                }
            };
            let identity = resources.identity();
            let files = Some((&[][..], resources.kind_events()));
            let rules = resources.rules.clone();
            let session = HumanSession::restore_with(rules, &identity, &text, files)?;
            let others = maps::others(&resources)?;
            self.map_shown = 0;
            let assets = storage::nonce()?;
            self.reset_notices();
            self.hearing.a_save_is_loaded();
            self.loaded = Some(Loaded {
                resources,
                atlas,
                identity,
                session,
                scenario_snapshot: None,
                files_shown: None,
                first_files: None,
                city_styles: Default::default(),
                civ_titles: Default::default(),
                others,
            });
            self.assets = assets;
        }
        self.together = None;
        self.take_up_the_record();
        // What the save lacks was not lost: the great news begin anew.
        self.great = Default::default();
        self.saved_turn = None;
        self.recruits.clear();
        self.report_return = None;
        if !self.city_open {
            self.city_panel = CityPanel::Info;
            self.first_city_pages();
        }
        self.advancing = false;
        self.active = focus;
        self.city = None;
        self.refresh();
        if let Some(city) = self.view().and_then(|v| v.production_context_city) {
            self.city = Some(city);
            self.city_open = true;
        }
        self.schedule_unit(None, focus.is_none());
        self.center();
        self.remember_game(Some((name, text.len())));
        self.status = match self.scenario_path() {
            Some(path) => format!("Loaded: {name} ({})", self.scenario_title(&path)),
            None => format!("Loaded: {name}"),
        };
        if let Some(pack) = without {
            let pack = pack.name.as_str();
            self.status +=
                &format!(". The modpack {pack} is not here; the usual pictures are shown.");
        }
        Ok(())
    }

    /// The hero's button: the last game goes on where it was saved.
    pub(super) fn continue_last(&mut self) -> Result<(), String> {
        let last = self.last.as_ref().and_then(|l| l.save.clone());
        self.load_game(&last.ok_or("There is no saved game to go on with")?)?;
        self.modal = None;
        self.required();
        Ok(())
    }

    fn loadable(&self) -> impl Iterator<Item = (usize, &Saved)> {
        let page = self.save_list.iter().skip(self.page * LOAD_ROWS);
        page.take(LOAD_ROWS).enumerate()
    }

    pub(super) fn load_buttons(&self) -> Vec<Button> {
        let button = |x, y, w, h, label: &str, action| Button {
            x,
            y,
            w,
            h,
            label: label.into(),
            action,
        };
        let rows = self.loadable().filter(|(_, s)| s.is_ours());
        let mut out: Vec<Button> = rows
            .map(|(row, s)| {
                let y = ROW_Y + row as f64 * ROW_STEP;
                button(212., y, 600., 38., &s.name, Action::Slot(s.name.clone()))
            })
            .collect();
        if self.save_list.len() > LOAD_ROWS {
            out.push(button(212., 529., 120., 28., "Previous", Action::Page(-1)));
            out.push(button(352., 529., 120., 28., "Next page", Action::Page(1)));
        }
        out
    }

    /// What a saved game is, for its row.
    fn saved_words(save: &Saved) -> String {
        match (&save.about, &save.scenario) {
            (Some(about), _) => about.line(),
            (None, Some(path)) => {
                let file = path.rsplit('/').next().unwrap_or(path);
                file.rsplit_once('.').map_or(file, |f| f.0).to_string()
            }
            (None, None) => String::new(),
        }
    }

    fn row_words(&self, row: usize, s: &Saved, draws: &mut Vec<Draw>) {
        let y = ROW_Y + row as f64 * ROW_STEP;
        let color = if s.is_ours() {
            [style::text_bright(), style::text()]
        } else {
            [style::band_edge(); 2]
        };
        let when = ago(s.when, now());
        let wide = style::letters_width(&when, style::TYPE_SMALL) * style::WIDEST;
        draws.push(text(
            804. - wide,
            y + 4.,
            &when,
            style::TYPE_SMALL,
            color[1],
        ));
        let name = fit(&s.name, style::TYPE_BODY, 580. - wide);
        draws.push(text(219., y + 2., &name, style::TYPE_BODY, color[0]));
        let mut words = Self::saved_words(s);
        if !s.is_ours() {
            let of = match s.version.as_str() {
                "" => "not a game of ToTEngine".into(),
                v => format!("of version {v}, cannot go on in this one"),
            };
            words = if words.is_empty() {
                of
            } else {
                format!("{of} · {words}")
            };
        }
        let words = fit(&words, style::TYPE_SMALL, 586.);
        draws.push(text(219., y + 21., &words, style::TYPE_SMALL, color[1]));
    }

    /// The rows' own look, over the plain buttons that they are.
    pub(super) fn load_row(&self, b: &Button, focused: bool, draws: &mut Vec<Draw>) {
        let Action::Slot(name) = &b.action else {
            return;
        };
        let chosen = *name == self.entry;
        let fill = if chosen || focused {
            style::select()
        } else {
            style::quiet_key()
        };
        style::button(draws, b.x, b.y, b.w, b.h, fill, focused);
        let start = draws.len();
        if let Some((row, s)) = self.loadable().find(|(_, s)| s.name == *name) {
            self.row_words(row, s, draws);
        }
        shift(&mut draws[start..], self.dx());
    }

    pub(super) fn saves_draws(&self, modal: &Modal, draws: &mut Vec<Draw>) {
        let small = |x, y, words: &str, room, color| {
            text(
                x,
                y,
                &fit(words, style::TYPE_SMALL, room),
                style::TYPE_SMALL,
                color,
            )
        };
        if matches!(modal, Modal::Load) {
            if self.save_list.is_empty() {
                let none = "No game is saved yet.";
                draws.push(text(
                    219.,
                    ROW_Y + 8.,
                    none,
                    style::TYPE_BODY,
                    style::text(),
                ));
            }
            for (row, s) in self.loadable().filter(|(_, s)| !s.is_ours()) {
                self.row_words(row, s, draws);
            }
            return;
        }
        let hint = "Letters, numbers, - and _ make a name. Enter saves the game under this one.";
        draws.push(small(212., 204., hint, 600., style::text()));
        if self.save_list.is_empty() {
            return;
        }
        draws.push(text(
            212.,
            SHOWN_Y - 28.,
            "Saved already",
            style::TYPE_BODY,
            style::text_bright(),
        ));
        for (row, s) in self.save_list.iter().take(SHOWN).enumerate() {
            let y = SHOWN_Y + row as f64 * SHOWN_STEP;
            draws.push(small(212., y, &s.name, 190., style::text_bright()));
            draws.push(small(410., y, &Self::saved_words(s), 290., style::text()));
            draws.push(small(708., y, &ago(s.when, now()), 104., style::text()));
        }
        let more = self.save_list.len().saturating_sub(SHOWN);
        if more > 0 {
            let y = SHOWN_Y + SHOWN as f64 * SHOWN_STEP;
            draws.push(small(
                212.,
                y,
                &format!("and {more} more"),
                600.,
                style::text(),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn how_long_ago_is_said_in_words() {
        for (seconds, words) in [
            (0, "just now"),
            (60, "1 minute ago"),
            (3599, "59 minutes ago"),
            (3600, "1 hour ago"),
            (86_399, "23 hours ago"),
            (86_400, "yesterday"),
            (172_800, "2 days ago"),
            (86_400 * 90, "3 months ago"),
            (86_400 * 365 * 3, "3 years ago"),
        ] {
            assert_eq!(ago(1_000, 1_000 + seconds), words);
        }
        assert_eq!(ago(9, 1), "just now");
    }

    #[test]
    fn names_for_files_are_plain_and_words_keep_to_their_room() {
        assert_eq!(plain("West Romans May 430"), "West-Romans-May-430");
        assert_eq!(plain("Éduens, 52 B.C."), "Eduens-52-B-C");
        assert_eq!(plain("秦"), "");
        assert_eq!(fit("Rome", 16, 100.), "Rome");
        let cut = fit(&"W".repeat(90), 16, 100.);
        assert!(cut.ends_with('…') && style::letters_width(&cut, 16) <= 100.);
    }
}
