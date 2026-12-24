//! Shared own-city workspace; adapters receive only filtered presentation.
//!
//! Decision 0009 / #439: the original draws floating stone panels over the
//! map (City Resources, Build, radius map, title/panels, Food Storage and the
//! citizen strip). Every string and command the Layout B window had is kept;
//! only the presentation moves.
use super::chrome::group_digits;
use super::style;
use super::*;
use engine::yields::{RADIUS_DX, RADIUS_DY};

/// Where the city surface begins over the band. The original keeps the
/// band's first lines (status, Loc, Viewing Pieces) and covers the rest; the
/// value sits on a band text boundary so no prompt is cut in half.
pub(super) const CITY_TOP: f64 = 92.;
/// City Resources panel `(x, y, w, h)` at the top left.
pub(super) const RESOURCES: (f64, f64, f64, f64) = (44., 96., 240., 240.);
/// Build panel at the left, below City Resources. Slightly wider than the
/// original's so the buy price clears the button with either serif face.
pub(super) const BUILD: (f64, f64, f64, f64) = (44., 376., 200., 276.);
/// Title panel at the top right: name, population and treasury.
pub(super) const TITLE: (f64, f64, f64, f64) = (608., 88., 388., 78.);
/// Left edge and top of the stacked Info/Support/Improvements/Happy/Close
/// keys.
pub(super) const PANEL_KEY: (f64, f64) = (624., 176.);
/// The info pane at the right.
pub(super) const INFO_PANE: (f64, f64, f64, f64) = (766., 176., 230., 348.);
/// Food Storage panel at the bottom right.
pub(super) const FOOD: (f64, f64, f64, f64) = (770., 584., 226., 122.);
/// Citizen strip along the bottom left.
pub(super) const STRIP: (f64, f64, f64, f64) = (44., 682., 590., 74.);
/// Role keys the citizen strip holds, and the slots whose role can change.
const STRIP_KEYS: usize = 12;
const EDITABLE_SPECIALISTS: usize = 16;
/// Centre of the city-radius diamonds and the step between tiles.
const RADIUS_CENTRE: (f64, f64) = (500., 466.);
const RADIUS_STEP: (f64, f64) = (60., 33.);
/// Drawn size of one radius tile.
const RADIUS_SIZE: (f64, f64) = (120., 66.);

pub(super) fn spot(k: usize) -> (f64, f64) {
    (
        RADIUS_CENTRE.0 + f64::from(RADIUS_DX[k]) * RADIUS_STEP.0,
        RADIUS_CENTRE.1 + f64::from(RADIUS_DY[k]) * RADIUS_STEP.1,
    )
}

/// Drawn size of a yield icon: the original's 10x10 cell at its city window's
/// 150% (measured in `docs/manual/screenshots/original/city.png`).
const YIELD_ICON: f64 = 15.;
/// Inset of the icon row from the tile's left and right points.
const YIELD_MARGIN: f64 = 12.;

/// Where each icon of one tile's row starts and what it shows (`0x4de6c5..0x4de8a6`):
/// food, then shields, then trade, centred on the tile. The step is one icon
/// plus a pixel; a longer row overlaps (`0x51b770`), each icon drawn over the
/// one before it.
pub(super) fn yield_row(yields: [i32; 3]) -> Vec<(f64, &'static str)> {
    let kinds: Vec<&'static str> = ["yield-food", "yield-shield", "yield-trade"]
        .into_iter()
        .zip(yields)
        .flat_map(|(sprite, n)| std::iter::repeat_n(sprite, n.max(0) as usize))
        .collect();
    let n = kinds.len().max(1) as i32;
    let avail = (RADIUS_SIZE.0 - 2. * YIELD_MARGIN) as i32;
    let full = YIELD_ICON as i32 + 1;
    let step = if n == 1 {
        full
    } else {
        ((avail - full) / (n - 1)).clamp(1, full)
    };
    let left = f64::from((avail - step * n).max(0) / 2) + YIELD_MARGIN - RADIUS_SIZE.0 / 2.;
    let kinds = if kinds.is_empty() {
        vec!["yield-none"]
    } else {
        kinds
    };
    kinds
        .into_iter()
        .enumerate()
        .map(|(i, sprite)| (left + f64::from(step * i as i32), sprite))
        .collect()
}

fn yield_icons(draws: &mut Vec<Draw>, x: f64, y: f64, yields: [i32; 3]) {
    for (dx, sprite) in yield_row(yields) {
        draws.push(Draw::Sprite {
            x: x + dx,
            y: y - 7.,
            w: YIELD_ICON,
            h: YIELD_ICON,
            sprite: sprite.into(),
        });
    }
}

/// Food Storage status: famine/deficit/blocked growth take precedence over
/// the next-citizen estimate. The engine's growth phase keeps the current size
/// when an Aqueduct/Sewer requirement blocks growth, so a finite estimate would
/// promise growth that cannot happen.
pub(super) fn growth_text(
    food_box: i32,
    surplus: i32,
    threshold: i32,
    blocked: bool,
) -> (String, bool) {
    if food_box < 0 {
        ("Food debt: famine pending".into(), true)
    } else if surplus < 0 {
        ("Food deficit: starvation risk".into(), true)
    } else if blocked {
        ("Growth requires improvement".into(), false)
    } else if surplus > 0 && food_box < threshold {
        let left = threshold - food_box;
        let turns = (left + surplus - 1) / surplus;
        (format!("Next Citizen: {turns} turns"), false)
    } else {
        ("Next Citizen: —".into(), false)
    }
}

impl Client {
    pub(super) fn close_city_production(&mut self) -> Result<(), String> {
        if let Some(city) = self.view().and_then(|v| v.production_context_city) {
            self.order(Command::CloseProduction { city })?;
        }
        Ok(())
    }
    pub(super) fn city_click(&mut self, x: f64, y: f64) -> Result<(), String> {
        let nearest = (0..21).find(|&k| {
            let (cx, cy) = spot(k);
            (x - cx).abs() / RADIUS_STEP.0 + (y - cy).abs() / RADIUS_STEP.1 <= 1.
        });
        if let Some(k) = nearest {
            self.city_tile = k as u8;
            let city = self.city.ok_or("Select an own city first")?;
            self.action(Action::Worker(city, k as u8))?;
        }
        Ok(())
    }

    pub(super) fn city_key(&mut self, key: &str) -> Result<(), String> {
        match key {
            "ArrowRight" | "ArrowDown" if self.city_panel == CityPanel::Info => {
                self.city_tile = (self.city_tile + 1) % 21;
                Ok(())
            }
            "ArrowLeft" | "ArrowUp" if self.city_panel == CityPanel::Info => {
                self.city_tile = (self.city_tile + 20) % 21;
                Ok(())
            }
            "PageDown" => self.action(Action::CityStep(1)),
            "PageUp" => self.action(Action::CityStep(-1)),
            " " if self.city_panel == CityPanel::Info => self.action(Action::Worker(
                self.city.ok_or("Select an own city first")?,
                self.city_tile,
            )),
            "Ctrl+s" => self.action(Action::Save),
            "Ctrl+l" => self.action(Action::Load),
            "?" => self.action(Action::Help),
            _ => Ok(()),
        }
    }

    pub(super) fn city_buttons(&self) -> Vec<Button> {
        let mut b = Vec::new();
        let mut add = |x, y, w, h, label: &str, action| {
            b.push(Button {
                x,
                y,
                w,
                h,
                label: label.into(),
                action,
            })
        };
        // Enter on a freshly opened window returns to the map, so Close is
        // the first focus target; it draws at the bottom of the stack.
        add(
            PANEL_KEY.0,
            PANEL_KEY.1 + 5. * 38.,
            136.,
            34.,
            "Close [Esc]",
            Action::CloseCity,
        );
        // The original's stacked panel keys above it.
        for (i, panel) in [
            CityPanel::Info,
            CityPanel::Support,
            CityPanel::Improvements,
            CityPanel::Happy,
        ]
        .into_iter()
        .enumerate()
        {
            add(
                PANEL_KEY.0,
                PANEL_KEY.1 + i as f64 * 38.,
                136.,
                34.,
                panel.label(),
                Action::CityPanel(panel),
            );
        }
        if let Some(city) = self.city {
            add(
                PANEL_KEY.0,
                PANEL_KEY.1 + 4. * 38.,
                136.,
                34.,
                "Rename",
                Action::RenameCity(city),
            );
        }
        // City cycling arrows in the title panel (PgUp/PgDn keep working).
        add(
            TITLE.0 + TITLE.2 - 92.,
            TITLE.1 + 8.,
            40.,
            20.,
            "PgUp",
            Action::CityStep(-1),
        );
        add(
            TITLE.0 + TITLE.2 - 48.,
            TITLE.1 + 8.,
            40.,
            20.,
            "PgDn",
            Action::CityStep(1),
        );
        if let Some(city) = self.city {
            let (bx, by, _, _) = BUILD;
            add(
                bx + 8.,
                by + 178.,
                160.,
                26.,
                "Choose production",
                Action::Production(city),
            );
            add(
                bx + 8.,
                by + 208.,
                104.,
                26.,
                "Buy production",
                Action::Buy(city),
            );
            add(
                bx + 8.,
                by + 238.,
                160.,
                26.,
                "Improvements / sell",
                Action::Improvements(city),
            );
            add(
                300.,
                626.,
                190.,
                26.,
                if self.city_panel == CityPanel::Info {
                    "Toggle selected tile [Space]"
                } else {
                    "Toggle selected tile"
                },
                Action::Worker(city, self.city_tile),
            );
            add(
                500.,
                626.,
                180.,
                26.,
                "Auto workers (centre tile)",
                Action::Worker(city, 20),
            );
            if let Some(detail) = self
                .view()
                .and_then(|v| v.city_citizens.into_iter().find(|c| c.index == city.slot))
            {
                // The citizens strip: specialists as role keys, six a row.
                // Only the first sixteen have editable roles (the rest are
                // fixed entertainers); past twelve they take a second page,
                // flipped by the last key.
                let editable = detail.specialists.len().min(EDITABLE_SPECIALISTS);
                let paged = editable > STRIP_KEYS;
                let first = if paged && self.specialist_page {
                    STRIP_KEYS - 1
                } else {
                    0
                };
                let shown = if paged { STRIP_KEYS - 1 } else { STRIP_KEYS };
                let at = |key: usize| (84. + (key % 6) as f64 * 90., 708. + (key / 6) as f64 * 22.);
                if paged {
                    let (x, y) = at(STRIP_KEYS - 1);
                    let other = if first == 0 {
                        format!("More: {}-{editable}", STRIP_KEYS)
                    } else {
                        format!("Back: 1-{}", STRIP_KEYS - 1)
                    };
                    add(x, y, 88., 20., &other, Action::SpecialistPage);
                }
                for (key, (i, role)) in detail
                    .specialists
                    .iter()
                    .enumerate()
                    .take(editable)
                    .skip(first)
                    .take(shown)
                    .enumerate()
                {
                    let name = match role {
                        1 => "Entertainer",
                        2 => "Tax collector",
                        3 => "Scientist",
                        _ => "Unused",
                    };
                    let (x, y) = at(key);
                    add(
                        x,
                        y,
                        88.,
                        20.,
                        &format!("{}: {name}", i + 1),
                        Action::Specialist(city, i as u8),
                    );
                }
            }
        }
        b.extend(self.city_panel_buttons());
        b
    }

    /// One floating stone panel, framed like the band's inset panels.
    fn city_panel(&self, draws: &mut Vec<Draw>, rect: (f64, f64, f64, f64)) {
        style::panel_frame(draws, rect.0, rect.1, rect.2, rect.3, false);
    }

    /// A gold serif section heading, as the original's city panels use.
    fn heading(&self, draws: &mut Vec<Draw>, x: f64, y: f64, label: &str) {
        draws.push(text(x, y, label, style::TYPE_BODY, style::GOLD));
        draws.push(rect(x, y + 20., 40., 1., style::GOLD_DIM));
    }

    /// The five measured 20x20 resource markers from the install's
    /// `Icons.bmp` (docs/ui/asset-preview.js), shared with the map frame.
    fn resource_icon(&self, draws: &mut Vec<Draw>, x: f64, y: f64, kind: usize) {
        let sprite = match kind {
            0 => "resource-food",
            1 => "resource-tax",
            2 => "resource-luxury",
            3 => "resource-science",
            _ => "resource-production",
        };
        draws.push(Draw::Sprite {
            x,
            y,
            w: 20.,
            h: 20.,
            sprite: sprite.into(),
        });
    }

    /// One labelled resource row: icon, label and value, as the original's
    /// City Resources panel.
    fn resource_row(
        &self,
        draws: &mut Vec<Draw>,
        x: f64,
        y: f64,
        kind: usize,
        label: &str,
        value: String,
    ) {
        self.resource_icon(draws, x, y + 1., kind);
        draws.push(text(x + 24., y, label, style::TYPE_SMALL, style::TEXT));
        // A fixed value column: the original aligns the five values, and an
        // estimate of the label's width overlaps them with a wider serif face
        // (the desktop build).
        draws.push(text(
            x + 24. + 170.,
            y,
            &value,
            style::TYPE_SMALL,
            style::TEXT_BRIGHT,
        ));
    }

    pub(super) fn city_draw(&self, draws: &mut Vec<Draw>, v: &HumanView) {
        let Some(city) = self.city else { return };
        let Some(c) = v
            .observation
            .cities
            .iter()
            .find(|c| c.index == city.slot && c.owner == v.observation.civ)
        else {
            return;
        };
        let Some(detail) = v.city_citizens.iter().find(|d| d.index == city.slot) else {
            return;
        };
        // The title panel: name, population and treasury (the original).
        self.city_panel(draws, TITLE);
        draws.push(text(
            TITLE.0 + 14.,
            TITLE.1 + 8.,
            &c.name,
            style::TYPE_TITLE,
            style::GOLD,
        ));
        let population = style::city_population(c.size);
        draws.push(text(
            TITLE.0 + 14.,
            TITLE.1 + 38.,
            &format!("Population {}", group_digits(population)),
            style::TYPE_SMALL,
            style::TEXT_BRIGHT,
        ));
        draws.push(text(
            TITLE.0 + 14.,
            TITLE.1 + 56.,
            &format!("Treasury: {} Gold", v.observation.treasury),
            style::TYPE_SMALL,
            style::TEXT,
        ));
        // City Resources: the original's five net rows.
        self.city_panel(draws, RESOURCES);
        self.heading(draws, RESOURCES.0 + 10., RESOURCES.1 + 8., "City Resources");
        let (rx, ry) = (RESOURCES.0 + 10., RESOURCES.1 + 40.);
        if let Some(e) = v
            .observation
            .city_economy
            .iter()
            .find(|e| e.index == city.slot)
        {
            self.resource_row(
                draws,
                rx,
                ry,
                0,
                "Net Food",
                format!("{:+}", e.food_surplus),
            );
            self.resource_row(
                draws,
                rx,
                ry + 30.,
                1,
                "Net Taxes",
                e.finance.taxes.to_string(),
            );
            self.resource_row(
                draws,
                rx,
                ry + 60.,
                2,
                "Net Luxury",
                e.finance.luxuries.to_string(),
            );
            self.resource_row(
                draws,
                rx,
                ry + 90.,
                3,
                "Net Science",
                e.finance.science.to_string(),
            );
            self.resource_row(
                draws,
                rx,
                ry + 120.,
                4,
                "Net Production",
                e.net_shields.to_string(),
            );
            // The Layout B detail stays available below the net rows.
            draws.push(text(
                rx,
                ry + 150.,
                &format!("Trade {}", c.output.unwrap_or_default().trade),
                style::TYPE_SMALL,
                style::TEXT_DIM,
            ));
            draws.push(text(
                rx,
                ry + 164.,
                &format!("Happy {} · unhappy {}", e.happy, e.unhappy),
                style::TYPE_SMALL,
                style::TEXT_DIM,
            ));
            draws.push(text(
                rx,
                ry + 178.,
                &format!("Upkeep {}", e.upkeep),
                style::TYPE_SMALL,
                style::TEXT_DIM,
            ));
        }
        // Build: item, progress, picture, turns and the buy price.
        self.city_panel(draws, BUILD);
        self.heading(draws, BUILD.0 + 10., BUILD.1 + 8., "Build");
        draws.push(text(
            BUILD.0 + 10.,
            BUILD.1 + 34.,
            "Currently producing:",
            style::TYPE_SMALL,
            style::TEXT_DIM,
        ));
        let item_id = c.building;
        let item = item_id
            .map(|id| self.item_name(id))
            .unwrap_or_else(|| "Unavailable".into());
        let mut name: Vec<_> = item.chars().collect();
        if name.len() > 22 {
            name.truncate(21);
            name.push('…');
        }
        draws.push(text(
            BUILD.0 + 10.,
            BUILD.1 + 50.,
            &name.iter().collect::<String>(),
            style::TYPE_BODY,
            style::WHITE,
        ));
        if let Some(p) = v.city_production.iter().find(|p| p.index == city.slot) {
            if let Some(cost) = p.required.filter(|c| *c > 0) {
                let done = (f64::from(p.stored) / f64::from(cost)).clamp(0., 1.);
                draws.push(rect(BUILD.0 + 10., BUILD.1 + 72., 156., 10., style::INSET));
                draws.push(rect(
                    BUILD.0 + 10.,
                    BUILD.1 + 72.,
                    156. * done,
                    10.,
                    style::GOLD,
                ));
            }
            let shields = p.required.map_or_else(
                || format!("Shields: {}", p.stored),
                |cost| format!("Shields: {} / {cost}", p.stored),
            );
            draws.push(text(
                BUILD.0 + 10.,
                BUILD.1 + 88.,
                &shields,
                style::TYPE_SMALL,
                style::TEXT,
            ));
            let estimate = match (p.remaining, p.turns) {
                (Some(0), _) => "Funded — next production phase".into(),
                (Some(n), Some(turns)) => format!("Remaining: {n} (~{turns} turns)"),
                (Some(n), None) => format!("Remaining: {n}; no current output"),
                _ => "No finite shield target".into(),
            };
            draws.push(text(
                BUILD.0 + 10.,
                BUILD.1 + 104.,
                &estimate,
                style::TYPE_SMALL,
                style::TEXT,
            ));
            // The item's picture, as the original's Build panel shows.
            if let Some(id) = item_id.filter(|id| *id > 0) {
                draws.push(Draw::Sprite {
                    x: BUILD.0 + 10.,
                    y: BUILD.1 + 122.,
                    w: 48.,
                    h: 48.,
                    sprite: format!("unit-{id}"),
                });
            }
            if let Ok(q) = &p.hurry {
                draws.push(text(
                    BUILD.0 + 128.,
                    BUILD.1 + 214.,
                    &format!("{} gold", q.price),
                    style::TYPE_SMALL,
                    style::TEXT_BRIGHT,
                ));
            }
        }
        // Food Storage, bottom right.
        self.city_panel(draws, FOOD);
        self.heading(draws, FOOD.0 + 10., FOOD.1 + 8., "Food Storage");
        let full = f64::from(detail.growth_threshold.max(1));
        let stored = f64::from(detail.food_box.max(0)).min(full);
        draws.push(rect(
            FOOD.0 + 12.,
            FOOD.1 + 36.,
            FOOD.2 - 24.,
            10.,
            style::INSET,
        ));
        draws.push(rect(
            FOOD.0 + 12.,
            FOOD.1 + 36.,
            (FOOD.2 - 24.) * stored / full,
            10.,
            style::MOVE_OK,
        ));
        draws.push(text(
            FOOD.0 + 10.,
            FOOD.1 + 52.,
            &format!(
                "Food store {} / {}",
                detail.food_box, detail.growth_threshold
            ),
            style::TYPE_SMALL,
            style::TEXT,
        ));
        let surplus = v
            .observation
            .city_economy
            .iter()
            .find(|e| e.index == city.slot)
            .map_or(0, |e| e.food_surplus);
        let blocked = v
            .observation
            .city_economy
            .iter()
            .find(|e| e.index == city.slot)
            .is_some_and(|e| e.growth_block.is_some());
        let (next, warn) = growth_text(
            i32::from(detail.food_box),
            surplus,
            detail.growth_threshold,
            blocked,
        );
        draws.push(text(
            FOOD.0 + 10.,
            FOOD.1 + 92.,
            &next,
            style::TYPE_SMALL,
            if warn { style::WARN } else { style::GOLD },
        ));
        // The citizen strip: portrait, worker count and the specialist keys.
        self.city_panel(draws, STRIP);
        draws.push(Draw::Sprite {
            x: STRIP.0 + 8.,
            y: STRIP.1 + 8.,
            w: 27.,
            h: 32.,
            sprite: "citizen-0".into(),
        });
        let workers = detail.radius.iter().take(20).filter(|t| t.worked).count();
        let specialists = detail.specialists.len();
        let hint = if specialists > EDITABLE_SPECIALISTS {
            format!(
                "click to cycle a role · {}-{specialists} stay entertainers",
                EDITABLE_SPECIALISTS + 1
            )
        } else {
            "click a specialist to cycle its role".into()
        };
        draws.push(text(
            STRIP.0 + 46.,
            STRIP.1 + 6.,
            &format!("Workers {workers} · specialists {specialists} · {hint}"),
            style::TYPE_SMALL,
            style::TEXT_BRIGHT,
        ));
        // The radius map: bigger, as the original's city view, with yields.
        let mut tiles = (0..21).collect::<Vec<_>>();
        tiles.sort_by_key(|&k| RADIUS_DY[k]);
        for k in tiles {
            let t = &detail.radius[k];
            let (x, y) = spot(k);
            let (tw, th) = RADIUS_SIZE;
            if let Some(t) = &t.terrain {
                draws.push(Draw::Sprite {
                    x: x - tw / 2.,
                    y: y - th / 2.,
                    w: tw,
                    h: th,
                    sprite: format!("terrain-{}-0", t.terrain),
                });
                if let Some(name) = match t.terrain {
                    3 => Some("forest"),
                    4 => Some("hills"),
                    5 => Some("mountains"),
                    _ => None,
                } {
                    draws.push(Draw::Sprite {
                        x: x - tw / 2.,
                        y: y - th / 2.,
                        w: tw,
                        h: th,
                        sprite: format!("{name}-0"),
                    });
                }
                if t.river || t.road || t.rail {
                    draws.push(Draw::Line {
                        x: x - 16.,
                        y: y + 8.,
                        x2: x + 16.,
                        y2: y + 8.,
                        color: if t.river { style::LINK } else { "#c1a780" }.into(),
                        width: 2.,
                    });
                }
            } else {
                draws.push(rect(x - 48., y - 20., 96., 40., style::INSET));
            }
            if k == 20 {
                draws.push(Draw::Sprite {
                    x: x - 32.,
                    y: y - 44.,
                    w: 64.,
                    h: 48.,
                    sprite: self.city_sprite(c.owner, c.size, c.size >= 8),
                });
            }
            if !t.available && k != 20 {
                draws.push(text(x - 22., y - 18., "×", style::TYPE_TITLE, style::WARN));
            }
            if self.city_tile as usize == k {
                for (a, b, cc, dd) in [
                    (x - 58., y, x, y - 32.),
                    (x, y - 32., x + 58., y),
                    (x + 58., y, x, y + 32.),
                    (x, y + 32., x - 58., y),
                ] {
                    draws.push(Draw::Line {
                        x: a,
                        y: b,
                        x2: cc,
                        y2: dd,
                        color: style::GOLD.into(),
                        width: 2.,
                    });
                }
            }
            // Yields as the original's icons, on worked squares and the centre
            // only (`0x4de661`); the Info pane has the selected square's figures.
            if t.worked || k == 20 {
                yield_icons(draws, x, y, t.yields);
            }
        }
        // The information pane and its content.
        self.city_panel(draws, INFO_PANE);
        self.city_panel_draw(draws, v);
        if v.decision.is_some() {
            draws.push(text(
                300.,
                612.,
                "Research or another choice is required.",
                style::TYPE_SMALL,
                style::WARN,
            ));
        }
    }
}

#[cfg(test)]
mod yield_tests {
    use super::yield_row;

    #[test]
    fn a_tiles_icons_are_centred_and_overlap_when_they_do_not_fit() {
        // Food, shields, trade, centred: three icons 16 apart over x - 60.
        assert_eq!(
            yield_row([2, 0, 1]),
            [
                (-24., "yield-food"),
                (-8., "yield-food"),
                (8., "yield-trade")
            ]
        );
        // Six still fit the 96 between the margins; twelve step (96 - 16) / 11.
        let six = yield_row([2, 2, 2]);
        assert_eq!(six[1].0 - six[0].0, 16.);
        let twelve = yield_row([5, 3, 4]);
        assert_eq!(twelve.len(), 12);
        assert!(twelve.windows(2).all(|w| w[1].0 - w[0].0 == 7.));
        assert!(twelve[11].0 + 15. <= 60.);
        // Nothing at all draws the original's marker.
        assert_eq!(yield_row([0, 0, 0]), [(-8., "yield-none")]);
        assert_eq!(yield_row([0, 0, 1]), [(-8., "yield-trade")]);
    }
}
