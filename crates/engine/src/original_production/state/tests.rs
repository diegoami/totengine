use super::*;
use crate::original_production::situation::native_rows;

const VECTORS: &str =
    include_str!("../../../../../docs/evidence/original-production-state-vectors.txt");

struct Fields<'a>(std::str::SplitWhitespace<'a>);

impl<'a> Fields<'a> {
    fn new(line: &'a str) -> Self {
        Self(line.split_whitespace())
    }

    fn next<T: std::str::FromStr>(&mut self) -> T {
        self.0.next().unwrap().parse().ok().unwrap()
    }

    fn flag(&mut self) -> bool {
        match self.next::<u8>() {
            0 => false,
            1 => true,
            value => panic!("Invalid boolean {value}"),
        }
    }

    fn more(&self) -> bool {
        self.0.clone().next().is_some()
    }

    fn finish(self) {
        assert!(!self.more());
    }

    fn array<T: std::str::FromStr, const N: usize>(mut self) -> [T; N] {
        let values = std::array::from_fn(|_| self.next());
        self.finish();
        values
    }

    fn site(&mut self) -> WorkSite {
        WorkSite {
            x: self.next(),
            y: self.next(),
            map: self.next(),
        }
    }
}

fn counts(line: &str) -> [u8; UNIT_TYPES] {
    let mut fields = Fields::new(line);
    let row = native_rows(0, |_| fields.next());
    fields.finish();
    row
}

fn fixtures(kind: &str) -> impl Iterator<Item = Vec<&'static str>> + '_ {
    VECTORS.lines().filter_map(move |line| {
        let (label, _) = line.split_once(" | ")?;
        (label.split_once(' ')?.0 == kind).then(|| line.split('|').map(str::trim).collect())
    })
}

#[test]
fn native_production_state_founding() {
    let mut cases = 0;
    for fields in fixtures("founding") {
        let [label, initial, tiles, expected] = fields.as_slice() else {
            panic!("invalid founding row")
        };
        let [initial] = Fields::new(initial).array();
        let [expected] = Fields::new(expected).array();
        let mut tiles = Fields::new(tiles);
        let tiles_value = std::array::from_fn(|_| {
            let terrain = tiles.next::<i8>();
            let river = tiles.flag();
            let region = tiles.next();
            let sea_size = tiles.next();
            u8::try_from(terrain).ok().map(|terrain| FoundingTile {
                terrain,
                river,
                region,
                sea_size,
            })
        });
        tiles.finish();
        assert_eq!(founding_flags(initial, tiles_value), expected, "{label}");
        cases += 1;
    }
    assert!(cases > 0);
}

#[test]
fn native_production_state_work_requests() {
    let mut cases = 0;
    for fields in fixtures("work") {
        let [label, input, pollution, searches, output, notes] = fields.as_slice() else {
            panic!("invalid work row")
        };
        check_work_request(label, input, pollution, searches, output, notes);
        cases += 1;
    }
    assert!(cases > 0);
}

fn check_work_request(
    label: &str,
    input: &str,
    pollution: &str,
    searches: &str,
    output: &str,
    notes: &str,
) -> (WorkRequest, bool) {
    let mut pollution = Fields::new(pollution);
    let mut polluted = Vec::new();
    while pollution.more() {
        polluted.push(pollution.site());
    }
    let mut input = Fields::new(input);
    let input_value = WorkInputs {
        flags: input.next(),
        size: input.next(),
        human: input.flag(),
        knows_advance_67: input.flag(),
        palace: input.flag(),
        pollution: &polluted,
    };
    let human = input_value.human;
    let value = input.next();
    let _supplied_search = input.flag();
    let site = input.more().then(|| input.site());
    input.finish();

    let mut output = Fields::new(output);
    let output_flags = output.next();
    let output_value = output.next();
    let output_site = output.more().then(|| output.site());
    output.finish();
    let mut notes = Fields::new(notes);
    let mut expected_notes = Vec::new();
    while notes.more() {
        expected_notes.push(WorkNote {
            site: notes.site(),
            value: notes.next(),
        });
    }
    let mut searches = Fields::new(searches);
    let actual = work_request(input_value, WorkScratch { site, value }, || {
        let candidate = searches.site();
        (candidate.x >= 0).then_some(candidate)
    });
    searches.finish();
    assert_eq!(
        actual,
        WorkRequest {
            flags: output_flags,
            scratch: WorkScratch {
                site: output_site,
                value: output_value,
            },
            notes: expected_notes,
        },
        "{label}"
    );
    (actual, human)
}

fn ai_slots(encoded: &str) -> [crate::ai_ferry::AiSlot; 48] {
    assert_eq!(encoded.len(), 48 * 16);
    std::array::from_fn(|slot| {
        let offset = slot * 16;
        let byte = |index: usize| {
            let start = offset + index * 2;
            u8::from_str_radix(&encoded[start..start + 2], 16).unwrap()
        };
        crate::ai_ferry::AiSlot {
            x: i16::from_le_bytes([byte(0), byte(1)]),
            y: i16::from_le_bytes([byte(2), byte(3)]),
            map: i16::from_le_bytes([byte(4), byte(5)]),
            kind: byte(6) as i8,
            value: byte(7) as i8,
        }
    })
}

#[test]
fn native_e6_work_notes() {
    let vectors = include_str!("../../../../../docs/evidence/ai-work-notes-vectors.txt");
    let mut world = crate::boot(&crate::tests_support::synthetic_save(), 1);
    let rules = tot_kit::Rules::default();
    let moves_left = vec![6; world.units.len()];
    let mut cases = 0;
    for row in vectors.lines().filter(|row| row.starts_with("work-notes ")) {
        let fields: Vec<_> = row.split('|').map(str::trim).collect();
        let [label, input, pollution, searches, output, notes, before, after] = fields.as_slice()
        else {
            panic!("invalid work-notes row")
        };
        let mut header = input.splitn(3, ' ');
        let owner: i32 = header.next().unwrap().parse().unwrap();
        let active = header.next().unwrap().parse().unwrap();
        let input = header.next().unwrap();
        let (request, human) = check_work_request(label, input, pollution, searches, output, notes);

        world.human_mask = u8::from(human) << owner;
        let mut table = ai_slots(before);
        for note in request.notes {
            let sent = world.ai_note(
                &rules,
                &mut table,
                owner,
                (note.site.x, note.site.y),
                0x15,
                note.value,
                note.site.map,
                active,
                &moves_left,
            );
            assert!(sent.is_empty(), "{label}");
        }
        let expected = ai_slots(after);
        for (index, (actual, expected)) in table.iter().zip(expected).enumerate() {
            assert_eq!(*actual, expected, "{label} slot {index}");
        }
        cases += 1;
    }
    assert_eq!(cases, 2_000);
}

#[test]
fn native_production_state_round_best() {
    let mut cases = 0;
    for fields in fixtures("best") {
        let [label, input, previous, expected, marker] = fields.as_slice() else {
            panic!("invalid best row")
        };
        let [civ, phase, shields, support]: [i32; 4] = Fields::new(input).array();
        let [marker]: [i32; 1] = Fields::new(marker).array();
        let mut tracker = ProductionState::new(Scope::default()).unwrap();
        tracker.best = Fields::new(previous).array();
        let expected: [i16; 8] = Fields::new(expected).array();
        tracker.record_refresh(
            5,
            CachedCityTotals {
                economy: CityTotals {
                    shields,
                    support,
                    ..CityTotals::default()
                },
                ..CachedCityTotals::default()
            },
        );
        if phase == 0 {
            tracker.begin_civ_round(civ as u8).unwrap();
        } else {
            tracker.finish_city_phase(civ as u8).unwrap();
        }
        for owner in 0..8u8 {
            assert_eq!(
                tracker.best_production(owner),
                Ok(expected[owner as usize]),
                "{label}, civ {owner}"
            );
        }
        assert_eq!(
            tracker.active_city(),
            usize::try_from(marker).ok(),
            "{label}"
        );
        cases += 1;
    }
    assert!(cases > 0);
}

#[test]
fn native_production_state_queue_updates() {
    let mut cases = 0;
    for fields in fixtures("queue") {
        let [label, input, initial, during, expected] = fields.as_slice() else {
            panic!("invalid queue row")
        };
        let [civ, old, answer, observed]: [i8; 4] = Fields::new(input).array();
        let initial = ProductionCounts::from_row(counts(initial));
        let during = counts(during);
        let expected = counts(expected);
        let mut tracker = ProductionState::new(Scope::default()).unwrap();
        tracker.keep_production_counts(civ as u8, initial).unwrap();
        let current = tracker.production_counts(civ as u8).unwrap();
        let candidate = current.without_current(old).unwrap();
        assert_eq!(candidate.row(), &during, "{label}, chooser sees decrement");
        assert_eq!(
            tracker.production_counts(civ as u8),
            Ok(initial),
            "{label}, temporary row stays separate"
        );
        let item = if answer >= 99 { old } else { answer };
        assert_eq!(item, observed, "{label}");
        let row = candidate.with_result(item).unwrap();
        tracker.keep_production_counts(civ as u8, row).unwrap();
        tracker.begin_civ_round(civ as u8).unwrap();
        assert_eq!(
            tracker.production_counts(civ as u8).unwrap().row(),
            &expected,
            "{label}"
        );
        cases += 1;
    }
    assert!(cases > 0);
}

fn cached(values: [i32; 13]) -> CachedCityTotals {
    let [food, settler_food, settlers, shields, support, trade, trade_lost, happy, unhappy, shield_row, waste, aggressive_units, supported_units] =
        values;
    CachedCityTotals {
        economy: CityTotals {
            food,
            settler_food,
            settlers,
            shields,
            support,
            trade,
            trade_lost,
            happy,
            unhappy,
            shield_row,
        },
        waste,
        aggressive_units,
        supported_units,
    }
}

fn numbers(cache: CachedCityTotals) -> [i32; 13] {
    let economy = cache.economy;
    [
        economy.food,
        economy.settler_food,
        economy.settlers,
        economy.shields,
        economy.support,
        economy.trade,
        economy.trade_lost,
        economy.happy,
        economy.unhappy,
        economy.shield_row,
        cache.waste,
        cache.aggressive_units,
        cache.supported_units,
    ]
}

#[test]
fn native_production_state_last_totals() {
    let mut cases = 0;
    for fields in fixtures("cache") {
        let [label, cities, first, unforced, retained, second, markers] = fields.as_slice() else {
            panic!("invalid cache row")
        };
        let [a, b, owner]: [usize; 3] = Fields::new(cities).array();
        let unforced: [i32; 13] = Fields::new(unforced).array();
        let retained: [i32; 13] = Fields::new(retained).array();
        let second: [i32; 13] = Fields::new(second).array();
        let [one, cleared, two]: [i32; 3] = Fields::new(markers).array();
        let mut tracker = ProductionState::new(Scope::default()).unwrap();
        tracker.record_refresh(a, cached(Fields::new(first).array()));
        let snapshot = tracker.totals_for_chooser().unwrap();
        assert_eq!(snapshot.slot, a, "{label}");
        assert_eq!(
            numbers(snapshot.totals),
            unforced,
            "{label}, a different unforced city"
        );
        assert_eq!(tracker.active_city(), usize::try_from(one).ok(), "{label}");
        tracker.finish_city_phase(owner as u8).unwrap();
        assert_eq!(
            tracker.active_city(),
            usize::try_from(cleared).ok(),
            "{label}"
        );
        let snapshot = tracker.totals_for_chooser().unwrap();
        assert_eq!(snapshot.slot, a, "{label}");
        assert_eq!(
            numbers(snapshot.totals),
            retained,
            "{label}, marker clear keeps all totals"
        );
        tracker.record_refresh(b, cached(second));
        let snapshot = tracker.totals_for_chooser().unwrap();
        assert_eq!(snapshot.slot, b, "{label}");
        assert_eq!(
            numbers(snapshot.totals),
            second,
            "{label}, next forced refresh"
        );
        assert_eq!(tracker.active_city(), usize::try_from(two).ok(), "{label}");
        cases += 1;
    }
    assert!(cases > 0);
}

#[test]
fn native_production_state_unit_counts() {
    let mut cases = 0;
    for fields in fixtures("support") {
        let [label, family, units, expected] = fields.as_slice() else {
            panic!("invalid support row")
        };
        let [family]: [u8; 1] = Fields::new(family).array();
        let [supported, aggressive] = Fields::new(expected).array();
        let mut units = Fields::new(units);
        let rows = std::iter::from_fn(|| {
            units.more().then(|| HomeUnit {
                live_owned_and_homed: units.flag(),
                role: units.next(),
                armed: units.flag(),
                air: units.flag(),
                sheltered: units.flag(),
            })
        });
        assert_eq!(
            unit_totals(family, rows),
            UnitTotals {
                supported,
                aggressive
            },
            "{label}"
        );
        cases += 1;
    }
    assert!(cases > 0);
}

#[test]
fn native_production_state_scope() {
    for (scope, error) in [
        (
            Scope {
                network_game: true,
                ..Scope::default()
            },
            StateError::NetworkGame,
        ),
        (
            Scope {
                several_maps: true,
                ..Scope::default()
            },
            StateError::SeveralMaps,
        ),
        (
            Scope {
                space_race: true,
                ..Scope::default()
            },
            StateError::SpaceRace,
        ),
    ] {
        assert_eq!(ProductionState::new(scope).err(), Some(error));
    }
    let mut tracker = ProductionState::new(Scope::default()).unwrap();
    assert_eq!(
        tracker.totals_for_chooser().err(),
        Some(StateError::MissingTotals)
    );
    assert_eq!(tracker.finish_city_phase(1), Err(StateError::MissingTotals));
    assert_eq!(tracker.begin_civ_round(8), Err(StateError::InvalidRecord));
    assert_eq!(tracker.production_counts(8), Err(StateError::InvalidRecord));
    assert_eq!(
        ProductionCounts::default().without_current(UNIT_TYPES as i8),
        Err(StateError::InvalidRecord)
    );
    assert_eq!(
        ProductionCounts::default().with_result(UNIT_TYPES as i8),
        Err(StateError::InvalidRecord)
    );
}

/// The checksum of a game without ToTPP's further types is what it was when the tables had 80 rows.
#[test]
fn further_types_are_in_the_checksum_only_where_there_are_any() {
    let mut row = [7; UNIT_TYPES];
    assert_eq!(in_digest(&row), row);
    row[NATIVE_UNIT_TYPES..].fill(0);
    assert_eq!(in_digest(&row), [7; 80]);
}
