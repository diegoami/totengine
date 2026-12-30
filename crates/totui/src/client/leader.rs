//! Who leads the person's side in a scenario: a man or a woman, and the name, as the original asks before a scenario begins
//! (`GENDER`, `0x418771`, and `NAME`, `0x418993`), with the file's chosen beforehand. The ruler's title goes by the first.

use super::brief::Page;
use super::*;
use engine::tribes::{Name, NAME_CHARS};

/// The leader of a side as the file has it.
#[derive(Clone)]
pub(super) struct Filed {
    pub(super) name: String,
    woman: bool,
    /// The ruler's title under the side's government, a man's and a woman's.
    titles: [String; 2],
}

/// What the box before a scenario knows of its leaders, and what the person has chosen for the side taken.
#[derive(Clone, Default)]
pub(super) struct Leader {
    /// For each side; none for a save, which goes on with its own.
    filed: Vec<Filed>,
    woman: Option<bool>,
    name: Option<Name>,
    /// The choice on the open page, which counts when the page is left by its button.
    draft: Option<bool>,
    /// "Male" and "Female", and the title of the box for the name, in the installation's words.
    sexes: [String; 2],
    asks: String,
}

/// A man's and a woman's title of a government in `@GOVERNMENTS`.
pub(super) fn titles(rules: &tot_kit::Rules, government: u8) -> Option<[String; 2]> {
    let row = rules.section("GOVERNMENTS")?;
    let row = row.rows.get(usize::from(government))?;
    let title = |n: usize| row.get(n).map(|t| t.trim().to_string());
    Some([title(1)?, title(2)?])
}

impl Leader {
    pub(super) fn of(
        sav: &tot_kit::SaveFile,
        rules: &tot_kit::Rules,
        civs: &[engine::scenario::ScenarioCiv],
        boxes: impl Fn(&str) -> Option<ending::GameBox>,
    ) -> Self {
        let world = engine::boot(sav, 0);
        let filed = civs.iter().map(|c| {
            let (name, woman) = engine::human::filed_leader(sav, c.civ);
            let government = world.governments[usize::from(c.civ)];
            Filed {
                name: name.trim().into(),
                woman,
                titles: titles(rules, government).unwrap_or_default(),
            }
        });
        let sexes = boxes("GENDER").and_then(|b| b.options.try_into().ok());
        let asks = boxes("NAME").and_then(|b| b.title);
        Self {
            filed: filed.collect(),
            sexes: sexes.unwrap_or_else(|| ["Male".into(), "Female".into()]),
            asks: asks.unwrap_or_else(|| "Please Enter Your Name".into()),
            ..Self::default()
        }
    }

    /// Another side has a leader of its own.
    pub(super) fn forget(&mut self) {
        (self.woman, self.name, self.draft) = (None, None, None);
    }

    /// What was chosen for the same side in another box of the same scenario.
    pub(super) fn take_from(&mut self, other: &Self) {
        (self.woman, self.name) = other.chosen();
    }

    /// The choice for the game: whether a woman, and the name, where they are not the file's.
    pub(super) fn chosen(&self) -> (Option<bool>, Option<Name>) {
        (self.woman, self.name)
    }

    fn is_woman(&self, civ: usize) -> bool {
        let filed = self.filed.get(civ).is_some_and(|f| f.woman);
        self.woman.unwrap_or(filed)
    }

    fn name(&self, civ: usize) -> &str {
        let filed = self.filed.get(civ).map_or("", |f| &f.name);
        self.name.as_ref().map_or(filed, Name::as_str)
    }

    /// The button beside "You play", in the room there is.
    pub(super) fn button(&self, civ: usize, room: f64) -> Option<String> {
        self.filed.get(civ)?;
        let sex = self.sexes[usize::from(self.is_woman(civ))].to_lowercase();
        let name = match self.name(civ) {
            "" => "a nameless leader",
            name => name,
        };
        let fits = |t: &String| style::letters_width(t, style::TYPE_SMALL) * 1.06 <= room;
        let whole = format!("as {name} ({sex}) ▸");
        Some(
            Some(whole)
                .filter(fits)
                .unwrap_or_else(|| format!("as {name} ▸")),
        )
    }

    fn drafted(&self, civ: usize) -> bool {
        self.draft.unwrap_or_else(|| self.is_woman(civ))
    }

    /// The buttons of the page for the two sexes: what each says, and whether it is a woman.
    pub(super) fn sex_buttons(&self, civ: usize) -> [(String, bool); 2] {
        [false, true].map(|woman| {
            let mark = if self.drafted(civ) == woman {
                "●"
            } else {
                "○"
            };
            (format!("{mark} {}", self.sexes[usize::from(woman)]), woman)
        })
    }

    /// The words of the page, from the top: the asking one and what the leader will be called with `typed`.
    pub(super) fn words(&self, civ: usize, typed: &str) -> (String, String) {
        let filed = self.filed.get(civ);
        let title = filed.map_or("", |f| &f.titles[usize::from(self.drafted(civ))]);
        let name = match typed.trim() {
            "" => filed.map_or("", |f| &f.name),
            typed => typed,
        };
        (self.asks.clone(), format!("{title} {name}").trim().into())
    }
}

impl Client {
    pub(super) fn open_leader(&mut self) {
        self.start_box_page(Page::Leader);
        if let Some(Modal::ScenarioStart(choice)) = &mut self.modal {
            choice.leader.draft = None;
            let name = choice.leader.name(choice.civ).to_string();
            self.entry = name;
        }
        // The text field of a new page is another one.
        self.modal_id += 1;
    }

    pub(super) fn draft_leader(&mut self, woman: bool) {
        if let Some(Modal::ScenarioStart(choice)) = &mut self.modal {
            choice.leader.draft = Some(woman);
        }
    }

    /// The page is done: what stands on it holds. An empty name is the author's.
    pub(super) fn keep_leader(&mut self) -> Result<(), String> {
        let typed = self.entry.trim().to_string();
        let name = match typed.is_empty() {
            true => None,
            false => Some(Name::new(&typed).map_err(|_| {
                format!("A leader's name has at most {NAME_CHARS} characters, without control characters.")
            })?),
        };
        if let Some(Modal::ScenarioStart(choice)) = &mut self.modal {
            let civ = choice.civ;
            let leader = &mut choice.leader;
            let woman = leader.drafted(civ);
            if let Some(filed) = leader.filed.get(civ) {
                leader.woman = Some(woman).filter(|&w| w != filed.woman);
                leader.name = name.filter(|n| n.as_str() != filed.name);
            }
        }
        self.start_box_page(Page::Front);
        Ok(())
    }

    /// The person's title and name, and the people, as the original has them over its reports; where the people have no names
    /// there is none.
    pub(super) fn whole_name(&self, v: &HumanView) -> Option<(String, String)> {
        let session = &self.loaded.as_ref()?.session;
        let named = session.tribe().is_some() || session.scenario_origin().is_some();
        let own = session.names_of(v.observation.civ);
        let leader = own.leader.trim();
        if !named || self.watching() || leader.is_empty() || own.plural.is_empty() {
            return None;
        }
        let title = self.ruler_title(v);
        Some((format!("{title} {leader}"), own.plural))
    }
}
