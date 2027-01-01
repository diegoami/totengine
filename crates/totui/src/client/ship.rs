//! Spaceships: the window with the picture, the figures and the launch (the original's `0x4ad0b7` and Spaceship Report
//! `0x5521e1`), which component or module a finished part becomes (`COMPONENT`, `MODULE`), and what there is to tell of
//! anybody's ship. The words are the installation's where it has them.

use super::*;
use crate::resources::ship_picture;
use engine::human::ShipSeen;
use engine::spaceship::{News, FIRST, LAUNCHED, LIMITS};

/// Each kind in the singular, by `Labels.txt` from 198 on (`0x5dd418`).
const KINDS: [&str; 6] = [
    "Structural",
    "Propulsion",
    "Fuel",
    "Habitation",
    "Life Support",
    "Solar Panel",
];
const LABELS: usize = 198;
const NO_LAUNCH: i32 = 0;
const LAUNCH: i32 = 1;

const PICTURE: (f64, f64, f64, f64) = (84., 150., 528., 396.);
const FIGURES_X: f64 = 632.;
/// Where the figures stand if the installation has no pictures.
const ALONE_X: f64 = 212.;
const OTHERS_Y: f64 = 552.;

/// The box of a question: the choice of a part if `decision` waits for one, else whether to launch.
#[derive(Clone)]
pub(super) struct ShipBox {
    decision: Option<u64>,
    pub(super) title: String,
    pub(super) lines: Vec<String>,
    pub(super) entries: Vec<(i32, String)>,
}

impl ShipBox {
    pub(super) fn decision(&self) -> Option<u64> {
        self.decision
    }
}

/// The window of one ship.
#[derive(Clone)]
pub(super) struct ShipView {
    civ: u8,
    title: String,
    figures: Vec<String>,
    notes: Vec<String>,
    /// The person may launch it.
    ready: bool,
    /// The civs that have a ship, if there are several.
    others: Vec<(u8, String)>,
    picture: Option<std::rc::Rc<(String, atlas::Sprite)>>,
}

impl ShipView {
    pub(super) fn across(&self) -> (f64, f64) {
        match self.picture {
            Some(_) => (60., 904.),
            None => (180., 664.),
        }
    }

    pub(super) fn picture(&self, name: &str) -> Option<&atlas::Sprite> {
        let picture = self.picture.as_ref()?;
        (picture.0 == name).then_some(&picture.1)
    }

    fn figures_x(&self) -> f64 {
        match self.picture {
            Some(_) => FIGURES_X,
            None => ALONE_X,
        }
    }
}

impl Client {
    fn ship_kind(&self, kind: usize) -> String {
        self.label(LABELS + kind, KINDS[kind])
    }

    pub(super) fn open_ship_part(&mut self, decision: u64, open: &[u8]) {
        let Some(l) = &self.loaded else { return };
        let parts = l.session.ship().parts;
        let component = open.iter().all(|&k| k < 3);
        let (key, ours, first) = match component {
            true => ("COMPONENT", "Select Spaceship Component", 1),
            false => ("MODULE", "Select Spaceship Module", 3),
        };
        let native = self.game_box(key).unwrap_or_default();
        let entry = |&k: &u8| {
            let kind = usize::from(k);
            let so_far = parts[kind].to_string();
            let words = kind.checked_sub(first);
            let words = words.and_then(|n| Some((n, native.options.get(n)?)));
            let words = words.map(|(n, w)| w.replace(&format!("%NUMBER{n}"), &so_far));
            let words = words.unwrap_or_else(|| format!("{} ({so_far} so far)", KINDS[kind]));
            let words: Vec<&str> = words.split_whitespace().collect();
            (i32::from(k), words.join(" "))
        };
        let asked = ShipBox {
            decision: Some(decision),
            entries: open.iter().map(entry).collect(),
            title: native.title.unwrap_or_else(|| ours.into()),
            lines: Vec::new(),
        };
        self.open(Modal::Ship(asked));
    }

    /// World, Spaceship: the person's own ship, else the first there is.
    pub(super) fn open_ship(&mut self) -> Result<(), String> {
        let l = self.loaded.as_ref().ok_or("Start a game first")?;
        if l.session.leaves_the_race_out() {
            return Err("This game has no space race: nobody can build a spaceship.".into());
        }
        if !l.session.has_ships() {
            return Err("This game has no spaceships.".into());
        }
        let me = l.session.view().observation.civ;
        let ships = l.session.ships();
        let ship = ships.iter().find(|s| s.civ == me).or(ships.first());
        let Some(ship) = ship else {
            let native = self.game_box("NOSPACESHIPS").map(|b| b.text.join(" "));
            let none = native.unwrap_or_else(|| "The space race has not yet begun!".into());
            return Err(format!(
                "{none} Parts can be built once the Apollo Program stands."
            ));
        };
        self.open_ship_of(ship.civ)
    }

    pub(super) fn open_ship_of(&mut self, civ: u8) -> Result<(), String> {
        let l = self.loaded.as_ref().ok_or("Start a game first")?;
        let ships = l.session.ships();
        let ship = ships.iter().find(|s| s.civ == civ);
        let ship = ship.ok_or("That civilization has no spaceship")?;
        let v = self.view().ok_or("Start a game first")?;
        let own = civ == v.observation.civ;
        let launched = ship.ship.flags & LAUNCHED != 0;
        let names = l.session.names_of(civ);
        let mut notes = Vec::new();
        let when = self.ship_date(ship.figures.arrival);
        if ship.ship.flags & FIRST != 0 {
            notes.push("It was the first to reach Alpha Centauri.".into());
        } else if launched {
            notes.push(format!("It is under way and arrives in {when}."));
        } else if ship.figures.chance == 0 {
            notes.push("It cannot be launched: it has no chance of success yet.".into());
        } else if own {
            notes.push(format!("Launched now it would arrive in {when}. No part can be added after the launch, and the ship is lost if your capital falls."));
        }
        if (1..6).any(|k| i32::from(ship.ship.parts[k]) > ship.carried[k]) {
            notes.push(
                "Parts that the structurals do not carry yet are shadows and do not count.".into(),
            );
        }
        let others = match ships.len() {
            1 => Vec::new(),
            _ => (ships.iter())
                .map(|s| (s.civ, l.session.names_of(s.civ).plural))
                .collect(),
        };
        let ready = own
            && !launched
            && ship.figures.chance > 0
            && v.phase == Phase::Human
            && v.decision.is_none();
        let view = ShipView {
            civ,
            title: format!("Spaceship · {}", names.plural),
            figures: self.ship_figures(ship),
            notes,
            ready,
            others,
            picture: self.ship_picture(ship),
        };
        self.open(Modal::ShipView(view));
        let close = |b: &Button| matches!(b.action, Action::Accept);
        self.focus_button = self.buttons().iter().position(close).unwrap_or(0);
        Ok(())
    }

    fn ship_picture(&self, seen: &ShipSeen) -> Option<std::rc::Rc<(String, atlas::Sprite)>> {
        let home = self.home.trim();
        if home.is_empty() {
            return None;
        }
        let library = ship_picture::library(Path::new(home))?;
        let burning = seen.ship.flags & LAUNCHED != 0;
        let picture = ship_picture::draw(&library, seen.ship.parts, seen.carried, burning)?;
        let mark = crate::resources::fingerprint(picture.as_raw());
        let sprite = atlas::Sprite {
            w: picture.width(),
            h: picture.height(),
            rgba: picture.into_raw(),
        };
        Some(std::rc::Rc::new((
            format!("{}{mark:016x}-ship", brief::TITLE),
            sprite,
        )))
    }

    /// The report's lines (`0x552328..0x55264b`).
    fn ship_figures(&self, seen: &ShipSeen) -> Vec<String> {
        let (ship, f) = (&seen.ship, &seen.figures);
        let mut lines: Vec<String> = (0..6)
            .map(|k| format!("{}: {} of {}", self.ship_kind(k), ship.parts[k], LIMITS[k]))
            .collect();
        lines.push(match ship.colonists {
            0 => "Population: none".into(),
            n => format!("Population: {n}0,000"),
        });
        let percent = |label, ours, n: i32| format!("{}: {}%", self.label(label, ours), n.min(100));
        lines.push(percent(204, "Support", f.life));
        lines.push(percent(205, "Energy", f.solar));
        lines.push(format!(
            "{}: {}00 {}",
            self.label(206, "Mass"),
            f.mass,
            self.label(209, "tons")
        ));
        // The original says "Fuel" of the tanks and of this.
        lines.push(format!("Fuel supply: {}%", f.fuel.min(100)));
        lines.push(format!(
            "{}: {}.{} {}",
            self.label(207, "Flight Time"),
            f.flight / 10,
            f.flight % 10,
            self.label(210, "years")
        ));
        lines.push(percent(208, "Prob. of Success", f.chance));
        lines
    }

    pub(super) fn ship_view_buttons(&self, view: &ShipView) -> Vec<Button> {
        let button = |x, y, w, h, label: String, action| Button {
            x,
            y,
            w,
            h,
            label,
            action,
        };
        let mut buttons = Vec::new();
        let left = view.across().0 + 24.;
        for (i, (civ, name)) in view.others.iter().enumerate() {
            let mark = if *civ == view.civ { "● " } else { "" };
            let x = left + i as f64 * 122.;
            let action = Action::ShipOf(*civ);
            buttons.push(button(
                x,
                OTHERS_Y,
                116.,
                28.,
                format!("{mark}{name}"),
                action,
            ));
        }
        if view.ready {
            let label = format!("{}…", self.label(213, "Launch"));
            let action = Action::AskLaunch;
            buttons.push(button(
                view.figures_x() + 200.,
                595.,
                108.,
                40.,
                label,
                action,
            ));
        }
        buttons.push(button(
            left,
            595.,
            240.,
            40.,
            "Close [Enter]".into(),
            Action::Accept,
        ));
        buttons
    }

    pub(super) fn ship_view_draws(&self, view: &ShipView, draws: &mut Vec<Draw>) {
        let left = view.across().0 + 24.;
        let title = &view.title;
        draws.push(text(
            left,
            119.,
            title,
            style::TYPE_TITLE,
            style::text_bright(),
        ));
        if let Some(picture) = &view.picture {
            let (x, y, w, h) = PICTURE;
            draws.push(Draw::Sprite {
                x,
                y,
                w,
                h,
                sprite: picture.0.clone(),
            });
        }
        let x = view.figures_x();
        let mut y = 150.;
        for line in &view.figures {
            draws.push(text(x, y, line, style::TYPE_BODY, style::text()));
            y += 21.;
        }
        let wide = if view.picture.is_some() { 308. } else { 600. };
        for note in &view.notes {
            y += 6.;
            let whole = watch::coloured(note, &[]);
            for line in style::wrap_parts(&whole, style::TYPE_SMALL, wide) {
                let line: String = line.iter().map(|p| p.text.as_str()).collect();
                draws.push(text(x, y, &line, style::TYPE_SMALL, style::text_dim()));
                y += 17.;
            }
        }
    }

    /// "Confirm spaceship launch" (`LAUNCH`, `0x5527be`).
    pub(super) fn ask_launch(&mut self) -> Result<(), String> {
        let l = self.loaded.as_ref().ok_or("Start a game first")?;
        let chance = l.session.ship_figures().chance.to_string();
        let native = self.game_box("LAUNCH");
        let native = native.filter(|b| b.options.len() == 2 && !b.text.is_empty());
        let (title, lines, options) = match native {
            Some(b) => (b.title, b.text, b.options),
            None => (
                None,
                vec!["Launch the spaceship? (%NUMBER0% chance of success)".into()],
                vec!["No".into(), "Launch it".into()],
            ),
        };
        let fill = |l: &String| l.replace("%NUMBER0", &chance).replace("%%", "%");
        let entries = [NO_LAUNCH, LAUNCH].into_iter().zip(options).collect();
        self.open(Modal::Ship(ShipBox {
            decision: None,
            title: title.unwrap_or_else(|| "Spaceship".into()),
            lines: lines.iter().map(fill).collect(),
            entries,
        }));
        Ok(())
    }

    /// The person's answer in the box.
    pub(super) fn answer_ship(&mut self, decision: Option<u64>) -> Result<(), String> {
        let choice = self.choice;
        if let Some(decision) = decision {
            let kind = choice.ok_or("Choose a part first")? as u8;
            self.modal = None;
            return self.order(Command::ShipPart { decision, kind });
        }
        self.modal = None;
        if choice == Some(LAUNCH) {
            self.order(Command::LaunchShip)?;
        }
        // It burns now, or stands as before.
        self.open_ship()
    }

    /// A date as the game writes it, months in a scenario that counts them.
    fn ship_date(&self, date: i32) -> String {
        let Some(l) = &self.loaded else {
            return date.to_string();
        };
        let style = l
            .session
            .view()
            .observation
            .date
            .map_or(engine::calendar::DateStyle::Years, |d| d.1);
        engine::calendar::date_text(date, style, l.resources.labels.as_ref())
    }

    /// One piece of news of a ship in the installation's words.
    fn ship_news(&self, one: News) -> String {
        let (civ, key, ours, when) = match one {
            News::Launched { civ, arrival } => (
                civ,
                "LAUNCHED",
                "%STRING0 launch a spaceship! Its arrival is expected in %NUMBER0.",
                self.ship_date(arrival.into()),
            ),
            News::Returns { civ } => (
                civ,
                "SPACERETURNS",
                "%STRING0 spaceship returns to Earth.",
                String::new(),
            ),
            News::Destroyed { civ } => (
                civ,
                "SPACEDESTROYED",
                "%STRING0 spaceship destroyed.",
                String::new(),
            ),
            News::Arrived { civ } => (
                civ,
                "EAGLEHASLANDED",
                "%STRING0 spaceship arrives on Alpha Centauri!",
                String::new(),
            ),
        };
        let words = self.game_box(key).map(|b| b.text.join(" "));
        let words = words
            .filter(|w| !w.is_empty())
            .unwrap_or_else(|| ours.into());
        let names = self.loaded.as_ref().map(|l| l.session.names_of(civ));
        let name = names.map(|n| match one {
            News::Launched { .. } => n.plural,
            _ => n.adjective,
        });
        words
            .replace("%STRING0", &name.unwrap_or_default())
            .replace("%NUMBER0", &when)
    }

    /// What has happened to ships since the last look: into the log and the list of the turn, or the box of its news.
    pub(super) fn hear_of_ships(&mut self, v: &HumanView) {
        let Some(l) = &self.loaded else { return };
        let news = l.session.ship_news().to_vec();
        let told = self.ships_told.replace(news.len()).unwrap_or(news.len());
        for one in news.into_iter().skip(told) {
            let line = self.ship_news(one);
            self.notice_log.push((v.observation.turn, line.clone()));
            if self.watching() {
                self.tell_event(&line);
            } else if self.own_list() {
                self.list_event(v, &line);
            } else {
                self.news.push(line);
            }
        }
    }

    /// What is told of the voyage that ended the game (`CENTAURI`, `0x45d539`).
    pub(super) fn voyage(&self) -> Vec<String> {
        let (Some(l), Some(b)) = (&self.loaded, self.game_box("CENTAURI")) else {
            return Vec::new();
        };
        let ship = l.session.ship();
        let (leader, _, _) = self.names();
        let people = format!("{}0,000", ship.colonists.max(0));
        let words = b.text.join(" ");
        let words = words
            .replace("%STRING0", &self.ship_date(ship.launched.into()))
            .replace("%STRING1", &people)
            .replace("%STRING2", &l.session.adjective())
            .replace("%STRING3", &self.ship_date(ship.arrival.into()))
            .replace("%STRING4", &leader);
        super::pedia::wrap(&words.replace('^', ""), 72)
    }
}
