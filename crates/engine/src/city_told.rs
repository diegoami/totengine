//! What a person's city has to say in its turn: for the eye alone. It follows from the city phase, changes nothing in it and is in no
//! saved game; a replay says it again. The original opens a box for each (the messages' addresses stand at each entry).
use crate::happiness::MoodTransition;

const DISORDER: u32 = 1;
const CELEBRATES: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CityTold {
    /// The stores are empty, and a unit of this type is lost (`FAMINE0`), or people (`FAMINE1`, `0x4c5a54`).
    Hunger(Option<u8>),
    /// The stores are empty, and the food sent to another city stops (`FAMINE2`).
    FoodRouteStops(usize),
    /// It could have grown but for this improvement (`FURTHERGROWTH`, `0x4c5e8e`).
    NeedsToGrow(u8),
    /// In three turns like this one the stores are empty (`FOODSHORTAGE`, `0x4cb245`).
    FoodLow,
    /// A unit of this type is disbanded, for the city cannot support it (`SUPPORT`, `0x4c98cb`).
    Unsupported(u8),
    /// Each turn that it lasts (`DISORDER`, `0x4c99cc`).
    Disorder,
    /// `RESTORED`, `0x4c9ca3`.
    Restored,
    /// "We love the king" day begins (`WELOVEKING`, `0x4c9e13`) or ends (`WEDONTLOVEKING`).
    KingsDay,
    KingsDayOver,
    /// The treasury was empty (`INHOCK`, `0x4ca7d5`): the improvement, and the gold for it.
    Sold(u8, i32),
}

/// What the mood's change is worth telling.
pub(crate) fn mood(before: u32, after: &MoodTransition) -> impl Iterator<Item = CityTold> {
    let (was, is) = (|bit| before & bit != 0, |bit| after.flags & bit != 0);
    let order = match (was(DISORDER), is(DISORDER)) {
        (_, true) => Some(CityTold::Disorder),
        (true, false) => Some(CityTold::Restored),
        _ => None,
    };
    let joy = match (was(CELEBRATES), is(CELEBRATES)) {
        (false, true) => Some(CityTold::KingsDay),
        (true, false) => Some(CityTold::KingsDayOver),
        _ => None,
    };
    order.into_iter().chain(joy)
}

/// Whether the stores go down so fast that three more turns empty them.
pub(crate) fn food_low(before: i32, now: i32, surplus: i32) -> bool {
    before > 0 && now < before && now + 3 * surplus < 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mood_is_told_when_it_changes_and_disorder_each_turn() {
        let told = |before: u32, flags: u32| {
            let after = MoodTransition {
                size: 5,
                flags,
                income: 0,
                choose_production: false,
                revolution: false,
            };
            mood(before, &after).collect::<Vec<_>>()
        };
        assert_eq!(told(0, 0), []);
        assert_eq!(told(0, 1), [CityTold::Disorder]);
        assert_eq!(told(1, 1), [CityTold::Disorder]);
        assert_eq!(told(1, 0), [CityTold::Restored]);
        assert_eq!(told(0, 2), [CityTold::KingsDay]);
        assert_eq!(told(2, 2), []);
        assert_eq!(told(2, 1), [CityTold::Disorder, CityTold::KingsDayOver]);
        assert_eq!(told(1, 2), [CityTold::Restored, CityTold::KingsDay]);
    }

    #[test]
    fn food_runs_low_three_turns_ahead() {
        assert!(food_low(10, 8, -3) && !food_low(10, 9, -3));
        assert!(!food_low(0, -2, -2) && !food_low(4, 5, -9));
    }
}
