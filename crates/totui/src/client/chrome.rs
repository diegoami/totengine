//! Map-screen chrome: the menu bar (#310) and the original's top band
//! (decision 0009, #439) — the status panel, the info panel and the circular
//! overview over a full-width map.
//!
//! Everything here is presentation. Every menu item and band key runs an
//! `Action` the client already had, and every key keeps its meaning; menus
//! only make the commands visible in one place. The overview is drawn from the
//! civilization's filtered view and a click on it only scrolls.
use super::*;

/// Height of the menu bar along the top of the map screen.
pub(super) const MENU_H: f64 = 26.;
/// Height of the top band: the status panel, the info panel and the circular
/// overview over the full-width map (decision 0009, #439).
pub(super) const BAND_H: f64 = 140.;
/// The map viewport `(x, y, w, h)` with every option off; the optional order
/// strip (#312) takes its bottom edge. The map runs full width below the
/// band, as in the original's frame.
pub(super) const MAP: (f64, f64, f64, f64) = (20., 174., 984. - bars::BAR, 560. - bars::BAR);
/// The status panel `(x, y, w, h)` in the band: population, cities/units and
/// the date, gold with rates, and the research icon.
pub(super) const STATUS_PANEL: (f64, f64, f64, f64) = (10., 34., 224., 122.);
/// Left edge and width of the info panel; its right edge meets the overview.
pub(super) const INFO_X: f64 = 242.;
/// Width of the circular-overview cell at the right of the band.
pub(super) const OVERVIEW_W: f64 = 124.;
/// Height the order strip takes from the map (#312).
pub(super) const STRIP_H: f64 = 46.;
/// Width of the side column a wide stage adds at the map's right (#337),
/// and the gap between the two.
pub(super) const SIDE_W: f64 = 232.;
const SIDE_GAP: f64 = 8.;
/// The narrowest stage that has the side column: 4:3 plus the column.
/// 16:9 (1365) has it; 16:10 (1228) and 4:3 keep the frame as it was.
pub(super) const WIDE_MIN: f64 = 1024. + SIDE_W + SIDE_GAP;
const ITEM_H: f64 = 26.;
/// Room for the line between two kinds of entries.
const APART_H: f64 = 7.;
const DROP_W: f64 = 250.;

/// Menu titles, left to right (the original's map-screen menus that the
/// client can fill today).
pub(super) const MENUS: [&str; 7] = [
    "Game",
    "Kingdom",
    "View",
    "Orders",
    "Advisors",
    "World",
    "Civilopedia",
];

/// A civ's colour on the dark overview: that of the map, and light for the barbarians' black.
pub(super) fn civ_color(owner: u8) -> &'static str {
    if owner == 0 {
        watch::letters(0)
    } else {
        watch::color(owner)
    }
}

/// Minimap colour of a terrain type: a few broad classes, game data rather
/// than chrome.
/// The order names the reference proves (none/fortifying/fortified); other
/// bytes exist but their names are not decoded, so they stay a dash.
/// The order names the evidence proves: none (`0xff`), fortifying (`1`),
/// fortified (`2`) and go-to (low nibble 12, the value the native goto wake
/// clears; the install's `Menu.txt` calls the command `Go To`). Other bytes
/// exist but their names are not decoded, so they stay a dash.
pub(super) fn order_text(orders: u8) -> &'static str {
    match orders {
        0xff => "NONE",
        1 => "Fortifying",
        2 => "Fortified",
        // Orders 3 is the sentry the native wake 0x41f63d clears; the panel
        // word is ours (Labels.txt's Civilopedia concept title).
        3 => "Sentry",
        // Terrain jobs (#560); the panel words are ours.
        4 => "Fortress",
        5 => "Road",
        6 => "Irrigation",
        7 => "Mine",
        8 => "Transform",
        9 => "Pollution",
        10 => "Airbase",
        11 => "Transporter",
        order if order & 0x0f == 12 => "Go To",
        _ => "\u{2014}",
    }
}

/// "Auto Settlers", as the original's panel (`0x53370a`) and list of units (`0x53428b`) say it.
pub(super) fn auto(v: &HumanView, slot: usize) -> &'static str {
    if v.automated.contains(&slot) {
        "Auto "
    } else {
        ""
    }
}

fn terrain_color(terrain: u8) -> &'static str {
    match terrain {
        10 => "#2e4a6b",
        3 | 8 | 9 => "#3a5831",
        4 | 5 => "#776848",
        0 => "#ad965c",
        6 | 7 => "#9aa39a",
        _ => "#5d7a40",
    }
}

fn title_w(title: &str) -> f64 {
    (title.chars().count() as f64 * 0.60 * f64::from(style::TYPE_SMALL) + 22.).ceil()
}

/// Left edge of each menu title.
fn title_x(m: usize) -> f64 {
    6. + MENUS[..m].iter().map(|t| title_w(t)).sum::<f64>()
}

/// One menu entry: its label, the key that does the same, and the action, or
/// why it is unavailable right now.
pub(super) struct MenuItem {
    pub label: String,
    /// The letter that is underlined and picks the entry while the menu is open, by its place in the label.
    pub letter: Option<usize>,
    /// A line above it: another kind of entries begins.
    pub apart: bool,
    pub key: &'static str,
    pub action: Result<Action, &'static str>,
}

/// `&` stands before the letter that is underlined, as in the original's `Menu.txt`, and `|` at the start of an entry
/// for a line above it.
fn entry(label: &str, key: &'static str, action: Result<Action, &'static str>) -> MenuItem {
    let apart = label.starts_with('|');
    let label = label.trim_start_matches('|');
    let letter = label.chars().position(|c| c == '&');
    MenuItem {
        label: label.replacen('&', "", 1),
        letter,
        apart,
        key,
        action,
    }
}

fn item(label: &str, key: &'static str, action: Action) -> MenuItem {
    entry(label, key, Ok(action))
}

/// How far from the right end of the band the keys of a stack begin, so that they end before the arrows.
const STACK_KEYS: f64 = 248.;
const STACK_KEY_W: f64 = 240.;

impl Client {
    /// The map screen is the active surface: a game is loaded and no dialog
    /// or city window is open.
    pub(super) fn map_surface(&self) -> bool {
        self.loaded.is_some()
            && self.modal.is_none()
            && !self.city_open
            && !self.closed
            && !self.filming()
    }

    /// How far the 1024-wide screens (dialogs, city window, setup) move right
    /// to sit centred on a wider stage (#321); 0 at 4:3.
    pub(super) fn dx(&self) -> f64 {
        if self.city_open && self.modal.is_none() && self.loaded.is_some() {
            return self.city_dx();
        }
        ((self.stage_w - f64::from(WIDTH)) / 2.).floor()
    }

    /// Whether the current screen is one of the centred 1024-wide ones.
    pub(super) fn centred(&self) -> bool {
        self.modal.is_some() || self.city_open || self.loaded.is_none() && !self.in_gallery()
    }

    /// Where centring puts a tile on the map: the middle of what is seen of it.
    pub(super) fn anchor(&self) -> (f64, f64) {
        if self.filming() {
            return (self.film_width() / 2., 390.);
        }
        let (x, y, w, h) = self.map_rect();
        (x + w / 2., y + h / 2.)
    }

    /// A watched game's map screen: nobody has a treasury or a unit to move, so the top band gives its room to the
    /// map, and the overview goes to the side column.
    pub(super) fn watching_map(&self) -> bool {
        self.watching() && !self.city_open && !self.filming()
    }

    /// Left edge of the side column (#337) when the stage is wide enough
    /// for it: the messages and notices move there from the new-messages
    /// overlay. Owner decision 2026-11-19: on by default from `WIDE_MIN`,
    /// 4:3 unchanged. It sits at the stage's right edge, below the top band
    /// (decision 0009).
    pub(super) fn side_x(&self) -> Option<f64> {
        let w = self.side_width(SIDE_W);
        (self.stage_w >= WIDE_MIN && !self.alone()).then_some(self.stage_w - w - SIDE_GAP)
    }

    /// The column at the map's right, its left edge and width: the side column, or in a watched game that with the
    /// list of events, which a narrow stage has as well.
    pub(super) fn side(&self) -> Option<(f64, f64)> {
        if self.alone() {
            return None;
        }
        if self.list_shown() && !self.filming() {
            let w = match self.side_x() {
                Some(_) if !self.watching() => watch::LIST_OWN,
                Some(_) => watch::LIST_WIDE,
                None => watch::LIST_NARROW,
            };
            let w = self.side_width(w);
            return Some((self.stage_w - w - SIDE_GAP, w));
        }
        self.side_x().map(|x| (x, self.side_width(SIDE_W)))
    }

    /// Where the list of events begins: under the civs and the overview, which a narrow stage has elsewhere.
    pub(super) fn beside_the_map_top(&self) -> f64 {
        let top = self.frame_top();
        if self.side_x().is_none() {
            // Head line and civs go over the whole stage.
            return top + self.head_height() + 6.;
        }
        let (_, y, _, h) = self.overview_rect();
        self.roster_bottom().max(y + h) + 6.
    }

    /// Height of the head line and the civs where they reach over the list of events as well.
    fn head_reach(&self) -> f64 {
        if self.watching() && self.list_shown() && self.side_x().is_none() {
            self.head_height() + 1.
        } else {
            0.
        }
    }

    /// Width of the controls under a watched game's map; they reach under the list of events,
    /// as far as the narrowest stage has room for them.
    pub(super) fn strip_width(&self) -> f64 {
        if self.list_shown() {
            return self.stage_w - SIDE_GAP - 20.;
        }
        self.map_rect().2
    }

    /// Top of the side column and of the map's right edge: below the band.
    pub(super) fn frame_top(&self) -> f64 {
        if self.watching_map() {
            return MENU_H + 4.;
        }
        if self.alone() {
            return MENU_H;
        }
        MENU_H + self.band() + 4.
    }

    /// The map viewport `(x, y, w, h)`: full width below the band, shorter
    /// while the order strip shows and on a wide stage beside the side
    /// column (#337).
    pub(super) fn map_rect(&self) -> (f64, f64, f64, f64) {
        if self.filming() {
            return (0., 0., self.stage_w, 768.);
        }
        let right = self.side().map_or(self.stage_w - MAP.0, |s| s.0 - SIDE_GAP) - bars::BAR;
        if self.watching_map() {
            // Down to the client's one line at the bottom.
            let (x, y) = (SIDE_GAP, self.frame_top());
            return (x, y, (right - x).max(64.), 738. - y - STRIP_H - bars::BAR);
        }
        let (x, y, w, end) = if self.alone() {
            (0., MENU_H, self.stage_w - bars::BAR, 738.)
        } else {
            (MAP.0, self.frame_top() + 4., (right - MAP.0).max(64.), 734.)
        };
        let h = end - y - bars::BAR;
        if self.enhancements.order_strip || self.watching() {
            (x, y, w, h - STRIP_H)
        } else {
            (x, y, w, h)
        }
    }

    /// The stone around a watched game's map, over the tiles that reach beyond it.
    pub(super) fn frame_draw(&self, draws: &mut Vec<Draw>) {
        let (x, y, w, h) = self.map_rect();
        let end = y + h + bars::BAR + STRIP_H;
        for (x, y, w, h) in [
            (0., MENU_H, self.stage_w, y - MENU_H),
            (0., y, x, 768. - y),
            (x + w, y + self.head_reach(), self.stage_w - x - w, h),
            (
                x + self.strip_width(),
                y + h,
                self.stage_w,
                STRIP_H + bars::BAR,
            ),
            (x, end, self.stage_w, 768. - end),
        ] {
            draws.push(Draw::Tile {
                x,
                y,
                w,
                h,
                sprite: "panel-mid".into(),
            });
        }
    }

    /// Whether `(x, y)` is on the map viewport.
    pub(super) fn on_map(&self, x: f64, y: f64) -> bool {
        let (mx, my, mw, mh) = self.map_rect();
        (mx..mx + mw).contains(&x) && (my..my + mh).contains(&y)
    }

    /// Whether a tile centre `(px, py)` is near enough to the viewport for
    /// its unit or city sprite to be drawn and hit-tested.
    pub(super) fn in_view(&self, px: f64, py: f64) -> bool {
        let (mx, my, mw, mh) = self.map_rect();
        // The map's window cuts what lies on its edges.
        let over = 60. * self.zoom + self.reach();
        (mx - over..mx + mw + over).contains(&px) && (my - over..my + mh + over).contains(&py)
    }

    /// Whether what stands at `(px, py)` is well to be seen.
    pub(super) fn in_sight(&self, px: f64, py: f64) -> bool {
        let (mx, my, mw, mh) = self.map_rect();
        if self.filming() || self.watching_map() {
            let over = 60. * self.zoom;
            return (mx - over..mx + mw + over).contains(&px)
                && (my - over..my + mh + over).contains(&py);
        }
        (mx + 32.0..mx + mw - 32.).contains(&px) && (my + 50.0..my + mh - 40.).contains(&py)
    }

    pub(super) fn menu_items(&self, m: usize) -> Vec<MenuItem> {
        let mut items = self.all_menu_items(m);
        // What only a game on several maps has.
        let more = match m {
            2 => vec![("Center View", "Next Map", ".", Action::NextMap)],
            // The original's names and keys for them, but that it says "Teleporter" here and "transporter" in its boxes.
            3 => vec![
                ("Airlift", "Move To Another World", "N", Action::Crossing),
                (
                    "Build Airbase",
                    "Build Transporter",
                    "Q",
                    Action::BuildTransporter,
                ),
            ],
            _ => Vec::new(),
        };
        let several = self.maps() > 1;
        for (after, label, key, action) in more.into_iter().filter(|_| several) {
            let at = items.iter().position(|i| i.label == after);
            let at = at.map_or(items.len(), |i| i + 1);
            // An order waits for the person's turn and a unit, as the one before it does.
            let action = match items.get(at - 1).map(|i| &i.action) {
                Some(Err(why)) => Err(*why),
                _ => Ok(action),
            };
            items.insert(at, entry(label, key, action));
        }
        items
    }

    fn all_menu_items(&self, m: usize) -> Vec<MenuItem> {
        let v = self.view();
        let human = v.as_ref().is_some_and(|v| v.phase == Phase::Human);
        let order = |label: &str, key: &'static str, action: Action, unit: bool| {
            let action = if !human {
                Err("Orders wait until your turn.")
            } else if unit && self.active.is_none() {
                Err("Select an own unit first.")
            } else {
                match self.cannot_do(&action) {
                    Some(why) => Err(words::why(why)),
                    None => Ok(action),
                }
            };
            entry(label, key, action)
        };
        if self.menu_over_question() {
            // The question is asked again when the box for the name closes.
            return vec![
                item("&Save Game", "", Action::Save),
                item("&Load Game", "", Action::Load),
            ];
        }
        match m {
            0 => vec![
                item("&Save Game", "Ctrl+S", Action::Save),
                item("&Load Game", "Ctrl+L", Action::Load),
                item("&New Game", "", Action::NewGame),
                item("Open S&cenario", "", Action::Scenarios),
                item(
                    "&Inspect ToT Save or Scenario",
                    "",
                    Action::InspectOriginalSaves,
                ),
                item("|Game &Options", "Ctrl+O", Action::Options),
                item("Pick &Music", "", Action::PickMusic(None)),
                item("S&ettings", "", Action::Settings),
                item("&Keys", "?", Action::Help),
                match self.loaded.as_ref().map(|l| l.scenario_snapshot.is_some()) {
                    Some(true) => item("&About This Scenario", "", Action::AboutScenario),
                    _ => entry(
                        "&About This Scenario",
                        "",
                        Err("This game is not a scenario."),
                    ),
                },
                match self.loaded.as_ref().map(|l| l.scenario_snapshot.is_some()) {
                    Some(true) => item("Rea&d Me", "", Action::ReadMe),
                    _ => entry("Rea&d Me", "", Err("This game is not a scenario.")),
                },
                match self.keeper.is_some() {
                    true => item(
                        "Save the Record of This Game",
                        "",
                        Action::Together(together::Do::SaveRecord),
                    ),
                    false => entry(
                        "Save the Record of This Game",
                        "",
                        Err("Only a game of a scenario is recorded."),
                    ),
                },
                order("|&Retire", "Ctrl+R", Action::Retire, false),
                item("&Quit", "", Action::Quit),
            ],
            1 => vec![
                item("&Tax Rate", "Shift+T", Action::Rates),
                item("|&REVOLUTION", "Shift+R", Action::Revolution),
                item("Find &City", "Shift+C", Action::FindCity),
                item("C&ities", "", Action::City),
            ],
            2 => vec![
                item(
                    if self.map_alone && !self.watching() {
                        "Bring the Bars Back"
                    } else {
                        "The Map Alone"
                    },
                    "Shift+H",
                    Action::Alone,
                ),
                item(
                    if self.moving {
                        "&View Pieces"
                    } else {
                        "&Move Pieces"
                    },
                    "V",
                    Action::Mode,
                ),
                item("|&Center View", "C", Action::Center),
                item("Show &Hidden Terrain", "T", Action::HiddenTerrain),
                item("|Zoom &In", "Z", Action::Zoom(super::ZOOM_STEP)),
                item("Zoom &Out", "X", Action::Zoom(-super::ZOOM_STEP)),
                item("Max Zoom In", "Ctrl+Z", Action::ZoomSet(super::ZOOM_MAX_IN)),
                item("Standard Zoom", "Shift+Z", Action::ZoomReset),
                item(
                    "Medium Zoom Out",
                    "Shift+X",
                    Action::ZoomSet(super::ZOOM_MEDIUM_OUT),
                ),
                item(
                    "Max Zoom Out",
                    "Ctrl+X",
                    Action::ZoomSet(super::ZOOM_MAX_OUT),
                ),
                item(
                    if self.grid {
                        "|Hide Map &Grid"
                    } else {
                        "|Show Map &Grid"
                    },
                    "Ctrl+G",
                    Action::Grid,
                ),
                item(
                    if self.enhancements.hide_events {
                        "Show the List of &Events"
                    } else {
                        "Hide the List of &Events"
                    },
                    "",
                    Action::Events,
                ),
                item(
                    if self.fullscreen {
                        "&Window"
                    } else {
                        "&Full Screen"
                    },
                    "Alt+Enter",
                    Action::FullScreen,
                ),
            ],
            3 => vec![
                // Menu.txt @ORDERS order, for the entries the client has.
                // The original's two names for it (labels 67 and 68).
                order(
                    match self.stands_in_a_city() {
                        true => "&Join City",
                        false => "&Build New City",
                    },
                    "B",
                    Action::Found,
                    true,
                ),
                order("Build &Road", "R", Action::Job(5), true),
                order("Build &Irrigation", "I", Action::Job(6), true),
                order("Build &Mines", "M", Action::Job(7), true),
                order("Transf&orm", "O", Action::Job(8), true),
                order("Build Airbas&e", "E", Action::Job(10), true),
                order("Build &Fortress", "F", Action::Job(4), true),
                order("Automate Settler", "K", Action::Automate, true),
                order("Clean Up &Pollution", "P", Action::Job(9), true),
                order("Pillage", "Shift+P", Action::Pillage, true),
                order("|&Unload", "U", Action::Unload, true),
                order("&Go To", "G", Action::GoTo, true),
                order("Paradrop", "P", Action::Paradrop, true),
                order("Airlift", "L", Action::Airlift, true),
                // The original's two names for it (labels 58 and 59).
                order(
                    match self.in_own_city() {
                        true => "Set &Home City",
                        false => "Go &Home To Nearest City",
                    },
                    "H",
                    Action::HomeCity,
                    true,
                ),
                order("|&Fortify", "F", Action::Fortify, true),
                order("&Sleep", "S", Action::Sentry, true),
                order("|Disband", "Shift+D", Action::Disband, true),
                order("&Activate Unit", "A", Action::Activate, false),
                order("&Wait", "W", Action::Wait, true),
                order("Skip Turn", "Space", Action::Skip, true),
                order("|End Player Turn", "Ctrl+N", Action::End, false),
            ],
            4 => vec![
                item(
                    "&City Status",
                    "F1",
                    Action::Report(ReportFamily::CityStatus),
                ),
                item(
                    "&Defense Minister",
                    "F2",
                    Action::Report(ReportFamily::Defense),
                ),
                item("&Foreign Minister", "F3", Action::Contacts),
                item(
                    "|&Attitude Advisor",
                    "F4",
                    Action::Report(ReportFamily::Attitude),
                ),
                item("&Trade Advisor", "F5", Action::Report(ReportFamily::Trade)),
                item("&Science Advisor", "F6", Action::Science),
                item("|&Research", "", Action::Research),
            ],
            5 => vec![
                item(
                    "&Wonders of the World",
                    "F7",
                    Action::Report(ReportFamily::Wonders),
                ),
                item(
                    "&Top 5 Cities",
                    "F8",
                    Action::Report(ReportFamily::RankedCities),
                ),
                item(
                    "&Civilization Score",
                    "F9",
                    Action::Report(ReportFamily::Score),
                ),
                item("&Spaceships", "F12", Action::Ship),
                item(
                    "&Demographics",
                    "F11",
                    Action::Report(ReportFamily::Demographics),
                ),
                item(
                    &if self.notice_log.is_empty() {
                        "|&Messages".into()
                    } else {
                        format!("|&Messages ({})", self.notice_log.len())
                    },
                    "",
                    Action::Messages,
                ),
            ],
            _ => {
                let part = |(i, label): (usize, &&str)| {
                    entry(label, "", self.pedia_has(i).map(|()| Action::Pedia(i)))
                };
                pedia::MENU.iter().enumerate().map(part).collect()
            }
        }
    }

    /// Why the unit in hand cannot be given the order, as the engine would answer.
    fn cannot_do(&self, action: &Action) -> Option<&'static str> {
        use engine::order_help::UnitOrder;
        let order = match action {
            Action::Found if self.stands_in_a_city() => UnitOrder::Join,
            Action::Found => UnitOrder::Found,
            Action::Job(job) => UnitOrder::Job(*job),
            Action::Automate => UnitOrder::Automate,
            Action::Pillage => UnitOrder::Pillage,
            Action::Unload => UnitOrder::Unload,
            Action::Paradrop => UnitOrder::Paradrop,
            Action::Airlift => UnitOrder::Airlift,
            Action::HomeCity => UnitOrder::Home,
            Action::Fortify => UnitOrder::Fortify,
            Action::Sentry => UnitOrder::Sleep,
            Action::Disband => UnitOrder::Disband,
            _ => return None,
        };
        let session = &self.loaded.as_ref()?.session;
        session.order_problem(self.active?, order).err()
    }

    /// Whether the unit in hand stands in a city, whosesoever.
    pub(super) fn stands_in_a_city(&self) -> bool {
        self.city_of_active().is_some()
    }

    pub(super) fn city_of_active(&self) -> Option<engine::player::CityView> {
        let (v, at) = self.view().zip(self.active_position())?;
        let mut cities = v.observation.cities.into_iter();
        cities.find(|c| (c.x, c.y) == at)
    }

    /// Whether the unit in hand stands in a city of its own.
    fn in_own_city(&self) -> bool {
        let v = self.view();
        let at = self.active_position();
        v.zip(at).is_some_and(|(v, at)| {
            let own = |c: &engine::player::CityView| c.owner == v.observation.civ;
            let mut cities = v.observation.cities.iter();
            cities.any(|c| own(c) && (c.x, c.y) == at)
        })
    }

    /// Menu titles, then the open menu's items.
    pub(super) fn menu_buttons(&self) -> Vec<Button> {
        let mut b: Vec<Button> = MENUS
            .iter()
            .enumerate()
            .map(|(m, title)| Button {
                x: title_x(m),
                y: 0.,
                w: title_w(title),
                h: MENU_H,
                label: (*title).into(),
                action: Action::Menu(m),
            })
            .collect();
        if let Some(m) = self.menu {
            let x = title_x(m).min(self.stage_w - DROP_W - 4.);
            let mut y = MENU_H + 3.;
            for (row, it) in self.menu_items(m).into_iter().enumerate() {
                y += if it.apart { APART_H } else { 0. };
                b.push(Button {
                    x,
                    y,
                    w: DROP_W,
                    h: ITEM_H,
                    label: it.label,
                    action: Action::MenuItem(m, row),
                });
                y += ITEM_H;
            }
        }
        b
    }

    /// Runs one menu entry, or says why it is unavailable.
    pub(super) fn menu_item(&mut self, m: usize, row: usize) -> Result<(), String> {
        self.menu = None;
        self.menu_row = None;
        let item = self
            .menu_items(m)
            .into_iter()
            .nth(row)
            .ok_or("That menu changed; open it again.")?;
        match item.action {
            Ok(a) => self.action(a),
            Err(why) => Err(why.into()),
        }
    }

    /// Keys while a menu is open; `None` lets the key fall through to the map
    /// (the menu closes first, so a shortcut still does what it always did).
    pub(super) fn menu_key(&mut self, key: &str) -> Option<Result<(), String>> {
        let m = self.menu?;
        if self.menu_over_question() && matches!(key, "ArrowLeft" | "ArrowRight") {
            return Some(Ok(()));
        }
        let rows = self.menu_items(m).len();
        match key {
            "ArrowLeft" | "ArrowRight" => {
                let step = if key == "ArrowLeft" {
                    MENUS.len() - 1
                } else {
                    1
                };
                self.menu = Some((m + step) % MENUS.len());
                self.menu_row = Some(0);
            }
            "ArrowDown" => self.menu_row = Some(self.menu_row.map_or(0, |r| (r + 1) % rows)),
            "ArrowUp" => {
                self.menu_row = Some(self.menu_row.map_or(rows - 1, |r| (r + rows - 1) % rows))
            }
            "Enter" => {
                return Some(match self.menu_row {
                    Some(row) => self.menu_item(m, row),
                    None => {
                        self.menu_row = Some(0);
                        Ok(())
                    }
                })
            }
            "Escape" | "F10" => {
                self.menu = None;
                self.menu_row = None;
            }
            _ => {
                // The underlined letter of an entry picks it; any other key closes the menu and keeps its meaning.
                let picks = |i: &MenuItem| {
                    let letter = i.letter.and_then(|n| i.label.chars().nth(n));
                    letter.is_some_and(|c| c.to_lowercase().eq(key.chars()))
                };
                // Orders have their own keys, some for two orders, by the unit.
                let picked = self.menu_items(m).iter().position(picks);
                if let Some(row) = picked.filter(|_| MENUS[m] != "Orders") {
                    return Some(self.menu_item(m, row));
                }
                self.menu = None;
                self.menu_row = None;
                return None;
            }
        }
        Some(Ok(()))
    }

    /// The menu bar, drawn under the band and map: its background and the
    /// window title at the right end.
    pub(super) fn menu_bar_draw(&self, draws: &mut Vec<Draw>, title: &str) {
        draws.push(rect(0., 0., self.stage_w, MENU_H, style::MENU_BAR));
        draws.push(rect(0., MENU_H, self.stage_w, 1., style::MENU_EDGE));
        // The menu bar already says which application this is.
        let title = title.strip_prefix("ToT Engine — ").unwrap_or(title);
        // With a little for a wider face.
        let width = |t: &str| style::letters_width(t, style::TYPE_SMALL) * 1.1;
        // The browser's licence link sits at the top-right corner. A long title gives up, one after the other, how many
        // turns there are, a leader's name (the ending screen has it; the tribe is never cut, #567), the scenario's, then
        // the turn and the date, both of which the band also shows. At last it ends in an ellipsis.
        // In a game on several maps the name of the one in sight stands before all that and is never cut.
        let map = (self.map_title()).map_or_else(String::new, |map| format!("{map} · "));
        let room = self.stage_w - 198. - (title_x(MENUS.len()) + 8.) - width(&map);
        let tribe = self.loaded.as_ref().and_then(|l| l.session.tribe());
        type Cut<'a> = &'a dyn Fn(&str) -> Option<String>;
        let shorter: [Cut; 5] = [
            &|t| {
                let (head, last) = t.rsplit_once(" of ")?;
                let number = last.chars().all(|c| c.is_ascii_digit());
                number.then(|| head.to_string())
            },
            // The names come from the session: a leader's may itself hold " of the ".
            &|t| {
                let (leader, people) = tribe.as_ref()?;
                Some(t.replacen(&format!("{leader} of the {people}"), people, 1))
            },
            &|t| Some(t.split_once(" · ")?.1.to_string()),
            &|t| Some(t.rsplit_once(", turn ")?.0.to_string()),
            &|t| Some(t.rsplit_once(": ")?.0.to_string()),
        ];
        let mut title = title.to_string();
        for cut in shorter {
            if width(&title) > room {
                title = cut(&title).unwrap_or(title);
            }
        }
        if width(&title) > room {
            let keep = (room / width("x")).floor().max(1.) as usize - 1;
            title = title.chars().take(keep).collect::<String>() + "…";
        }
        let title = map + &title;
        let w = width(&title);
        draws.push(text(
            (self.stage_w - 198. - w).max(title_x(MENUS.len()) + 8.),
            8.,
            &title,
            style::TYPE_SMALL,
            style::MENU_TEXT,
        ));
    }

    /// Menu titles and the open dropdown, drawn on top of everything else on
    /// the map screen. Titles show under dialogs too; only the map surface
    /// opens them.
    pub(super) fn menu_draw(&self, draws: &mut Vec<Draw>, buttons: &[Button], focus: usize) {
        let focused = buttons.get(focus).map(|b| &b.action);
        for (m, title) in MENUS.iter().enumerate() {
            let on = self.menu == Some(m) || matches!(focused, Some(Action::Menu(f)) if *f == m);
            // Over a dialog or the city window the titles are inert, and look it.
            let idle = if self.map_surface() || m == 0 && self.menu_over_question() {
                style::MENU_TEXT
            } else {
                style::MENU_DISABLED
            };
            let x = title_x(m);
            if on {
                draws.push(rect(x, 1., title_w(title), MENU_H - 2., style::MENU_SELECT));
            }
            draws.push(text(
                x + 11.,
                6.,
                title,
                style::TYPE_SMALL,
                if on { style::MENU_SELECT_TEXT } else { idle },
            ));
        }
        let Some(m) = self.menu else { return };
        let items = self.menu_items(m);
        let apart = items.iter().filter(|i| i.apart).count() as f64;
        let high = items.len() as f64 * ITEM_H + apart * APART_H;
        let x = title_x(m).min(self.stage_w - DROP_W - 4.);
        draws.push(rect(x + 3., MENU_H + 3., DROP_W, high + 6., style::SHADOW));
        draws.push(rect(
            x - 1.,
            MENU_H,
            DROP_W + 2.,
            high + 6.,
            style::MENU_EDGE,
        ));
        draws.push(rect(x, MENU_H + 1., DROP_W, high + 4., style::MENU_DROP));
        for (i, b) in buttons.iter().enumerate() {
            let Action::MenuItem(_, row) = b.action else {
                continue;
            };
            let Some(it) = items.get(row) else { continue };
            let selected = self.menu_row == Some(row) || i == focus;
            let color = if selected {
                draws.push(rect(b.x, b.y, b.w, b.h, style::MENU_SELECT));
                style::MENU_SELECT_TEXT
            } else if it.action.is_ok() {
                style::MENU_TEXT
            } else {
                style::MENU_DISABLED
            };
            if it.apart {
                draws.push(rect(b.x + 6., b.y - 4., b.w - 12., 1., style::GOLD_DIM));
            }
            draws.push(text(b.x + 12., b.y + 5., &b.label, style::TYPE_BODY, color));
            if let Some(letter) = it.letter {
                let to = |n: usize| {
                    let words: String = b.label.chars().take(n).collect();
                    b.x + 12. + style::letters_width(&words, style::TYPE_BODY)
                };
                let (from, end) = (to(letter), to(letter + 1));
                draws.push(rect(from, b.y + 21., end - from, 1., color));
            }
            if !it.key.is_empty() {
                let kw = it.key.chars().count() as f64 * 0.56 * f64::from(style::TYPE_SMALL);
                draws.push(text(
                    b.x + b.w - 10. - kw,
                    b.y + 7.,
                    it.key,
                    style::TYPE_SMALL,
                    color,
                ));
            }
        }
    }

    /// Own units on the inspected tile, in view order.
    fn stack_at_cursor(&self, v: &HumanView) -> Vec<Entity> {
        v.units
            .iter()
            .filter(|e| {
                v.observation
                    .units
                    .iter()
                    .any(|u| u.index == e.slot && self.inspect == Some((u.x, u.y)))
            })
            .copied()
            .collect()
    }

    /// The order strip under the map (#312): the active unit's orders that
    /// the client supports, each sending exactly what its key sends.
    fn strip_buttons(&self, v: &HumanView) -> Vec<Button> {
        if !self.enhancements.order_strip || v.phase != Phase::Human {
            return Vec::new();
        }
        let (_, my, _, mh) = self.map_rect();
        let y = my + mh + bars::BAR + 6.;
        let mut x = 84.;
        [
            (
                if self.moving { "View [V]" } else { "Move [V]" },
                100.,
                Action::Mode,
            ),
            ("Wait [W]", 100., Action::Wait),
            ("Skip [Space]", 130., Action::Skip),
            ("Fortify [F]", 110., Action::Fortify),
            ("Sleep [S]", 100., Action::Sentry),
            ("Found city [B]", 140., Action::Found),
            ("Activate [A]", 120., Action::Activate),
        ]
        .into_iter()
        .map(|(label, w, action)| {
            let b = Button {
                x,
                y,
                w,
                h: 34.,
                label: label.into(),
                action,
            };
            x += w + 6.;
            b
        })
        .collect()
    }

    /// The order strip's frame and caption.
    pub(super) fn strip_draw(&self, draws: &mut Vec<Draw>, v: &HumanView) {
        if !self.enhancements.order_strip {
            return;
        }
        let (mx, my, mw, mh) = self.map_rect();
        let mh = mh + bars::BAR;
        draws.push(rect(mx, my + mh, mw, STRIP_H, style::STATUS_BG));
        draws.push(rect(mx, my + mh, mw, 1., style::GOLD_DIM));
        draws.push(text(
            mx + 8.,
            my + mh + 16.,
            if v.phase == Phase::Human {
                "Orders:"
            } else {
                "Orders wait for your turn."
            },
            style::TYPE_SMALL,
            style::TEXT_BRIGHT,
        ));
    }

    /// The status panel `(x, y, w, h)` in the band.
    fn status_rect(&self) -> (f64, f64, f64, f64) {
        let (x, y, w, h) = STATUS_PANEL;
        (x, y, w, h + self.band() - BAND_H)
    }

    /// The info panel `(x, y, w, h)`: it stretches from the status panel to
    /// the circular overview.
    fn info_rect(&self) -> (f64, f64, f64, f64) {
        let (ox, _, _, _) = self.overview_rect();
        (
            INFO_X,
            STATUS_PANEL.1,
            ox - INFO_X - 8.,
            self.status_rect().3,
        )
    }

    /// The overview cell `(x, y, w, h)` at the right of the band; in a watched game under the list of the civs in the side
    /// column, and nowhere on a stage without one.
    fn overview_rect(&self) -> (f64, f64, f64, f64) {
        if self.alone() {
            return (0., -1000., 120., 120.);
        }
        if self.watching_map() {
            let (w, h) = (OVERVIEW_W - 4., BAND_H - 8.);
            return match self.side_x() {
                // Beside the list of the civs, or below it in the slender column.
                Some(_) if self.list_shown() => {
                    let x = self.stage_w - SIDE_GAP - w - 3.;
                    (x, self.frame_top() + 6., w, h)
                }
                Some(x) => (
                    x + (self.side_width(SIDE_W) - w) / 2.,
                    self.roster_bottom() + 4.,
                    w,
                    h,
                ),
                None => (0., -1000., w, h),
            };
        }
        // As wide as high, or nearly: the disc grows with the bar.
        let h = self.band() - 8.;
        let w = h - (BAND_H - 8. - (OVERVIEW_W - 4.));
        // The info panel keeps the width that its words and the keys of a stack need.
        let w = w.min(self.stage_w - INFO_X - 636.);
        (self.stage_w - w - 8., MENU_H + 4., w, h)
    }

    /// The switch between the maps of a game on several, in the corner that the disc leaves free: "2/4".
    fn map_button(&self) -> Option<Button> {
        let (x, y, _, _) = self.overview_rect();
        (self.maps() > 1 && y > 0.).then(|| Button {
            x: x + 4.,
            y: y + 4.,
            w: 36.,
            h: 22.,
            label: format!("{}/{}", self.map_shown + 1, self.maps()),
            action: Action::NextMap,
        })
    }

    /// Centre and radius of the circular overview.
    pub(super) fn overview_circle(&self) -> (f64, f64, f64) {
        let (x, y, w, h) = self.overview_rect();
        (x + w / 2., y + h / 2., (w.min(h) / 2. - 12.).max(8.))
    }

    /// The keys of the units on the inspected square: what each says and shows, and what it does. Where there are more than
    /// have room, the last leads to the list of all.
    pub(super) fn stack_keys(&self, v: &HumanView) -> Vec<(String, Option<u8>, Action)> {
        let (_, room) = self.stack_room(self.status_rect().3);
        let units = self.stack_at_cursor(v);
        let all = units.len();
        let shown = if all > room { room - 1 } else { all };
        let one = |unit: &Entity| {
            let words = self.unit_words(v, unit.slot).unwrap_or_default();
            let kind = v.observation.units.iter().find(|u| u.index == unit.slot);
            // In short: the list of all says it at length.
            let vet = if words.veteran { ", vet." } else { "" };
            let order = match words.order.as_str() {
                "no orders" => String::new(),
                order => format!(" · {order}"),
            };
            let line = format!("{}{vet}{order}", words.name);
            let line = ledger::cut(&line, style::TYPE_SMALL, STACK_KEY_W - 36.);
            (line, kind.map(|u| u.type_id), Action::Unit(*unit))
        };
        let mut keys: Vec<_> = units.iter().take(shown).map(one).collect();
        if let (true, Some(at)) = (all > shown, self.inspect) {
            let label = format!("All {all} units here…");
            keys.push((label, None, Action::UnitsAt(at)));
        }
        keys
    }

    /// Buttons of the top band (#439): the end-of-turn slot (or the pacer),
    /// the stack under the inspected tile, and
    /// the optional dock's message link.
    pub(super) fn band_buttons(&self, v: &HumanView) -> Vec<Button> {
        let mut b = self.strip_buttons(v);
        b.extend(self.watch_buttons());
        if self.alone() {
            b.extend(self.edge_buttons(v));
            return b;
        }
        b.extend(self.map_button());
        if self.watching_map() {
            b.extend(self.message_buttons());
            return b;
        }
        let (ix, iy, iw, ih) = self.info_rect();
        let mut add = |x, y, w, h, label: String, action| {
            b.push(Button {
                x,
                y,
                w,
                h,
                label,
                action,
            })
        };
        let (top, _) = self.stack_room(ih);
        for (i, (label, _, action)) in self.stack_keys(v).into_iter().enumerate() {
            let (x, y) = (ix + iw - STACK_KEYS, iy + top + i as f64 * 26.);
            add(x, y, STACK_KEY_W, 24., label, action);
        }
        // The lower-left slot is actionable only when its visible text is:
        // the pacer during opponents, or the End of Turn prompt when idle.
        // In Moving/Viewing mode that strip carries the mode caption, so it
        // must not start the End Turn confirmation under a mode label.
        // In a low bar these words are its first line.
        let (ky, kh) = if ih < STATUS_PANEL.3 {
            (iy + 2., 20.)
        } else {
            (iy + ih - 48., 40.)
        };
        if v.phase == Phase::Opponents && !self.watching() {
            add(
                ix + 6.,
                ky,
                150.,
                kh,
                if self.advancing {
                    "Pause opponents"
                } else {
                    "Continue opponents"
                }
                .into(),
                Action::Work,
            );
        } else if v.phase == Phase::Human && v.decision.is_none() && !self.can_still_move(v) {
            add(
                ix + 6.,
                ky,
                150.,
                kh,
                "End turn [Ctrl+N]".into(),
                Action::End,
            );
        }
        b.extend(self.message_buttons());
        b
    }

    /// The way to all messages, at the foot of the dock or of the side column.
    fn message_buttons(&self) -> Vec<Button> {
        let dock = self
            .dock_rect()
            .map(|(x, y, w, h)| (x + 6., y + h - 32., w - 12.));
        // A narrow stage has only the list of events there.
        let side = self
            .side()
            .filter(|_| self.side_x().is_some() || !self.watching());
        let side = side.map(|(x, w)| {
            let (_, my, _, mh) = self.map_rect();
            let end = if self.list_shown() && self.watching() {
                my + mh
            } else {
                768. - 8.
            };
            (x + 6., end - 30., w - 12.)
        });
        (dock.into_iter().chain(side))
            .map(|(x, y, w)| Button {
                x,
                y,
                w,
                h: 26.,
                label: format!("All messages ({})", self.notice_log.len()),
                action: Action::Messages,
            })
            .collect()
    }

    /// The date as the original writes it, with the game's `Labels.txt`
    /// (#330); `None` while the scenario calendar is not located. A scenario's scripts can write another.
    pub(super) fn date_label(&self, o: &engine::player::Observation) -> Option<String> {
        let loaded = self.loaded.as_ref();
        let labels = loaded.and_then(|l| l.resources.labels.as_ref());
        let date = (o.date).map(|(n, style)| engine::calendar::date_text(n, style, labels));
        let text = date.clone().unwrap_or_else(|| format!("Turn {}", o.turn));
        let own = loaded.and_then(|l| l.session.date_by_scripts(o.turn, &text));
        own.or(date)
    }

    /// The side column (#337): this turn's messages in full (wrapped), then
    /// earlier ones newest first, as many as fit. Presentation only, like
    /// the dock it replaces on a wide stage.
    pub(super) fn side_draw(&self, draws: &mut Vec<Draw>, v: &HumanView) {
        let Some((x, w)) = self.side() else {
            return;
        };
        let top = self.frame_top() + self.head_reach() + self.card_height();
        if self.list_shown() && !self.watching() {
            style::panel_frame(draws, x, top, w, 768. - 8. - top, false);
            self.list_draw(draws);
            return;
        }
        if self.list_shown() {
            let (_, my, _, mh) = self.map_rect();
            style::panel_frame(draws, x, top, w, my + mh - top, false);
            if self.side_x().is_some() {
                self.roster_draw(draws, x, top);
                self.overview_draw(draws, v);
            }
            self.list_draw(draws);
            return;
        }
        let h = 768. - 8. - top;
        style::panel_frame(draws, x, top, w, h, false);
        let cx = x + 6.;
        let bottom = top + h - 44.;
        let mut y = top + 8.;
        if self.watching_map() {
            self.roster_draw(draws, x, top);
            self.overview_draw(draws, v);
            let (_, oy, _, oh) = self.overview_rect();
            y = oy + oh + 8.;
        }
        let side_chars = (SIDE_CHARS as f64 * (w - 12.) / (SIDE_W - 12.)) as usize;
        let turn = self.notice_turn;
        let header = match turn {
            // "New" only on the turn they arrived and until read.
            Some(t) if self.notice_unread && t == v.observation.turn => {
                format!("Turn {t} — new messages")
            }
            Some(t) => format!("Turn {t} messages"),
            None => "Messages".into(),
        };
        draws.push(text(cx, y, &header, style::TYPE_SMALL, style::TEXT_BRIGHT));
        y += 22.;
        if self.notice_log.is_empty() {
            draws.push(text(
                cx,
                y,
                "No messages yet.",
                style::TYPE_SMALL,
                style::TEXT_DIM,
            ));
        }
        let (now, earlier): (Vec<_>, Vec<_>) = self
            .notice_log
            .iter()
            .rev()
            .partition(|(t, _)| Some(*t) == turn);
        'now: for (_, line) in now.iter().rev() {
            for part in wrap(line, side_chars) {
                if y + 16. > bottom {
                    break 'now;
                }
                draws.push(text(cx, y, &part, style::TYPE_SMALL, style::TEXT));
                y += 16.;
            }
            y += 4.;
        }
        if !earlier.is_empty() && y + 42. <= bottom {
            y += 6.;
            draws.push(rect(x, y - 4., w, 1., style::INSET));
            draws.push(rect(x, y - 1., w, 1., style::GOLD_DIM));
            draws.push(text(
                cx,
                y + 4.,
                "Earlier",
                style::TYPE_SMALL,
                style::TEXT_BRIGHT,
            ));
            y += 26.;
            for (t, line) in earlier {
                if y + 16. > bottom {
                    break;
                }
                let mut s = format!("T{t} {line}");
                if self.watching() {
                    // A film shows whole lines, and fewer of them.
                    let parts = wrap(&s, side_chars);
                    if y + 16. * parts.len() as f64 > bottom {
                        break;
                    }
                    for part in parts {
                        draws.push(text(cx, y, &part, style::TYPE_SMALL, style::TEXT_DIM));
                        y += 16.;
                    }
                    y += 4.;
                    continue;
                }
                if s.chars().count() > side_chars {
                    s = s.chars().take(side_chars - 1).collect::<String>() + "…";
                }
                draws.push(text(cx, y, &s, style::TYPE_SMALL, style::TEXT_DIM));
                y += 16.;
            }
        }
    }

    /// The band's frame, the status panel, the info panel's map report and
    /// the circular overview (decision 0009, #439).
    pub(super) fn band_draw(&self, draws: &mut Vec<Draw>, v: &HumanView) {
        draws.push(Draw::Tile {
            x: 0.,
            y: MENU_H,
            w: self.stage_w,
            h: self.band(),
            sprite: "band".into(),
        });
        draws.push(rect(0., MENU_H, self.stage_w, 1., style::INSET));
        draws.push(rect(0., MENU_H + 1., self.stage_w, 1., style::BAND_LIGHT));
        draws.push(rect(
            0.,
            MENU_H + self.band() - 1.,
            self.stage_w,
            1.,
            style::INSET,
        ));
        let (sx, sy, sw, sh) = self.status_rect();
        style::panel_frame(draws, sx, sy, sw, sh, true);
        self.status_panel_draw(draws, v, (sx, sy, sw, sh));
        let (ix, iy, iw, ih) = self.info_rect();
        style::panel_frame(draws, ix, iy, iw, ih, false);
        self.info_panel_draw(draws, v, (ix, iy, iw, ih));
        self.overview_draw(draws, v);
    }

    /// The status panel: population, cities/units with the date, gold with
    /// the tax/luxury/science digits and the research icon.
    fn status_panel_draw(
        &self,
        draws: &mut Vec<Draw>,
        v: &HumanView,
        (x, y, w, h): (f64, f64, f64, f64),
    ) {
        let whole = self.all_of(v);
        let o = &whole.observation;
        let own = |owner: u8| owner == o.civ;
        let cities = o.cities.iter().filter(|c| own(c.owner)).count();
        let units = o.units.iter().filter(|u| own(u.owner)).count();
        let population: u64 = o
            .cities
            .iter()
            .filter(|c| own(c.owner))
            .map(|c| style::city_population(c.size))
            .sum();
        if h < STATUS_PANEL.3 {
            // What there is room for, whole lines; the first of them matter most.
            let rates = v.rates.map_or_else(String::new, |r| {
                format!(" {}.{}.{}", r.tax, r.luxury, r.science)
            });
            let date = self
                .date_label(o)
                .map_or_else(String::new, |d| format!(" · {d}"));
            let topic = o.research.target;
            let topic = topic.map_or_else(|| "No research".into(), |t| self.tech_name(t));
            let cost = o.research.cost.filter(|c| *c > 0);
            let cost = cost.map_or_else(String::new, |c| format!("/{c}"));
            let lines = [
                format!("{} Gold{rates}", o.treasury),
                format!("{cities}C {units}U{date}"),
                format!("{topic} {}{cost}", o.research.progress),
                format!("{} People", group_digits(population)),
            ];
            compact(draws, &lines, (x, y, w, h), 1);
            return;
        }
        draws.push(text(
            x + 10.,
            y + 22.,
            &format!("{} People", group_digits(population)),
            style::TYPE_BODY,
            style::TEXT_BRIGHT,
        ));
        draws.push(text(
            x + 10.,
            y + 44.,
            &format!("{cities}C {units}U"),
            style::TYPE_SMALL,
            style::TEXT,
        ));
        if let Some(date) = self.date_label(o) {
            draws.push(text(
                x + w - 10. - estimate(&date, style::TYPE_SMALL),
                y + 44.,
                &date,
                style::TYPE_SMALL,
                style::TEXT,
            ));
        }
        let rates = v.rates.map_or_else(
            || "0.0.0".to_string(),
            |r| format!("{}.{}.{}", r.tax, r.luxury, r.science),
        );
        draws.push(text(
            x + 10.,
            y + 64.,
            &format!("{} Gold {rates}", o.treasury),
            style::TYPE_SMALL,
            style::TEXT_BRIGHT,
        ));
        // The research icon: the install's own 20x20 science flask from the
        // measured `Icons.bmp` crop (docs/ui/asset-preview.js), not a glyph.
        let fx = x + 10.;
        let fy = y + 76.;
        draws.push(Draw::Sprite {
            x: fx,
            y: fy,
            w: 20.,
            h: 20.,
            sprite: "resource-science".into(),
        });
        let topic = o
            .research
            .target
            .map_or_else(|| "No research".to_string(), |t| self.tech_name(t));
        let cost = o.research.cost.unwrap_or(0);
        draws.push(text(
            x + 30.,
            y + 86.,
            &topic,
            style::TYPE_SMALL,
            style::TEXT_BRIGHT,
        ));
        draws.push(text(
            x + 30.,
            y + 102.,
            &format!(
                "{} / {}",
                o.research.progress,
                if cost > 0 {
                    cost.to_string()
                } else {
                    "—".to_string()
                }
            ),
            style::TYPE_SMALL,
            style::TEXT_DIM,
        ));
    }

    /// The info panel: the mode across the top, the location and terrain of
    /// the inspected tile, the active unit, the end-of-turn prompt and the
    /// overview arrows.
    pub(super) fn info_panel_draw(
        &self,
        draws: &mut Vec<Draw>,
        v: &HumanView,
        (x, y, w, h): (f64, f64, f64, f64),
    ) {
        let o = &v.observation;
        let idle = !self.can_still_move(v);
        let mode = match v.phase {
            Phase::Human if v.decision.is_some() => "Choice Required",
            Phase::Human if self.moving => "Moving Units",
            Phase::Human => "Viewing Pieces",
            Phase::Opponents if self.watching() => "Watching",
            Phase::Opponents => "Opponents Playing",
            Phase::Eliminated => "Civilization Eliminated",
            Phase::TurnLimit => "Turn Limit Reached",
            Phase::GameOver => "Game Over",
        };
        if h < STATUS_PANEL.3 {
            return self.info_compact_draw(draws, v, mode, (x, y, w, h));
        }
        draws.push(text(
            x + (w - estimate(mode, style::TYPE_BODY)) / 2.,
            y + 20.,
            mode,
            style::TYPE_BODY,
            style::TEXT_BRIGHT,
        ));
        // The inspected tile: the viewing cursor, else the selected unit.
        let active = self
            .active
            .and_then(|e| o.units.iter().find(|u| u.index == e.slot));
        let at = self
            .inspect
            .or_else(|| active.map(|u| (u.x, u.y)))
            .or_else(|| {
                o.units
                    .iter()
                    .find(|u| u.owner == o.civ)
                    .map(|u| (u.x, u.y))
            });
        let rules = self.rules_here();
        if let (Some(u), Some(rules), true) = (active, rules, self.moving) {
            // The original's Moving Units block (reference moving-units.png):
            // the icon with a health bar over it, `Moves:`, the order and the
            // nationality at its right, and `Unit` / `(Terrain)` under it.
            // `Loc:` is not drawn in this mode.
            let name = rules
                .unit_names()
                .get(u.type_id as usize)
                .map_or_else(|| "Unit".to_string(), ToString::to_string);
            let name = format!("{}{name}", auto(v, u.index));
            let terrain = o
                .seen
                .get(paths::stored(o, u.x, u.y))
                .copied()
                .flatten()
                .map_or_else(
                    || "Terrain".into(),
                    |tile| self.ground_words(tile.terrain, (u.x, u.y)),
                );
            draws.push(rect(x + 10., y + 28., 30., 4., style::INSET));
            if let Some((_, hp, max)) = v
                .unit_health
                .iter()
                .find(|(slot, _, _)| *slot == u.index)
                .copied()
            {
                if max > 0 {
                    draws.push(rect(
                        x + 11.,
                        y + 29.,
                        28. * f64::from(hp.min(max)) / f64::from(max),
                        2.,
                        style::MOVE_OK,
                    ));
                }
            }
            draws.push(Draw::Sprite {
                x: x + 10.,
                y: y + 34.,
                w: 30.,
                h: 30.,
                sprite: format!("unit-{}", u.type_id),
            });
            draws.push(text(
                x + 10.,
                y + 82.,
                &name,
                style::TYPE_SMALL,
                style::GOLD,
            ));
            draws.push(text(
                x + 10.,
                y + 96.,
                &format!("({terrain})"),
                style::TYPE_SMALL,
                style::GOLD,
            ));
            draws.push(text(
                x + 46.,
                y + 40.,
                &format!(
                    "Moves: {}{}",
                    tips::moves_text(u.moves_left, v.observation.movement_parts),
                    tips::fuel_text(&v.unit_fuel, u.index)
                ),
                style::TYPE_SMALL,
                style::TEXT_BRIGHT,
            ));
            let order = o
                .unit_orders
                .iter()
                .find(|(slot, _)| *slot == u.index)
                .map_or("—", |(_, order)| order_text(*order));
            draws.push(text(
                x + 46.,
                y + 54.,
                order,
                style::TYPE_SMALL,
                style::TEXT,
            ));
            // The home city, and whether it has won a battle, in a column of their own.
            let words = self.unit_words(v, u.index).unwrap_or_default();
            let home = words
                .home
                .map_or_else(|| "No home city".into(), |h| format!("Home: {h}"));
            let room = w - STACK_KEYS - 190. - 8.;
            for (dy, words) in [
                (40., home.as_str()),
                (54., if words.veteran { "Veteran" } else { "" }),
            ] {
                if !words.is_empty() {
                    let words = ledger::cut(words, style::TYPE_SMALL, room);
                    let at = (x + 190., y + dy);
                    draws.push(text(at.0, at.1, &words, style::TYPE_SMALL, style::TEXT));
                }
            }
            let nation = o
                .civ_names
                .get(u.owner as usize)
                .filter(|name| !name.is_empty())
                .map_or("—", String::as_str);
            draws.push(text(
                x + 46.,
                y + 68.,
                nation,
                style::TYPE_SMALL,
                style::TEXT,
            ));
        } else {
            if let Some((tx, ty)) = at {
                draws.push(text(
                    x + 10.,
                    y + 42.,
                    &format!("Loc: ({tx}, {ty})"),
                    style::TYPE_SMALL,
                    style::TEXT_BRIGHT,
                ));
                if let Some(tile) = o.seen.get(paths::stored(o, tx, ty)).copied().flatten() {
                    let mut parts = vec![self.ground_words(tile.terrain, (tx, ty))];
                    if tile.river {
                        parts.push("River".into());
                    }
                    if tile.rail {
                        parts.push("Railroad".into());
                    } else if tile.road {
                        parts.push("Road".into());
                    }
                    draws.push(text(
                        x + 10.,
                        y + 58.,
                        &format!("({})", parts.join(", ")),
                        style::TYPE_SMALL,
                        style::TEXT,
                    ));
                }
            }
            if let (Some(u), Some(_)) = (active, rules) {
                let words = self.unit_words(v, u.index).unwrap_or_default();
                let fuel = tips::fuel_text(&v.unit_fuel, u.index);
                let room = w - STACK_KEYS - 200. - 8.;
                let small = style::TYPE_SMALL;
                for (dy, line, color) in [
                    (42., words.title(), style::GOLD),
                    (58., format!("{}{fuel}", words.moves), style::TEXT),
                    (
                        74.,
                        format!("{} · {}", words.from(), words.order),
                        style::TEXT,
                    ),
                ] {
                    let line = ledger::cut(&line, small, room);
                    draws.push(text(x + 200., y + dy, &line, small, color));
                }
            } else {
                draws.push(text(
                    x + 200.,
                    y + 42.,
                    "No unit selected",
                    style::TYPE_SMALL,
                    style::TEXT_DIM,
                ));
            }
        }
        // Units on the inspected tile, as small stone keys (the original
        // shows a stack chooser when units share a tile). The city window
        // floats over the band, so its keys are not drawn there.
        self.stack_keys_draw(draws, v, (x, y, w, h));
        // The end-of-turn prompt, or what the opponents are doing. The
        // original shows no bottom prompt while Moving Units (reference
        // moving-units.png); the mode line at the top already says it.
        let over = self.how_it_ended(v);
        let prompt = match v.phase {
            Phase::Human if v.decision.is_some() => Some((
                "A choice waits for you",
                Some("Advisors > Research shows it"),
            )),
            Phase::Human if idle => Some(("End of Turn", Some("(Press ENTER)"))),
            Phase::Human if self.moving => None,
            Phase::Human => Some(("Viewing Pieces", None)),
            Phase::Opponents if self.watching() => None,
            Phase::Opponents if self.advancing => Some(("Opponents are playing", None)),
            Phase::Opponents => Some(("Opponents paused", Some("(Press ENTER)"))),
            Phase::Eliminated => Some(("No cities or units remain", None)),
            Phase::TurnLimit => Some(("Turn limit reached", Some("Save a checkpoint"))),
            Phase::GameOver => Some((over.as_str(), None)),
        };
        // Beside the unit in hand, whose name and ground stand in the corner.
        let px = match active.is_some() && self.moving && rules.is_some() {
            true => x + 190.,
            false => x + 10.,
        };
        if let Some((line, sub)) = prompt {
            draws.push(text(
                px,
                y + h - 42.,
                line,
                style::TYPE_SMALL,
                if line == "End of Turn" {
                    style::GOLD
                } else {
                    style::TEXT_BRIGHT
                },
            ));
            if let Some(sub) = sub {
                draws.push(text(
                    px,
                    y + h - 26.,
                    sub,
                    style::TYPE_SMALL,
                    style::TEXT_DIM,
                ));
            }
        }
    }

    /// The keys of [`Self::stack_keys`] in the info panel.
    fn stack_keys_draw(
        &self,
        draws: &mut Vec<Draw>,
        v: &HumanView,
        (x, y, w, h): (f64, f64, f64, f64),
    ) {
        let (top, _) = self.stack_room(h);
        let keys = match self.city_open {
            true => Vec::new(),
            false => self.stack_keys(v),
        };
        for (i, (label, kind, _)) in keys.into_iter().enumerate() {
            let kx = x + w - STACK_KEYS;
            let ky = y + top + i as f64 * 26.;
            draws.push(rect(kx, ky, STACK_KEY_W, 24., style::INSET));
            let inside = STACK_KEY_W - 2.;
            draws.push(rect(kx + 1., ky + 1., inside, 22., style::BAND_KEY));
            draws.push(rect(kx + 1., ky + 1., inside, 1., style::BAND_LIGHT));
            if let Some(kind) = kind {
                draws.push(Draw::Sprite {
                    x: kx + 2.,
                    y: ky - 1.,
                    w: 26.,
                    h: 26.,
                    sprite: format!("unit-{kind}"),
                });
            }
            draws.push(text(
                kx + if kind.is_some() { 30. } else { 8. },
                ky + 5.,
                &label,
                style::TYPE_SMALL,
                style::MENU_TEXT,
            ));
        }
    }

    /// Where the keys of a stack begin in the info panel, and how many there is room for.
    fn stack_room(&self, h: f64) -> (f64, usize) {
        let top = if h < STATUS_PANEL.3 { 5. } else { 34. };
        (top, ((h - top - 4.) / 26.).floor().max(1.) as usize)
    }

    /// The info panel of a low top bar: the same in short lines beside each other.
    fn info_compact_draw(
        &self,
        draws: &mut Vec<Draw>,
        v: &HumanView,
        mode: &str,
        (x, y, w, h): (f64, f64, f64, f64),
    ) {
        let o = &v.observation;
        let unit = self
            .active
            .and_then(|e| o.units.iter().find(|u| u.index == e.slot));
        let at = match unit.filter(|_| self.moving) {
            Some(u) => Some((u.x, u.y)),
            None => self.inspect.or(unit.map(|u| (u.x, u.y))),
        };
        let mut lines = vec![mode.to_string()];
        // What the key at the same place does.
        match v.phase {
            Phase::Human if v.decision.is_some() => {}
            Phase::Human if !self.can_still_move(v) => {
                lines[0] = "End of Turn (Press ENTER)".into()
            }
            Phase::Opponents if !self.advancing => lines[0] = "Opponents paused (ENTER)".into(),
            _ => {}
        }
        if let Some(u) = unit {
            lines.push(format!(
                "{}{}",
                auto(v, u.index),
                self.item_name(u.type_id as i8)
            ));
            let moves = tips::moves_text(u.moves_left, o.movement_parts);
            let fuel = tips::fuel_text(&v.unit_fuel, u.index);
            let hp = v.unit_health.iter().find(|s| s.0 == u.index);
            let hp = hp.map_or_else(String::new, |s| format!(" · {}/{} hp", s.1, s.2));
            lines.push(format!("Moves {moves}{fuel}{hp}"));
            let order = o.unit_orders.iter().find(|(slot, _)| *slot == u.index);
            let order = order.map_or("—", |(_, order)| order_text(*order));
            lines.push(format!("Order: {order}"));
        }
        if let Some((tx, ty)) = at {
            lines.push(format!("Loc: ({tx}, {ty})"));
            let tile = o.seen.get(paths::stored(o, tx, ty)).copied().flatten();
            lines.extend(tile.map(|t| self.ground_words(t.terrain, (tx, ty))));
        }
        compact(draws, &lines, (x, y, w - STACK_KEYS, h), 2);
        self.stack_keys_draw(draws, v, (x, y, w, h));
    }

    /// Why the game is over, in a few words.
    fn how_it_ended(&self, v: &HumanView) -> String {
        use engine::victory::Cause;
        let why = match v.ending.as_ref().map(|e| e.cause) {
            Some(Cause::Retired) => "you have retired",
            Some(Cause::Conquest) => "the world is conquered",
            Some(Cause::Defeat) => "our civilization is destroyed",
            Some(Cause::DateLimit) => "its time has run out",
            Some(Cause::Spaceship) => "our spaceship has arrived",
            Some(Cause::RivalSpaceship) => "another's spaceship has arrived",
            None => "the scenario has ended it",
        };
        format!("Game over: {why}")
    }

    /// The circular overview: the known world clipped to a disc, the view
    /// outline and the scroll arrows' ring.
    pub(super) fn overview_draw(&self, draws: &mut Vec<Draw>, v: &HumanView) {
        let (x, y, w, h) = self.overview_rect();
        style::panel_frame(draws, x, y, w, h, false);
        let (cx, cy, r) = self.overview_circle();
        // A dark disc, row by row, before the known-world cells: the original
        // overview is an opaque circle rather than a square minimap.
        let mut yy = -r;
        while yy < r {
            let half = (r * r - yy * yy).sqrt();
            draws.push(rect(cx - half, cy + yy, 2. * half, 2., style::FIELD));
            yy += 2.;
        }
        let m = (cx - r, cy - r, 2. * r, 2. * r);
        let o = &v.observation;
        let (cw, ch) = Self::minimap_cell(o, m);
        let cols = usize::from(o.w2 / 2);
        for row in 0..usize::from(o.h) {
            let row_y = m.1 + row as f64 * ch + ch / 2.;
            let dy = row_y - cy;
            if dy.abs() >= r {
                continue;
            }
            let half = (r * r - dy * dy).sqrt();
            let (left, right) = (cx - half, cx + half);
            let shift = if row % 2 == 1 { cw / 2. } else { 0. };
            let mut run: Option<(usize, &str)> = None;
            for col in 0..=cols {
                let here = (col < cols)
                    .then(|| o.seen.get(row * cols + col).copied().flatten())
                    .flatten()
                    .map(|t| {
                        let own = self.ground_color(t.terrain);
                        own.unwrap_or(terrain_color(t.terrain))
                    });
                if run.map(|(_, c)| Some(c)) != Some(here) {
                    if let Some((start, c)) = run {
                        let x0 = (m.0 + shift + start as f64 * cw).max(left);
                        let x1 = (m.0 + shift + col as f64 * cw).min(right);
                        if x1 > x0 {
                            draws.push(rect(x0, m.1 + row as f64 * ch, x1 - x0, ch, c));
                        }
                    }
                    run = here.map(|c| (col, c));
                }
            }
        }
        let dot = |x: u16, y: u16| (m.0 + f64::from(x) * cw / 2., m.1 + f64::from(y) * ch);
        let inside = |px: f64, py: f64| (px - cx).powi(2) + (py - cy).powi(2) <= (r - 1.).powi(2);
        for u in &o.units {
            let (px, py) = dot(u.x, u.y);
            if inside(px, py) {
                draws.push(rect(px, py, 2., 2., civ_color(u.owner)));
            }
        }
        for c in &o.cities {
            let (px, py) = dot(c.x, c.y);
            if inside(px, py) {
                draws.push(rect(px - 1., py - 1., 4., 4., civ_color(c.owner)));
            }
        }
        // The map view's outline, clipped to the disc.
        let z = self.zoom;
        let lx = |sx: f64| ((sx - self.pan.0) / (32. * z)).clamp(0., f64::from(o.w2));
        let ly = |sy: f64| ((sy - self.pan.1) / (16. * z)).clamp(0., f64::from(o.h));
        let map = self.map_rect();
        let (x0, y0) = (m.0 + lx(map.0) * cw / 2., m.1 + ly(map.1) * ch);
        let (x1, y1) = (
            (m.0 + lx(map.0 + map.2) * cw / 2.).min(m.0 + m.2 - 1.),
            (m.1 + ly(map.1 + map.3) * ch).min(m.1 + m.3 - 1.),
        );
        for (px, py, pw, ph) in [
            (x0, y0, x1 - x0, 1.),
            (x0, y1, x1 - x0 + 1., 1.),
            (x0, y0, 1., y1 - y0),
            (x1, y0, 1., y1 - y0),
        ] {
            if inside(px, py) {
                draws.push(rect(px, py, pw.max(1.), ph.max(1.), style::TEXT_BRIGHT));
            }
        }
        // A thin dark rim around the disc, drawn in short segments.
        for i in 0..48 {
            let a = std::f64::consts::TAU * i as f64 / 48.;
            let b = std::f64::consts::TAU * (i + 1) as f64 / 48.;
            draws.push(Draw::Line {
                x: cx + a.cos() * r,
                y: cy + a.sin() * r,
                x2: cx + b.cos() * r,
                y2: cy + b.sin() * r,
                color: style::INSET.into(),
                width: 2.,
            });
        }
        // The switch between the maps, a raised key as those of the band.
        if let Some(b) = self.map_button().filter(|_| !self.city_open) {
            draws.push(rect(b.x, b.y, b.w, b.h, style::INSET));
            draws.push(rect(
                b.x + 1.,
                b.y + 1.,
                b.w - 2.,
                b.h - 2.,
                style::BAND_KEY,
            ));
            draws.push(rect(b.x + 1., b.y + 1., b.w - 2., 1., style::BAND_LIGHT));
            draws.push(text(
                b.x + 8.,
                b.y + 4.,
                &b.label,
                style::TYPE_SMALL,
                style::MENU_TEXT,
            ));
        }
    }

    /// The optional message dock (#313): a floating panel over the map's
    /// right side, newest first, as many rows as fit.
    pub(super) fn dock_rect(&self) -> Option<(f64, f64, f64, f64)> {
        if !self.enhancements.message_dock || self.side_x().is_some() || self.list_shown() {
            return None;
        }
        let (mx, my, mw, mh) = self.map_rect();
        let h = (mh - 48.).min(300.);
        Some((mx + mw - 232., my + 24., 224., h))
    }

    pub(super) fn dock_draw(&self, draws: &mut Vec<Draw>) {
        let Some((x, y, w, h)) = self.dock_rect() else {
            return;
        };
        style::panel_frame(draws, x, y, w, h, false);
        draws.push(text(
            x + 8.,
            y + 18.,
            "Messages",
            style::TYPE_SMALL,
            style::TEXT_BRIGHT,
        ));
        let rows = ((h - 40.) / 16.).floor().max(0.) as usize;
        if self.notice_log.is_empty() {
            draws.push(text(
                x + 8.,
                y + 38.,
                "No messages yet.",
                style::TYPE_SMALL,
                style::TEXT_DIM,
            ));
            return;
        }
        for (i, (turn, line)) in self.notice_log.iter().rev().take(rows).enumerate() {
            let mut s = format!("T{turn} {line}");
            if s.chars().count() > 31 {
                s = s.chars().take(30).collect::<String>() + "…";
            }
            draws.push(text(
                x + 8.,
                y + 38. + i as f64 * 16.,
                &s,
                style::TYPE_SMALL,
                style::TEXT,
            ));
        }
    }

    /// Minimap cell size `(w, h)` for the observed map.
    fn minimap_cell(o: &engine::player::Observation, m: (f64, f64, f64, f64)) -> (f64, f64) {
        let cols = f64::from(o.w2 / 2).max(1.);
        let rows = f64::from(o.h).max(1.);
        (m.2 / (cols + 0.5), m.3 / rows)
    }

    /// A click on the minimap centres the map there; it never selects or
    /// orders anything. `false` when the point is not on the minimap.
    pub(super) fn minimap_click(&mut self, x: f64, y: f64) -> bool {
        let (cx, cy, r) = self.overview_circle();
        if self.view().is_none()
            || !self.map_surface()
            || (x - cx).powi(2) + (y - cy).powi(2) > r * r
        {
            return false;
        }
        self.overview_to(x, y);
        self.status = "Map centred from the overview.".into();
        true
    }

    /// Centres the map on what the overview shows at a place, or at the nearest it has.
    pub(super) fn overview_to(&mut self, x: f64, y: f64) {
        let Some(v) = self.view() else { return };
        let (cx, cy, r) = self.overview_circle();
        let m = (cx - r, cy - r, 2. * r, 2. * r);
        let (cw, ch) = Self::minimap_cell(&v.observation, m);
        let lx = (x.clamp(m.0, m.0 + m.2) - m.0) / (cw / 2.);
        let ly = (y.clamp(m.1, m.1 + m.3) - m.1) / ch;
        let (ax, ay) = self.anchor();
        self.pan = (ax - lx * 32. * self.zoom, ay - ly * 16. * self.zoom);
    }
}

/// Lines below each other in a low panel, as many as it has room for, in so many columns.
fn compact(
    draws: &mut Vec<Draw>,
    lines: &[String],
    (x, y, w, h): (f64, f64, f64, f64),
    columns: usize,
) {
    let rows = ((h - 8.) / 16.).floor().max(1.) as usize;
    let wide = (w - 12.) / columns as f64;
    for (i, line) in lines.iter().take(rows * columns).enumerate() {
        let (column, row) = (i / rows, i % rows);
        draws.push(text(
            x + 8. + column as f64 * wide,
            y + 5. + row as f64 * 16.,
            &ledger::cut(line, style::TYPE_SMALL, wide - 10.),
            style::TYPE_SMALL,
            if i == 0 { style::GOLD } else { style::TEXT },
        ));
    }
}

/// Rough width of a string at one type step, for right-aligned band text.
fn estimate(s: &str, size: u32) -> f64 {
    s.chars().count() as f64 * 0.52 * f64::from(size)
}

/// Population grouped as the original writes it (`10,000`).
pub(super) fn group_digits(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Characters per side-column line (the dock's 220 px measure).
const SIDE_CHARS: usize = 31;

/// Greedy word wrap to `width` characters; longer words are cut.
fn wrap(line: &str, width: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for word in line.split_whitespace() {
        let mut word: String = word.into();
        while word.chars().count() > width {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            out.push(word.chars().take(width).collect());
            word = word.chars().skip(width).collect();
        }
        let n = cur.chars().count();
        if n > 0 && n + 1 + word.chars().count() > width {
            out.push(std::mem::take(&mut cur));
        }
        if !cur.is_empty() {
            cur.push(' ');
        }
        cur.push_str(&word);
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}
