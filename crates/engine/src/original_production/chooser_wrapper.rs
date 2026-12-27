//! The original AI chooser followed by its production-change wrapper.

use super::situation::{Recommendations, UNIT_TYPES, WONDERS};
use super::{chooser, wrapper};
use crate::rng::GameRng;

pub struct Application<'a> {
    pub production_counts: &'a [u8; UNIT_TYPES],
    /// Original table before the chooser's wonder-expiry lookup.
    pub wonder_places: &'a [i16; WONDERS],
    pub wonder_notices: &'a [u8; WONDERS],
    pub autoplay: bool,
}

#[derive(Debug)]
pub struct Outcome {
    /// Includes the effects staged during the chooser's call.
    pub choice: chooser::Outcome,
    /// The wrapper writes that follow those chooser effects.
    pub application: wrapper::Outcome,
}

/// The chooser and the wrapper read one set of city and civilization facts.
/// Queries stage changes in a disposable private view. On success, the
/// caller can apply those changes, then the wrapper's writes.
pub fn choose_and_apply(
    mut input: chooser::Inputs<'_>,
    application: &Application<'_>,
    queries: &mut impl chooser::Queries,
    rng: &mut (impl GameRng + Clone),
) -> Result<Outcome, wrapper::Error<chooser::Error>> {
    input.situation.recommendations = Recommendations::default();
    let situation = &input.situation;
    let cities: Vec<_> = situation
        .cities
        .iter()
        .map(|city| wrapper::CitySlot {
            live: city.live,
            owner: city.owner,
            production: city.production,
            shields: city.shield_box,
        })
        .collect();
    let wonders = situation.wonders;
    let wonder_costs = wonders.map(|wonder| wonder.cost);
    let wonder_groups = input.civs.map(|civ| civ.scoring.wonder_groups);
    let inputs = wrapper::Inputs {
        scope: situation.scope,
        city: situation.city_index,
        cities: &cities,
        production_counts: application.production_counts,
        wonder_places: application.wonder_places,
        wonder_notices: application.wonder_notices,
        wonder_costs: &wonder_costs,
        wonder_groups: &wonder_groups,
        human_mask: situation.human_mask,
        difficulty: situation.difficulty,
        autoplay: application.autoplay,
        human_switch: None,
    };
    let mut staged_rng = rng.clone();
    let mut choice = None;
    let application = wrapper::wrap(
        &inputs,
        wrapper::Request::Choose,
        |queued| {
            let outcome = chooser::choose(input, queued, queries, &mut staged_rng)?;
            // Without recommendations its word for "nothing" is 999.
            let answer = Some(outcome.choice).filter(|&item| item < UNIT_TYPES as i32);
            choice = Some(outcome);
            Ok(answer)
        },
        |_, wonder| wonders[wonder].works_for_owner,
    )?;
    *rng = staged_rng;
    Ok(Outcome {
        choice: choice.expect("a successful chooser request returns a chooser outcome"),
        application,
    })
}

#[cfg(test)]
mod tests;
