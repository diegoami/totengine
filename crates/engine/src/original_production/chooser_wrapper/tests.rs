use super::*;
use crate::original_production::situation::Recommendations;

const VECTORS: &str =
    include_str!("../../../../../docs/evidence/original-production-chooser-wrapper-vectors.txt");

#[test]
fn native_chooser_wrapper() {
    let mut rows = VECTORS.lines().filter(|row| !row.starts_with('#'));
    let mut contexts = 0;
    let mut draws = 0;
    let mut exits = [0; 3];
    let mut old_units = 0;
    while let Some(wrapper_line) = rows.next() {
        let chooser_line = rows.next().expect("paired whole-wrapper chooser row");
        let ((end, native_draws), old_unit) =
            wrapper::tests::against_native(wrapper_line, |native, case| {
                assert_eq!(case.request, wrapper::Request::Choose);
                assert_eq!(chooser_line.split(" | ").next(), Some(case.label));
                let mut application = None;
                let mut old_unit = false;
                let mut post_defence_effects = false;
                let stats = chooser::tests::native_row_with(
                    chooser_line,
                    false,
                    |mut input, chooser_counts, queries, rng| {
                        let situation = &input.situation;
                        assert_eq!(Some(*chooser_counts), case.chooser_counts, "{}", case.label);
                        assert_eq!(situation.city_index, native.city, "{}", case.label);
                        assert_eq!(situation.difficulty, native.difficulty, "{}", case.label);
                        assert_eq!(situation.human_mask, native.human_mask, "{}", case.label);
                        assert_eq!(
                            situation.cities.len(),
                            native.cities.len(),
                            "{}",
                            case.label
                        );
                        for (choice_city, application_city) in
                            situation.cities.iter().zip(native.cities)
                        {
                            assert_eq!(choice_city.live, application_city.live, "{}", case.label);
                            assert_eq!(choice_city.owner, application_city.owner, "{}", case.label);
                            assert_eq!(
                                choice_city.production, application_city.production,
                                "{}",
                                case.label
                            );
                            assert_eq!(
                                choice_city.shield_box, application_city.shields,
                                "{}",
                                case.label
                            );
                        }
                        assert_eq!(
                            &situation.wonders.map(|wonder| wonder.cost),
                            native.wonder_costs
                        );
                        assert_eq!(
                            &input.civs.map(|civ| civ.scoring.wonder_groups),
                            native.wonder_groups
                        );
                        if let Some((owner, wonder, active)) = case.active_wonder {
                            assert_eq!(situation.cities[native.city].owner, owner);
                            assert_eq!(situation.wonders[wonder].works_for_owner, active);
                        }
                        old_unit = native.cities[native.city].production >= 0;
                        input.situation.recommendations = Recommendations {
                            unit: true,
                            improvement: true,
                        };
                        let result = choose_and_apply(
                            input,
                            &Application {
                                production_counts: native.production_counts,
                                wonder_places: native.wonder_places,
                                wonder_notices: native.wonder_notices,
                                autoplay: native.autoplay,
                            },
                            queries,
                            rng,
                        )
                        .unwrap_or_else(|error| panic!("{}: {error:?}", case.label));
                        assert_eq!(
                            result.choice.choice, case.answer,
                            "{}: native wrapper answer",
                            case.label
                        );
                        post_defence_effects = result.choice.trace.effects.is_some();
                        application = Some(result.application);
                        Ok(result.choice)
                    },
                );
                assert_eq!(
                    post_defence_effects,
                    stats.0 != chooser::End::EarlyUnit,
                    "{}: post-defence effects",
                    case.label
                );
                (application.expect(case.label), (stats, old_unit))
            });
        contexts += 1;
        draws += native_draws;
        exits[end as usize] += 1;
        old_units += usize::from(old_unit);
    }
    assert_eq!((contexts, old_units, draws), (9, 6, 5));
    assert_eq!(exits, [1, 1, 7]);
}
