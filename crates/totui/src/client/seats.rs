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

impl Client {
    pub(super) fn choose_seat(&mut self, what: Choice) {
        let Some(Modal::ScenarioStart(choice)) = &mut self.modal else {
            return;
        };
        let lineup = choice.lineup();
        match what {
            Choice::Open => choice.seats_open = choice.offers_original(),
            Choice::Back => choice.seats_open = false,
            Choice::Civ(civ) => {
                let other = setup::other_opponents(lineup.of(civ));
                choice.seats = Some(lineup.with(civ, other));
            }
            Choice::All(bot) => choice.seats = Some(bot.into()),
        }
    }
}

pub(super) fn buttons(choice: &ScenarioChoice) -> Vec<Button> {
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
    let lineup = choice.lineup();
    for (i, c) in choice.preflight.civs.iter().enumerate() {
        let bot = lineup.of(c.civ);
        let label = format!("{} {}", sign(bot), watch::bot_name(bot));
        let y = FIRST + i as f64 * STEP;
        out.push(button(516., y, 296., label, Choice::Civ(c.civ)));
    }
    out
}

pub(super) fn draws(choice: &ScenarioChoice, draws: &mut Vec<Draw>) {
    let mut line = |x, y, words: &str, size, ink| draws.push(text(x, y, words, size, ink));
    let bright = style::TEXT_BRIGHT;
    line(212., 150., &choice.path, style::TYPE_BODY, bright);
    let what = "For watching. A click on a civilization's bot changes it.";
    line(212., 172., what, style::TYPE_SMALL, style::TEXT);
    for (i, c) in choice.preflight.civs.iter().enumerate() {
        let y = FIRST + i as f64 * STEP + 5.;
        line(218., y, &c.name, style::TYPE_BODY, bright);
        let has = format!("{} cities, {} units", c.cities, c.units);
        line(352., y + 2., &has, style::TYPE_SMALL, style::TEXT_DIM);
    }
    let y = FIRST + choice.preflight.civs.len() as f64 * STEP + 8.;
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
