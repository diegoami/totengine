//! The city's window: everything has its own place in every installed scenario, and the pictures say what the figures do.
use super::ten_windows::{apart, in_every_scenario, Place};
use super::*;
use crate::client::ledger;

/// The Fall of Rome as the West Romans with Roma open, or nothing without an installation.
fn roma(scratch: &Path) -> Option<Client> {
    let home = std::env::var("CIVTOT_HOME").ok()?;
    let mut c = seeded_client(home, scratch.join("saves"));
    c.pick_scenario("FallRome/ROMFALL.scn").ok()?;
    key(&mut c, "Enter");
    let v = c.view()?;
    let roma = v.observation.cities.iter().find(|x| x.name == "Roma")?;
    c.city = v.cities.iter().copied().find(|e| e.slot == roma.index);
    c.action(Action::OpenCity).unwrap();
    Some(c)
}

/// Words lie on no other words, no button of another's, no picture, and stay in the panel where they begin; and no button
/// lies on another.
pub(super) fn assert_places(c: &Client, whose: &str) {
    let dx = c.dx();
    let moved = |(x, y, w, h): Place| (x + dx, y, w, h);
    let window = moved(c.city_window());
    let frame = c.frame();
    let ground =
        |d: &Draw| matches!(d, Draw::Rect { x, y, w, h, .. } if (*x, *y, *w, *h) == window);
    let from = frame.draws.iter().position(ground).expect("a city is open");
    let mut buttons = c.buttons();
    buttons.retain(|b| !matches!(b.action, Action::Menu(_)));
    let mut texts: Vec<(Place, &str)> = Vec::new();
    let mut pictures: Vec<(Place, &str)> = Vec::new();
    for d in &frame.draws[from..] {
        match d {
            // The clients' own line at the bottom, the menu bar, and the crosses on the map's squares.
            Draw::Text { y, text, .. } if *y == 744. || *y < chrome::MENU_H || text == "×" => (),
            Draw::Text {
                x, y, text, size, ..
            } => {
                let s = f64::from(*size);
                let place = (*x, *y + s * 0.15, ledger::width(text, *size), s * 0.95);
                texts.push((place, text));
            }
            Draw::Sprite { x, y, w, h, sprite } => pictures.push(((*x, *y, *w, *h), sprite)),
            _ => (),
        }
    }
    for (place, name) in &pictures {
        let on = !apart(*place, window);
        assert!(on, "{whose}: {name} is outside: {place:?}");
    }
    let works = c.works_pane().unwrap_or(c.info_pane());
    let panels = [
        city::RESOURCES,
        city::BUILD,
        city::TITLE,
        c.info_pane(),
        works,
        c.food_panel(),
        city::STRIP,
        c.city_window(),
    ];
    for (i, (place, words)) in texts.iter().enumerate() {
        let whole = |panel: Place| {
            let (x, y, w, h) = moved(panel);
            let begins = (x..x + w).contains(&place.0) && (y..y + h).contains(&place.1);
            let inside = place.0 + place.2 <= x + w - 3. && place.1 + place.3 <= y + h;
            !begins || inside
        };
        for panel in panels {
            assert!(
                whole(panel),
                "{whose}: \"{words}\" leaves {panel:?}: {place:?}"
            );
        }
        for (other, said) in &texts[..i] {
            assert!(apart(*place, *other), "{whose}: \"{words}\" on \"{said}\"");
        }
        for (picture, name) in &pictures {
            assert!(apart(*place, *picture), "{whose}: \"{words}\" on {name}");
        }
        for b in &buttons {
            let own = *words == b.label && b.contains(place.0, place.1);
            let within = place.0 + place.2 <= b.x + b.w;
            let off = !own && apart(*place, (b.x, b.y, b.w, b.h));
            assert!(
                own && within || off,
                "{whose}: \"{words}\" {place:?} and [{}] {:?}",
                b.label,
                (b.x, b.y, b.w, b.h)
            );
        }
    }
    for (i, b) in buttons.iter().enumerate() {
        let all = (b.x, b.y, b.w, b.h);
        let said = texts.iter().any(|t| t.1 == b.label);
        let face = matches!(b.action, Action::Specialist(..));
        assert!(said || face, "{whose}: [{}] has no words", b.label);
        let one = |p: &&(Place, &str)| (p.0 .0, p.0 .1) == (b.x, b.y);
        assert!(
            !face || pictures.iter().any(|p| one(&p)),
            "{whose}: no face"
        );
        for other in &buttons[..i] {
            let two = (other.x, other.y, other.w, other.h);
            let far = apart(all, two);
            assert!(far, "{whose}: [{}] on [{}]", b.label, other.label);
        }
    }
    for tip in &frame.tips {
        for d in &tip.draws {
            let (x, y, w, h) = match d {
                Draw::Rect { x, y, w, h, .. } => (*x, *y, *w, *h),
                Draw::Text {
                    x, y, text, size, ..
                } => (*x, *y, ledger::width(text, *size), f64::from(*size)),
                _ => continue,
            };
            let on_stage = x >= 0. && x + w <= frame.width && y >= 0. && y + h <= 768.;
            assert!(
                on_stage,
                "{whose}: a tip leaves the stage: {d:?}",
                d = (x, y, w, h)
            );
        }
    }
}

/// All panels of the open city with all pages of their lists.
fn assert_panels(c: &mut Client, whose: &str) {
    for panel in [
        CityPanel::Info,
        CityPanel::Support,
        CityPanel::Improvements,
        CityPanel::Happy,
    ] {
        c.action(Action::CityPanel(panel)).unwrap();
        for page in 0..c.city_panel_pages() {
            c.city_panel_page = page;
            assert_places(c, &format!("{whose}, {}, {page}", panel.label()));
        }
    }
}

fn look_at_cities(c: &mut Client, whose: &str) {
    let v = c.view().unwrap();
    let size = |e: &Entity| {
        let mut all = v.observation.cities.iter();
        all.find(|k| k.index == e.slot).map_or(0, |k| k.size)
    };
    let mut cities = v.cities.clone();
    cities.sort_by_key(|e| std::cmp::Reverse(size(e)));
    for (i, city) in cities.into_iter().enumerate() {
        c.city = Some(city);
        if c.action(Action::OpenCity).is_err() {
            continue;
        }
        let whose = format!("{whose}, city {}", city.slot);
        let widths: &[u32] = if i < 3 { &[1024, 1365, 1792] } else { &[1024] };
        for &width in widths {
            let fullscreen = false;
            input(
                c,
                Input::Display {
                    width,
                    fullscreen,
                    tall: 768.,
                },
            );
            // Whatever the scenario begins with lies over the window.
            c.modal = None;
            if i < 3 {
                assert_panels(c, &format!("{whose}, {width}"));
            } else {
                assert_places(c, &whose);
            }
        }
    }
    c.city_open = false;
}

#[test]
fn the_city_window_fits_in_every_installed_scenario() {
    in_every_scenario(look_at_cities);
}

/// The same without an installation, and with the largest city there can be and many specialists.
#[test]
fn the_city_window_fits_without_an_installation() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    look_at_cities(&mut c, "the open demo");
    for (size, specialists) in [(1, 0), (20, 0), (24, 16), (60, 20), (63, 43), (127, 63)] {
        let session = &mut c.loaded.as_mut().unwrap().session;
        session.edit_world_for_tests(|w, _| {
            let city = &mut w.cities[0];
            city.size = size;
            city.worked = city.worked & 0x03ff_ffff | specialists << 26;
            city.specialists = 0x1b1b_1b1b;
            (city.name, city.food_box) = ("Wwwwwwwwwwwwwww".into(), 900);
            (city.shield_box, city.buildings) = (999, [0xff; 5]);
        });
        c.refresh();
        look_at_cities(&mut c, &format!("size {size}, {specialists} specialists"));
        c.action(Action::OpenCity).unwrap();
        c.action(Action::CityPanel(CityPanel::Info)).unwrap();
        let faces = |c: &Client| {
            let draws = c.frame().draws;
            let face = |d: &&Draw| matches!(d, Draw::Sprite { sprite, .. } if sprite.starts_with("citizen-") || sprite.starts_with("face-"));
            draws.iter().filter(face).count()
        };
        assert_eq!(faces(&c), usize::from(size));
        c.city_open = false;
    }
}

/// So many icons of a kind stand in the rows as the figures beside them say.
#[test]
fn the_rows_of_icons_are_the_figures() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = roma(scratch.path()) else {
        return;
    };
    let v = c.view().unwrap();
    let (_, y, _, h) = city::RESOURCES;
    for city in v.cities.clone() {
        c.city = Some(city);
        let frame = c.frame();
        let icons = |name: &str| {
            let one = |d: &&Draw| matches!(d, Draw::Sprite { sprite, y: at, .. } if sprite == name && (y..y + h).contains(at));
            frame.draws.iter().filter(one).count() as i32
        };
        let e = v.observation.city_economy.iter();
        let e = e.clone().find(|e| e.index == city.slot).unwrap();
        let s = c.sources().unwrap();
        let support = v.city_support.iter().find(|x| x.0 == city.slot).unwrap().1;
        assert_eq!(icons("sum-tax"), e.finance.taxes);
        assert_eq!(icons("sum-luxury"), e.finance.luxuries);
        assert_eq!(icons("sum-science"), e.finance.science);
        assert_eq!(icons("sum-hunger"), (-e.food_surplus).max(0));
        assert_eq!(icons("sum-shield"), support + e.net_shields.max(0));
        let trade = engine::city_sources::CitySources::sum(&s.trade);
        assert_eq!(icons("sum-trade"), trade);
        let out = v.observation.cities.iter().find(|k| k.index == city.slot);
        let out = out.unwrap().output.unwrap();
        assert_eq!(icons("sum-corruption"), out.corruption);
        assert_eq!(icons("sum-shortage"), out.waste + (-e.net_shields).max(0));
        assert_eq!(icons("sum-food"), out.food);
    }
}

/// Resting on a figure tells what makes it up, down to the building.
#[test]
fn a_figure_tells_where_it_comes_from() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(c) = roma(scratch.path()) else {
        return;
    };
    let tips = c.frame().tips;
    let said = |x: f64, y: f64| -> Vec<String> {
        let tip = tip_at(&tips, x, y).unwrap_or_else(|| panic!("nothing at {x}, {y}"));
        let words = tip.draws.iter().filter_map(|d| match d {
            Draw::Text { text, .. } => Some(text.clone()),
            _ => None,
        });
        words.collect()
    };
    let (x, y, w, _) = city::RESOURCES;
    let row = |i: usize| y + 40. + city_rows::ROW * i as f64;
    let food = said(x + 30., row(0));
    assert_eq!(food[0], "Food left over: 0");
    assert!(
        food.contains(&"−45  eaten by 15 citizens".to_string()),
        "{food:?}"
    );
    let gold = said(x + 30., row(2));
    assert!(gold.iter().any(|l| l.ends_with("MarketPlace")), "{gold:?}");
    assert!(
        gold.iter().any(|l| l.ends_with("70% of the trade")),
        "{gold:?}"
    );
    let shields = said(x + w - 30., row(3));
    assert!(
        shields.contains(&"−4  support of 4 units".to_string()),
        "{shields:?}"
    );
    let upkeep = said(x + w - 30., y + 40. + city_rows::ROW * 4. - 5.);
    assert!(upkeep.iter().any(|l| l.contains("Temple")), "{upkeep:?}");
    let mood = said(x + 30., city::STRIP.1 + 20.);
    assert!(
        mood.iter().any(|l| l.ends_with("after military units")),
        "{mood:?}"
    );
}

/// Units stand there with their pictures, names, homes and orders, and never with the program's number; every improvement can
/// be reached by the wheel, with its picture.
#[test]
fn units_and_improvements_have_pictures_and_words() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = roma(scratch.path()) else {
        return;
    };
    let said = texts_of(&c);
    assert!(
        said.contains(&"WRE Roman Inf. (veteran)".to_string()),
        "{said:?}"
    );
    assert!(
        said.contains(&"from Roma · fortified".to_string()),
        "{said:?}"
    );
    assert!(!said.iter().any(|t| t.contains('#')), "{said:?}");
    c.action(Action::CityPanel(CityPanel::Support)).unwrap();
    let said = texts_of(&c);
    assert!(said.iter().any(|t| t.starts_with("in Roma · ")), "{said:?}");
    assert!(!said.iter().any(|t| t.contains('#')), "{said:?}");
    c.action(Action::CityPanel(CityPanel::Improvements))
        .unwrap();
    let v = c.view().unwrap();
    let info = v.city_info.iter().find(|d| d.index == c.city.unwrap().slot);
    let all: Vec<u8> = info.unwrap().improvements.iter().map(|i| i.id).collect();
    assert!(all.len() > 12);
    let mut seen = std::collections::BTreeSet::new();
    let (x, y, _, _) = city::INFO_PANE;
    for _ in 0..c.city_panel_pages() {
        for d in c.frame().draws {
            if let Draw::Sprite { sprite, x: at, .. } = d {
                if let Some(id) = sprite.strip_prefix("improvement-").filter(|_| at > x) {
                    seen.insert(id.parse::<u8>().unwrap());
                }
            }
        }
        let (x, y) = (x + 60., y + 100.);
        input(&mut c, Input::Wheel { x, y, delta: 1 });
    }
    assert_eq!(seen.into_iter().collect::<Vec<_>>(), {
        let mut all = all;
        all.sort_unstable();
        all
    });
}

/// The faces of a city with a specialist: a click on that face changes the work.
#[test]
fn a_specialists_face_is_clicked() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = roma(scratch.path()) else {
        return;
    };
    let city = c.city.unwrap();
    let detail = |c: &Client| {
        let v = c.view().unwrap();
        let mut all = v.city_citizens.into_iter();
        all.find(|d| d.index == city.slot).unwrap()
    };
    let radius = detail(&c).radius;
    let tile = radius.iter().take(20).position(|t| t.worked).unwrap();
    let (x, y) = city::spot(tile);
    input(&mut c, Input::Click { x, y });
    assert_eq!(detail(&c).specialists, [1]);
    let place = c.buttons().into_iter();
    let place = place
        .into_iter()
        .find(|b| matches!(b.action, Action::Specialist(..)))
        .unwrap();
    let sprite = |c: &Client| {
        let mut all = c.frame().draws.into_iter();
        all.find_map(|d| match d {
            Draw::Sprite { x, y, sprite, .. } if (x, y) == (place.x, place.y) => Some(sprite),
            _ => None,
        })
        .unwrap()
    };
    assert!(sprite(&c).ends_with("-8"), "{}", sprite(&c));
    let (x, y) = (place.x + 10., place.y + 10.);
    input(&mut c, Input::Click { x, y });
    assert_eq!(detail(&c).specialists, [2]);
    assert!(sprite(&c).ends_with("-9"), "{}", sprite(&c));
}

/// On an ordinary wide screen the improvements stand beside the units, whichever panel is open, and a large city needs no
/// second page for them; on a narrow one they keep their key.
#[test]
fn a_wide_stage_has_units_and_improvements_side_by_side() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = roma(scratch.path()) else {
        return;
    };
    c.modal = None;
    let keys = |c: &Client| -> Vec<String> { c.buttons().into_iter().map(|b| b.label).collect() };
    assert!(keys(&c).contains(&"Improvements".to_string()));
    assert_eq!(c.works_pane(), None);
    let display = |c: &mut Client, width| {
        let fullscreen = false;
        input(
            c,
            Input::Display {
                width,
                fullscreen,
                tall: 768.,
            },
        );
        c.modal = None;
    };
    // 1366 x 768 and 1920 x 1080.
    display(&mut c, 1365);
    assert!(!keys(&c).contains(&"Improvements".to_string()));
    let info = c.view().unwrap().city_info;
    let info = info.iter().find(|d| d.index == c.city.unwrap().slot);
    let info = info.unwrap();
    assert!(info.improvements.len() > 8, "a large city");
    for panel in [CityPanel::Info, CityPanel::Support, CityPanel::Happy] {
        c.action(Action::CityPanel(panel)).unwrap();
        let said = texts_of(&c);
        for item in &info.improvements {
            let name = c.item_name(-(item.id as i8));
            assert!(said.contains(&name), "{name} beside {}", panel.label());
        }
    }
    // Its order is its own.
    c.action(Action::CityPanel(CityPanel::Support)).unwrap();
    c.action(Action::CityPanelSort(true)).unwrap();
    let labels = keys(&c);
    let sorts: Vec<_> = labels.iter().filter(|l| l.starts_with("Sort: ")).collect();
    assert_eq!(sorts, ["Sort: listed", "Sort: name"]);
    // The window stands in the middle, and what is clicked is what is drawn.
    let (x, _, w, _) = c.city_window();
    assert!((x + c.dx() - (1365. - x - c.dx() - w)).abs() <= 1.);
    let sale = c.buttons().into_iter();
    let sale = { sale }.find(|b| matches!(b.action, Action::InspectSale(..)));
    let sale = sale.expect("something can be sold");
    assert!(sale.x > city::INFO_PANE.0 + city::INFO_PANE.2 + c.dx());
    click_point(&mut c, (sale.x + 3., sale.y + 3.));
    assert!(matches!(c.modal, Some(Modal::Sale { .. })));
}

/// No words of programmers in the city's windows.
#[test]
fn the_citys_windows_speak_to_a_player() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    open_city(&mut c);
    let mut said = Vec::new();
    for tile in 0..21 {
        c.city_tile = tile;
        said.extend(texts_of(&c));
    }
    for panel in [
        CityPanel::Support,
        CityPanel::Improvements,
        CityPanel::Happy,
    ] {
        c.action(Action::CityPanel(panel)).unwrap();
        said.extend(texts_of(&c));
    }
    let city = c.city.unwrap();
    for action in [Action::Production(city), Action::Improvements(city)] {
        c.action(action).unwrap();
        said.extend(texts_of(&c));
        c.action(Action::Cancel).unwrap();
    }
    for words in [
        "inspect", "Draft", "Toggle", "Edits", "edits", "Tile ", "tile", "List ",
    ] {
        let bad = said.iter().find(|t| t.contains(words));
        assert_eq!(bad, None, "\"{words}\"");
    }
}

/// No label reaches over the edge of its key, in the window with the lowest keys.
#[test]
fn labels_stay_in_their_keys() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    open_city(&mut c);
    let draws = c.frame().draws;
    let mut low = 0;
    for b in c.buttons().iter().filter(|b| b.h < 36.) {
        let label = draws.iter().find_map(|d| match d {
            Draw::Text {
                x, y, text, size, ..
            } if *text == b.label && *x == b.x + 7. && (b.y..b.y + b.h).contains(y) => {
                Some((*y, f64::from(*size)))
            }
            _ => None,
        });
        let Some((y, size)) = label else { continue };
        low += 1;
        assert!(
            y + size * 0.95 <= b.y + b.h,
            "{} {y} {size} {}",
            b.label,
            b.y + b.h
        );
    }
    assert!(low >= 5, "{low}");
}
