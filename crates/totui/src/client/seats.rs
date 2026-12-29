//! Who plays whom in a watched scenario: a page of the start box with a bot for each civ, and the signs
//! that tell the bots apart in the picture. The person who plays has one policy against them, and
//! saves name one; so this is for watching only.
use super::scenario::ScenarioChoice;
use super::*;
use engine::lineup::LineUp;

/// What is clicked on the page, or to come to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Choice {
    Open,
    Back,
    /// The other bot for this civ.
    Civ(u8),
    /// The same bot for all.
    All(AiPolicy),
    /// A character for each civ that has one, and the original's AI for the others.
    Characters,
}

const FIRST: f64 = 240.;
const STEP: f64 = 38.;

/// The mark of a bot, in the page and in the legend.
pub(super) fn sign(bot: AiPolicy) -> &'static str {
    match bot {
        AiPolicy::OriginalUnits1 => "●",
        // Of the common signs every desktop font has (WGL4); a half-filled circle is not one.
        AiPolicy::Character1 => "◊",
        AiPolicy::BuiltIn2 => "□",
        _ => "○",
    }
}

/// The bots of a game, each with its sign when there are several.
pub(super) fn who(lineup: &LineUp) -> String {
    if let Some(bot) = lineup.alike() {
        return watch::bot_name(bot).into();
    }
    let mut bots: Vec<AiPolicy> = Vec::new();
    for bot in (1..8).map(|civ| lineup.of(civ)) {
        if !bots.contains(&bot) {
            bots.push(bot);
        }
    }
    bots.sort_by_key(|bot| match bot {
        AiPolicy::OriginalUnits1 => 0,
        AiPolicy::Character1 => 1,
        AiPolicy::BuiltIn2 => 2,
        _ => 3,
    });
    let named = |bot: &AiPolicy| format!("{} {}", sign(*bot), watch::bot_name(*bot));
    bots.iter().map(named).collect::<Vec<_>>().join(" · ")
}

/// The bot after this one at a click on `civ`'s; a character only where one is written.
fn next(bot: AiPolicy, civ: u8, characters: u8) -> AiPolicy {
    match bot {
        AiPolicy::OriginalUnits1 if characters >> civ & 1 != 0 => AiPolicy::Character1,
        AiPolicy::Character1 => AiPolicy::BuiltIn1,
        // Only here and by name: a person does not play against it yet.
        AiPolicy::BuiltIn1 => AiPolicy::BuiltIn2,
        _ => setup::other_opponents(bot),
    }
}

impl ScenarioChoice {
    /// Who plays each civ when the scenario is watched.
    pub(super) fn lineup(&self) -> LineUp {
        self.seats.unwrap_or_else(|| self.bot().into())
    }
}

/// What the page lists: a line about the game, and each civ with a word on it.
pub(super) struct Page {
    about: String,
    civs: Vec<(u8, String, String)>,
    lineup: LineUp,
    /// The civs with a character, a bit each, and those of them whose army is ToTEngine's own.
    characters: u8,
    our_armies: u8,
}

impl Page {
    pub(super) fn of_scenario(choice: &ScenarioChoice) -> Self {
        let civs = choice.preflight.civs.iter();
        let row = |c: &engine::scenario::ScenarioCiv| {
            let has = format!("{} cities, {} units", c.cities, c.units);
            (c.civ, c.name.clone(), has)
        };
        Self {
            about: choice.path.clone(),
            civs: civs.map(row).collect(),
            lineup: choice.lineup(),
            characters: choice.characters,
            our_armies: choice.our_armies,
        }
    }
}

impl Client {
    /// The page of the setup screen's new world, whose civs have only numbers yet.
    pub(super) fn world_page(&self) -> Page {
        let row = |civ| (civ, format!("Civilization {civ}"), String::new());
        Page {
            about: "A new world".into(),
            civs: (1..=self.civs).map(row).collect(),
            lineup: self.world_lineup(),
            characters: 0,
            our_armies: 0,
        }
    }

    /// Who plays each civ when the setup screen's new world is watched.
    pub(super) fn world_lineup(&self) -> LineUp {
        let chosen = self.world_seats.unwrap_or_else(|| self.opponents.into());
        // Only the civs that will be there count.
        let first = LineUp::from(chosen.of(1));
        (1..=self.civs).fold(first, |all, civ| all.with(civ, chosen.of(civ)))
    }

    pub(super) fn choose_seat(&mut self, what: Choice) {
        let changed = |lineup: LineUp, characters: u8| match what {
            Choice::Civ(civ) => Some(lineup.with(civ, next(lineup.of(civ), civ, characters))),
            Choice::All(bot) => Some(bot.into()),
            Choice::Characters => {
                let civs = (1..8).filter(|c| characters >> c & 1 != 0);
                let rest = LineUp::from(AiPolicy::OriginalUnits1);
                Some(civs.fold(rest, |all, civ| all.with(civ, AiPolicy::Character1)))
            }
            Choice::Open | Choice::Back => None,
        };
        if let Some(Modal::ScenarioStart(choice)) = &mut self.modal {
            match what {
                Choice::Open => choice.seats_open = choice.offers_original(),
                Choice::Back => choice.seats_open = false,
                _ => choice.seats = changed(choice.lineup(), choice.characters),
            }
        } else if matches!(self.modal, Some(Modal::WorldSeats)) {
            match what {
                Choice::Back => self.modal = None,
                Choice::Open => {}
                _ => self.world_seats = changed(self.world_lineup(), 0),
            }
        } else if self.modal.is_none() && self.loaded.is_none() && what == Choice::Open {
            self.open(Modal::WorldSeats);
        }
    }
}

pub(super) fn buttons(page: &Page) -> Vec<Button> {
    let button = |x: f64, y: f64, w: f64, label: String, what: Choice| Button {
        x,
        y,
        w,
        h: 30.,
        label,
        action: Action::Seats(what),
    };
    let mut heads: Vec<_> = [AiPolicy::OriginalUnits1, AiPolicy::BuiltIn1]
        .map(|bot| (format!("All: {}", watch::bot_name(bot)), Choice::All(bot)))
        .into();
    if page.characters != 0 {
        let sign = sign(AiPolicy::Character1);
        heads.insert(1, (format!("{sign} All characters"), Choice::Characters));
    }
    // Side by side over the page's 600 pixels.
    let step = 608. / heads.len() as f64;
    let head = |(i, (label, what)): (usize, (String, Choice))| {
        button(212. + i as f64 * step, 196., step - 8., label, what)
    };
    let mut out: Vec<Button> = heads.into_iter().enumerate().map(head).collect();
    for (i, (civ, name, _)) in page.civs.iter().enumerate() {
        let bot = page.lineup.of(*civ);
        // A character is one civilization's and bears its name.
        let label = match bot {
            AiPolicy::Character1 => format!("{} {name}, our character", sign(bot)),
            _ => format!("{} {}", sign(bot), watch::bot_name(bot)),
        };
        let y = FIRST + i as f64 * STEP;
        out.push(button(516., y, 296., label, Choice::Civ(*civ)));
    }
    out
}

pub(super) fn draws(page: &Page, draws: &mut Vec<Draw>) {
    let mut line = |x, y, words: &str, size, ink| draws.push(text(x, y, words, size, ink));
    let bright = style::TEXT_BRIGHT;
    line(212., 150., &page.about, style::TYPE_BODY, bright);
    let what = "For watching. A click on a civilization's bot changes it.";
    line(212., 172., what, style::TYPE_SMALL, style::TEXT);
    for (i, (_, name, has)) in page.civs.iter().enumerate() {
        let y = FIRST + i as f64 * STEP + 5.;
        line(218., y, name, style::TYPE_BODY, bright);
        line(352., y + 2., has, style::TYPE_SMALL, style::TEXT_DIM);
    }
    let y = FIRST + page.civs.len() as f64 * STEP + 8.;
    let mut notes = vec![
        "ToTEngine's own AI knows no treaties: it attacks whom it can, and a",
        "peace with it ends there. It builds no wonders, ships or aircraft.",
    ];
    if page.characters != 0 {
        let [what, rest] = match page.our_armies == page.characters {
            true => [
                "A character (◊) is ours too: ToTEngine's own army with the plan of the",
                "scenario's author. It is not the original's AI. It has no secret help.",
            ],
            false => [
                "A character (◊) is ours too: the original's AI, and a plan of ours for this",
                "civilization before it. It is not the original's AI. It has no secret help.",
            ],
        };
        notes.extend([what, rest]);
    }
    for (i, words) in notes.into_iter().enumerate() {
        let y = y + i as f64 * 19.;
        line(212., y, words, style::TYPE_SMALL, style::TEXT);
    }
}
