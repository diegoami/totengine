//! The person's spaceship: which component or module a finished part becomes, the page with its figures and the launch,
//! and what there is to tell of anybody's ship. The original's windows are its Spaceship Report and the boxes
//! COMPONENT, MODULE and LAUNCH; these are small boxes of our own ([`super::asking`]) with the same figures.

use super::*;
use engine::spaceship::{News, FIRST, LAUNCHED, LIMITS};

const KINDS: [&str; 6] = [
    "Structurals",
    "Propulsion",
    "Fuel",
    "Habitation",
    "Life Support",
    "Solar Panels",
];
const LAUNCH: i32 = 1;

/// The box: the choice of a part if `decision` waits for one, else the ship and its launch.
#[derive(Clone)]
pub(super) struct ShipBox {
    decision: Option<u64>,
    pub(super) title: &'static str,
    pub(super) lines: Vec<String>,
    pub(super) entries: Vec<(i32, String)>,
}

impl ShipBox {
    pub(super) fn decision(&self) -> Option<u64> {
        self.decision
    }
}

impl Client {
    pub(super) fn open_ship_part(&mut self, decision: u64, open: &[u8]) {
        let Some(l) = &self.loaded else { return };
        let parts = l.session.ship().parts;
        let entries = open.iter().map(|&k| {
            let kind = usize::from(k);
            (
                i32::from(k),
                format!("{} ({} so far)", KINDS[kind], parts[kind]),
            )
        });
        let component = open.iter().all(|&k| k < 3);
        let asked = ShipBox {
            decision: Some(decision),
            title: match component {
                true => "Select Spaceship Component",
                false => "Select Spaceship Module",
            },
            lines: Vec::new(),
            entries: entries.collect(),
        };
        self.open(Modal::Ship(asked));
    }

    /// World, Spaceship.
    pub(super) fn open_ship(&mut self) -> Result<(), String> {
        let l = self.loaded.as_ref().ok_or("Start a game first")?;
        if !l.session.has_ships() {
            return Err("This game has no spaceships.".into());
        }
        let ship = *l.session.ship();
        if ship.flags == 0 {
            return Err(
                "You have no spaceship. Its parts can be built once the Apollo Program stands."
                    .into(),
            );
        }
        let f = l.session.ship_figures();
        let counts = (0..6).map(|k| format!("{} {} of {}", KINDS[k], ship.parts[k], LIMITS[k]));
        let counts: Vec<String> = counts.collect();
        let years = format!("{}.{} years", f.flight / 10, f.flight % 10);
        let colonists = match ship.colonists {
            0 => "none".to_string(),
            n => format!("{n}0,000"),
        };
        let mut lines = vec![
            counts[..3].join(" · "),
            counts[3..].join(" · "),
            format!("Colonists: {colonists}. Mass: {}00 tons.", f.mass),
            format!(
                "Fuel {}%, life support {}%, solar energy {}%.",
                f.fuel.min(100),
                f.life.min(100),
                f.solar.min(100)
            ),
        ];
        if f.chance > 0 {
            lines.push(format!(
                "Flight: {years}. Chance of success: {}%.",
                f.chance
            ));
        }
        let mut entries = Vec::new();
        if ship.flags & LAUNCHED != 0 {
            let when = self.ship_date(f.arrival);
            lines.push(match ship.flags & FIRST {
                0 => format!("It is under way and arrives in {when}."),
                _ => "It was the first to reach Alpha Centauri.".into(),
            });
        } else if f.chance > 0 {
            let when = self.ship_date(f.arrival);
            lines.push(format!("Launched now it would arrive in {when}. No part can be added after the launch, and the ship is lost if your capital falls."));
            entries.push((LAUNCH, "Launch the spaceship".into()));
        } else {
            lines.push("It cannot be launched: it has no chance of success yet.".into());
        }
        self.open(Modal::Ship(ShipBox {
            decision: None,
            title: "Spaceship",
            lines,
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
        match choice {
            Some(LAUNCH) => self.order(Command::LaunchShip),
            _ => Ok(()),
        }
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

    /// What has happened to ships since the last look: into the log and the list of the turn, or the box of its news.
    pub(super) fn hear_of_ships(&mut self, v: &HumanView) {
        let Some(l) = &self.loaded else { return };
        let news = l.session.ship_news().to_vec();
        let told = self.ships_told.replace(news.len()).unwrap_or(news.len());
        for one in news.into_iter().skip(told) {
            let (civ, tail) = match one {
                News::Launched { civ, arrival } => {
                    let when = self.ship_date(arrival.into());
                    (
                        civ,
                        format!("spaceship is launched. Its arrival is expected in {when}."),
                    )
                }
                News::Returns { civ } => (
                    civ,
                    "spaceship returns to Earth: the capital is lost.".into(),
                ),
                News::Destroyed { civ } => {
                    (civ, "spaceship is destroyed: the capital is lost.".into())
                }
                News::Arrived { civ } => (civ, "spaceship arrives on Alpha Centauri!".into()),
            };
            let name = v.observation.civ_names.get(usize::from(civ)).cloned();
            let line = format!(
                "{}: {tail}",
                name.unwrap_or_else(|| format!("Civilization {civ}"))
            );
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
}
