//! What a city can build, as a list: the units first, then the improvements, then the wonders, each by its number in the
//! Rules, as the original adds them (`0x4ec213`, `0x4ec428`, `0x4ec52e`, static). It begins at what the city builds now, as
//! the original's does (`0x4ec3ea`, `0x4ec4f3`, `0x4ec612`, static), and every row has a picture, the turns, the cost and
//! a unit's figures.
use super::*;

/// Left edge and width of the rows, before a wide stage's centring.
pub(super) const LEFT: f64 = 146.;
const WIDE: f64 = 732.;
/// The window's top and height: as much as the stage has below the menu bar.
pub(super) const DOWN: (f64, f64) = (34., 702.);
const TOP: f64 = 100.;
const ROW: f64 = 24.;
const HEADING: f64 = 19.;
/// The window's left edge and width.
pub(super) const ACROSS: (f64, f64) = (126., 772.);
/// Where the name begins in a row, behind the picture, and where the figures end.
pub(super) const NAME: f64 = 54.;
const FIGURES: f64 = WIDE - 218.;
const COST: f64 = WIDE - 100.;
const BUILT: &str = "being built";
pub(super) const PAGE: usize = 19;
/// Below the rows of a full page with its three headings: the keys that leaf, and what the choice does.
const KEYS_Y: f64 = 620.;
const CHOICE_Y: f64 = 652.;
pub(super) const ACCEPT_Y: f64 = 690.;

/// 0 for units, 1 for improvements, 2 for wonders.
fn kind(item: i8) -> usize {
    match engine::scripts::unit_in_item(item) {
        Some(_) => 0,
        None if item > -40 => 1,
        None => 2,
    }
}

/// Where "being built" ends in a row with these figures: left of them, however long they are.
fn built_end(figures: &str) -> f64 {
    let small = style::TYPE_SMALL;
    FIGURES - (ledger::width(figures, small) + 10.).max(132.)
}

/// The place in the list.
fn order(item: i8) -> (usize, i32) {
    match engine::scripts::unit_in_item(item) {
        Some(unit) => (0, unit as i32),
        None => (kind(item), -i32::from(item)),
    }
}

impl Client {
    /// The items in their order. The engine takes an order for a ship from any city; the original offers it by open water
    /// alone (`engine::open_water`).
    pub(super) fn production_rows(&self, v: &HumanView, city: Entity) -> Vec<i8> {
        let Some(l) = &self.loaded else {
            return Vec::new();
        };
        let items = v.production_choices.iter().find(|(c, _)| *c == city);
        let sea = l.session.city_offers_ships(city);
        let rules = l.session.rules_in_force();
        let offered = |item: &i8| match engine::scripts::unit_in_item(*item) {
            Some(unit) => rules.unit_domain(unit) != Some(2) || sea,
            None => true,
        };
        let items = items.into_iter().flat_map(|i| &i.1);
        let mut items: Vec<i8> = items.copied().filter(offered).collect();
        items.sort_by_key(|&item| order(item));
        items
    }

    fn built_now(&self, city: Entity) -> Option<i8> {
        let v = self.view()?;
        let mut all = v.city_production.iter();
        all.find(|p| p.index == city.slot).map(|p| p.item)
    }

    /// Opens the list with what is built now in sight and chosen.
    pub(super) fn open_production(&mut self, city: Entity) {
        self.open(Modal::Production { city });
        let now = self.built_now(city).map(i32::from);
        let at = self.current_choices().iter().position(|c| Some(c.0) == now);
        if let Some(at) = at {
            self.choice = now;
            (self.page, self.focus_button) = (at / PAGE, at % PAGE);
        }
    }

    /// A city that the person has founded opens its window at once, as in the original (`0x547be4..0x547bfa`, static: the box
    /// "Found New City", then the city's window).
    pub(super) fn show_new_city(&mut self) {
        let founded = self.status.clone();
        let slot = founded
            .strip_prefix("founded ")
            .and_then(|s| s.parse().ok());
        let v = self.whole_view();
        let city = v.and_then(|v| v.cities.into_iter().find(|c| Some(c.slot) == slot));
        if city.is_none() {
            return;
        }
        let modal = self.modal.take();
        self.city = city;
        self.city_panel = CityPanel::Info;
        self.first_city_pages();
        if self.action(Action::OpenCity).is_ok() {
            self.status = founded;
        }
        self.modal = modal;
    }

    /// The rows of the open page: their tops, and the headings over them.
    fn production_places(&self, items: &[i8]) -> (Vec<f64>, Vec<(f64, String)>) {
        let name = |kind: usize| match kind {
            0 => self.label(0xc4, "Units"),
            1 => self.label(0x1c0, "City Improvements"),
            _ => self.label(0x58, "Wonders"),
        };
        let (mut rows, mut headings, mut y, mut last) = (Vec::new(), Vec::new(), TOP, None);
        for &item in items {
            let kind = kind(item);
            if last != Some(kind) {
                last = Some(kind);
                headings.push((y, name(kind).trim().to_string()));
                y += HEADING;
            }
            rows.push(y);
            y += ROW;
        }
        (rows, headings)
    }

    /// Attack, defence and movement of a unit; of anything else nothing.
    fn figures_of(&self, item: i8) -> String {
        let unit = engine::scripts::unit_in_item(item).zip(self.loaded.as_ref());
        unit.map_or_else(String::new, |(unit, l)| {
            figures::unit_figures(l.session.rules_in_force(), unit)
        })
    }

    fn production_page(&self) -> Vec<i8> {
        let choices = self.current_choices().into_iter();
        let page = choices.skip(self.page * PAGE).take(PAGE);
        page.map(|c| c.0 as i8).collect()
    }

    /// The rows as keys, and the keys of the pages and of the Civilopedia.
    pub(super) fn production_buttons(&self) -> Vec<Button> {
        let items = self.production_page();
        let (rows, _) = self.production_places(&items);
        let button = |x, y, w, h, label: String, action| Button {
            x,
            y,
            w,
            h,
            label,
            action,
        };
        let now = match self.modal {
            Some(Modal::Production { city }) => self.built_now(city),
            _ => None,
        };
        let row = |(item, y): (&i8, f64)| {
            let id = i32::from(*item);
            let mark = if self.choice == Some(id) {
                "●"
            } else {
                "○"
            };
            let name = format!("{mark} {}", self.item_name(*item));
            let mut room = FIGURES - 190. - NAME;
            if now == Some(*item) {
                let built = ledger::width(BUILT, style::TYPE_SMALL) + 6.;
                room = room.min(built_end(&self.figures_of(*item)) - built - NAME);
            }
            let name = ledger::cut(&name, style::TYPE_BODY, room);
            button(LEFT, y, WIDE, ROW - 1., name, Action::Choose(id))
        };
        let mut out: Vec<Button> = items.iter().zip(rows).map(row).collect();
        let y = KEYS_Y;
        if self.current_choices().len() > PAGE {
            let (last, next) = ("Previous".into(), "Next page".into());
            out.push(button(LEFT, y, 120., 26., last, Action::Page(-1)));
            out.push(button(LEFT + 130., y, 120., 26., next, Action::Page(1)));
        }
        let x = LEFT + WIDE - 170.;
        out.push(button(
            x,
            y,
            170.,
            26.,
            "Civilopedia [H]".into(),
            Action::PediaFor,
        ));
        out
    }

    /// The headings, and what each row has beside its key: picture, figures, cost and turns.
    pub(super) fn production_draws(&self, draws: &mut Vec<Draw>, v: &HumanView, city: Entity) {
        let small = style::TYPE_SMALL;
        let items = self.production_page();
        let (rows, headings) = self.production_places(&items);
        for (y, words) in headings {
            draws.push(text(LEFT, y + 2., &words, small, style::gold()));
            let x = LEFT + ledger::width(&words, small) + 8.;
            draws.push(rect(x, y + 10., LEFT + WIDE - x, 1., style::gold_dim()));
        }
        let own = v.city_production.iter().find(|p| p.index == city.slot);
        let (Some(own), Some(l)) = (own, &self.loaded) else {
            return;
        };
        let all = self.current_choices().len();
        let pages = all.div_ceil(PAGE).max(1);
        let words = match pages {
            1 => format!("{all} things"),
            _ => format!("{all} things · page {} of {pages}", self.page + 1),
        };
        let at = LEFT + WIDE - ledger::width(&words, small);
        draws.push(text(at, DOWN.0 + 46., &words, small, style::text_dim()));
        for (item, y) in items.into_iter().zip(rows) {
            // A unit's picture has a wide clear edge, so it may reach over its row.
            let over = if kind(item) == 0 { 8. } else { -1. };
            let place = (LEFT + 5., y - over, 42., ROW - 1. + 2. * over);
            self.item_picture(draws, item, place);
            let mut right = |words: &str, end: f64, color: &str| {
                let x = LEFT + end - ledger::width(words, small);
                draws.push(text(x.round(), y + 6., words, small, color));
            };
            let figures = self.figures_of(item);
            if item == own.item {
                right(BUILT, built_end(&figures), style::gold());
            }
            if !figures.is_empty() {
                right(&figures, FIGURES, style::text());
            }
            let cost = l.session.preview_production(city, item);
            let cost = cost.ok().and_then(|q| q.target_cost);
            if let Some(cost) = cost {
                right(&format!("{cost} shields"), COST, style::text());
            }
            let turns = l.session.production_turns(city, item, own.net_shields);
            let turns = match l.session.cities_work_again() {
                true => turns.map_or_else(|| "no end".into(), figures::turns),
                false => "too late".into(),
            };
            right(&turns, WIDE - 8., style::text());
        }
    }

    /// What it means to build the chosen thing: its cost, and what becomes of the shields in the box.
    pub(super) fn production_choice_draws(&self, draws: &mut Vec<Draw>, city: Entity, item: i8) {
        let Some(l) = &self.loaded else { return };
        let small = style::TYPE_SMALL;
        let quote = match l.session.preview_production(city, item) {
            Ok(quote) => quote,
            Err(why) => {
                draws.push(text(LEFT, CHOICE_Y, why, small, style::warn()));
                return;
            }
        };
        let name = self.item_name(quote.item);
        let words = match quote.target_cost {
            Some(cost) => format!("{name}: {cost} shields"),
            None => format!("{name}: goes on without an end"),
        };
        draws.push(text(LEFT, CHOICE_Y, &words, small, style::text_bright()));
        let (now, then) = (quote.current_shields, quote.retained);
        let words = match i32::from(then) - i32::from(now) {
            0 => format!("The {now} shields in the box stay."),
            n @ ..0 => format!("Of the {now} shields in the box {} are lost.", -n),
            n => format!("The {n} shields lost by the last change come back: {then} in the box."),
        };
        draws.push(text(LEFT, CHOICE_Y + 16., &words, small, style::text()));
        if !l.session.cities_work_again() {
            let words = "This is the last turn: nothing more is built.";
            draws.push(text(LEFT, CHOICE_Y + 32., words, small, style::warn()));
        }
    }

    /// The Civilopedia's page of the chosen thing; closing it comes back to the list.
    pub(super) fn pedia_for_item(&mut self) -> Result<(), String> {
        let item = self.choice.ok_or("Select something to build first")? as i8;
        match engine::scripts::unit_in_item(item) {
            Some(unit) => self.pedia_from_here("UNIT", unit),
            None => {
                let section = ["", "IMPROVEMENT", "WONDER"][kind(item)];
                self.pedia_from_here(section, (-i32::from(item)) as usize)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::order;

    #[test]
    fn units_come_before_improvements_and_wonders_last() {
        let mut items = vec![-67, -40, -39, -4, -1, 0, 7, 79, -100, -68];
        items.sort_by_key(|&i| order(i));
        // The numbers below the last wonder are units beyond the 128th.
        assert_eq!(items, [0, 7, 79, -100, -68, -1, -4, -39, -40, -67]);
    }
}
