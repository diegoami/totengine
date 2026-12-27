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
}

const FIRST: f64 = 240.;
const STEP: f64 = 38.;

/// The mark of a bot, in the page and in the legend.
pub(super) fn sign(bot: AiPolicy) -> &'static str {
    match bot {
        AiPolicy::OriginalUnits1 => "●",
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
    bots.sort_by_key(|bot| *bot != AiPolicy::OriginalUnits1);
    let named = |bot: &AiPolicy| format!("{} {}", sign(*bot), watch::bot_name(*bot));
    bots.iter().map(named).collect::<Vec<_>>().join(" · ")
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
        let changed = |lineup: LineUp| match what {
            Choice::Civ(civ) => Some(lineup.with(civ, setup::other_opponents(lineup.of(civ)))),
            Choice::All(bot) => Some(bot.into()),
            Choice::Open | Choice::Back => None,
        };
        if let Some(Modal::ScenarioStart(choice)) = &mut self.modal {
            match what {
                Choice::Open => choice.seats_open = choice.offers_original(),
                Choice::Back => choice.seats_open = false,
                _ => choice.seats = changed(choice.lineup()),
            }
        } else if matches!(self.modal, Some(Modal::WorldSeats)) {
            match what {
                Choice::Back => self.modal = None,
                Choice::Open => {}
                _ => self.world_seats = changed(self.world_lineup()),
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
    let all = |x, bot: AiPolicy| {
        let label = format!("All: {}", watch::bot_name(bot));
        button(x, 196., 296., label, Choice::All(bot))
    };
    let mut out = vec![
        all(212., AiPolicy::OriginalUnits1),
        all(516., AiPolicy::BuiltIn1),
    ];
    for (i, (civ, ..)) in page.civs.iter().enumerate() {
        let bot = page.lineup.of(*civ);
        let label = format!("{} {}", sign(bot), watch::bot_name(bot));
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
    for (i, words) in [
        "ToTEngine's own AI knows no treaties: it attacks whom it can, and a",
        "peace with it ends there. It builds no wonders, ships or aircraft.",
    ]
    .into_iter()
    .enumerate()
    {
        let y = y + i as f64 * 19.;
        line(212., y, words, style::TYPE_SMALL, style::TEXT);
    }
}
