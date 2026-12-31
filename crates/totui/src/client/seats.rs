//! Who plays whom in a scenario: a page of the start box with a bot for each civ, and the signs that tell the bots apart in
//! the picture. The person's own civ is the person's; given to a bot as well, the scenario is watched.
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

/// Who plays the civs of a game against a person, in words: the most of them first, then the others by name.
pub(super) fn said(lineup: &LineUp, civs: &[(u8, String)]) -> String {
    let mut groups: Vec<(AiPolicy, Vec<&str>)> = Vec::new();
    for (civ, name) in civs {
        let bot = lineup.of(*civ);
        match groups.iter_mut().find(|g| g.0 == bot) {
            Some(group) => group.1.push(name.trim()),
            None => groups.push((bot, vec![name.trim()])),
        }
    }
    // Of equals the first.
    groups.sort_by_key(|g| std::cmp::Reverse(g.1.len()));
    let mut groups = groups.into_iter();
    let Some((most, _)) = groups.next() else {
        return "Nobody plays against you".into();
    };
    let name = watch::bot_name(most);
    let rest = groups.map(|(bot, who)| format!("{} {}", watch::bot_name(bot), who.join(", ")));
    let rest: Vec<String> = rest.collect();
    match rest.is_empty() {
        true => format!("Against you plays {name}"),
        false => format!("Against you plays {name}; but {}", rest.join("; ")),
    }
}

/// The bot after this one at a click on `civ`'s; a character only where one is written.
fn next(bot: AiPolicy, civ: u8, characters: u8) -> AiPolicy {
    match bot {
        AiPolicy::OriginalUnits1 if characters >> civ & 1 != 0 => AiPolicy::Character1,
        AiPolicy::Character1 => AiPolicy::BuiltIn1,
        // Only here and by name; the button of the opponents has the two others.
        AiPolicy::BuiltIn1 => AiPolicy::BuiltIn2,
        _ => setup::other_opponents(bot),
    }
}

impl ScenarioChoice {
    /// The civ of the person who plays.
    pub(super) fn own_civ(&self) -> u8 {
        self.preflight.civs.get(self.civ).map_or(1, |c| c.civ)
    }

    /// Who plays each civ when the scenario is watched; the person's own the rule of the others, unless a bot has it.
    pub(super) fn lineup(&self) -> LineUp {
        let all = self.seats.unwrap_or_else(|| self.bot().into());
        match self.given {
            true => all,
            false => all.against(self.own_civ()),
        }
    }

    /// Who plays the others when the person plays.
    pub(super) fn against(&self) -> LineUp {
        let all = self.seats.unwrap_or_else(|| self.policy.into());
        all.against(self.own_civ())
    }

    /// The civs against the person, with their names.
    pub(super) fn others(&self) -> Vec<(u8, String)> {
        let civs = self
            .preflight
            .civs
            .iter()
            .filter(|c| c.civ != self.own_civ());
        civs.map(|c| (c.civ, c.name.clone())).collect()
    }

    /// The one bot of all others, if they have one.
    pub(super) fn one_for_all(&self) -> Option<AiPolicy> {
        let lineup = self.against();
        let mut bots = self.others().into_iter().map(|c| lineup.of(c.0));
        let first = bots.next().unwrap_or(self.policy);
        bots.all(|b| b == first).then_some(first)
    }

    /// Takes a line-up of an earlier game, as far as this file has it: a character only where one is written.
    pub(super) fn take_seats(&mut self, earlier: LineUp) {
        if !self.offers_original() {
            return;
        }
        let none = |civ: &u8| self.characters >> civ & 1 == 0;
        let gone = (1..8).filter(|c| earlier.of(*c) == AiPolicy::Character1 && none(c));
        let seats = gone.fold(earlier, |all, civ| all.with(civ, AiPolicy::OriginalUnits1));
        match self.one_of_two(seats) {
            Some(bot) => {
                (self.seats, self.wants) = (None, bot);
                self.settle();
            }
            None => self.seats = Some(seats),
        }
    }

    /// The bot of all others, where it is one of the two that the button of the opponents has.
    fn one_of_two(&self, seats: LineUp) -> Option<AiPolicy> {
        let two = [AiPolicy::OriginalUnits1, AiPolicy::BuiltIn1];
        (seats.against(self.own_civ()).alike()).filter(|bot| two.contains(bot))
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
    /// The person's own civ, if one sits there.
    own: Option<u8>,
    /// Whether it can be the person's at all: a new world has this page for watching alone.
    played: Option<u8>,
}

impl Page {
    pub(super) fn of_scenario(choice: &ScenarioChoice) -> Self {
        let own = choice.own_civ();
        let sits = (!choice.given).then_some(own);
        // Nobody plays the person's civ, so its character is not offered.
        let offered = |civs: u8| civs & !sits.map_or(0, |civ| 1 << civ);
        let civs = choice.preflight.civs.iter();
        let row = |c: &engine::scenario::ScenarioCiv| {
            let has = format!("{} cities, {} units", c.cities, c.units);
            (c.civ, c.name.clone(), has)
        };
        Self {
            about: choice.path.clone(),
            civs: civs.map(row).collect(),
            lineup: match choice.given {
                true => choice.lineup(),
                false => choice.against(),
            },
            characters: offered(choice.characters),
            our_armies: offered(choice.our_armies),
            own: sits,
            played: Some(own),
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
            own: None,
            played: None,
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
            if !choice.offers_original() {
                return;
            }
            let own = choice.own_civ();
            let now = Page::of_scenario(choice);
            match what {
                Choice::Open => choice.seats_open = true,
                Choice::Back => choice.seats_open = false,
                Choice::Civ(civ) if civ == own && !choice.given => {
                    // A click on "you" gives the place to a bot: the scenario is watched then.
                    choice.seats = Some(now.lineup.with(own, AiPolicy::OriginalUnits1));
                    choice.given = true;
                }
                Choice::Civ(civ) if civ == own && now.lineup.of(own) == AiPolicy::BuiltIn2 => {
                    choice.given = false;
                }
                Choice::All(bot) if !choice.given => {
                    // As the button of the opponents has it.
                    (choice.seats, choice.wants, choice.picked) = (None, bot, true);
                    choice.settle();
                }
                _ => choice.seats = changed(now.lineup, now.characters),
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
        let y = FIRST + i as f64 * STEP;
        if page.own == Some(*civ) {
            out.push(button(516., y, 296., "you".into(), Choice::Civ(*civ)));
            continue;
        }
        let bot = page.lineup.of(*civ);
        // A character is one civilization's and bears its name.
        let label = match bot {
            AiPolicy::Character1 => format!("{} {name}, our character", sign(bot)),
            _ => format!("{} {}", sign(bot), watch::bot_name(bot)),
        };
        out.push(button(516., y, 296., label, Choice::Civ(*civ)));
    }
    out
}

pub(super) fn draws(page: &Page, draws: &mut Vec<Draw>) {
    let mut line = |x, y, words: &str, size, ink| draws.push(text(x, y, words, size, ink));
    let bright = style::TEXT_BRIGHT;
    line(212., 150., &page.about, style::TYPE_BODY, bright);
    let what = match (page.played, page.own) {
        (None, _) => "For watching. A click on a civilization's bot changes it.",
        (_, Some(_)) => {
            "A click on a civilization's bot changes it. One on \"you\" gives your place to a bot, to watch."
        }
        _ => "Bots have all the places, so you watch. More clicks on your own bring you back.",
    };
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
