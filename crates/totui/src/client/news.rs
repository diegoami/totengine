//! Pollution, meltdowns and global warming in the turn's messages (#23), and the box of the first
//! Philosophy (#863), before its free advance is chosen.
//!
//! The engine reports only what the person's civ can see ([`engine::human::Notice`]). Every report
//! becomes a line of the message log, in the turn's order. Meltdowns and warming also open one box
//! a turn, however many there are; the original opens a box for each, pollution included.
//! The words are those of the player's `Game.txt` (`@POLLUTION`, `@CHERNOBYL`, `@FEARWARMING`,
//! `@GLOBALWARMING`, `@GOLDENAGE`); without it, as with the open demo, they are ours.

use engine::city_told::CityTold;
use engine::human::Notice;

use super::*;

/// The box names this many meltdowns, and has this many lines of cities; the log has them all.
const NEWS_MELTDOWNS: usize = 3;
const NEWS_CITIES: usize = 6;
pub(super) const NEWS_TITLE: &str = "Newspaper";
pub(super) const GOLDEN_AGE_TITLE: &str = "The first philosophers";
const PHILOSOPHY: usize = 60;
const PALACE: usize = 1;

/// Whether this module words the notice.
pub(super) fn is_news(n: &Notice) -> bool {
    words(n).is_some()
}

/// The `Game.txt` key of a notice, our words for it, and its city.
fn words(n: &Notice) -> Option<(&'static str, &'static str, Option<usize>)> {
    let (key, ours, city) = match n {
        Notice::Pollution(city) => ("POLLUTION", "The land near %STRING0 is polluted.", city),
        Notice::Meltdown(city) => (
            "CHERNOBYL",
            "The Nuclear Plant in %STRING0 has melted down.",
            city,
        ),
        Notice::WarmingFeared => {
            let ours = "Pollution is warming the world. Clean it up before the land changes.";
            return Some(("FEARWARMING", ours, None));
        }
        Notice::Warmed => {
            let ours =
                "The world has warmed: coasts turn to swamp and jungle, other land dries out.";
            return Some(("GLOBALWARMING", ours, None));
        }
        Notice::City(city, told) => {
            let (key, ours) = city_words(told);
            (key, ours, city)
        }
        _ => return None,
    };
    Some((key, ours, Some(*city)))
}

/// What a city of the person's has to say, as the original's advisors put it, and in our words.
fn city_words(told: &CityTold) -> (&'static str, &'static str) {
    match told {
        CityTold::Hunger(Some(_)) => ("FAMINE0", "%STRING0 has no food left. %STRING1 are lost."),
        CityTold::Hunger(None) => ("FAMINE1", "%STRING0 has no food left. People starve."),
        CityTold::FoodRouteStops(_) => (
            "FAMINE2",
            "%STRING0 has no food left and sends no more to %STRING1.",
        ),
        CityTold::NeedsToGrow(_) => ("FURTHERGROWTH", "%STRING0 cannot grow without %STRING1."),
        CityTold::FoodLow => ("FOODSHORTAGE", "%STRING0 will soon have no food left."),
        CityTold::Unsupported(_) => (
            "SUPPORT",
            "%STRING0 cannot support %STRING1. The unit is disbanded.",
        ),
        CityTold::Disorder => ("DISORDER", "%STRING0 is in disorder."),
        CityTold::Restored => ("RESTORED", "Order is restored in %STRING0."),
        CityTold::KingsDay => ("WELOVEKING", "%STRING0 celebrates its %STRING1."),
        CityTold::KingsDayOver => (
            "WEDONTLOVEKING",
            "%STRING0 no longer celebrates its %STRING1.",
        ),
        CityTold::Sold(..) => (
            "INHOCK",
            "%STRING0 cannot pay for %STRING1. It is sold for %NUMBER0 gold.",
        ),
    }
}

impl Client {
    /// The Golden Age of Philosophy: the person has just learnt it and has a free advance to choose. The
    /// original draws one of the civ's cities, the larger and the capital more often; here it is the one
    /// with the most chances, so that a message draws nothing.
    fn golden_age(&self, v: &HumanView) -> Option<String> {
        let learnt = v.notices.contains(&Notice::Discovery(PHILOSOPHY));
        if !learnt || v.observation.research.free_advances == 0 {
            return None;
        }
        let own = v.cities.iter().map(|c| c.slot);
        let cities = own.filter_map(|slot| v.observation.cities.iter().find(|c| c.index == slot));
        let city = cities.max_by_key(|c| {
            let own = v
                .observation
                .city_economy
                .iter()
                .find(|e| e.index == c.index);
            let capital = own.is_some_and(|e| e.buildings[PALACE / 8] >> PALACE & 1 != 0);
            let chances = u32::from(c.size) << u32::from(capital);
            (chances, std::cmp::Reverse(c.index))
        })?;
        let text = self
            .game_box("GOLDENAGE")
            .map(|b| b.text.join(" "))
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| {
                "Philosophers gather in the %STRING0 city of %STRING1. You learn another advance at once.".into()
            });
        let civ = self.loaded.as_ref()?.session.adjective();
        Some(
            text.replace("%STRING0", &civ)
                .replace("%STRING1", &city.name),
        )
    }

    /// Tells of it before the choice, which its box brings back when it closes.
    pub(super) fn open_golden_age(&mut self, v: &HumanView) {
        if !matches!(self.modal, None | Some(Modal::Research)) {
            return;
        }
        if let Some(text) = self.golden_age(v) {
            if self.own_list() {
                self.list_event(v, &text);
                return;
            }
            self.open(Modal::Notice {
                title: GOLDEN_AGE_TITLE,
                lines: event_box_lines(&text),
            });
        }
    }

    /// The name of a city of the person's, also of one that is gone.
    pub(super) fn own_city_name(&self, v: &HumanView, id: usize) -> String {
        let known = v.observation.cities.iter().find(|c| c.index == id);
        let gone = || self.loaded.as_ref()?.session.lost_city_name(id);
        let name = known.map(|c| c.name.as_str()).or_else(gone);
        name.map_or_else(|| format!("City {id}"), str::to_string)
    }

    /// What a city speaks of besides itself, and the gold.
    fn city_matter(&self, v: &HumanView, told: &CityTold) -> (String, i32) {
        let what = match *told {
            CityTold::Hunger(Some(kind)) | CityTold::Unsupported(kind) => {
                self.item_name(kind as i8)
            }
            CityTold::NeedsToGrow(i) | CityTold::Sold(i, _) => self.item_name(-(i as i8)),
            CityTold::FoodRouteStops(city) => self.own_city_name(v, city),
            CityTold::KingsDay | CityTold::KingsDayOver => self.ruler_title(v),
            _ => String::new(),
        };
        let gold = match told {
            CityTold::Sold(_, gold) => *gold,
            _ => 0,
        };
        (what, gold)
    }

    /// The ruler's title under the government, a man's or a woman's.
    pub(super) fn ruler_title(&self, v: &HumanView) -> String {
        let female = |l: &Loaded| l.session.female_leader();
        self.title_of(v.observation.civ, v.observation.government, female)
            .unwrap_or_else(|| "ruler".into())
    }

    /// The title of a civ's leader, a man or a woman, who rules like this: the file's own, else by the Rules in force.
    pub(super) fn title_of(
        &self,
        civ: u8,
        government: u8,
        female: impl Fn(&Loaded) -> bool,
    ) -> Option<String> {
        let l = self.loaded.as_ref()?;
        let stored = l.civ_titles[usize::from(civ & 7)].get(usize::from(government));
        if let Some(own) = stored.filter(|t| !t.is_empty()) {
            return Some(own.clone());
        }
        if let Some(own) = l.session.own_title(civ, government) {
            return Some(own.into());
        }
        let row = l.session.leader_row(civ);
        let [man, woman] = leader::titles(l.session.rules_in_force(), row, government)?;
        let title = if female(l) { woman } else { man };
        Some(title).filter(|t| !t.is_empty())
    }

    /// One log line for each notice of this module, in order; queues the turn's box.
    pub(super) fn pollution_news(&mut self, v: &HumanView) -> Vec<String> {
        // Read once for all of the turn's notices.
        let mut native: BTreeMap<&str, Option<String>> = BTreeMap::new();
        let (mut meltdowns, mut troubles) = (0, 0);
        let mut lines = Vec::new();
        self.news.clear();
        for n in &v.notices {
            let Some((key, ours, city)) = words(n) else {
                continue;
            };
            let text = native
                .entry(key)
                .or_insert_with(|| {
                    let text = self.game_box(key)?.text;
                    let text: Vec<&str> = text.iter().map(|l| l.trim_start_matches('^')).collect();
                    (!text.is_empty()).then(|| text.join(" "))
                })
                .clone()
                .unwrap_or_else(|| ours.into());
            let name = city.map(|id| self.own_city_name(v, id));
            let mut line = text.replace("%STRING0", &name.unwrap_or_default());
            if let Notice::City(_, told) = n {
                let (what, gold) = self.city_matter(v, told);
                line = line.replace("%STRING1", &what);
                line = line.replace("%NUMBER0", &gold.to_string());
            }
            let told = match n {
                // Many a turn: with the list off the messages have them, and a box what costs something at once.
                Notice::Pollution(_) => false,
                Notice::City(_, told) => {
                    use CityTold::*;
                    let trouble = matches!(told, Disorder | Hunger(_) | Unsupported(_) | Sold(..));
                    troubles += usize::from(trouble);
                    trouble && troubles <= NEWS_CITIES
                }
                Notice::Meltdown(_) => {
                    meltdowns += 1;
                    meltdowns <= NEWS_MELTDOWNS
                }
                _ => true,
            };
            if told {
                self.news.push(line.clone());
            }
            lines.push(line);
        }
        if meltdowns > NEWS_MELTDOWNS {
            self.news.insert(
                NEWS_MELTDOWNS,
                format!(
                    "{} more meltdowns: see World > Messages.",
                    meltdowns - NEWS_MELTDOWNS
                ),
            );
        }
        if troubles > NEWS_CITIES {
            let more = troubles - NEWS_CITIES;
            self.news.push(format!(
                "{more} more from the cities: see World > Messages."
            ));
        }
        lines
    }

    /// Opens the turn's box when nothing else is open, before the scenario's event boxes: the
    /// round close warms the world before it runs the events.
    pub(super) fn open_news(&mut self, v: &HumanView) {
        if self.news.is_empty()
            || self.modal.is_some()
            || self.city_open
            || !matches!(v.phase, Phase::Human | Phase::GameOver)
        {
            return;
        }
        let text = std::mem::take(&mut self.news).join("\n");
        self.open(Modal::Notice {
            title: NEWS_TITLE,
            lines: event_box_lines(&text),
        });
    }
}
