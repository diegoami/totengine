//! Before a fight and after it: a unit that has not a whole move left fights with less, and the original asks for that
//! (`Game.txt` `@FATIGUE`, `0x54e2b7`); and one that proved itself is a veteran from then on (`@PROMOTED`, `0x53ff64`).

use super::ending::Question;
use super::*;

/// The person's units that are no veterans yet.
pub(super) type Recruits = std::collections::BTreeSet<(usize, u32)>;

impl Client {
    /// What the attack box adds when the attacker is tired.
    pub(super) fn fatigue(&self) -> Option<Question> {
        let Some(Modal::Confirm { command, .. }) = &self.modal else {
            return None;
        };
        let (Command::Move { unit, to } | Command::MoveSure { unit, to }) = command else {
            return None;
        };
        let v = self.view()?;
        let o = &v.observation;
        let own = o.units.iter().find(|u| u.index == unit.slot)?;
        let foe = |u: &engine::player::UnitView| u.owner != o.civ && (u.x, u.y) == *to;
        if !o.units.iter().any(foe) || !self.is_tired(o.movement_parts, own.moves_left) {
            return None;
        }
        let native = self.game_box("FATIGUE");
        let native = native.filter(|b| b.options.len() == 2 && !b.text.is_empty());
        let fill = |s: &str| {
            s.replace("%NUMBER0", &own.moves_left.to_string())
                .replace("%NUMBER1", &o.movement_parts.to_string())
        };
        Some(match native {
            Some(b) => Question {
                title: b.title.unwrap_or_default(),
                text: vec![fill(&b.text.join(" "))],
                yes: b.options[0].trim_matches('"').into(),
                no: b.options[1].trim_matches('"').into(),
            },
            None => Question {
                title: String::new(),
                text: vec![fill(
                    "The unit is tired: it fights with %NUMBER0/%NUMBER1 of its strength.",
                )],
                yes: "Attack".into(),
                no: "Let it rest".into(),
            },
        })
    }

    /// Something is left of its move, but not a whole one.
    pub(super) fn is_tired(&self, whole: u32, left: u32) -> bool {
        (1..whole).contains(&left)
    }

    /// The original's box before an act that breaks a treaty with `other`, if the installation has it.
    pub(super) fn incident_box(&self, key: &str, other: u8) -> Option<Question> {
        let b = self.game_box(key)?;
        if b.options.len() != 2 || b.text.is_empty() {
            return None;
        }
        let them = self.civ_words(other).0;
        Some(Question {
            title: b.title.unwrap_or_default(),
            text: vec![b.text.join(" ").replace("%STRING1", &them)],
            yes: b.options[1].trim_matches('"').into(),
            no: b.options[0].trim_matches('"').into(),
        })
    }

    /// The original's question about a treaty that the box on the screen asks.
    pub(super) fn incident(&self) -> Option<&Question> {
        let Some(Modal::Confirm { command, .. }) = &self.modal else {
            return None;
        };
        let asked = self.incident_asked.as_ref();
        asked.filter(|a| a.0 == *command).map(|a| &a.1)
    }

    /// The box asks before an attack: from where, and onto which square.
    pub(super) fn attack_asked(&self) -> Option<((u16, u16), (u16, u16))> {
        let Some(Modal::Confirm { command, .. }) = &self.modal else {
            return None;
        };
        let (unit, to) = match *command {
            Command::Move { unit, to } | Command::MoveSure { unit, to } => (unit, to),
            _ => return None,
        };
        let v = self.view()?;
        let units = &v.observation.units;
        let own = units.iter().find(|u| u.index == unit.slot)?;
        let foe = units
            .iter()
            .any(|u| (u.x, u.y) == to && u.owner != own.owner);
        foe.then_some(((own.x, own.y), to))
    }

    /// Tells of the units that have become veterans since the last look.
    pub(super) fn tell_of_valor(&mut self, v: &HumanView) {
        let o = &v.observation;
        let mut recruits = Recruits::new();
        let mut proved = Vec::new();
        for entity in &v.units {
            let Some(u) = o.units.iter().find(|u| u.index == entity.slot) else {
                continue;
            };
            let who = (entity.slot, entity.id);
            if !u.veteran {
                recruits.insert(who);
            } else if self.recruits.contains(&who) {
                proved.push((u.type_id, (u.x, u.y)));
            }
        }
        self.recruits = recruits;
        for (kind, at) in proved {
            let words = self.game_box("PROMOTED").map(|b| b.text.join(" "));
            let words = words
                .filter(|w| !w.is_empty())
                .unwrap_or_else(|| "Your %STRING0 has proved itself and is a veteran now.".into());
            let words = words.replace("%STRING0", &self.item_name(kind as i8));
            self.notice_log.push((o.turn, words.clone()));
            self.list_event_at(v, &words, at);
        }
    }
}
