//! Pollution, meltdowns and global warming in the turn's messages (#23), and the box of the first
//! Philosophy (#863), before its free advance is chosen.
//!
//! The engine reports only what the person's civ can see ([`engine::human::Notice`]). Every report
//! becomes a line of the message log, in the turn's order. Meltdowns and warming also open one box
//! a turn, however many there are; the original opens a box for each, pollution included.
//! The words are those of the player's `Game.txt` (`@POLLUTION`, `@CHERNOBYL`, `@FEARWARMING`,
//! `@GLOBALWARMING`, `@GOLDENAGE`); without it, as with the open demo, they are ours.

use engine::human::Notice;

use super::*;

/// The box names this many meltdowns; the log has them all.
const NEWS_MELTDOWNS: usize = 3;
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
    Some(match n {
        Notice::Pollution(city) => (
            "POLLUTION",
            "The land near %STRING0 is polluted.",
            Some(*city),
        ),
        Notice::Meltdown(city) => (
            "CHERNOBYL",
            "The Nuclear Plant in %STRING0 has melted down.",
            Some(*city),
        ),
        Notice::WarmingFeared => (
            "FEARWARMING",
            "Pollution is warming the world. Clean it up before the land changes.",
            None,
        ),
        Notice::Warmed => (
            "GLOBALWARMING",
            "The world has warmed: coasts turn to swamp and jungle, other land dries out.",
            None,
        ),
        _ => return None,
    })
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

    /// One log line for each notice of this module, in order; queues the turn's box.
    pub(super) fn pollution_news(&mut self, v: &HumanView) -> Vec<String> {
        // Read once for all of the turn's notices.
        let mut native: BTreeMap<&str, Option<String>> = BTreeMap::new();
        let mut meltdowns = 0;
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
            let name = city.map(|id| {
                let known = v.observation.cities.iter().find(|c| c.index == id);
                known.map_or_else(|| format!("City {id}"), |c| c.name.clone())
            });
            let line = text.replace("%STRING0", &name.unwrap_or_default());
            let told = match n {
                Notice::Pollution(_) => false,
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
