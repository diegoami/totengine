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
/// The dark ground of the whole window, `(x, y, w, h)`.
pub(super) const WINDOW: (f64, f64, f64, f64) = (36., 92., 968., 650.);
/// City Resources panel `(x, y, w, h)` at the top left: rows of icons ([`super::city_rows`]).
pub(super) const RESOURCES: (f64, f64, f64, f64) = (42., 96., 640., 200.);
/// Build panel at the left, below City Resources.
pub(super) const BUILD: (f64, f64, f64, f64) = (42., 302., 208., 360.);
/// Title panel at the top right: name, population and treasury.
pub(super) const TITLE: (f64, f64, f64, f64) = (688., 96., 310., 84.);
/// Left edge and top of the Info/Support/Improvements/Happy/Rename/Close keys, three to a line, and their size.
pub(super) const PANEL_KEY: (f64, f64) = (688., 186.);
const KEY: (f64, f64) = (100., 27.);
const KEY_STEP: (f64, f64) = (105., 31.);
/// The info pane at the right.
pub(super) const INFO_PANE: (f64, f64, f64, f64) = (688., 250., 310., 292.);
/// Food Storage panel at the bottom right.
pub(super) const FOOD: (f64, f64, f64, f64) = (688., 548., 310., 190.);
/// Citizen strip along the bottom left.
pub(super) const STRIP: (f64, f64, f64, f64) = (42., 668., 640., 70.);
const EDITABLE_SPECIALISTS: usize = 16;
/// A face, and where the faces stand in the strip.
const FACE: (f64, f64) = (27., 30.);
const FACES_Y: f64 = STRIP.1 + 32.;
/// Centre of the city-radius diamonds and the step between tiles.
const RADIUS_CENTRE: (f64, f64) = (467., 432.);
const RADIUS_STEP: (f64, f64) = (52., 29.);
/// Drawn size of one radius tile.
const RADIUS_SIZE: (f64, f64) = (104., 58.);
/// The square chosen in the map, in words below it.
const SQUARE_Y: f64 = 566.;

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
const YIELD_MARGIN: f64 = 4.;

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

/// The columns of `People` for so many working citizens: men and women by turns through the happy, the content, the unhappy
/// and the angry (`0x4dd300..0x4dd4c6`, static). The engine counts the angry among the unhappy.
pub(super) fn face_columns(mood: engine::happiness::Happiness, working: i32) -> Vec<usize> {
    let angry = mood.angry.clamp(0, mood.unhappy);
    let content = working - mood.happy - mood.unhappy;
    let kinds = [mood.happy, content, mood.unhappy - angry, angry];
    let mut columns = Vec::new();
    for (n, first) in kinds.into_iter().zip([0, 2, 4, 6]) {
        for _ in 0..n {
            columns.push(first + columns.len() % 2);
        }
    }
    columns.truncate(working.max(0) as usize);
    columns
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
        let key = |k: usize| {
            (
                PANEL_KEY.0 + KEY_STEP.0 * (k % 3) as f64,
                PANEL_KEY.1 + KEY_STEP.1 * (k / 3) as f64,
            )
        };
        // Enter on a freshly opened window returns to the map, so Close is
        // the first focus target; it draws as the last of the keys.
        let (x, y) = key(5);
        add(x, y, KEY.0, KEY.1, "Close [Esc]", Action::CloseCity);
        for (i, panel) in [
            CityPanel::Info,
            CityPanel::Support,
            CityPanel::Improvements,
            CityPanel::Happy,
        ]
        .into_iter()
        .enumerate()
        {
            let (x, y) = key(i);
            add(x, y, KEY.0, KEY.1, panel.label(), Action::CityPanel(panel));
        }
        if let Some(city) = self.city {
            let (x, y) = key(4);
            add(x, y, KEY.0, KEY.1, "Rename", Action::RenameCity(city));
        }
        // City cycling arrows in the title panel (PgUp/PgDn keep working).
        for (from_right, label, by) in [(100., "PgUp", -1), (52., "PgDn", 1)] {
            let (x, y) = (TITLE.0 + TITLE.2 - from_right, TITLE.1 + TITLE.3 - 27.);
            add(x, y, 44., 20., label, Action::CityStep(by));
        }
        if let Some(city) = self.city {
            let (bx, by, bw, bh) = BUILD;
            let low = |k: usize| by + bh - 8. - 30. * (3 - k) as f64 + 4.;
            add(
                bx + 8.,
                low(0),
                bw - 16.,
                26.,
                "Choose production",
                Action::Production(city),
            );
            add(
                bx + 8.,
                low(1),
                112.,
                26.,
                "Buy production",
                Action::Buy(city),
            );
            add(
                bx + 8.,
                low(2),
                bw - 16.,
                26.,
                "Improvements / sell",
                Action::Improvements(city),
            );
            let y = SQUARE_Y + 44.;
            add(
                262.,
                y,
                205.,
                26.,
                if self.city_panel == CityPanel::Info {
                    "Toggle selected tile [Space]"
                } else {
                    "Toggle selected tile"
                },
                Action::Worker(city, self.city_tile),
            );
            add(
                473.,
                y,
                205.,
                26.,
                "Auto workers (centre tile)",
                Action::Worker(city, 20),
            );
            // The specialists' own faces: a click changes what one does.
            for (i, (x, w)) in self.specialist_places().into_iter().enumerate() {
                let role = self.role_of(city, i);
                add(
                    x,
                    FACES_Y,
                    w,
                    FACE.1,
                    &format!("{}: {role}", i + 1),
                    Action::Specialist(city, i as u8),
                );
            }
        }
        b.extend(self.city_panel_buttons());
        b
    }

    fn role_of(&self, city: Entity, slot: usize) -> &'static str {
        let v = self.view();
        let detail =
            (v.as_ref()).and_then(|v| v.city_citizens.iter().find(|c| c.index == city.slot));
        match detail.and_then(|d| d.specialists.get(slot)) {
            Some(1) => "Entertainer",
            Some(2) => "Tax collector",
            Some(3) => "Scientist",
            _ => "Unused",
        }
    }

    /// The faces of the open city from the left: where each stands, its column in `People` ([`face_columns`]), and the
    /// specialist it is. The original draws them from `0x4dd28b` on: happy, content, unhappy, the angry last of these, then
    /// the specialists in their order (static). The specialists whose work can change always stand whole, to be clicked.
    fn citizens(&self) -> Vec<(f64, usize, Option<usize>)> {
        let (Some(city), Some(v)) = (self.city, self.view()) else {
            return Vec::new();
        };
        let detail = v.city_citizens.iter().find(|c| c.index == city.slot);
        let info = v.city_info.iter().find(|c| c.index == city.slot);
        let size = v.observation.cities.iter().find(|c| c.index == city.slot);
        let (Some(detail), Some(info), Some(size)) = (detail, info, size) else {
            return Vec::new();
        };
        let mood = info.happiness[4];
        let specialists = detail.specialists.len();
        let working = usize::from(size.size).saturating_sub(specialists);
        let columns = face_columns(mood, working as i32);
        let first = columns.len();
        let columns = (columns.into_iter().map(|c| (c, None))).chain(
            (detail.specialists.iter().enumerate())
                .map(|(i, role)| (8 + usize::from((*role).clamp(1, 3)) - 1, Some(i))),
        );
        let editable = specialists.min(EDITABLE_SPECIALISTS);
        let room = STRIP.2 - 20. - FACE.0;
        let whole = FACE.0 + 1.;
        // What stays for those who cannot be clicked.
        let left = room - whole * editable as f64;
        let others = first + specialists - editable;
        let step = match others {
            0 => whole,
            n => (left / n as f64).min(whole),
        };
        let mut x = STRIP.0 + 10.;
        let mut out = Vec::new();
        for (column, slot) in columns {
            out.push((x, column, slot));
            x += match slot {
                Some(i) if i < EDITABLE_SPECIALISTS => whole,
                _ => step,
            };
        }
        out
    }

    /// Left edge and width of the specialists that can be clicked.
    fn specialist_places(&self) -> Vec<(f64, f64)> {
        let faces = self.citizens().into_iter();
        let mine = faces.filter(|f| f.2.is_some_and(|i| i < EDITABLE_SPECIALISTS));
        mine.map(|f| (f.0, FACE.0)).collect()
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
        // The ground of the window, so that the map behind it does not run into its words.
        let (x, y, w, h) = WINDOW;
        draws.push(rect(x, y, w, h, style::INSET));
        style::frame_line(draws, WINDOW);
        self.title_draw(draws, v, c);
        // City Resources: rows of icons, as the original draws them.
        self.city_panel(draws, RESOURCES);
        self.heading(draws, RESOURCES.0 + 10., RESOURCES.1 + 7., "City Resources");
        let economy = v.observation.city_economy.iter();
        let economy = economy.clone().find(|e| e.index == city.slot);
        if let (Some(e), Some(sources)) = (economy, self.sources()) {
            self.rows_draw(draws, v, e, &sources);
        }
        self.build_draw(draws, v, c);
        self.food_draw(draws, c, detail, economy);
        self.strip_draw_faces(draws, v, detail);
        // The radius map: bigger, as the original's city view, with yields.
        let mut tiles = (0..21).collect::<Vec<_>>();
        tiles.sort_by_key(|&k| RADIUS_DY[k]);
        let (tw, th) = RADIUS_SIZE;
        let ground = ground::Ground::of(self, v, (tw / 64., th / 32.), false, false);
        // Under all pictures: what is off the map or unknown must not cut into its neighbours.
        for &k in tiles
            .iter()
            .filter(|&&k| detail.radius[k].terrain.is_none())
        {
            let (x, y) = spot(k);
            draws.push(rect(x - 42., y - 17., 84., 34., style::INSET));
        }
        for k in tiles {
            let t = &detail.radius[k];
            let (x, y) = spot(k);
            let shown = t
                .position
                .filter(|p| engine::several_maps::map_of(p.1) == self.map_shown);
            let shown = shown.map(|(x, y)| (x, engine::several_maps::without_map(y)));
            if let (Some(_), Some(at)) = (&t.terrain, shown) {
                let i = paths::stored(&v.observation, at.0, at.1);
                self.tile_draw(draws, &ground, (i, at.0, at.1), (x, y));
            }
            if k == 20 {
                draws.push(Draw::Sprite {
                    x: x - 32.,
                    y: y - 44.,
                    w: 64.,
                    h: 48.,
                    sprite: self.city_sprite(c.owner, c.size, (c.x, c.y), c.size >= 8),
                });
            }
            if !t.available && k != 20 {
                draws.push(text(x - 22., y - 18., "×", style::TYPE_TITLE, style::WARN));
            }
            if self.city_tile as usize == k {
                for (a, b, cc, dd) in [
                    (x - 50., y, x, y - 28.),
                    (x, y - 28., x + 50., y),
                    (x + 50., y, x, y + 28.),
                    (x, y + 28., x - 50., y),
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
        self.square_draw(draws, detail);
        if v.decision.is_some() {
            let words = "Research or another choice is required.";
            let at = (262., SQUARE_Y + 78.);
            draws.push(text(at.0, at.1, words, style::TYPE_SMALL, style::WARN));
        }
    }

    /// Name, population, what the city counts for, and the treasury.
    fn title_draw(&self, draws: &mut Vec<Draw>, v: &HumanView, c: &engine::player::CityView) {
        self.city_panel(draws, TITLE);
        let (x, y, w, _) = TITLE;
        let room = w - 28.;
        let name = ledger::cut(&c.name, style::TYPE_TITLE, room);
        draws.push(text(x + 14., y + 7., &name, style::TYPE_TITLE, style::GOLD));
        let population = group_digits(style::city_population(c.size));
        let population = format!("Population {population}");
        let small = style::TYPE_SMALL;
        draws.push(text(
            x + 14.,
            y + 37.,
            &population,
            small,
            style::TEXT_BRIGHT,
        ));
        if let Some(words) = self.objective_words(v, c.index) {
            let at = x + w - 14. - ledger::width(&words, style::TYPE_BODY);
            draws.push(text(at, y + 34., &words, style::TYPE_BODY, style::GOLD));
        }
        let treasury = format!("Treasury: {} Gold", v.observation.treasury);
        draws.push(text(x + 14., y + 60., &treasury, small, style::TEXT));
    }

    /// Build: the item with its picture, the box of shields, how long it takes and the price.
    fn build_draw(&self, draws: &mut Vec<Draw>, v: &HumanView, c: &engine::player::CityView) {
        self.city_panel(draws, BUILD);
        let (x, y, w, h) = (BUILD.0 + 10., BUILD.1, BUILD.2 - 20., BUILD.3);
        self.heading(draws, x, y + 7., "Build");
        let small = style::TYPE_SMALL;
        let words = "Currently producing:";
        draws.push(text(x, y + 33., words, small, style::TEXT_DIM));
        let item = c.building.map(|id| self.item_name(id));
        let item = item.unwrap_or_else(|| "Unavailable".into());
        let size = ledger::fitting(&item, style::TYPE_BODY, w);
        let item = ledger::cut(&item, size, w);
        draws.push(text(x, y + 49., &item, size, style::WHITE));
        if let Some(id) = c.building {
            self.item_picture(draws, id, (x, y + 72., 72., 48.));
        }
        let mine = v.city_production.iter().find(|p| p.index == c.index);
        let Some(p) = mine else { return };
        let shields = p.required.map_or_else(
            || format!("Shields: {}", p.stored),
            |cost| format!("Shields: {} / {cost}", p.stored),
        );
        draws.push(text(x + 80., y + 80., &shields, small, style::TEXT));
        let turns = p.turns.map(|n| format!("~{}", figures::turns(n)));
        if let Some(turns) = &turns {
            draws.push(text(x + 80., y + 98., turns, small, style::TEXT));
        }
        if let Some(cost) = p.required.filter(|c| *c > 0) {
            let (columns, lines, each) = city_rows::shield_box(cost.into());
            let place = (x, y + 126., w, 74.);
            let filled = i32::from(p.stored) / each;
            city_rows::box_draw(draws, place, (columns, lines), filled, "sum-shield");
        }
        let estimate = match (p.remaining, p.turns) {
            (Some(0), _) => "Done in the next turn".into(),
            (Some(n), Some(_)) => format!("{n} more are needed"),
            (Some(n), None) => format!("{n} more, and none come in"),
            _ => "Goes on without an end".into(),
        };
        draws.push(text(x, y + 206., &estimate, small, style::TEXT));
        if let Ok(q) = &p.hurry {
            let price = ledger::cut(&format!("{} gold", q.price), small, w - 118.);
            let at = (x + 116., y + h - 61.);
            draws.push(text(at.0, at.1, &price, small, style::TEXT_BRIGHT));
        }
    }

    /// The picture of a thing to build in the middle of its place.
    pub(super) fn item_picture(
        &self,
        draws: &mut Vec<Draw>,
        item: i8,
        (x, y, w, h): (f64, f64, f64, f64),
    ) {
        let (sprite, wide, high) = match engine::scripts::unit_in_item(item) {
            Some(unit) => (format!("unit-{unit}"), h, h),
            None => {
                let high = (w * 20. / 36.).min(h);
                (
                    format!("improvement-{}", -i32::from(item)),
                    high * 1.8,
                    high,
                )
            }
        };
        if self.has_picture(&sprite) {
            draws.push(Draw::Sprite {
                x: x + (w - wide) / 2.,
                y: y + (h - high) / 2.,
                w: wide,
                h: high,
                sprite,
            });
        }
    }

    /// Food Storage: a column for each citizen and one more, as many lines as the Rules have rows.
    fn food_draw(
        &self,
        draws: &mut Vec<Draw>,
        c: &engine::player::CityView,
        detail: &engine::citizens::CityCitizens,
        economy: Option<&engine::player::CityEconomyView>,
    ) {
        self.city_panel(draws, FOOD);
        let (x, y, w) = (FOOD.0 + 10., FOOD.1, FOOD.2 - 20.);
        self.heading(draws, x, y + 7., "Food Storage");
        let columns = i32::from(c.size) + 1;
        let lines = detail.growth_threshold / columns.max(1);
        let place = (x, y + 33., w, 112.);
        let filled = i32::from(detail.food_box.max(0));
        city_rows::box_draw(draws, place, (columns, lines), filled, "sum-food");
        let store = format!(
            "Food store {} / {}",
            detail.food_box, detail.growth_threshold
        );
        let small = style::TYPE_SMALL;
        draws.push(text(x, y + 150., &store, small, style::TEXT));
        let surplus = economy.map_or(0, |e| e.food_surplus);
        let blocked = economy.is_some_and(|e| e.growth_block.is_some());
        let (next, warn) = growth_text(
            i32::from(detail.food_box),
            surplus,
            detail.growth_threshold,
            blocked,
        );
        let color = if warn { style::WARN } else { style::GOLD };
        draws.push(text(x, y + 167., &next, small, color));
    }

    /// The citizens' faces, and in words how many work and how many do something else.
    fn strip_draw_faces(
        &self,
        draws: &mut Vec<Draw>,
        v: &HumanView,
        detail: &engine::citizens::CityCitizens,
    ) {
        self.city_panel(draws, STRIP);
        let age = engine::city_look::age_of_faces(&v.observation.techs);
        for (x, column, slot) in self.citizens() {
            let face = format!("face-{age}-{column}");
            // Artwork without the sheet of faces has one for each kind of work.
            let sprite = match (self.has_picture(&face), slot) {
                (true, _) => face,
                (false, Some(_)) => format!("citizen-{}", column - 7),
                (false, None) => "citizen-0".into(),
            };
            draws.push(Draw::Sprite {
                x,
                y: FACES_Y,
                w: FACE.0,
                h: FACE.1,
                sprite,
            });
        }
        let workers = detail.radius.iter().take(20).filter(|t| t.worked).count();
        let specialists = detail.specialists.len();
        let hint = if specialists > EDITABLE_SPECIALISTS {
            format!(
                "click a specialist's face to change the work · {}-{specialists} stay entertainers",
                EDITABLE_SPECIALISTS + 1
            )
        } else if specialists > 0 {
            "click a specialist's face to change the work".into()
        } else {
            "click a worked square to make a specialist".into()
        };
        let words = format!("Workers {workers} · specialists {specialists} · {hint}");
        draws.push(text(
            STRIP.0 + 10.,
            STRIP.1 + 8.,
            &words,
            style::TYPE_SMALL,
            style::TEXT_BRIGHT,
        ));
    }

    /// The chosen square in words.
    fn square_draw(&self, draws: &mut Vec<Draw>, detail: &engine::citizens::CityCitizens) {
        let t = &detail.radius[usize::from(self.city_tile)];
        let state = match (t.worked, t.available) {
            (true, _) => "worked",
            (_, true) => "free",
            _ => "cannot be worked",
        };
        let at = (t.position).map_or_else(|| "off the map".into(), |(x, y)| format!("({x}, {y})"));
        // Its own text: the client route checks look for it.
        let tile = format!("Tile {}", self.city_tile);
        let small = style::TYPE_SMALL;
        draws.push(text(262., SQUARE_Y, &tile, small, style::GOLD));
        let [food, shields, trade] = t.yields;
        let words = format!("{at}: food {food}, shields {shields}, trade {trade}, {state}");
        draws.push(text(312., SQUARE_Y, &words, small, style::TEXT_BRIGHT));
        let help = "Arrows select; Space edits. Edits take effect at once.";
        draws.push(text(262., SQUARE_Y + 18., help, small, style::TEXT_DIM));
    }
}

#[cfg(test)]
mod yield_tests {
    use super::yield_row;

    #[test]
    fn a_tiles_icons_are_centred_and_overlap_when_they_do_not_fit() {
        // Food, shields, trade, centred: three icons 16 apart over x - 52.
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
        assert!(twelve[11].0 + 15. <= 52.);
        // Nothing at all draws the original's marker.
        assert_eq!(yield_row([0, 0, 0]), [(-8., "yield-none")]);
        assert_eq!(yield_row([0, 0, 1]), [(-8., "yield-trade")]);
    }
}
