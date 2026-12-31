//! Settlers join a city (`B` in one, `0x547631`): at once and without a question, as in the original. Its two boxes stand
//! where it refuses; the one before a city that is not the person's is ours, for the unit would be given away.

use super::*;
use engine::join_city::{ONLY_SETTLERS, TOO_LARGE};

impl Client {
    pub(super) fn join(
        &mut self,
        unit: Entity,
        city: &engine::player::CityView,
    ) -> Result<(), String> {
        let v = self.view().ok_or("No running game")?;
        let command = Command::JoinCity { unit };
        let session = &self.loaded.as_ref().ok_or("No running game")?.session;
        if let Err(why) = session.order_problem(unit, engine::order_help::UnitOrder::Join) {
            return self.join_refusal(why);
        }
        if city.owner == v.observation.civ {
            return self.order(command);
        }
        self.open(Modal::Confirm {
            command,
            revision: v.revision,
            label: format!(
                "This city is not ours. Shall our settlers become citizens of {}?",
                city.name
            ),
        });
        Ok(())
    }

    /// `@ONLYSETTLERS` and `@ONLY10`; what the original never asks of such a unit stands in the line below.
    fn join_refusal(&mut self, why: &str) -> Result<(), String> {
        let (key, title, ours) = match why {
            ONLY_SETTLERS => (
                "ONLYSETTLERS",
                "Civ Rules: Settlers",
                "Only Settlers and Engineers can do that.",
            ),
            TOO_LARGE => (
                "ONLY10",
                "Civ Rules: Cities",
                "Settlers and Engineers cannot make a city larger than %NUMBER0.",
            ),
            other => return Err(other.into()),
        };
        let native = self.game_box(key).filter(|b| !b.text.is_empty());
        let words = native.map_or_else(|| ours.to_string(), |b| b.text.join(" "));
        let limit = (self.loaded.as_ref())
            .map(|l| engine::WorldState::join_limit(l.session.rules_in_force()))
            .unwrap_or_default();
        self.open(Modal::Notice {
            title,
            lines: vec![words.replace("%NUMBER0", &limit.to_string())],
        });
        Ok(())
    }
}
