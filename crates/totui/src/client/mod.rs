//! One controller, filtered presentation and persistence for both native adapters.
mod anew;
mod asking;
mod atlas;
mod audience;
mod autosave;
pub mod bars;
mod battles;
mod brief;
pub mod browser;
mod chrome;
mod city;
mod city_panels;
mod city_reports;
mod city_rows;
mod colours;
#[cfg(feature = "desktop")]
pub mod desktop;
#[cfg(any(feature = "desktop", test))]
mod editor;
mod emissary;
mod ending;
mod facts;
mod figures;
mod front;
mod gallery;
mod great;
mod ground;
pub mod hand;
mod isotrident;
mod join;
mod leader;
mod ledger;
mod levels;
mod maps;
mod marks;
mod minister;
mod moves;
mod music;
mod news;
mod objectives;
mod odds;
mod options;
mod overview;
mod packs;
mod panels;
mod paths;
mod result;
mod saves;
mod scenario;
mod schemes;
mod science;
mod script_box;
mod seats;
mod selection;
mod setup;
mod shapes;
mod ship;
mod sound;
#[cfg(feature = "desktop")]
mod speaker;
mod square;
pub mod start;
pub mod storage;
mod style;
mod teller;
mod tips;
mod together;
mod tutorial;
mod units;
mod valor;
mod warnings;
mod watch;
mod words;
use crate::resources::Resources;
pub use atlas::{Atlas, Sprite};
use engine::campaign::AiPolicy;
use engine::human::{
    Command, Decision, Entity, HumanSession, HumanView, Phase, ReportFamily, Request, TalksReply,
    TalksStage, OTHER_DECISION,
};
use engine::kinds::Kind;
use engine::newgame::NewGameConfig;
use engine::player::CityName;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use city_panels::CityPanel;

/// Message log rows per page and retained entries (#284).
const MESSAGE_ROWS: usize = 16;
/// Checkpoint names per Load page (#284: more than one page now scrolls).
const LOAD_ROWS: usize = 8;
const MESSAGE_LOG_CAP: usize = 500;
const NOTICE_OVERLAY_LINES: usize = 6;

pub const WIDTH: u32 = 1024;
pub const HEIGHT: u32 = 768;
/// Widest logical stage (21:9 at 768 high); wider windows letterbox (#321).
pub const MAX_WIDTH: u32 = 1792;
/// The logical stage width for a window `w`×`h` pixels: 768 high, as wide as
/// the window's aspect allows, from 1024 (4:3) up to `MAX_WIDTH`.
pub fn stage_width(w: u32, h: u32) -> u32 {
    if h == 0 {
        return WIDTH;
    }
    ((f64::from(w) * f64::from(HEIGHT) / f64::from(h)).floor() as u32).clamp(WIDTH, MAX_WIDTH)
}
// Presentation labels for the authored demo, kept separate from its versioned
// rules so existing demo checkpoints retain their original identity.
const DEMO_TECH_NAMES: [&str; 12] = [
    "Agriculture",
    "Masonry",
    "Metalworking",
    "Writing",
    "Pottery",
    "Navigation",
    "Commerce",
    "Mathematics",
    "Engineering",
    "Medicine",
    "Education",
    "Astronomy",
];

/// The original's zoom level (`0x61fb38`, read, not executed): `z` and `x` step by one between -7
/// and 8 (`0x4bd62f`, `0x4bd65d`), and a length of the standard size is drawn as `(8 + level) / 8` of
/// it (`0x45ea20`; a tile is 64 x 32). [`Client::zoom`] holds that factor.
const ZOOM_STEP: f64 = 0.125;
/// Max Zoom In, level 8 (`0x4bd68b`).
const ZOOM_MAX_IN: f64 = 2.;
/// Medium Zoom Out, level -3 (`0x4bd6e3`).
const ZOOM_MEDIUM_OUT: f64 = 0.625;
/// Max Zoom Out, level -7 (`0x4bd703`).
const ZOOM_MAX_OUT: f64 = 0.125;
/// Title of View > Show Hidden Terrain's box (Game.txt @HIDDENTERRAIN). While it is open the
/// original's flag `0x5d4900` (`0x4bd19b`) keeps everything but the land itself, its specials and its
/// pollution off the map (read, not executed: `0x464ebc..0x466433`, `0x466bf1`, `0x466eda`).
const HIDDEN_TERRAIN_TITLE: &str = "Hidden Terrain";

fn random_seed() -> Result<String, String> {
    let mut bytes = [0; 4];
    getrandom::fill(&mut bytes).map_err(|e| format!("Cannot generate a random seed: {e}"))?;
    Ok(u32::from_le_bytes(bytes).to_string())
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Input {
    Click {
        x: f64,
        y: f64,
    },
    DoubleClick {
        x: f64,
        y: f64,
        first_click: u64,
    },
    /// A left press that became the original's map drag (cursor mode
    /// `0x1fe`, release handler `0x40e83b`; [`map_drag_press`]), released
    /// over a logical position. In Moving Units mode with a unit selected it
    /// is a Go To to the released tile with one step at once; anywhere else,
    /// or on the unit's own tile, it is an ordinary click at the release
    /// position.
    Drag {
        x: f64,
        y: f64,
    },
    /// The right button without a drag: marks the square, brings it into the middle and tells what is there.
    RightClick {
        x: f64,
        y: f64,
    },
    /// The middle button without a drag: brings the square into the middle.
    MiddleClick {
        x: f64,
        y: f64,
    },
    Key {
        key: String,
    },
    /// One mouse-wheel notch over a logical position: positive scrolls down
    /// (later rows). Presentation-only; it never issues an order (#284).
    Wheel {
        x: f64,
        y: f64,
        delta: i32,
    },
    /// The map dragged by this much, or moved with the wheel; `held` until the last of a drag, which has it false. Never an
    /// order. Accepted at any revision, like the two below, since it asks nothing of what is on the map ([`hand`]).
    Pan {
        dx: f64,
        dy: f64,
        held: bool,
    },
    /// The map nearer (positive) or further by so many steps; what is at this place stays there.
    Zoom {
        x: f64,
        y: f64,
        by: i32,
    },
    /// A scroll bar's thumb begins here now, on the stage along the bar.
    Scroll {
        down: bool,
        to: f64,
    },
    /// The border of the top bar, or of the side bar, dragged to this place; nothing puts it where it usually is. `done`
    /// when it is let go: then it is kept.
    Border {
        side: bool,
        to: Option<f64>,
        done: bool,
    },
    /// A slider or a scroll bar of ours dragged to this part of its track, from 0 to 1.
    Slide {
        track: teller::Track,
        part: f64,
    },
    /// The left edge of the plan of the day, in the same way.
    ListEdge {
        to: Option<f64>,
        done: bool,
    },
    /// The line below the small map dragged to this height, as [`Input::Border`].
    Divide {
        to: Option<f64>,
        done: bool,
    },
    /// The map over the place of the overview to which a drag there has come.
    Overview {
        x: f64,
        y: f64,
    },
    Edit {
        field: String,
        value: String,
    },
    Focus {
        focused: bool,
    },
    /// The adapter's display (#321): the logical stage width that fits the
    /// window at 768 high, and whether it is full screen. Presentation-only
    /// and accepted at any revision, since a window can resize at any time.
    Display {
        width: u32,
        fullscreen: bool,
        /// How high the stage is on the screen, in the system's own pixels (not a dense display's finer ones): a larger
        /// window shows more land, not the same land larger. 0, or nothing: 768.
        #[serde(default)]
        tall: f64,
    },
    /// How many device pixels the stage's height has, for pictures that fall on whole ones.
    /// Presentation-only and accepted at any revision, like the display.
    Pixels {
        height: u32,
    },
    /// The piece of music with this number has come to its end, or could not be played. Presentation-only and accepted at any
    /// revision, like the display.
    MusicOver {
        serial: u64,
        failed: bool,
    },
    Tick,
}
#[derive(Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Draw {
    Tile {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        sprite: String,
    },
    Rect {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        color: String,
    },
    Text {
        x: f64,
        y: f64,
        text: String,
        color: String,
        size: u32,
    },
    /// One line of several colours, each part after the one before it. A client draws the line
    /// narrower where its face is wider than `w`.
    Words {
        x: f64,
        y: f64,
        w: f64,
        size: u32,
        /// A dark edge around the letters, for any ground.
        edge: bool,
        parts: Vec<Part>,
    },
    Sprite {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        sprite: String,
    },
    /// A part of a picture, its left, top, width and height in pixels, drawn hard and on whole device pixels.
    Piece {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        sprite: String,
        from: [u32; 4],
    },
    /// A rectangle on whole device pixels.
    Dot {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        color: String,
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        blink: bool,
    },
    UnitSprite {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        sprite: String,
        unit: usize,
        own: bool,
        selected: bool,
        moves_left: u32,
        blink: bool,
    },
    Cursor {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        color: String,
        blink: bool,
    },
    /// From here to [`Draw::MapEnd`] stands what moves with the map, in its window: nothing of it is seen beyond.
    Map {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
    },
    MapEnd,
    Line {
        x: f64,
        y: f64,
        x2: f64,
        y2: f64,
        color: String,
        width: f64,
    },
}
/// Words of one colour in a line of several ([`Draw::Words`]).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Part {
    pub text: String,
    pub color: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub bold: bool,
}
impl Part {
    pub fn new(text: impl Into<String>, color: &str) -> Self {
        Self {
            text: text.into(),
            color: color.into(),
            bold: false,
        }
    }
    #[must_use]
    pub fn bold(self) -> Self {
        Self { bold: true, ..self }
    }
}
#[derive(Clone, Serialize)]
pub struct Entry {
    pub id: String,
    pub value: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    /// What stands in it is a proposal: the first letter typed takes its place.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub all: bool,
}
#[derive(Serialize)]
pub struct Frame {
    /// The colours of the page around the picture, where the scheme is not the dark one.
    #[serde(skip_serializing_if = "Option::is_none")]
    page: Option<BTreeMap<&'static str, &'static str>>,
    pub revision: u64,
    pub phase: String,
    pub advancing: bool,
    pub city_click: Option<u64>,
    /// Current game turn from the loaded observation; `None` before a game.
    pub turn: Option<i16>,
    pub draws: Vec<Draw>,
    pub entry: Option<Entry>,
    pub status: String,
    pub assets: String,
    /// Logical width the draws use (#321); the height is always 768.
    pub width: f64,
    /// The player asked for full screen (View menu or Alt+Enter); adapters
    /// apply it and report back through `Input::Display`.
    pub fullscreen: bool,
    /// The game plays itself: a key or click pressed during a tick is sent after it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub watching: bool,
    /// A program that sits beside the person has something to do: ticks are to be sent, and a key or click pressed during one
    /// goes after it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub ticks: bool,
    /// It plays without asking: any click stops it, wherever.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub plays_on: bool,
    /// Letters go into a search, whatever of the screen is painted yet: none may be lost.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub typing: bool,
    /// Only the map is shown: the page's own labels go too.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub film: bool,
    /// The bars around the map are away: the page's label of the version has no room.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub alone: bool,
    /// Milliseconds until a watched game's next picture is due; a tick before does nothing.
    #[serde(skip_serializing_if = "is_zero")]
    pub wait: u32,
    /// A battle or a step that the adapter plays by itself, and how much of it is over.
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "shared")]
    pub play: Option<Arc<battles::Play>>,
    #[serde(skip_serializing_if = "is_zero")]
    pub gone: u32,
    /// Map tooltips (#284), when enabled: each client shows a tip's draws
    /// after the pointer rests inside its hit area. Built from the filtered
    /// view only; showing one never sends input.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tips: Vec<Tip>,
    /// The same without a rest: what the pointer is over brightens at once.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub lit: Vec<Tip>,
    /// Path preview (#284): the route steps tips point into. A tip with a
    /// `route` also shows each step from there back along `parent`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub route: Vec<RouteStep>,
    /// The last sounds (#322): an adapter plays those above the last number it has heard.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sounds: Vec<sound::SoundCue>,
    /// One that goes on and on, from `after` its first appearance until it is here no more.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drums: Option<sound::SoundCue>,
    /// How loud, 0 (off) to 10.
    pub volume: u8,
    /// The piece of music that plays, and how loud.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub music: Option<music::Piece>,
    pub music_volume: u8,
    /// Where the map can be dragged, while it is there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hand: Option<hand::Hand>,
}
fn shared<S: serde::Serializer>(
    play: &Option<Arc<battles::Play>>,
    to: S,
) -> Result<S::Ok, S::Error> {
    play.as_deref().serialize(to)
}
fn is_zero(wait: &u32) -> bool {
    *wait == 0
}
/// One step of a previewed route: its marker draws (empty off the map or at
/// the unit itself) and the step before it.
#[derive(Clone, Serialize)]
pub struct RouteStep {
    pub parent: Option<usize>,
    pub draws: Vec<Draw>,
}
/// One hover area: a diamond centred on `(x, y)` with half-extents `(hw, hh)`
/// when `diamond`, else the rectangle `x, y, hw*2, hh*2` from its corner.
#[derive(Clone, Serialize)]
pub struct Tip {
    pub x: f64,
    pub y: f64,
    pub hw: f64,
    pub hh: f64,
    pub diamond: bool,
    /// It goes after [`TIP_STAYS_MS`], for the pointer may rest there while one looks at what it covers.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub brief: bool,
    pub draws: Vec<Draw>,
    /// Path preview: the last route step before this tip's tile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub route: Option<usize>,
}
impl Tip {
    pub fn contains(&self, px: f64, py: f64) -> bool {
        if self.diamond {
            (px - self.x).abs() / self.hw + (py - self.y).abs() / self.hh <= 1.
        } else {
            (self.x..self.x + 2. * self.hw).contains(&px)
                && (self.y..self.y + 2. * self.hh).contains(&py)
        }
    }
}
/// The first tip under the pointer; earlier tips (unit and city sprites)
/// take precedence over the tile diamonds behind them.
pub fn tip_at(tips: &[Tip], x: f64, y: f64) -> Option<&Tip> {
    tips.iter().find(|t| t.contains(x, y))
}
/// What the capture confirmation says a capture can do: `engine::capture`'s occupation with the
/// dispatcher's first part (`engine::capital`: a new Palace, a computer victim's civil war), the
/// conqueror's advance (`engine::conquest_tech`) and the campaign's new tribe.
const CAPTURE_EFFECTS: [&str; 4] = [
    "Capture covers ownership, treasury, population and buildings.",
    "You may also take an advance that the enemy knows.",
    "A fallen capital may move, or split a computer civilization.",
    "A new tribe may replace a destroyed computer civilization.",
];
/// What a shown tip adds to the frame: its route's step markers, then its
/// own draws on top. Bounded by the route length, so a bad parent cannot loop.
pub fn tip_draws(route: &[RouteStep], tip: &Tip) -> Vec<Draw> {
    let mut draws = Vec::new();
    let mut at = tip.route;
    for _ in 0..route.len() {
        let Some(step) = at.and_then(|i| route.get(i)) else {
            break;
        };
        draws.extend(step.draws.iter().cloned());
        at = step.parent;
    }
    draws.extend(tip.draws.iter().cloned());
    draws
}
/// How long the pointer must rest before a tip shows, in both clients.
pub const TIP_DELAY_MS: u128 = 450;
/// So long a brief one stays; `play.js` has the same.
pub const TIP_STAYS_MS: u128 = 4000;
mod pedia;
mod production;
mod reading;
mod reports;
mod routes;
/// One opt-in enhancement toggle on the settings screen (#284).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Enhancement {
    NoticeOverlay,
    ConfirmMoves,
    MapTooltips,
    PathPreview,
    GoalEstimates,
    OrderStrip,
    MessageDock,
}
#[derive(Clone)]
enum Modal {
    /// The map of the whole known world, large over the main one.
    Chart,
    /// The right button's: the square and all units on it that are seen.
    Square {
        at: (u16, u16),
    },
    /// The maps the unit has a way to, and whether it is open.
    Crossing {
        unit: Entity,
        ways: Vec<(usize, bool)>,
    },
    /// The cities on other maps that the unit can go to by its city's Transporter.
    CityTransport {
        unit: Entity,
        cities: Vec<(Entity, String)>,
    },
    /// Where the unit can build a transporter to: the choice, map and kind (`<< 4`), and its words.
    Transporter {
        unit: Entity,
        entries: Vec<(i32, String)>,
    },
    /// A part of the spaceship or its launch ([`ship`]).
    Ship(ship::ShipBox),
    ShipView(ship::ShipView),
    /// The new-game boxes ([`setup`]).
    Wizard,
    Name,
    /// The city window's Rename: a text field holding the current name.
    Rename {
        city: Entity,
    },
    /// Asks for the turn a watched game is taken to.
    GoToTurn,
    Research,
    /// `review` is the pending `Decision::Rates` id after a government change.
    Rates {
        review: Option<u64>,
        government: u8,
        cap: u8,
        /// `[tax, luxury, science]` draft and the split the dialog opened with.
        draft: [u8; 3],
        opened: [u8; 3],
        row: usize,
        quote: Option<engine::rates::RatesQuote>,
    },
    Revolution,
    Government {
        decision: u64,
    },
    Science,
    /// A plain informational dialog: `title` and its lines, closed with
    /// Enter or Esc (#292: a toolbar button that cannot act explains why).
    Notice {
        title: &'static str,
        lines: Vec<String>,
    },
    /// A record of another edition of its scenario than the one here is to be watched, by these words of the command line.
    OtherEdition {
        question: ending::Question,
        watch: Box<start::Watch>,
    },
    /// A city lost or taken and the like, with a picture ([`great`]).
    Great(great::News),
    /// An author's words, by pages.
    Reading(reading::Reading),
    /// The keyboard help overlay (#284): original keys plus our additions.
    Help,
    Contacts,
    Talks,
    /// The persistent message log (#284), newest first, paged.
    Messages,
    /// Opt-in enhancements (#284): the B-layer settings, all off by default.
    Settings,
    /// The original's Game Options (`Ctrl+O`): the two that act here.
    Options,
    CityReports,
    /// The colour schemes.
    Colours,
    Goal,
    /// Civilopedia reference text; `back` is the dialog (and research choice) to
    /// return to when it was opened from one.
    Pedia {
        section: usize,
        selected: usize,
        reading: bool,
        scroll: usize,
        back: Option<Box<pedia::PediaOrigin>>,
    },
    /// An own-civilization report; `selected` indexes the sorted rows.
    Report {
        family: ReportFamily,
        sort: usize,
        descending: bool,
        selected: usize,
    },
    Production {
        city: Entity,
    },
    Improvements {
        city: Entity,
    },
    Purchase {
        city: Entity,
        quote: engine::city_production::HurryQuote,
        revision: u64,
    },
    Sale {
        city: Entity,
        preview: engine::city_production::SalePreview,
        revision: u64,
    },
    /// The city window's unit popup (#561; Game.txt @UNITOPTIONS).
    CityUnit {
        unit: Entity,
    },
    Units {
        at: (u16, u16),
        units: Vec<Entity>,
    },
    /// The Airlift destination list (`L`; Game.txt @AIRLIFTSELECT, #564).
    Airlift {
        unit: Entity,
        offers: Vec<engine::human::AirliftOffer>,
    },
    /// Kingdom > Find City (`Shift+C`; Game.txt @FINDCITY, "Where in the
    /// heck is . . ."): the known cities by name and a "Zoom To City" accept.
    /// The tracks to pick from.
    PickMusic,
    FindCity,
    /// The Go To city list (`G`; Game.txt @GOTO, native `0x5493c7`, #623).
    GoTo {
        unit: Entity,
        list: engine::human::GotoList,
    },
    /// The Pillage menu (`Shift+P`; Game.txt @PILLAGEWHAT, native `0x548c61`,
    /// #561): what to destroy when the tile holds two or more things. `gate`
    /// is the incident check's first question for the pick.
    Pillage {
        unit: Entity,
        entries: Vec<u8>,
        gate: Option<engine::incident::Gate>,
    },
    /// The Caravan Options menu (Game.txt @CARAVANMENU, native `0x54bf25`,
    /// #566): a caravan about to step onto its own city. `items` are the
    /// native item ids (0 keep moving, 2 help build wonder).
    Caravan {
        unit: Entity,
        to: (u16, u16),
        city: Entity,
        items: Vec<u8>,
    },
    /// The Spy Options menu (Game.txt @SPYOPTIONS, native `0x4a53ab`, #566): a
    /// Diplomat or Spy about to step onto a foreign city. `items` are the native
    /// mission ids, `greyed` the ones shown but not available.
    Diplomat {
        unit: Entity,
        city: Entity,
        items: Vec<u8>,
        greyed: Vec<u8>,
    },
    /// The Spy's technology list (native `0x53b26b`, #566): the advances the city's civ knows
    /// and ours lacks; `incident` asks the INCIDENT question after the pick.
    StealList {
        unit: Entity,
        city: Entity,
        items: Vec<u8>,
        incident: bool,
    },
    /// The Spy's improvement list (native `0x4a69b4`): ids of the city's improvements, 0 the
    /// production; `incident` asks INCIDENT after the pick, `danger` the box of improvement 1 or
    /// of a pick of 8.
    SabotageList {
        unit: Entity,
        city: Entity,
        items: Vec<u8>,
        incident: bool,
        danger: bool,
    },
    /// Incite a Revolt's price menu (native `0x4a78f0`, #566): pay the price, or twice
    /// under a treaty (no incident).
    Incite {
        unit: Entity,
        city: Entity,
        price: i32,
        twice: bool,
    },
    /// A Spy about to step onto a foreign unit in the open (Game.txt @SABOTAGEOPTIONS, native
    /// `0x4a88c9`, #883): bribe it or sabotage it.
    SpyUnit {
        unit: Entity,
        to: (u16, u16),
    },
    /// The price of a foreign unit (Game.txt @DESERT2, native `0x4a7eb3`): forget it or pay.
    Bribe {
        unit: Entity,
        to: (u16, u16),
        price: i32,
        label: String,
    },
    Confirm {
        command: Command,
        revision: u64,
        label: String,
    },
    Save,
    Load,
    NewGame,
    Quit,
    /// Experimental scenario entry (decision 0008, 2026-11-18): the file list
    /// and the preflight shown before starting.
    Scenarios,
    ScenarioStart(Box<scenario::ScenarioChoice>),
    /// Who plays whom when the setup screen's new world is watched.
    WorldSeats,
    OriginalSaves,
    OriginalSaveReport {
        path: String,
        lines: Vec<String>,
    },
    /// The retirement confirmation ([`ending`]).
    Retire(ending::Question),
    /// A change of production that costs shields ([`figures`]).
    Switch {
        city: Entity,
        question: ending::Question,
        quote: engine::city_production::ProductionChangeQuote,
    },
    /// "Continue moving unit?" (Game.txt @LONGMOVE, native `0x550cbb`, #818): the Go To of
    /// `unit` waits for the answer. It has to be given; Esc says No.
    LongMove {
        unit: Entity,
        question: ending::Question,
    },
    /// The barbarians' demand for a city (Game.txt @RANSOMCITY, native `0x50af45`, #876). It has to
    /// be answered; Esc says "Do your worst!".
    Ransom {
        decision: u64,
        question: ending::Question,
    },
    /// The advances the person may take in an exchange ([`emissary`]). One must be taken.
    Learn {
        items: Vec<u8>,
    },
    /// An emissary's question ([`emissary`], row 9). It has to be answered; Esc says no, but not where a no is a war at once.
    Emissary {
        decision: u64,
        question: ending::Question,
        yes_first: bool,
        war: bool,
    },
    /// A unit steps at a lone envoy ([`engine::expel`]): send it home (yes), attack it, or leave it (no).
    Envoy {
        unit: Entity,
        to: (u16, u16),
        question: ending::Question,
        attack: String,
    },
    /// What a script of the scenario asks ([`script_box`]).
    Script(script_box::Asked),
    /// What the person can say in an audience ([`audience`]). Esc says nothing and leaves.
    Audience(audience::AudienceBox),
    /// The ending screen ([`ending`]).
    Ending(ending::Screen),
    /// A remark for the record, or what stops a program that plays on ([`together`]).
    Together(together::Sheet),
}
/// A G list row: the city name and the native item's decoration
/// (`0x5493c7`: the Settlers' polluted-tile count and the Airport marker);
/// the wording is the client's own.
fn goto_label(name: &str, marks: engine::goto_list::CityMarks) -> String {
    let mut label = name.to_string();
    if marks.polluted > 0 {
        label.push_str(&format!(" ({} polluted)", marks.polluted));
    }
    if marks.airport {
        label.push_str(" [Airport]");
    }
    label
}
/// The Caravan Options menu's words, by the native item id (`0x54bf25`).
/// How long the left button must be held on the map before the press is the
/// map drag: the original's left-press handler `0x40deb9` arms a timer of
/// `0x190` ms whose callback `0x40de0d` enters drag mode `0x1fe`. The browser
/// script carries the same figure (`MAP_DRAG_HOLD_MS` in `play.js`).
pub const MAP_DRAG_HOLD_MS: u64 = 400;

/// Whether a left press released after `held_ms` is the map drag. `0x40deb9`
/// enters it at once with Shift down (`GetKeyState(0x10)`), otherwise when the
/// 400 ms timer fires before the release (`0x40dffc` cancels it); never for
/// the second press of a double click (`0x40e10c`). Both clients decide on
/// the release, where the original's click handler `0x40e3b6` runs.
pub fn map_drag_press(shift: bool, held_ms: u64, clicks: u8) -> bool {
    clicks <= 1 && (shift || held_ms >= MAP_DRAG_HOLD_MS)
}

/// The question before a unit is disbanded; `others` go down with a ship at sea.
fn disband_question(name: &str, others: usize) -> String {
    let lost = match others {
        0 => String::new(),
        1 => " The other unit on its square goes down with it.".into(),
        n => format!(" The {n} other units on its square go down with it."),
    };
    format!("Really disband {name}?{lost}")
}

fn caravan_label(item: u8) -> &'static str {
    match item {
        engine::caravan::HELP_WONDER => "Help build wonder",
        engine::caravan::ESTABLISH_ROUTE => "Establish trade route",
        _ => "Keep moving",
    }
}
/// The Spy Options menu's words (Game.txt @SPYOPTIONS), by mission id.
fn diplomat_label(mission: u8) -> &'static str {
    match mission {
        engine::diplomat::ESTABLISH_EMBASSY => "Establish Embassy",
        engine::diplomat::INVESTIGATE_CITY => "Investigate City",
        engine::diplomat::STEAL_TECHNOLOGY => "Steal Technology",
        engine::diplomat::INDUSTRIAL_SABOTAGE => "Industrial Sabotage",
        engine::diplomat::POISON_WATER => "Poison Water Supply",
        engine::diplomat::PLANT_NUCLEAR => "Plant Nuclear Device",
        _ => "Incite a Revolt",
    }
}
/// Why Incite a Revolt shows no price menu.
fn incite_refusal(why: engine::incite::Refusal) -> String {
    use engine::incite::Refusal;
    match why {
        Refusal::Democracy => "A Democracy cannot be incited to revolt.".into(),
        Refusal::TooClose => "The city is too close to its capital to be incited.".into(),
        Refusal::Poor { price } => {
            format!("Inciting this city costs {price} gold. We cannot pay that.")
        }
    }
}
/// The Pillage menu's words (Game.txt @PILLAGEMENU), by menu id.
fn pillage_label(entry: u8) -> &'static str {
    match entry {
        engine::pillage::FARMLAND => "Farmland",
        engine::pillage::IRRIGATION => "Irrigation",
        engine::pillage::MINE => "Mine",
        engine::pillage::AIRBASE => "Airbase",
        engine::pillage::TRANSPORTER => "Transporter",
        engine::pillage::FORTRESS => "Fortress",
        engine::pillage::RAILROAD => "Railroad",
        _ => "Road",
    }
}
#[derive(Clone)]
enum Action {
    /// Playing together with a program ([`together`]).
    Together(together::Do),
    /// The recorder in the panel that says what happens ([`teller`]).
    Recorder(teller::Key),
    /// On the first page of a scenario: begins it so.
    Begin(front::Way),
    Gallery(gallery::Go),
    /// To the place that great news speaks of.
    GreatPlace,
    /// Such boxes are not to come again.
    GreatNever,
    /// The box of a square with all its units.
    SquareAt((u16, u16)),
    /// The choice that must be made.
    Choice,
    /// A page of a scenario's start box.
    StartPage(brief::Page),
    /// Whose pictures this scenario has: 0 its author's, else a modpack of the list.
    ScenarioPictures(usize),
    Knower(usize, brief::Knower),
    /// What its author told before it began.
    AboutScenario,
    /// What its author wrote beside it for the player.
    ReadMe,
    /// The person's spaceship.
    Ship,
    ShipOf(u8),
    AskLaunch,
    /// Opens the list of tracks, or plays one.
    PickMusic(Option<i32>),
    /// In a scenario's start box: on all its maps, or on the first alone.
    AllMaps,
    /// A box to tick in a script's question, and a page of its text.
    Tick(usize),
    ScriptText(i32),
    /// Shows the next map of a game on several.
    NextMap,
    /// A key of the small map of the world, or of the large one.
    Overview(overview::Key),
    /// Asks to which map the active unit goes.
    Crossing,
    BuildTransporter,
    /// Open the new-game boxes; true adds the custom-world ones.
    /// Opens the page of a new game ([`anew`]).
    NewGameBoxes,
    /// Chooses another kind of game on it.
    Kind(Kind),
    Modpacks(packs::ShelfAct),
    /// Asks for one of its settings.
    Setting(setup::Setting),
    /// Its settings as they are for somebody who has chosen nothing yet.
    UsualSettings,
    /// Select a row of the current new-game box.
    Pick(usize),
    /// The box's "Random" button.
    /// The space race left out of the new game, or not.
    /// A line of the original's "Select Custom Features", by its place among those that are here.
    Feature(usize),
    /// The button Custom of the size box.
    OwnSize,
    OwnTitles,
    WizardRandom,
    /// Built-in opponents, or the original's AI.
    Opponents,
    QuickStart,
    /// The new game that the page shows, with the standard AI beside the person from the first turn.
    BeginBeside,
    AboutNewPartner,
    Start,
    /// Opens the experimental scenario list.
    Scenarios,
    /// Starts the preflight's scenario with a computer player in every seat.
    WatchScenario,
    /// Starts the setup screen's game the same way.
    WatchGame,
    /// A control of a watched game.
    Watch(watch::Key),
    InspectOriginalSaves,
    ScenarioPick(String),
    ScenarioCiv(usize),
    /// The rules a scenario asks ToTPP for, followed or not.
    TotppRules,
    /// The next of the levels the scenario's author made files for.
    AuthorLevel,
    /// The next level of difficulty for the scenario, and of its barbarians ([`levels`]).
    NextDifficulty,
    NextBarbarians,
    /// The page of the person's leader, and a man or a woman on it ([`leader`]).
    OpenLeader,
    LeaderSex(bool),
    /// The next of the files a new game may begin from, or have its events from, instead of the lot.
    NextStart,
    NextEvents,
    /// Opens the page that gives each civ of a watched scenario its own bot, and the choices on it.
    Seats(seats::Choice),
    Civs,
    Human,
    Difficulty,
    Size,
    Mode,
    Work,
    Found,
    /// Opens the enhancements settings.
    Settings,
    /// Flips one enhancement.
    Toggle(Enhancement),
    /// Opens Game Options.
    Options,
    /// Flips one game option.
    ToggleOption(options::GameOption),
    CityReports,
    /// The box of the colour schemes, and one of them chosen.
    Colours,
    Scheme(usize),
    /// A City Report Option by its bit ([`city_reports`]).
    ToggleReport(u8),
    Volume(i8),
    MusicVolume(i8),
    TestSound,
    /// Opens the message log.
    Messages,
    /// Hides the new-messages overlay on the map.
    DismissNotices,
    /// Opens the keyboard help overlay.
    Help,
    Contacts,
    BeginTalks(u8),
    SendEmissary(u8),
    /// Attack the envoy that could be sent home ([`Modal::Envoy`]).
    AttackEnvoy,
    /// A line of an audience ([`audience`]).
    Say(usize),
    /// What the embassy with a civ tells ([`minister`]).
    Intelligence(u8),
    ReplyToTalks(u64, TalksReply),
    Research,
    Rates,
    Revolution,
    /// Retire (`Ctrl+R`): asks first.
    Retire,
    Science,
    /// The Civilopedia at one of its seven parts.
    Pedia(usize),
    /// The page of a thing, by its category and its number in the Rules.
    PediaLink(usize, usize),
    PediaOrder,
    PediaSection(usize),
    PediaFor,
    Report(ReportFamily),
    ReportFamily(ReportFamily),
    ReportSort(usize),
    /// The other page of a report that has two.
    ReportTurn,
    GoalList,
    ClearGoal,
    RateStep(usize, i32),
    RateLock(usize),
    City,
    OpenCity,
    RenameCity(Entity),
    CloseCity,
    CityStep(i32),
    CityPanel(CityPanel),
    CityPanelPage(bool, i32),
    /// Next presentation order of the open city panel's list (#284).
    CityPanelSort(bool),
    InspectSale(Entity, u8),
    Worker(Entity, u8),
    Specialist(Entity, u8),
    Production(Entity),
    Buy(Entity),
    Improvements(Entity),
    Choose(i32),
    Accept,
    Cancel,
    End,
    Wait,
    Skip,
    /// Fortify the active unit (`F`; #561).
    Fortify,
    /// Sleep (sentry) the active unit (`S`; #561).
    Sentry,
    /// Ask to disband the active unit (`Shift+D`; #561).
    Disband,
    /// Make the active unit's city its home (`H`; #561).
    HomeCity,
    /// A unit row of the city window (#561).
    CityUnit(Entity),
    /// A Settlers/Engineers terrain job (#560): 4 fortress, 5 road,
    /// 6 irrigation, 7 mine, 8 transform, 9 pollution, 10 airbase.
    Job(u8),
    /// Automate Settler (`K`, #560).
    Automate,
    /// Pick a Go To destination for the active unit (`G`; #562).
    GoTo,
    /// Pick a Paradrop target for the active paratrooper (`P`; #564).
    Paradrop,
    /// Pillage the active land unit's tile (`Shift+P`; #561).
    Pillage,
    /// List the Airlift destinations for the active unit (`L`; #564).
    Airlift,
    /// The Go To list's "All Players" button: every known city (#623).
    GoToAll,
    /// Kingdom > Find City (`Shift+C`).
    FindCity,
    /// View > Show Hidden Terrain (`t`): the map without units and cities
    /// while the box is open.
    HiddenTerrain,
    /// Leave the Go To list to click a destination tile instead (an opt-in
    /// stand-in until the original's map drag is bound, #623).
    GoToTile,
    /// Wake the sentried cargo in the active unit's stack (`U`; #563).
    Unload,
    Center,
    /// The city on that square, from the box of the right button.
    OpenCityAt((u16, u16)),
    Zoom(f64),
    /// Standard zoom (Shift+Z). What is in the middle stays there, as with all of these.
    ZoomReset,
    /// A zoom preset: Max Zoom In (Ctrl+Z), Medium Zoom Out
    /// (Shift+X) and Max Zoom Out (Ctrl+X). The original's pixel sizes per
    /// level are not decoded; the factors are the client's (`ZOOM_*`).
    ZoomSet(f64),
    /// View > Show Map Grid (Ctrl+G): the tile outlines over the terrain.
    /// The list of events, there or not.
    Events,
    Grid,
    /// Puts the bars around the map away, or brings them back.
    Alone,
    /// Opens or closes one menu of the menu bar (#310).
    Menu(usize),
    /// Runs one menu entry: `(menu, row)`.
    MenuItem(usize, usize),
    /// Flips the science advisor's available-advances order (#315).
    ScienceSort,
    /// Asks the adapter for full screen, or back to a window (#321).
    FullScreen,
    Pan(f64, f64),
    Save,
    Load,
    NewGame,
    Quit,
    Page(i32),
    Slot(String),
    Unit(Entity),
    Activate,
    Home,
    Seed,
}
#[derive(Clone)]
struct Button {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    label: String,
    action: Action,
}
impl Button {
    fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
}
struct Loaded {
    resources: Resources,
    atlas: Atlas,
    session: HumanSession,
    identity: String,
    scenario_snapshot: Option<Vec<u8>>,
    /// For the pictures of the cities of a game that began from a file.
    city_styles: engine::city_look::CityStyles,
    civ_titles: leader::StoredTitles,
    /// The second map's look and on, in a game on several.
    others: Vec<maps::Look>,
    /// The events that had led on in the author's files when their names and pictures were taken last, and what they took
    /// the place of ([`Client::sync_files`]).
    files_shown: Option<Vec<usize>>,
    first_files: Option<FirstFiles>,
}

/// What a game began with that its author's next files have replaced on the screen.
struct FirstFiles {
    rules: tot_kit::Rules,
    sheets: Vec<(&'static str, image::RgbaImage)>,
}

impl Loaded {
    /// The Rules and pictures the game began with, to go on from them or to begin it again.
    fn show_first_files(&mut self) {
        if let Some(first) = self.first_files.take() {
            self.resources.rules = first.rules;
            for (key, sheet) in first.sheets {
                self.resources.sheets.insert(key.into(), sheet);
            }
            // Whatever is shown next is made anew.
            self.files_shown = Some(vec![usize::MAX]);
        }
    }
}

#[derive(Clone, Copy)]
struct CityClick {
    first: u64,
    city: Entity,
    x: f64,
    y: f64,
    session_revision: u64,
}
/// A line of the game's texts without its marks for the layout. The original takes one or two `^` off a
/// line's start and never draws them (static, `0x55869e..0x5586cb`): `^` gives the line a line of its own instead
/// of running it on in the paragraph (an empty one, if nothing follows), `^^` centres it as well (`0x559c3e`).
fn unmarked(line: &str) -> &str {
    let line = line.strip_prefix('^').unwrap_or(line);
    line.strip_prefix('^').unwrap_or(line)
}

/// What the person has to do before the game goes on, as the end of a sentence.
fn still_asked(decision: &Decision) -> &'static str {
    match decision {
        Decision::Research { .. } => "choose what to research first.",
        Decision::Founding { .. } => "name the new city first.",
        Decision::Government { .. } => "choose a government first.",
        Decision::Rates { .. } => "set the rates first.",
        Decision::ShipPart { .. } => "choose the part of the spaceship first.",
        Decision::Talks { .. } => "finish the conversation first.",
        _ => "answer the question first.",
    }
}

/// Lines of one event TEXT box in the notice dialog, without their layout marks ([`unmarked`]): each source line
/// word-wrapped to the dialog, at most [`EVENT_BOX_LINES`] (Macro.txt allows
/// ten lines of 255 characters; longer boxes end with an ellipsis).
fn event_box_lines(text: &str) -> Vec<String> {
    let mut lines = event_lines(text);
    if lines.len() > EVENT_BOX_LINES {
        lines.truncate(EVENT_BOX_LINES - 1);
        lines.push("…".into());
    }
    lines
}

/// The same, however long it is.
fn event_lines(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = text
        .lines()
        .flat_map(|l| {
            let w = pedia::wrap(unmarked(l), 68);
            if w.is_empty() {
                vec![String::new()]
            } else {
                w
            }
        })
        .collect();
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    lines
}
const EVENT_BOX_LINES: usize = 16;

pub struct Client {
    loaded: Option<Loaded>,
    /// The new-game boxes while they are open.
    wizard: Option<Box<setup::Wizard>>,
    /// Presentation-only message log (#284): each turn's notices, oldest
    /// first. Not part of checkpoints; a new game or a load starts it empty.
    notice_log: Vec<(i16, String)>,
    /// The list of events, in a watched game and in a person's own.
    chronicle: watch::Chronicle,
    teller: teller::Teller,
    /// How many of the session's sights and dispatches are in it.
    sight_seen: u64,
    dispatch_listed: u64,
    /// Cities and units lost in the others' moves, until the list sums them up.
    lost: (usize, usize),
    /// The turn whose notices were last appended, so each turn logs once.
    notice_turn: Option<i16>,
    /// New notices arrived since the log or overlay was last dismissed.
    notice_unread: bool,
    /// Scenario event TEXT boxes (#326) waiting to open, oldest first, and
    /// the session's `event_serial` already taken into the queue.
    event_boxes: Vec<(String, Vec<engine::scripts::ScriptPicture>)>,
    /// The unit the person has chosen last, and that of which the scripts have heard in this turn.
    clicked: Option<Entity>,
    told_unit: Option<(Entity, i16)>,
    /// The sheets that scripts have chosen for the ground of each map, as they are shown.
    ground_shown: Vec<Option<[String; 2]>>,
    /// Those with pictures, which open a box although they stand in the list of events.
    picture_boxes: Vec<(String, Vec<engine::scripts::ScriptPicture>)>,
    event_seen: u64,
    /// So much of the news of spaceships has been told; nothing of a game that has just been opened.
    ships_told: Option<usize>,
    /// A scenario has begun and its opening is not read yet.
    opening: bool,
    /// The author's last words and their turn, for the end of the game; and whether that end has been shown.
    last_words: Option<(i16, String)>,
    words_end: Option<(i16, String)>,
    end_shown: bool,
    /// The turn's news of meltdowns and warming, waiting for its one box.
    news: Vec<String>,
    /// The installation's `Pedia.txt`, read when the Civilopedia opens.
    pedia_words: facts::Words,
    /// Its lists in the order of the Rules, not of the alphabet.
    pedia_by_rules: bool,
    recruits: valor::Recruits,
    /// The turn in which a unit of the person's has had an order last ([`options`]).
    ordered_on: Option<i16>,
    tutor: tutorial::Tutor,
    /// The advances known when the game was looked at last, and those whose page is still to be shown ([`options`]).
    known_before: Option<tot_kit::KnownAdvances>,
    pages_due: std::collections::VecDeque<usize>,
    /// The other civ's move that is on the screen ([`moves`]).
    shown_move: Option<moves::Shown>,
    battles: battles::Battles,
    /// The turn of which the warnings are told.
    warned: Option<i16>,
    /// The original's question before the attack that the box asks about.
    incident_asked: Option<(Command, ending::Question)>,
    /// The civ that hears the person's emissary.
    audience_with: Option<u8>,
    /// The turn that is saved, or was there when the game was opened.
    saved_turn: Option<i16>,
    /// What the Foreign Minister said when their box opened.
    foreign: Option<engine::human::ForeignReport>,
    /// How much of the engine's news of the other civs' moves has been taken up, and what still waits for its
    /// box: the civ whose words it is, and the text.
    dispatch_seen: u64,
    dispatches: Vec<(Option<u8>, String)>,
    /// The end whose screen already opened, and the turn whose warning did ([`ending`]).
    ending_seen: Option<(i16, &'static str)>,
    warning_seen: Option<i16>,
    scenario_end: result::ScenarioEnd,
    /// How a game that plays itself is being watched.
    watch: Option<Box<watch::Watching>>,
    /// Device pixels to a pixel of the stage.
    stage_pixels: f64,
    pub closed: bool,
    advancing: bool,
    saves: PathBuf,
    home: String,
    seed: String,
    civs: u8,
    human: u8,
    difficulty: u8,
    size: usize,
    /// Who plays the other civs of the next generated game. Never remembered: every new game begins with the
    /// built-in opponents again.
    opponents: AiPolicy,
    /// So long the others play in one tick ([`moves::AT_ONCE`]).
    at_once: std::time::Duration,
    /// Whom the person has chosen last to play a scenario against; the original's AI while nobody has chosen.
    scenario_opponents: Option<AiPolicy>,
    /// Who played whom in the scenarios played last, by file ([`storage::SetupMemory::scenario_seats`]).
    scenario_seats: Vec<(String, engine::lineup::LineUp)>,
    /// Whose pictures a scenario is shown with ([`storage::SetupMemory::scenario_pictures`]).
    scenario_pictures: Vec<(String, String)>,
    /// For watching a new world, a bot for each seat instead of `opponents` for all.
    world_seats: Option<engine::lineup::LineUp>,
    revision: u64,
    receipts: BTreeMap<u64, (u64, Input)>,
    status: String,
    modal: Option<Modal>,
    entry: String,
    modal_id: u64,
    editing: String,
    focused: bool,
    focus_button: usize,
    page: usize,
    choice: Option<i32>,
    active: Option<Entity>,
    city: Option<Entity>,
    city_open: bool,
    city_tile: u8,
    pending_city_click: Option<CityClick>,
    /// Go To destination picking (#562): the unit waiting for a map click.
    goto_pick: Option<Entity>,
    /// The paratrooper waiting for its drop target (`P`; #564).
    paradrop_pick: Option<Entity>,
    city_panel: CityPanel,
    city_panel_page: usize,
    city_panel_sort: city_panels::CitySort,
    /// The same of the improvements in a column of their own ([`city`]).
    works_page: usize,
    works_sort: city_panels::CitySort,
    /// Slider locks persist for the client session only (the original keeps
    /// them in globals); they are never engine state or checkpointed.
    rate_locks: [bool; 3],
    /// The report a city workspace was opened from; Esc returns to it.
    report_return: Option<Modal>,
    /// The open report shows its other page.
    second_page: bool,
    inspect: Option<(u16, u16)>,
    moving: bool,
    /// Opt-in enhancements (#284), persisted beside the saves; all off by default.
    enhancements: storage::Enhancements,
    /// The original's Game Options, persisted beside the saves.
    options: options::GameOptions,
    hearing: sound::Hearing,
    musician: music::Musician,
    pan: (f64, f64),
    /// Stage pixels to a pixel of the standard size: the original's level ([`Client::level`]) over `land`.
    zoom: f64,
    /// How much larger the stage is drawn than 768 high, at least 1.
    land: f64,
    /// The bars around the map are away ([`bars`]).
    map_alone: bool,
    holding: hand::Holding,
    /// View > Show Map Grid (Ctrl+G); presentation only, not in checkpoints.
    grid: bool,
    /// The open menu of the menu bar (#310) and its highlighted row;
    /// presentation only.
    menu: Option<usize>,
    menu_row: Option<usize>,
    /// Logical stage width reported by the adapter (#321).
    stage_w: f64,
    /// Full screen as requested by the player (#321).
    fullscreen: bool,
    /// The science advisor lists available advances by name (#315).
    science_by_name: bool,
    /// Files listed by the experimental scenario entry.
    scenarios: Vec<String>,
    /// The scenarios of the installation, once they have been looked for ([`gallery`]).
    catalogue: std::cell::RefCell<Option<std::rc::Rc<crate::resources::gallery::Catalogue>>>,
    /// The page of the start screen, what is searched for there, and the page of the cards.
    stage: gallery::Stage,
    search: String,
    /// The first row of its cards that is to be seen, and in which order they stand.
    card_row: usize,
    card_sort: gallery::Sort,
    /// The button that had the focus when a box was opened from there.
    gallery_at: usize,
    /// The next card chosen is to be watched; and whether the open scenario was chosen by a card.
    watch_next: bool,
    from_gallery: bool,
    /// The game that was played last, and the saved games of the open list.
    last: Option<storage::LastGame>,
    save_list: Vec<storage::Saved>,
    assets: String,
    /// The map on the screen, 0 the first ([`maps`]).
    map_shown: usize,
    fallback_pack: Option<PathBuf>,
    /// What great news one has heard of ([`great`]).
    great: great::Watcher,
    /// What has been typed in an open list of cities ([`Client::type_in_list`]).
    typed: String,
    /// By which rule the installation counts objectives ([`objectives`]).
    counted: objectives::Counted,
    overview: overview::Overview,
    /// The program that plays with the person, the record of the game, and what stops the program ([`together`]).
    together: Option<Box<together::Together>>,
    keeper: Option<together::Keeper>,
    stops: together::Stops,
    /// The record is whole, and its place has yet to be said.
    record_is_saved: Option<(String, (usize, usize))>,
    /// The keys have chosen a button: then Enter is for that.
    tabbed: bool,
}
impl Client {
    pub fn new(home: String, saves: PathBuf) -> Self {
        let pack = std::env::var_os("TOTENGINE_ISOTRIDENT")
            .map(PathBuf::from)
            .or_else(|| {
                let path = std::env::current_exe().ok()?.parent()?.join("isotrident");
                path.is_dir().then_some(path)
            });
        Self::with_fallback(home, saves, pack)
    }

    /// Explicit configuration also lets tests avoid process-global environment.
    pub fn with_fallback(home: String, saves: PathBuf, fallback_pack: Option<PathBuf>) -> Self {
        let enhancements = storage::load_enhancements(&saves);
        let stops = together::Stops::load(&saves);
        let memory = storage::load_setup_memory(&saves);
        let options = options::GameOptions::load(&saves);
        let last = storage::last_game(&saves);
        let (seed, status) = match random_seed() {
            Ok(seed) => (seed, gallery::HINT.into()),
            Err(why) => (String::new(), format!("{why}. Enter a seed manually.")),
        };
        Self {
            together: None,
            keeper: None,
            stops,
            record_is_saved: None,
            tabbed: false,
            loaded: None,
            wizard: None,
            closed: false,
            advancing: false,
            notice_log: Vec::new(),
            chronicle: watch::Chronicle::default(),
            teller: teller::Teller::default(),
            sight_seen: 0,
            dispatch_listed: 0,
            lost: (0, 0),
            notice_turn: None,
            notice_unread: false,
            event_boxes: Vec::new(),
            picture_boxes: Vec::new(),
            clicked: None,
            told_unit: None,
            ground_shown: Vec::new(),
            ending_seen: None,
            warning_seen: None,
            scenario_end: result::ScenarioEnd::default(),
            watch: None,
            stage_pixels: 1.,
            news: Vec::new(),
            pedia_words: Default::default(),
            pedia_by_rules: false,
            recruits: Default::default(),
            ordered_on: None,
            tutor: Default::default(),
            known_before: None,
            pages_due: Default::default(),
            shown_move: None,
            battles: Default::default(),
            warned: None,
            incident_asked: None,
            audience_with: None,
            saved_turn: None,
            foreign: None,
            dispatch_seen: 0,
            dispatches: Vec::new(),
            event_seen: 0,
            ships_told: None,
            opening: false,
            last_words: None,
            words_end: None,
            end_shown: false,
            saves,
            options,
            hearing: Default::default(),
            musician: Default::default(),
            // An explicit home (e.g. CIVTOT_HOME) wins; otherwise the last
            // successfully started ToT directory is remembered (#266).
            home: if home.is_empty() {
                memory.as_ref().map(|m| m.home.clone()).unwrap_or_default()
            } else {
                home
            },
            seed,
            civs: memory.as_ref().map_or(5, |m| m.civs),
            human: memory.as_ref().map_or(1, |m| m.human),
            difficulty: memory.as_ref().map_or(2, |m| m.difficulty),
            size: memory.as_ref().map_or(0, |m| m.size),
            opponents: setup::USUAL_OPPONENTS,
            scenario_pictures: (memory.as_ref()).map_or_else(Vec::new, |m| {
                let kept = m.scenario_pictures.iter().cloned();
                kept.take(storage::MOST_SEATS).collect()
            }),
            scenario_seats: (memory.as_ref())
                .map_or_else(Vec::new, |m| storage::seats_of(&m.scenario_seats)),
            // The tests count ticks, whatever the speed of the machine.
            at_once: match cfg!(test) {
                true => std::time::Duration::MAX,
                false => moves::AT_ONCE,
            },
            scenario_opponents: memory
                .as_ref()
                .and_then(|m| storage::opponents(m.scenario_opponents.as_deref()?)),
            world_seats: None,
            revision: 0,
            receipts: BTreeMap::new(),
            status,
            modal: None,
            entry: String::new(),
            modal_id: 0,
            editing: String::new(),
            focused: true,
            focus_button: 0,
            page: 0,
            choice: None,
            active: None,
            city: None,
            city_open: false,
            city_tile: 20,
            pending_city_click: None,
            goto_pick: None,
            paradrop_pick: None,
            city_panel: CityPanel::Info,
            city_panel_page: 0,
            city_panel_sort: city_panels::CitySort::Listed,
            works_page: 0,
            works_sort: city_panels::CitySort::Listed,
            rate_locks: [false; 3],
            report_return: None,
            second_page: false,
            inspect: None,
            moving: false,
            enhancements,
            pan: (0., 0.),
            zoom: 1.,
            land: 1.,
            map_alone: false,
            holding: Default::default(),
            grid: false,
            menu: None,
            menu_row: None,
            stage_w: f64::from(WIDTH),
            fullscreen: false,
            science_by_name: false,
            scenarios: Vec::new(),
            catalogue: Default::default(),
            stage: Default::default(),
            search: String::new(),
            card_row: 0,
            card_sort: (memory.as_ref())
                .and_then(|m| gallery::Sort::named(m.scenario_sort.as_deref()?))
                .unwrap_or_default(),
            gallery_at: 0,
            watch_next: false,
            from_gallery: false,
            last,
            save_list: Vec::new(),
            assets: "none".into(),
            map_shown: 0,
            fallback_pack,
            great: Default::default(),
            typed: String::new(),
            counted: Default::default(),
            overview: Default::default(),
        }
    }
    /// The files of a new game of this kind.
    fn load_kind(&self, kind: Kind) -> Result<(Resources, Atlas), String> {
        if kind == Kind::Original {
            return self.load_resources();
        }
        let resources = Resources::load_kind(Path::new(self.home.trim()), kind)?;
        let atlas = Atlas::load(&resources)?;
        Ok((resources, atlas))
    }
    fn load_resources(&self) -> Result<(Resources, Atlas), String> {
        if !self.home.trim().is_empty() {
            match Resources::load(Path::new(&self.home), "Original")
                .and_then(|r| Atlas::load(&r).map(|a| (r, a)))
            {
                Ok(loaded) => return Ok(loaded),
                Err(original_error) => {
                    // An explicitly entered install must supply its own rules.
                    // Never replace a typo/corrupt install with different balance.
                    let root = Path::new(&self.home)
                        .canonicalize()
                        .map_err(|_| original_error.clone())?;
                    let path = if root.is_file() {
                        root.clone()
                    } else {
                        crate::resources::client_rules_path(&root)?.ok_or(original_error.clone())?
                    };
                    let pack = self.fallback_pack.as_ref().ok_or(original_error)?;
                    let r = Resources::load_isotrident(pack, Some(&path))?;
                    let a = Atlas::load(&r)?;
                    return Ok((r, a));
                }
            }
        }
        let pack = self.fallback_pack.as_ref().ok_or("Isotrident artwork pack missing; install it beside the client or set TOTENGINE_ISOTRIDENT")?;
        let r = Resources::load_isotrident(pack, None)?;
        let a = Atlas::load(&r)?;
        Ok((r, a))
    }
    /// The world of the setup screen.
    fn setup_config(&self, seed: u32) -> NewGameConfig {
        NewGameConfig {
            world: engine::worldgen::WorldConfig {
                width: [80, 40, 32][self.size],
                height: [50, 30, 24][self.size],
                seed,
                ..Default::default()
            },
            gameplay_seed: seed,
            civilizations: self.civs,
            difficulty: self.difficulty,
            options: Default::default(),
        }
    }
    /// Enter the game just generated.
    fn begin(
        &mut self,
        session: HumanSession,
        resources: Resources,
        atlas: Atlas,
    ) -> Result<(), String> {
        let identity = resources.identity();
        let others = maps::others(&resources)?;
        self.map_shown = 0;
        self.leave_the_record();
        self.reset_notices();
        self.loaded = Some(Loaded {
            resources,
            atlas,
            session,
            identity,
            scenario_snapshot: None,
            files_shown: None,
            first_files: None,
            city_styles: Default::default(),
            civ_titles: Default::default(),
            others,
        });
        self.assets = storage::nonce()?;
        // Chosen for one game.
        self.opponents = setup::USUAL_OPPONENTS;
        self.advancing = self.view().is_some_and(|v| v.phase == Phase::Opponents);
        self.city_panel = CityPanel::Info;
        self.first_city_pages();
        self.editing.clear();
        self.refresh();
        self.schedule_unit(None, true);
        self.center();
        self.required();
        self.status = format!(
            "Generated game ready. Seed: {}. Required choices are never selected for you.",
            self.seed
        );
        let played_by = self.loaded.as_ref().map(|l| l.session.policy());
        if let Some(other) = played_by.filter(|p| *p != setup::USUAL_OPPONENTS) {
            self.status += &format!(" Opponents: {}.", watch::bot_name(other));
        }
        Ok(())
    }
    /// Remember this setup for the next launch (#266); best-effort. Without new choices the
    /// remembered ones stay.
    fn remember_setup(&self, new_game: Option<storage::NewGameMemory>) {
        let new_game =
            new_game.or_else(|| storage::load_setup_memory(&self.saves).and_then(|m| m.new_game));
        let _ = storage::save_setup_memory(
            &self.saves,
            &storage::SetupMemory {
                format: "totengine-setup 1".into(),
                home: self.home.clone(),
                civs: self.civs,
                human: self.human,
                difficulty: self.difficulty,
                size: self.size,
                scenario_opponents: self.scenario_opponents.map(|p| p.id().into()),
                scenario_sort: self.card_sort.name().map(str::to_string),
                scenario_pictures: self.scenario_pictures.clone(),
                scenario_seats: (self.scenario_seats.iter())
                    .map(|(path, seats)| (path.clone(), seats.to_string()))
                    .collect(),
                new_game,
            },
        );
    }
    pub fn checkpoint(&self) -> Option<String> {
        self.loaded
            .as_ref()
            .map(|l| l.session.checkpoint(&l.identity))
    }
    fn open(&mut self, modal: Modal) {
        if matches!(modal, Modal::Ending(_)) && !self.watching() {
            self.play_the_end();
        }
        self.modal = Some(modal);
        self.modal_id += 1;
        self.page = 0;
        self.choice = None;
        self.typed.clear();
        self.entry.clear();
        self.focus_button = if matches!(self.modal, Some(Modal::Name)) {
            1
        } else if self.page_open().is_some() {
            // Enter opens the row unless Tab has moved on to something else.
            self.buttons().len().saturating_sub(2)
        } else {
            0
        };
    }
    fn required(&mut self) {
        // The program is asked, and its answer is a proposal like its orders.
        if self.program_answers() {
            return;
        }
        match self.view().and_then(|v| v.decision) {
            Some(Decision::Audience {
                id,
                civ,
                key,
                gold,
                choices,
                ..
            }) => self.open_audience(id, civ, (key, gold), &choices),
            Some(Decision::Talks { .. }) => self.open(Modal::Talks),
            Some(Decision::Founding { .. }) => {
                self.open(Modal::Name);
                // The original's proposal; nothing in a game that numbers its cities.
                self.entry = (self.loaded.as_ref())
                    .and_then(|l| l.session.proposed_city_name())
                    .unwrap_or_default();
            }
            Some(Decision::Research {
                available, default, ..
            }) => {
                self.open(Modal::Research);
                // A goal-steered suggestion is pre-selected, never accepted for you.
                if let Some(d) = default {
                    self.choice = Some(d as i32);
                    self.page = available.iter().position(|&a| a == d).unwrap_or(0) / 12;
                }
            }
            Some(Decision::Government { id, .. }) => self.open(Modal::Government { decision: id }),
            Some(Decision::Rates { .. }) => {
                if let Err(why) = self.open_rates() {
                    self.status = why;
                }
            }
            Some(Decision::ShipPart { id, open }) => self.open_ship_part(id, &open),
            Some(Decision::Ransom { id, city, gold }) => self.open_ransom(id, city, gold),
            Some(Decision::Emissary {
                id,
                civ,
                key,
                gold,
                about,
            }) => self.open_emissary(id, civ, key, gold, about),
            Some(Decision::Script { id, question }) => {
                let serial = self.view().map_or(0, |v| v.event_serial);
                if self.event_boxes.is_empty()
                    && self.picture_boxes.is_empty()
                    && serial == self.event_seen
                {
                    self.open_script_box(Some(id), question);
                }
            }
            None => self.open_long_move(),
        }
    }
    fn center(&mut self) {
        if let Some(v) = self.whole_view() {
            let spot = self
                .active
                .and_then(|a| {
                    v.observation
                        .units
                        .iter()
                        .find(|u| u.index == a.slot)
                        .map(|u| (u.x, u.y))
                })
                .or_else(|| {
                    v.observation
                        .cities
                        .iter()
                        .find(|c| c.owner == v.observation.civ)
                        .map(|c| (c.x, c.y))
                });
            if let Some(at) = spot {
                let (x, y) = self.show_map_of(at);
                self.center_on(x, y);
            }
        }
    }
    /// Pan so that tile (x, y) sits at the view's anchor.
    fn center_on(&mut self, x: u16, y: u16) {
        let (ax, ay) = self.anchor();
        self.pan = (
            ax - f64::from(x) * 32. * self.zoom,
            ay - f64::from(y) * 16. * self.zoom,
        );
        self.snap_pan();
    }
    /// The new-messages overlay (#284) shows on the map until dismissed.
    fn notice_overlay(&self) -> bool {
        self.enhancements.notice_overlay
            && self.side_x().is_none()
            && !self.list_shown()
            && self.notice_unread
            && self.modal.is_none()
            && !self.city_open
            && self.loaded.is_some()
    }
    /// Flips one opt-in enhancement and persists it (best effort).
    fn toggle_enhancement(&mut self, e: Enhancement) {
        let (flag, name) = match e {
            Enhancement::NoticeOverlay => (
                &mut self.enhancements.notice_overlay,
                "New-messages overlay",
            ),
            Enhancement::ConfirmMoves => {
                (&mut self.enhancements.confirm_moves, "Confirm every move")
            }
            Enhancement::MapTooltips => (&mut self.enhancements.map_tooltips, "Map tooltips"),
            Enhancement::PathPreview => (&mut self.enhancements.hide_path, "Path preview"),
            Enhancement::GoalEstimates => (&mut self.enhancements.goal_estimates, "Goal estimates"),
            Enhancement::OrderStrip => (&mut self.enhancements.order_strip, "Order strip"),
            Enhancement::MessageDock => (&mut self.enhancements.message_dock, "Message dock"),
        };
        *flag = !*flag;
        // This one is on from the start, so what is kept is that it is off.
        let on = *flag != matches!(e, Enhancement::PathPreview);
        let state = if on { "on" } else { "off" };
        self.status = match storage::save_enhancements(&self.saves, &self.enhancements) {
            Ok(()) => format!("{name}: {state}."),
            Err(why) => format!("{name}: {state} for this session (not saved: {why})."),
        };
    }
    /// The overlay's latest-turn lines and its frame `(x, y, w, h)`.
    fn notice_overlay_rect(&self) -> (Vec<&str>, (f64, f64, f64, f64)) {
        let turn = self.notice_turn;
        let lines: Vec<&str> = self
            .notice_log
            .iter()
            .filter(|(t, _)| Some(*t) == turn)
            .map(|(_, s)| s.as_str())
            .take(NOTICE_OVERLAY_LINES)
            .collect();
        let h = 44. + lines.len() as f64 * 20. + 40.;
        (lines, (24., 112., 400., h))
    }
    fn reset_notices(&mut self) {
        (self.ordered_on, self.shown_move, self.warned) = (None, None, None);
        self.end_the_play();
        self.tutor = Default::default();
        self.known_before = None;
        self.pages_due.clear();
        self.notice_log.clear();
        self.chronicle = watch::Chronicle::default();
        self.teller = teller::Teller::default();
        self.recruits.clear();
        self.saved_turn = None;
        (self.sight_seen, self.dispatch_listed, self.lost) = (0, 0, (0, 0));
        self.notice_turn = None;
        self.notice_unread = false;
        self.event_boxes.clear();
        self.picture_boxes.clear();
        (self.clicked, self.told_unit) = (None, None);
        self.ground_shown.clear();
        self.event_seen = 0;
        self.ships_told = None;
        self.opening = false;
        (self.last_words, self.words_end) = (None, None);
        self.end_shown = false;
        self.hearing.forget();
        self.musician.forget();
        self.news.clear();
        self.great = Default::default();
        self.dispatch_seen = 0;
        self.dispatches.clear();
        self.ending_seen = None;
        self.warning_seen = None;
        self.scenario_end = result::ScenarioEnd::default();
        self.watch = None;
    }
    /// Queues new scenario event TEXT boxes (#326) and opens the oldest as a
    /// pop-up once the human's turn has no other dialog or city window open
    /// (required choices come first). Each box is also kept in the log.
    fn sync_event_boxes(&mut self, v: &HumanView) {
        if v.event_serial > self.event_seen {
            let new = usize::try_from(v.event_serial - self.event_seen)
                .unwrap_or(usize::MAX)
                .min(v.event_texts.len());
            let turn = v.observation.turn;
            let session = self.loaded.as_ref().map(|l| &l.session);
            let last = v.event_texts.len();
            for (i, t) in v.event_texts.iter().enumerate().skip(last - new) {
                let serial = v.event_serial - (last - 1 - i) as u64;
                let pictures = session.map(|s| s.pictures_of_event(serial).to_vec());
                let first = (t.lines().map(|l| unmarked(l.trim()).trim())).find(|l| !l.is_empty());
                self.notice_log.push((
                    turn,
                    format!("Event: {}", first.unwrap_or("(empty message)")),
                ));
                // The engine's own words for the end stand on its screen ([`result`]).
                if t.starts_with(engine::events::ENDGAME_SAID) {
                    // Other events of the turn may still speak; the words before this are those of the end.
                    self.words_end = self.words_end.take().or(self.last_words.clone());
                    continue;
                }
                if !t.starts_with("Video not played") {
                    self.last_words = Some((turn, t.clone()));
                }
                self.event_boxes
                    .push((t.clone(), pictures.unwrap_or_default()));
            }
            let excess = self.notice_log.len().saturating_sub(MESSAGE_LOG_CAP);
            self.notice_log.drain(..excess);
            self.event_seen = v.event_serial;
        }
        if self.watching() {
            for (words, _) in std::mem::take(&mut self.event_boxes) {
                self.tell_event(&words);
            }
            return;
        }
        if self.own_list() {
            for (words, pictures) in std::mem::take(&mut self.event_boxes) {
                self.list_event(v, &words);
                if !pictures.is_empty() {
                    self.picture_boxes.push((words, pictures));
                }
            }
        }
        if self.modal.is_some()
            || self.city_open
            || !matches!(v.phase, Phase::Human | Phase::GameOver)
        {
            return;
        }
        while !self.picture_boxes.is_empty() {
            let (text, pictures) = self.picture_boxes.remove(0);
            if self.open_told_box(&text, pictures) {
                return;
            }
        }
        if self.event_boxes.is_empty() {
            // What a script told before it asks has been said now.
            if matches!(v.decision, Some(Decision::Script { .. })) {
                self.required();
            }
            return;
        }
        let (text, pictures) = self.event_boxes.remove(0);
        if self.open_told_box(&text, pictures) {
            return;
        }
        self.open(Modal::Notice {
            title: "Scenario event",
            lines: event_box_lines(&text),
        });
    }
    /// Appends the current turn's notices to the log once (#284).
    fn sync_notices(&mut self) {
        let Some(v) = self.whole_view() else {
            self.reset_notices();
            return;
        };
        let v = self.wanted_reports(v);
        let turn = v.observation.turn;
        let new = !v.notices.is_empty() && self.notice_turn != Some(turn);
        let lines = if new {
            self.pollution_news(&v)
        } else {
            Vec::new()
        };
        // A watched game's round is told before its end is.
        if !self.watching() || self.watch.as_ref().is_some_and(|w| w.told()) {
            self.sync_ending(&v);
        }
        self.hear_dispatches(&v);
        self.list_the_others_moves(&v);
        if !self.watching() {
            self.tell_of_valor(&v);
        }
        if self.own_list() {
            // It tells them all; what asks for something is a decision and keeps its box.
            self.dispatches.clear();
            self.news.clear();
        }
        self.open_dispatches(&v);
        self.hear_of_ships(&v);
        self.open_news(&v);
        self.sync_event_boxes(&v);
        self.read_the_opening(&v);
        self.sync_event_end(&v);
        self.hear_great_news(&v);
        if !new {
            return;
        }
        self.open_golden_age(&v);
        self.notice_turn = Some(turn);
        let mut told = lines.into_iter();
        let logged = self.notice_log.len();
        for n in &v.notices {
            // Told by the city itself; an empty line keeps the notices' places.
            let line = if news::is_news(n) {
                told.next().unwrap_or_default()
            } else {
                self.notice_text(&v, n)
            };
            self.notice_log.push((turn, line));
        }
        let news: Vec<String> = (self.notice_log[logged..].iter())
            .map(|l| l.1.clone())
            .collect();
        self.list_news(&v, &news);
        self.notice_log.retain(|l| !l.1.is_empty());
        let excess = self.notice_log.len().saturating_sub(MESSAGE_LOG_CAP);
        self.notice_log.drain(..excess);
        self.notice_unread = true;
    }
    fn notice_text(&self, v: &HumanView, n: &engine::human::Notice) -> String {
        use engine::human::Notice;
        let city_name = |id: usize| {
            v.observation
                .cities
                .iter()
                .find(|c| c.index == id)
                .map_or_else(|| format!("City {id}"), |c| c.name.clone())
        };
        match n {
            Notice::Grew(id) => format!("{} grew", city_name(*id)),
            // [`Notice::City`] says which, and what is lost.
            Notice::Starved(_) | Notice::UnitDisbanded(_) | Notice::City(..) => String::new(),
            Notice::CityDestroyed(id) => format!("{} was lost", self.own_city_name(v, *id)),
            Notice::Production(id, built) => {
                use engine::production::Built;
                let item = match built {
                    Built::Unit(unit) => v
                        .observation
                        .units
                        .iter()
                        .find(|u| u.index == *unit)
                        .map(|u| self.item_name(u.type_id as i8)),
                    Built::Improvement(i) => Some(self.item_name(-(*i as i8))),
                    Built::Wonder(w) => Some(self.item_name(-((*w + 40) as i8))),
                };
                match item {
                    Some(item) => format!("{} completed {item}", city_name(*id)),
                    None => format!("{} completed production", city_name(*id)),
                }
            }
            Notice::Discovery(id) => format!("Discovered {}", self.tech_name(*id)),
            Notice::Revolution => {
                "Your government fell into anarchy; save to preserve this unsupported choice".into()
            }
            // [`Client::pollution_news`] words these.
            Notice::Pollution(_) | Notice::Meltdown(_) => String::new(),
            Notice::WarmingFeared | Notice::Warmed => String::new(),
        }
    }
    fn refresh(&mut self) {
        if let Some(v) = self.whole_view() {
            if self.active.is_none_or(|a| !v.units.contains(&a)) {
                self.active = v.units.iter().copied().find(|e| {
                    v.observation
                        .units
                        .iter()
                        .any(|u| u.index == e.slot && u.moves_left > 0)
                });
            }
            if self.city.is_none_or(|c| !v.cities.contains(&c)) {
                self.city = v.cities.first().copied();
            }
            if self.city.is_none() {
                self.city_open = false;
            }
        }
    }
    /// The Pillage command's refusals: a city tile and a tile with nothing
    /// to destroy show the original's CANTDO box; the rest is silent there
    /// and a status line here (#561).
    fn pillage_refusal(&mut self, reason: &str) -> Result<(), String> {
        match reason {
            "a city cannot be pillaged" | "nothing here can be pillaged" => {
                self.open(Modal::Notice {
                    title: "Civ Rules: Orders",
                    lines: vec!["That function cannot be performed here.".into()],
                });
                Ok(())
            }
            other => Err(other.into()),
        }
    }
    /// Pillage with the menu `choice` (0 when the tile offers fewer than
    /// two things): a city of another civ under treaty first asks the
    /// diplomatic-incident question, and the order carries the answer
    /// (#561, `engine::incident`).
    fn pillage_go(
        &mut self,
        unit: Entity,
        choice: u8,
        gate: Option<engine::incident::Gate>,
    ) -> Result<(), String> {
        if let Some(engine::incident::Gate::Ask(key)) = gate {
            let revision = self.view().ok_or("No running game")?.revision;
            let label = match key {
                "ANNOYPEACE" => {
                    "We have a peace treaty with them. Pillaging near their city \
                     would break it. Go on?"
                }
                "ANNOYVASSAL" => {
                    "They are our vassal state. Pillaging near their city would \
                     end that arrangement. Go on?"
                }
                "ANNOYCEASE" => {
                    "We have a cease-fire with them. Pillaging near their city \
                     would end it. Go on?"
                }
                _ => "Pillaging near their city would be an act of aggression. Go on?",
            };
            self.open(Modal::Confirm {
                command: Command::Pillage {
                    unit,
                    choice,
                    sure: true,
                },
                revision,
                label: label.into(),
            });
            return Ok(());
        }
        self.order(Command::Pillage {
            unit,
            choice,
            sure: false,
        })
    }
    /// A refused pillage: the ally and the senate explain themselves in a
    /// notice, as for Paradrop (#561).
    fn pillage_order_refusal(&mut self, reason: &str) {
        let (first, second) = match reason {
            "an ally's land cannot be pillaged" => (
                "That land belongs to an ally.",
                "We will not make war on an ally.",
            ),
            "the senate overrules the pillage" => (
                "The Senate overrules the pillage.",
                "It will not go to war against that civilization.",
            ),
            _ => return,
        };
        self.open(Modal::Notice {
            title: "Diplomatic incident",
            lines: vec![first.into(), second.into()],
        });
    }
    /// The Paradrop refusals Game.txt explains (@PARADROPRULES1/2), in a
    /// notice; anything else is a status line (#564).
    fn paradrop_refusal(&mut self, reason: &str) -> Result<(), String> {
        let lines = match reason {
            "a paratrooper must be unmoved to drop" => [
                "This paratrooper has already moved this turn.",
                "A paratrooper can only paradrop at the beginning",
                "of its turn.",
            ],
            "paratroopers drop from a city or airbase" => [
                "This paratrooper is not in a city or airbase square.",
                "In order to make paradrops, a paratroop unit must",
                "begin its turn on a friendly city or airbase.",
            ],
            other => return Err(other.into()),
        };
        self.open(Modal::Notice {
            title: "Civ Rules: Paradrops",
            lines: lines.iter().map(|l| (*l).into()).collect(),
        });
        Ok(())
    }
    /// Paradrop onto `to`: a city under treaty first asks the player the
    /// diplomatic-incident question (the original's @ANNOY dialogs, in our
    /// words), and the order carries the answer (#564, `engine::incident`).
    fn paradrop_to(&mut self, unit: Entity, to: (u16, u16)) -> Result<(), String> {
        let gate = self
            .loaded
            .as_ref()
            .ok_or("Start a game first")?
            .session
            .preview_incident(unit, self.there(to))?;
        if let Some(engine::incident::Gate::Ask(key)) = gate {
            let revision = self.view().ok_or("No running game")?.revision;
            let label = match key {
                "ANNOYPEACE" => {
                    "We have a peace treaty with them. Dropping on their city \
                                 would break it. Go on?"
                }
                "ANNOYVASSAL" => {
                    "They are our vassal state. Dropping on their city would \
                                  end that arrangement. Go on?"
                }
                "ANNOYCEASE" => {
                    "We have a cease-fire with them. Dropping on their city \
                                 would end it. Go on?"
                }
                _ => "Dropping on their city would be an act of aggression. Go on?",
            };
            self.open(Modal::Confirm {
                command: Command::Paradrop {
                    unit,
                    to,
                    sure: true,
                },
                revision,
                label: label.into(),
            });
            return Ok(());
        }
        self.order(Command::Paradrop {
            unit,
            to,
            sure: false,
        })
    }
    /// A refused paradrop target: Game.txt @PARADROPTARGET / @PARADROPTARGET1
    /// explain the ocean and the range, in a notice (#564).
    fn paradrop_target_refusal(&mut self, reason: &str) {
        let incident = match reason {
            "an ally's city cannot be dropped on" => Some((
                "That city belongs to an ally.",
                "We will not make war on an ally.",
            )),
            "the senate overrules the drop" => Some((
                "The Senate overrules the drop.",
                "It will not go to war against that civilization.",
            )),
            _ => None,
        };
        if let Some((first, second)) = incident {
            self.open(Modal::Notice {
                title: "Diplomatic incident",
                lines: vec![first.into(), second.into()],
            });
            return;
        }
        let first = match reason {
            "paratroopers cannot land on the ocean" => "That is an ocean square.",
            "beyond the paradrop range" => "That square is out of range.",
            _ => return,
        };
        self.open(Modal::Notice {
            title: "Civ Rules: Paradrops",
            lines: vec![
                first.into(),
                "Paradrops may only target unoccupied (or friendly-occupied)".into(),
                "land squares within range of the paradropping unit.".into(),
            ],
        });
    }
    /// Why a zone of control refused a step (#803): the original's box
    /// `@ZOC`, in the words of the player's `Game.txt` when there is one. The
    /// original opens it with its tutorial on and only plays a sound
    /// otherwise; the clients have neither and always show it.
    fn open_zone_box(&mut self) {
        let native = self.game_box("ZOC").map(|b| b.text).unwrap_or_default();
        let lines: Vec<String> = if native.is_empty() {
            [
                "A unit may not step from one square next to a rival's unit",
                "straight to another square next to one.",
                "Diplomats, Caravans, ships and aircraft may. Any unit may enter or",
                "leave a city, or join a friendly unit.",
            ]
            .map(String::from)
            .into()
        } else {
            // A `^` starts a paragraph in the original's boxes.
            native
                .iter()
                .map(|l| l.trim_start_matches('^').to_string())
                .collect()
        };
        self.open(Modal::Notice {
            title: "Civ Rules: Zones of Control",
            lines,
        });
    }
    /// Whether the Go To of `unit` just stopped, awake and short of nothing,
    /// where a rival's zone of control holds it.
    fn go_to_met_a_zone(&self, unit: Entity) -> bool {
        let (Some(loaded), Some(v)) = (self.loaded.as_ref(), self.view()) else {
            return false;
        };
        let o = &v.observation;
        let awake = o
            .unit_orders
            .iter()
            .any(|&(i, orders)| i == unit.slot && orders == engine::unit_orders::NONE);
        o.units.iter().any(|u| {
            u.index == unit.slot
                && awake
                && u.moves_left > 0
                && paths::zone_holds(&loaded.resources.rules, o, u)
        })
    }
    /// The Airlift refusals Game.txt explains (@NOAIRPORT, @NOAIRPORT2,
    /// @ALREADYAIRLIFT, @LIFTSHIP, @LIFTPLANE), in a notice (#564).
    fn airlift_refusal(
        &mut self,
        reason: &str,
        offer: Option<engine::human::AirliftOffer>,
    ) -> Result<(), String> {
        let (title, lines): (&'static str, Vec<String>) = match reason {
            "the city has no airport" => (
                "Civ Rules: Airlifts",
                vec![
                    "Units may only be airlifted between".into(),
                    "cities with airports.".into(),
                ],
            ),
            "no other city has an airport" => (
                "Civ Rules: Airlifts",
                vec![
                    "None of your other cities have airports!".into(),
                    "Units may only be airlifted between".into(),
                    "cities with airports.".into(),
                ],
            ),
            "ships cannot be airlifted" => (
                "Civ Rules: Airlifts",
                vec!["Ships cannot be airlifted, silly.".into()],
            ),
            "aircraft cannot be airlifted" => (
                "Civ Rules: Airlifts",
                vec![
                    "Air units cannot be airlifted by transport craft.  They".into(),
                    "must relocate under their own power.".into(),
                ],
            ),
            "the city has already airlifted this turn" | "airlifted" => {
                let name = self.airlift_city_name(offer);
                (
                    "Civ Rules: Airlifts",
                    vec![
                        format!("The city of {name} has already conducted"),
                        "an airlift operation this turn.  Only one".into(),
                        "unit may be lifted into or out of a city in".into(),
                        "a single turn.".into(),
                    ],
                )
            }
            other => return Err(other.into()),
        };
        self.modal = None;
        self.open(Modal::Notice { title, lines });
        Ok(())
    }
    /// The destination's name when `offer` names one, else the active
    /// unit's own city (the source of a refused lift).
    fn airlift_city_name(&self, offer: Option<engine::human::AirliftOffer>) -> String {
        let Some(v) = self.whole_view() else {
            return String::new();
        };
        let at = match offer {
            Some(o) => v.observation.cities.iter().find(|c| c.index == o.city.slot),
            None => self.active.and_then(|a| {
                let u = v.observation.units.iter().find(|u| u.index == a.slot)?;
                v.observation
                    .cities
                    .iter()
                    .find(|c| (c.x, c.y) == (u.x, u.y))
            }),
        };
        at.map(|c| c.name.clone()).unwrap_or_default()
    }
    /// An order whose place, if it names one, lies on the map shown.
    fn order(&mut self, command: Command) -> Result<(), String> {
        self.order_whole(command.on_map(self.map_shown))
    }

    /// An order whose place has its map in it.
    fn order_whole(&mut self, command: Command) -> Result<(), String> {
        // The source city's name for the airlift notice, before the unit moves.
        let airlift_from = if matches!(command, Command::Airlift { .. }) {
            Some(self.airlift_city_name(None))
        } else {
            None
        };
        let loaded = self.loaded.as_mut().ok_or("Start a game first")?;
        // A loaded save with automated units: they begin with the first order, as the original's turn has
        // them work when the save opens.
        let marked = loaded.session.view();
        let begins = !loaded.session.automation_works()
            && !marked.automated.is_empty()
            && marked.phase == Phase::Human
            && marked.decision.is_none()
            && !matches!(command, Command::Automate { .. });
        // This client can show the box "Continue moving unit?": before a Go To can first walk
        // here, or at the next turn's start, the game is told to ask. A game that never uses
        // Go To keeps the checkpoint it had.
        let walks = match command {
            Command::GoTo { .. } | Command::Automate { .. } => true,
            Command::EndTurn => {
                let o = loaded.session.view().observation;
                o.unit_orders
                    .iter()
                    .any(|&(_, orders)| engine::goto::is_goto(orders))
                    || !marked.automated.is_empty()
            }
            _ => begins,
        };
        let homes = matches!(command, Command::SetHomeCity { .. });
        let asks = [
            (walks && !loaded.session.asks_long_moves()).then_some(Command::AskLongMoves),
            // From then on it also goes round the units that stand on the map now.
            ((walks || homes) && !loaded.session.asks_live_units()).then_some(Command::LiveUnits),
        ];
        for ask in asks.into_iter().flatten() {
            loaded.session.submit(Request {
                civ: loaded.session.view().observation.civ,
                revision: loaded.session.view().revision,
                id: loaded.session.next_request_id()?,
                command: ask,
            })?;
        }
        if begins {
            let session = &mut loaded.session;
            for unit in marked.units {
                // One the player takes in hand now does not begin.
                if !marked.automated.contains(&unit.slot)
                    || command == (Command::ClearOrders { unit })
                    || session.long_move_question().is_some()
                {
                    continue;
                }
                let request = Request {
                    civ: marked.observation.civ,
                    revision: session.view().revision,
                    id: session.next_request_id()?,
                    command: Command::Automate { unit },
                };
                // A unit these Rules cannot automate stands as it is.
                let _ = session.submit(request);
            }
            if session.long_move_question().is_some() {
                self.refresh();
                self.required();
                return Err("A unit waits for your answer first.".into());
            }
        }
        // The same for the barbarians' own turn, whose ransom demand this client can show.
        if command == Command::EndTurn
            && !loaded.session.barbarians_move()
            && loaded.session.may_wake_barbarians()
        {
            loaded.session.submit(Request {
                civ: loaded.session.view().observation.civ,
                revision: loaded.session.view().revision,
                id: loaded.session.next_request_id()?,
                command: Command::WakeBarbarians,
            })?;
        }
        let v = loaded.session.view();
        let walker = match &command {
            Command::Move { unit, .. }
            | Command::MoveSure { unit, .. }
            | Command::GoTo { unit, .. }
            | Command::LongMove { unit, .. }
            | Command::Occupy { unit, .. }
            | Command::OccupySure { unit, .. }
            | Command::Landfall { unit, .. } => Some(unit.slot),
            _ => None,
        };
        let stood = walker.and_then(|slot| self.stands_at(slot));
        let fighters = self.who_fights(&command, &v);
        let loaded = self.loaded.as_mut().ok_or("Start a game first")?;
        let submitted = loaded.session.submit(Request {
            civ: v.observation.civ,
            revision: v.revision,
            id: loaded.session.next_request_id()?,
            command,
        });
        let result = match submitted {
            Ok(result) => result,
            Err(error) => {
                if matches!(command, Command::Paradrop { .. }) {
                    self.paradrop_target_refusal(error);
                }
                if matches!(command, Command::Pillage { .. }) {
                    self.pillage_order_refusal(error);
                }
                if error == engine::movement::ZONE_REFUSED {
                    self.open_zone_box();
                }
                // An order, where the game waits for an answer.
                if let Some(decision) = v.decision.as_ref().filter(|_| error == OTHER_DECISION) {
                    return Err(format!("No orders yet: {}", still_asked(decision)));
                }
                return Err(error.to_string());
            }
        };
        let outcome = result.result.clone();
        self.hear_order(outcome.as_ref(), fighters);
        if let Some(slot) = walker {
            self.has_stepped(slot, stood);
        }
        self.status = result
            .result
            .map_or_else(|| "Decision ready".into(), |r| r.to_string());
        if let Some(engine::player::OrderResult::LostAtSea { .. }) = outcome {
            // The original's TRIREME notice (#563), in our words.
            self.open(Modal::Notice {
                title: "Triremes",
                lines: vec![
                    "Our ship has been lost at sea, with all aboard.".into(),
                    "A Trireme can sink when it ends its move away from land.".into(),
                ],
            });
        }
        if let (Some(engine::player::OrderResult::Airlifted), Command::Airlift { city, .. }) =
            (&outcome, &command)
        {
            // Game.txt @AIRLIFT, in our words.
            let to = self.airlift_city_name(Some(engine::human::AirliftOffer {
                city: *city,
                interceptors: 0,
                airlifted: false,
            }));
            self.open(Modal::Notice {
                title: "Defense Minister",
                lines: vec![format!(
                    "Airlift from {} to {to} successful!",
                    airlift_from.unwrap_or_default()
                )],
            });
        }
        if let Some(engine::player::OrderResult::ShotDown) = outcome {
            // Game.txt @SHOTDOWN, in our words.
            self.open(Modal::Notice {
                title: "Defense Minister",
                lines: vec!["Enemy fighters have shot down our airlift!".into()],
            });
        }
        if let Some(engine::player::OrderResult::OutOfFuel { .. }) = outcome {
            // The original's FUEL notice (#564), in our words.
            self.open(Modal::Notice {
                title: "Fuel",
                lines: vec![
                    "Our aircraft has run out of fuel and crashed.".into(),
                    "Aircraft must land in a city, on an airbase or on a Carrier".into(),
                    "before their range runs out.".into(),
                ],
            });
        }
        if let Some(engine::player::OrderResult::MissileStrike { intercepted: true }) = outcome {
            // The original's SDI notice, in our words.
            self.open(Modal::Notice {
                title: "SDI Defense",
                lines: vec!["SDI Defense intercepted our missile.".into()],
            });
        }
        if command == Command::EndTurn {
            self.advancing = true;
        }
        self.refresh();
        match command {
            Command::Move { unit, .. }
            | Command::MoveSure { unit, .. }
            | Command::Wait { unit }
            | Command::Skip { unit }
            | Command::Fortify { unit }
            | Command::Sentry { unit }
            | Command::Disband { unit }
            | Command::JoinCity { unit }
            | Command::SetHomeCity { unit }
            | Command::TerrainJob { unit, .. }
            | Command::Automate { unit }
            | Command::Paradrop { unit, .. }
            | Command::HelpWonder { unit, .. }
            | Command::EstablishRoute { unit, .. }
            | Command::DiplomatMission { unit, .. }
            | Command::InciteRevolt { unit, .. }
            | Command::BribeUnit { unit, .. }
            | Command::StealSpecific { unit, .. }
            | Command::SabotageSpecific { unit, .. }
            | Command::Pillage { unit, .. }
            | Command::Airlift { unit, .. }
            | Command::LongMove { unit, .. }
            | Command::GoTo { unit, .. } => {
                self.ordered_on = self.view().map(|v| v.observation.turn);
                if let Some(focus) = self
                    .loaded
                    .as_ref()
                    .and_then(|loaded| loaded.session.saved_order_focus())
                {
                    self.active = Some(focus);
                }
                // A Go To may have led to another map.
                let at = self.whole_view().and_then(|v| {
                    let mut units = v.observation.units.iter();
                    units.find(|u| u.index == unit.slot).map(|u| (u.x, u.y))
                });
                if at.is_some_and(|at| engine::several_maps::split(at).0 != self.map_shown) {
                    self.active = Some(unit);
                    self.center();
                }
                self.schedule_unit(Some(unit), false);
            }
            Command::Occupy { unit, .. }
            | Command::OccupySure { unit, .. }
            | Command::Landfall { unit, .. } => {
                self.ordered_on = self.view().map(|v| v.observation.turn);
                self.schedule_unit(Some(unit), false);
            }
            // The original makes the last woken unit that can move active.
            Command::Unload { unit } => {
                if let Some(engine::player::OrderResult::Unloaded(Some(slot))) = outcome {
                    if let Some(e) = self
                        .view()
                        .and_then(|v| v.units.iter().copied().find(|e| e.slot == slot))
                    {
                        self.active = Some(e);
                    }
                }
                self.schedule_unit(Some(unit), false);
            }
            Command::Research { .. } | Command::NameCity { .. } | Command::CancelFound { .. } => {
                if matches!(command, Command::NameCity { .. }) {
                    self.ordered_on = self.view().map(|v| v.observation.turn);
                }
                self.schedule_unit(None, true);
            }
            Command::EndTurn => self.moving = false,
            Command::Cross { unit, .. } | Command::CityTransport { unit, .. } => {
                self.active = Some(unit);
                self.center();
                self.schedule_unit(Some(unit), false);
            }
            _ => (),
        }
        // A caravan's Go To stops before its destination city's Caravan
        // Options menu (#566, `goto`): ask it now.
        if let Command::GoTo { unit, .. }
        | Command::LongMove {
            unit, go_on: true, ..
        } = command
        {
            let gate = self
                .loaded
                .as_ref()
                .and_then(|loaded| loaded.session.preview_goto_gate(unit).ok().flatten());
            if let Some((city, items, to)) = gate {
                self.active = Some(unit);
                self.choice = None;
                self.page = 0;
                self.open(Modal::Caravan {
                    unit,
                    to,
                    city,
                    items,
                });
            } else if self.go_to_met_a_zone(unit) {
                self.active = Some(unit);
                self.status = "goto-zone".into();
                self.open_zone_box();
            }
        }
        self.required();
        Ok(())
    }
    pub fn input(&mut self, revision: u64, id: u64, input: Input) -> Result<(), String> {
        // What is kept in colours is kept in those of the dark scheme ([`schemes::of_dark`]).
        style::choose(0);
        let done = self.take_input(revision, id, input);
        self.paint_by_scheme();
        done
    }

    fn take_input(&mut self, revision: u64, id: u64, input: Input) -> Result<(), String> {
        if let Some((old, input_old)) = self.receipts.get(&id) {
            return if *old == revision && *input_old == input {
                Ok(())
            } else {
                Err("Request ID already used".into())
            };
        }
        if self.closed {
            return Err("Client is closed".into());
        }
        if self.receipts.len() >= 100_000 {
            return Err("Client input limit reached; save and restart".into());
        }
        if let Input::MusicOver { serial, failed } = input {
            self.music_is_over(serial, failed);
            self.revision += 1;
            self.receipts.insert(id, (revision, input));
            return Ok(());
        }
        if let Input::Pixels { height } = input {
            self.set_stage_pixels(height);
            self.revision += 1;
            self.receipts.insert(id, (revision, input));
            return Ok(());
        }
        if let Input::Display {
            width,
            fullscreen,
            tall,
        } = input
        {
            self.set_land(tall);
            // A window can resize at any time; never stale (#321).
            self.stage_w = f64::from(width.clamp(WIDTH, MAX_WIDTH));
            self.fullscreen = fullscreen;
            self.stage_anew();
            self.revision += 1;
            self.receipts.insert(id, (revision, input));
            return Ok(());
        }
        // Without a receipt: a hand gives sixty of them in a second.
        if self.look_elsewhere(id, &input)? {
            return Ok(());
        }
        if revision != self.revision {
            return Err("Stale input: inspect the refreshed selection before acting".into());
        }
        let was_overlay = self.modal.is_some() || self.city_open;
        if !matches!(input, Input::DoubleClick { .. }) {
            self.pending_city_click = None;
        }
        let look = self.look_before();
        if !matches!(input, Input::Focus { .. }) {
            self.end_the_play();
        }
        let result = match self.stop_playing_on(&input) {
            true => Ok(()),
            false => match self.hands_the_question_over(&input) {
                Some(done) => done,
                None => self.handle(input.clone(), id),
            },
        };
        if !matches!(&input, Input::Tick | Input::Key { .. }) {
            self.tabbed = false;
        }
        self.tell_of_the_record();
        self.heed_the_person();
        self.tell_of_unit();
        self.sync_files();
        self.sync_ground();
        if was_overlay && self.modal.is_none() && !self.city_open {
            self.focus_end_if_idle();
            if self.at_start() {
                self.focus_button = self.gallery_at;
            }
        }
        // UI errors are shown and acknowledged; retrying one cannot change state.
        if let Err(error) = &result {
            if sound::REFUSED.contains(&error.as_str()) {
                self.hearing.cue(sound::Cue::Step(true));
            }
            if error == engine::human::EXPERIMENTAL_CHANGED {
                // Too long for the line at the foot, and the box that was open covers it.
                self.open(Modal::Notice {
                    title: "Saved game",
                    lines: event_box_lines(error),
                });
            }
            self.status = error.clone();
        }
        self.sync_notices();
        self.warn_in_time();
        self.show_new_advances();
        self.teach();
        self.end_the_turn_by_itself();
        self.autosave();
        self.sync_watch();
        self.listen();
        self.show_battles(look);
        self.revision += 1;
        // A watched game ticks for hours, and so does one with a program beside the person; a tick sent twice does no harm there.
        let ticks = self.watching() || self.together.is_some();
        if !(ticks && matches!(input, Input::Tick)) {
            self.receipts.insert(id, (revision, input));
        }
        if let Some(path) = std::env::var_os("TOTENGINE_CLIENT_TRACE") {
            use std::io::Write;
            if let Ok(mut file) = std::fs::OpenOptions::new()
                .append(true)
                .create(true)
                .open(path)
            {
                if let Ok(mut bytes) = serde_json::to_vec(
                    &serde_json::json!({"input":self.receipts.get(&id).map(|(_,input)|input),"frame":self.frame(),"checkpoint":self.checkpoint()}),
                ) {
                    bytes.push(b'\n');
                    let _ = file.write_all(&bytes);
                }
            }
        }
        Ok(())
    }
    fn opponent_work_running(&self) -> bool {
        self.advancing
            && !matches!(
                self.modal,
                Some(
                    Modal::Scenarios
                        | Modal::ScenarioStart(_)
                        | Modal::OriginalSaves
                        | Modal::OriginalSaveReport { .. }
                        // A scenario's result is read before its last turn's events.
                        | Modal::Ending(_)
                )
            )
    }

    fn handle(&mut self, input: Input, id: u64) -> Result<(), String> {
        let drag = matches!(input, Input::Drag { .. });
        match input {
            Input::Focus { focused } => {
                self.focused = focused;
                Ok(())
            }
            Input::Tick if self.watching() => {
                self.watch_tick();
                Ok(())
            }
            Input::Tick if self.great_news_passes() => {
                self.let_great_news_pass();
                Ok(())
            }
            Input::Tick => {
                if self.program_ticks() {
                    self.together_tick();
                    return Ok(());
                }
                if !self.opponent_work_running() || self.shows_a_move() || !self.may_go_on() {
                    return Ok(());
                }
                if let Some(l) = self.loaded.as_ref() {
                    if l.session.phase() == Phase::Opponents {
                        // The original's AI takes one item for each visit of a unit, some hundreds a
                        // round and a fraction of a millisecond each.
                        let items = match l.session.moving().unwrap_or(l.session.policy()) {
                            bot if bot.runs_the_originals() => 256,
                            _ => 16,
                        };
                        self.advance_to_a_move(items);
                        self.refresh();
                        if self.view().is_some_and(|v| v.phase != Phase::Opponents) {
                            self.advancing = false;
                            self.shown_move = None;
                            self.schedule_turn_from_inspection();
                            self.status=match self.view().unwrap().phase {Phase::Human=>"Your turn. Choose actions or resolve the required choice.",Phase::Eliminated=>"Your civilization has no units or cities. Load a checkpoint or start a new game.",Phase::TurnLimit=>"Turn limit reached. Save a checkpoint to preserve this game.",Phase::GameOver=>"Game over. You can save a checkpoint, load a game or start a new game.",Phase::Opponents=>"Opponents playing"}.into();
                            let ended = self.loaded.as_ref().and_then(|l| l.session.gave_up());
                            if let Some(why) = ended {
                                self.status = why.into();
                            }
                            self.required();
                        }
                    }
                }
                Ok(())
            }
            _ if !self.focused => Err("Window is unfocused; input ignored".into()),
            Input::Edit { field, value } => {
                if self.entry_meta().is_none_or(|e| e.id != field) {
                    return Err("Text field changed; input ignored".into());
                }
                if value.len() > 1024 || value.chars().any(char::is_control) {
                    return Err("Text is too long or contains control characters".into());
                }
                if self.loaded.is_none() && self.modal.is_none() {
                    if field == "home" {
                        self.home = value
                    } else {
                        self.seed = value
                    }
                } else {
                    self.entry = value;
                }
                Ok(())
            }
            Input::DoubleClick { x, y, first_click } => {
                if self.can_open_double_click(first_click, x, y) {
                    // Keep the consumed gesture until a new intent arrives, so a
                    // third mouse-down cannot become a city worker edit.
                    let gesture = self.pending_city_click.unwrap();
                    self.modal = None;
                    self.city = Some(gesture.city);
                    self.action(Action::OpenCity)?;
                } else if !self.city_open {
                    // A failed second click cannot be repaired by a third event.
                    self.pending_city_click = None;
                }
                Ok(())
            }
            Input::Click { x, y } | Input::Drag { x, y } => {
                if !x.is_finite() || !y.is_finite() {
                    return Err("Invalid pointer position".into());
                }
                let buttons = self.buttons();
                // An open menu takes the click: an entry runs, a title
                // switches menus, anywhere else only closes it (#310).
                if self.menu.is_some() {
                    if let Some(b) = buttons.into_iter().find(|b| {
                        matches!(b.action, Action::Menu(_) | Action::MenuItem(..))
                            && b.contains(x, y)
                    }) {
                        return self.action(b.action);
                    }
                    self.menu = None;
                    self.menu_row = None;
                    return Ok(());
                }
                if let Some(b) = buttons.into_iter().find(|b| b.contains(x, y)) {
                    if self.clicked_too_soon(&b.action) {
                        return Ok(());
                    }
                    return self.action(b.action);
                }
                if self.large_click(x, y) {
                    return Ok(());
                }
                if self.plan_click(x, y) || self.list_click(x, y) || self.on_the_panel(x, y) {
                    return Ok(());
                }
                if matches!(self.modal, Some(Modal::Square { .. })) {
                    // It asks nothing: a click beside it puts it away.
                    let (bx, by, bw, bh) = self.box_rect().unwrap_or_default();
                    if !((bx..bx + bw).contains(&x) && (by..by + bh).contains(&y)) {
                        self.modal = None;
                    }
                    return Ok(());
                }
                self.chronicle.forget_the_place();
                if self.minimap_click(x, y) {
                    return Ok(());
                }
                // Dialogs and the city window are centred on a wide stage.
                let cx = x - self.dx();
                if matches!(self.modal, Some(Modal::Report { .. })) {
                    return self.report_click(cx, y);
                }
                if matches!(self.modal, Some(Modal::Pedia { .. })) {
                    self.pedia_click(cx, y);
                    return Ok(());
                }
                if self.modal.is_none() && self.city_open {
                    return self.city_click(cx, y);
                }
                if self.notice_overlay() {
                    let (_, (ox, oy, ow, oh)) = self.notice_overlay_rect();
                    if (ox..ox + ow).contains(&x) && (oy..oy + oh).contains(&y) {
                        // The overlay sits over the map: a click on it
                        // dismisses it and never becomes a map order.
                        self.notice_unread = false;
                        return Ok(());
                    }
                }
                if self.modal.is_none() && self.loaded.is_some() && self.on_map(x, y) {
                    self.map_click(x, y, id, drag)
                } else if self.view().is_some_and(|v| v.decision.is_some()) {
                    // A click that lands on nothing while a required choice is
                    // pending gets the same visible reason the keys give
                    // (#283/#284: no silent dead zones during acceptance).
                    self.status = self.waits_first().into();
                    Ok(())
                } else {
                    Ok(())
                }
            }
            Input::Key { key } => self.key(&key),
            Input::RightClick { x, y } => self.right_click(x, y),
            Input::MiddleClick { x, y } => {
                self.middle_click(x, y);
                Ok(())
            }
            Input::Display { .. }
            | Input::Pixels { .. }
            | Input::MusicOver { .. }
            | Input::Pan { .. }
            | Input::Zoom { .. }
            | Input::Scroll { .. }
            | Input::Border { .. }
            | Input::ListEdge { .. }
            | Input::Slide { .. }
            | Input::Divide { .. }
            | Input::Overview { .. } => Ok(()),
            Input::Wheel { x, y, delta } => {
                if !x.is_finite() || !y.is_finite() {
                    return Err("Invalid pointer position".into());
                }
                let way = delta.signum();
                if !self.overview_wheel(x, y, way)
                    && !self.recorder_wheel(x, y, way)
                    && !self.plan_wheel(x, y, way)
                    && !self.list_wheel(x, y, way)
                {
                    self.wheel(x, delta.signum());
                }
                Ok(())
            }
        }
    }
    /// The open box has a list for the wheel, wherever the pointer is.
    fn wheel_pages(&self) -> bool {
        match &self.modal {
            Some(
                Modal::Report { .. }
                | Modal::Pedia { .. }
                | Modal::Messages
                | Modal::Science
                | Modal::Load
                | Modal::Scenarios
                | Modal::OriginalSaves,
            ) => true,
            Some(Modal::Square { at }) => self.square_pages(*at) > 1,
            Some(_) => !self.current_choices().is_empty(),
            None => false,
        }
    }
    /// Scroll the list under the pointer one page per notch. Only lists
    /// scroll: over a dialog without a list the wheel does nothing, so it
    /// can never move a unit or change a game choice. Over the map an adapter
    /// sends [`Input::Zoom`] instead.
    fn wheel(&mut self, x: f64, delta: i32) {
        if delta == 0 {
            return;
        }
        let key = if delta > 0 { "PageDown" } else { "PageUp" };
        let _ = match &self.modal {
            Some(Modal::Report { .. }) => self.report_key(key).unwrap_or(Ok(())),
            Some(Modal::Pedia { .. }) => self.pedia_key(key).unwrap_or(Ok(())),
            Some(Modal::Messages) => {
                let most = self.notice_log.len().saturating_sub(MESSAGE_ROWS);
                self.page = self
                    .page
                    .saturating_add_signed(3 * delta as isize)
                    .min(most);
                Ok(())
            }
            Some(Modal::Science | Modal::Load | Modal::Scenarios | Modal::OriginalSaves) => {
                self.action(Action::Page(delta))
            }
            Some(Modal::Square { .. }) => self.action(Action::Page(delta)),
            Some(_) if !self.current_choices().is_empty() => self.action(Action::Page(delta)),
            Some(_) => Ok(()),
            None if self.in_gallery() => {
                self.scroll_cards(self.card_row.saturating_add_signed(delta as isize));
                Ok(())
            }
            None if self.city_open && x - self.dx() >= city::INFO_PANE.0 => {
                let column = (self.works_pane()).is_some_and(|p| x - self.dx() >= p.0);
                self.action(Action::CityPanelPage(column, delta))
            }
            None => Ok(()),
        };
    }
    fn key(&mut self, key: &str) -> Result<(), String> {
        if let Some(result) = self.menu_key(key) {
            return result;
        }
        if let Some(result) = self.large_key(key) {
            return result;
        }
        // The digits above the letters have a name of their own for a scenario's scripts alone.
        if let Some(result) = self.watch_key(key.strip_prefix("Digit").unwrap_or(key)) {
            return result;
        }
        if self.map_surface()
            && self.list_shown()
            && !self.plan_open()
            && matches!(key, "PageUp" | "PageDown")
        {
            self.scroll_list(if key == "PageUp" { 8 } else { -8 });
            return Ok(());
        }
        if !self.watching() {
            self.chronicle.forget_the_place();
        }
        if key == "Alt+Enter" {
            return self.action(Action::FullScreen);
        }
        if let Some(result) = self.start_key(key) {
            return result;
        }
        if self.script_key(key) {
            return Ok(());
        }
        if key == "Shift+m" {
            self.switch_music();
            return Ok(());
        }
        if key == "Shift+h" && (self.map_surface() || self.filming()) {
            return self.switch_alone();
        }
        if key == "Shift+s" {
            self.switch_sound();
            return Ok(());
        }
        // The upper row's digits move a unit too, where no script listens.
        let key = key.strip_prefix("Digit").unwrap_or(key);
        if key == "F10" && (self.map_surface() || self.menu_over_question()) {
            self.menu = Some(0);
            self.menu_row = Some(0);
            return Ok(());
        }
        if let Some(result) = self.together_key(key) {
            return result;
        }
        self.tabbed = matches!(key, "Tab" | "ShiftTab");
        if self.front_open() && self.arrow(key) {
            return Ok(());
        }
        if key == "Tab" || key == "ShiftTab" {
            let count = self.buttons().len();
            if count > 0 {
                self.focus_button =
                    (self.focus_button + if key == "Tab" { 1 } else { count - 1 }) % count;
            }
            return Ok(());
        }
        if matches!(self.modal, Some(Modal::Wizard)) {
            return self.wizard_key(key);
        }
        if key == "Enter" {
            if self.modal.is_some() {
                let start_box =
                    matches!(&self.modal, Some(Modal::ScenarioStart(c)) if !c.seats_open);
                if let Some(b) = self.buttons().get(self.focus_button) {
                    // There the frame stands on the button to begin, until Tab moves it.
                    if start_box {
                        return self.action(b.action.clone());
                    }
                    if matches!(
                        b.action,
                        Action::Save
                            | Action::Load
                            | Action::ReportSort(_)
                            | Action::ReportTurn
                            | Action::ReportFamily(_)
                            | Action::Contacts
                            | Action::Science
                            | Action::GoalList
                            | Action::ClearGoal
                            | Action::Page(1)
                            | Action::PediaSection(_)
                            | Action::PediaLink(..)
                            | Action::PediaOrder
                            | Action::BeginTalks(_)
                            | Action::ReplyToTalks(..)
                            | Action::Say(_)
                            | Action::SendEmissary(_)
                            | Action::Intelligence(_)
                            | Action::Tick(_)
                            | Action::ScriptText(_)
                            | Action::Page(-1)
                            | Action::PickMusic(_)
                            | Action::Scheme(_)
                            | Action::PediaFor
                            | Action::GreatPlace
                            | Action::Together(_)
                    ) || matches!(self.modal, Some(Modal::Square { .. } | Modal::Chart))
                    {
                        return self.action(b.action.clone());
                    }
                }
            }
            if self.modal.is_some()
                && self
                    .buttons()
                    .get(self.focus_button)
                    .is_some_and(|b| matches!(b.action, Action::Cancel))
            {
                return self.action(Action::Cancel);
            }
            return if self.modal.is_some() {
                self.action(Action::Accept)
            } else {
                let buttons = self.buttons();
                if let Some(b) = buttons.get(self.focus_button).filter(|b| {
                    // "ENTER key closes City Screen", switched off.
                    self.options.enter_closes_city || !matches!(b.action, Action::CloseCity)
                }) {
                    self.action(b.action.clone())
                } else {
                    Ok(())
                }
            };
        }
        if key == "Escape" && matches!(self.modal, Some(Modal::Emissary { war: true, .. })) {
            self.status = "Choose an answer: if the troops stay, it is war.".into();
            return Ok(());
        }
        if key == "Escape" {
            // A game that is over leads back to the start screen.
            if self.modal.is_none() && !self.city_open && !self.watching() && self.is_over() {
                return self.open_start_screen();
            }
            if self.goto_pick.take().is_some() {
                self.status = "Go To cancelled.".into();
                return Ok(());
            }
            if self.paradrop_pick.take().is_some() {
                self.status = "Paradrop cancelled.".into();
                return Ok(());
            }
            if self.modal.is_none() && self.city_open {
                return self.action(Action::CloseCity);
            }
            return self.action(Action::Cancel);
        }
        if self.modal.is_some() {
            if let Some(result) = self.route_key(key) {
                return result;
            }
            if let Some(result) = self.report_key(key) {
                return result;
            }
            if let Some(Modal::Audience(asked)) = &self.modal {
                let rows = asked.rows(self.page);
                if matches!(key, "ArrowDown" | "ArrowUp") {
                    let by = if key == "ArrowDown" { 1 } else { rows - 1 };
                    self.focus_button = (self.focus_button.min(rows - 1) + by) % rows;
                    return Ok(());
                }
            }
            if let Some(result) = self.pedia_key(key) {
                return result;
            }
            if self.type_in_list(key) {
                return Ok(());
            }
            match key {
                "ArrowDown" | "ArrowUp" => {
                    let choices = self.current_choices();
                    if choices.is_empty() {
                        return Ok(());
                    }
                    let at = choices.iter().position(|(id, _)| Some(*id) == self.choice);
                    let next = if key == "ArrowDown" {
                        at.map_or(0, |i| (i + 1).min(choices.len() - 1))
                    } else {
                        at.map_or(choices.len() - 1, |i| i.saturating_sub(1))
                    };
                    let rows = self.rows_to_a_page();
                    self.page = next / rows;
                    self.focus_button = next % rows;
                    self.action(Action::Choose(choices[next].0))
                }
                "PageDown" | "PageUp" if matches!(self.modal, Some(Modal::Script(_))) => {
                    self.action(Action::ScriptText(if key == "PageDown" { 1 } else { -1 }))
                }
                "ArrowLeft" | "ArrowRight" if matches!(self.modal, Some(Modal::Reading(_))) => {
                    self.action(Action::Page(if key == "ArrowRight" { 1 } else { -1 }))
                }
                "PageDown" => self.action(Action::Page(1)),
                "PageUp" => self.action(Action::Page(-1)),
                "h" if matches!(self.modal, Some(Modal::Production { .. })) => {
                    self.action(Action::PediaFor)
                }
                // A key the open modal does not handle: during a REQUIRED
                // choice, say so instead of swallowing it silently — live,
                // the route keys looked "not connected" (#283/#284).
                _ => {
                    if self.view().is_some_and(|v| v.decision.is_some())
                        && (key.starts_with('F') || key.len() == 1)
                    {
                        self.status = self.waits_first().into();
                    }
                    Ok(())
                }
            }
        } else if self.city_open {
            self.city_key(key)
        } else {
            match key {
                "b" => self.action(Action::Found),
                "?" => self.action(Action::Help),
                "Shift+t" => self.action(Action::Rates),
                "Shift+c" => self.action(Action::FindCity),
                "t" => self.action(Action::HiddenTerrain),
                "Shift+r" => self.action(Action::Revolution),
                "Ctrl+r" => self.action(Action::Retire),
                "F6" => self.action(Action::Science),
                "F1" => self.action(Action::Report(ReportFamily::CityStatus)),
                "F2" => self.action(Action::Report(ReportFamily::Defense)),
                "F3" => self.action(Action::Contacts),
                "F4" => self.action(Action::Report(ReportFamily::Attitude)),
                "F5" => self.action(Action::Report(ReportFamily::Trade)),
                "F7" => self.action(Action::Report(ReportFamily::Wonders)),
                "F8" => self.action(Action::Report(ReportFamily::RankedCities)),
                "F9" => self.action(Action::Report(ReportFamily::Score)),
                "F11" => self.action(Action::Report(ReportFamily::Demographics)),
                "F12" => self.action(Action::Ship),
                "v" => self.action(Action::Mode),
                "a" => self.action(Action::Activate),
                "c" => self.action(Action::Center),
                "Ctrl+n" => self.action(Action::End),
                "w" => self.action(Action::Wait),
                " " => self.action(Action::Skip),
                "Ctrl+s" => self.action(Action::Save),
                "Ctrl+l" => self.action(Action::Load),
                "z" | "+" | "=" => self.action(Action::Zoom(ZOOM_STEP)),
                "x" | "-" => self.action(Action::Zoom(-ZOOM_STEP)),
                "Shift+z" => self.action(Action::ZoomReset),
                "Ctrl+z" => self.action(Action::ZoomSet(ZOOM_MAX_IN)),
                "Shift+x" => self.action(Action::ZoomSet(ZOOM_MEDIUM_OUT)),
                "Ctrl+x" => self.action(Action::ZoomSet(ZOOM_MAX_OUT)),
                "Ctrl+g" => self.action(Action::Grid),
                "Ctrl+o" => self.action(Action::Options),
                "Shift+w" => self.action(Action::Overview(overview::Key::Large)),
                "ArrowLeft" if self.moving => self.step(-2, 0),
                "ArrowRight" if self.moving => self.step(2, 0),
                "ArrowUp" if self.moving => self.step(0, -2),
                "ArrowDown" if self.moving => self.step(0, 2),
                "ArrowLeft" => self.action(Action::Pan(64., 0.)),
                "ArrowRight" => self.action(Action::Pan(-64., 0.)),
                "ArrowUp" => self.action(Action::Pan(0., 32.)),
                "ArrowDown" => self.action(Action::Pan(0., -32.)),
                "1" => self.step(-1, 1),
                "2" => self.step(0, 2),
                "3" => self.step(1, 1),
                "4" => self.step(-2, 0),
                "6" => self.step(2, 0),
                "7" => self.step(-1, -1),
                "8" => self.step(0, -2),
                "9" => self.step(1, -1),
                // F is Fortify, except for settlers, whose F builds a fortress
                // (Menu.txt lists Build Fortress first; #560).
                // F and P are overloaded by unit role, as Menu.txt lists them:
                // a Settlers unit's F builds a fortress and its P cleans up
                // pollution; for other units F fortifies and P paradrops.
                "f" if !self.active_is_settler() => self.action(Action::Fortify),
                "f" => self.action(Action::Job(engine::terrain_work::FORTRESS)),
                "p" if self.active_is_settler() => {
                    self.action(Action::Job(engine::terrain_work::POLLUTION))
                }
                "r" => self.action(Action::Job(engine::terrain_work::ROAD)),
                "i" => self.action(Action::Job(engine::terrain_work::IRRIGATE)),
                "m" => self.action(Action::Job(engine::terrain_work::MINE)),
                "o" => self.action(Action::Job(engine::terrain_work::TRANSFORM)),
                "e" => self.action(Action::Job(engine::terrain_work::AIRBASE)),
                "q" if self.maps() > 1 => self.action(Action::BuildTransporter),
                "k" => self.action(Action::Automate),
                "s" => self.action(Action::Sentry),
                "g" => self.action(Action::GoTo),
                "n" if self.maps() > 1 => self.action(Action::Crossing),
                "." if self.maps() > 1 => self.action(Action::NextMap),
                "u" => self.action(Action::Unload),
                "h" => self.action(Action::HomeCity),
                "Shift+d" => self.action(Action::Disband),
                "Shift+p" => self.action(Action::Pillage),
                "p" => self.action(Action::Paradrop),
                "l" => self.action(Action::Airlift),
                _ => Ok(()),
            }
        }
    }
    fn action(&mut self, a: Action) -> Result<(), String> {
        let before = self.loaded.is_none();
        let confirms = matches!(
            a,
            Action::Accept
                | Action::ScenarioPick(_)
                | Action::Scenarios
                | Action::NewGameBoxes
                | Action::Gallery(
                    gallery::Go::Card(_) | gallery::Go::Start(_) | gallery::Go::NewGame
                )
        );
        let done = self.act(a);
        if before && done.is_ok() {
            if self.loaded.is_some() {
                self.cue(sound::Cue::Begun);
            } else if confirms {
                self.cue(sound::Cue::Confirmed);
            }
        }
        done
    }

    fn act(&mut self, a: Action) -> Result<(), String> {
        if matches!(self.modal, Some(Modal::Wizard))
            && matches!(
                a,
                Action::Pick(_)
                    | Action::WizardRandom
                    | Action::Kind(_)
                    | Action::Modpacks(_)
                    | Action::Setting(_)
                    | Action::UsualSettings
                    | Action::Opponents
                    | Action::Feature(_)
                    | Action::OwnSize
                    | Action::OwnTitles
                    | Action::Accept
                    | Action::Cancel
            )
        {
            return self.wizard_action(a);
        }
        match a {
            Action::Gallery(go) => self.go(go)?,
            Action::NewGameBoxes => {
                if self.at_start() {
                    self.gallery_at = self.focus_button;
                }
                self.open_wizard()?;
            }
            Action::Pick(_)
            | Action::WizardRandom
            | Action::Kind(_)
            | Action::Modpacks(_)
            | Action::Setting(_)
            | Action::UsualSettings
            | Action::Feature(_)
            | Action::OwnSize
            | Action::OwnTitles => {}
            Action::NextMap => self.next_map()?,
            Action::Overview(key) => self.overview_key(key)?,
            Action::Crossing => self.open_crossing()?,
            Action::BuildTransporter => self.open_transporter()?,
            Action::Home => self.editing = "home".into(),
            Action::Seed => self.editing = "seed".into(),
            Action::Civs => {
                self.civs = if self.civs == 7 { 2 } else { self.civs + 1 };
                self.human = self.human.min(self.civs)
            }
            Action::Human => {
                self.human = if self.human == self.civs {
                    1
                } else {
                    self.human + 1
                }
            }
            Action::Difficulty => self.difficulty = (self.difficulty + 1) % 6,
            Action::Size => self.size = (self.size + 1) % 3,
            // In a scenario's preflight the choice is that scenario's.
            Action::Opponents => match &mut self.modal {
                Some(Modal::ScenarioStart(choice)) if choice.offers_original() => {
                    // From a mixture first to one for all.
                    if choice.one_for_all() == Some(choice.policy) {
                        choice.wants = setup::other_opponents(choice.policy);
                    }
                    (choice.picked, choice.seats, choice.given) = (true, None, false);
                    choice.settle();
                }
                _ => {
                    self.world_seats = None;
                    self.opponents = setup::other_opponents(self.opponents);
                }
            },
            Action::QuickStart => {
                self.seed = random_seed()?;
                self.action(Action::Start)?;
            }
            Action::AboutNewPartner => self.read_about_the_new_partner(),
            Action::BeginBeside => {
                self.action(Action::Accept)?;
                // Where it has not begun the page says why.
                if self.wizard.is_none() && self.loaded.is_some() {
                    let asked = self.glance().is_some_and(|v| v.decision.is_some());
                    if let Err(why) = self.program_on() {
                        self.status = format!("{why} You play alone; J tries it again.");
                    } else if asked {
                        // It is asked first.
                        self.modal = None;
                    }
                }
            }
            Action::Start => {
                self.report_return = None;
                let seed = self
                    .seed
                    .parse::<u32>()
                    .map_err(|_| "Seed must be a whole number from 0 to 4294967295")?;
                let (resources, atlas) = self.load_resources()?;
                let mut session = HumanSession::generated_with_events(
                    self.setup_config(seed),
                    resources.rules.clone(),
                    resources.kind_events(),
                    self.human,
                    setup::able(self.opponents, &resources.rules),
                )?;
                session.ask_corrections()?;
                self.begin(session, resources, atlas)?;
                self.begin_the_record(Default::default());
                self.remember_setup(None);
                self.remember_game(None);
            }
            Action::Work => {
                if self.view().is_none_or(|v| v.phase != Phase::Opponents) {
                    return Err("Opponents are not waiting".into());
                }
                self.advancing = !self.advancing;
            }
            Action::Mode => {
                if self.moving {
                    self.moving = false;
                    self.inspect = self.active_position();
                    self.status =
                        "Viewing: inspect terrain or click an own unit to activate it.".into();
                } else {
                    self.schedule_unit(None, false);
                    if !self.moving {
                        return Err(
                            "No ready unit; resolve any required choice or end your turn.".into(),
                        );
                    }
                    self.status = "Moving: keypad, cursor arrows or adjacent empty terrain. Click an own unit to select it.".into();
                }
            }
            Action::Toggle(e) => self.toggle_enhancement(e),
            Action::Settings => self.open(Modal::Settings),
            Action::Options => self.open(Modal::Options),
            Action::CityReports => self.open(Modal::CityReports),
            Action::Colours => {
                self.open(Modal::Colours);
                self.focus_button = self.scheme_chosen();
            }
            Action::Scheme(n) => self.choose_scheme(n),
            Action::ToggleReport(bit) => self.toggle_report(bit),
            Action::ToggleOption(option) => self.toggle_option(option),
            Action::Volume(by) => self.set_volume(by),
            Action::MusicVolume(by) => self.set_music_volume(by),
            Action::TestSound => {
                self.sample();
                self.status = "Two notes: that is how loud it is.".into();
            }
            Action::Contacts => {
                self.view().ok_or("Start a game first")?;
                self.open_minister();
            }
            Action::SendEmissary(civ) => self.send_emissary(civ)?,
            Action::AttackEnvoy => {
                if let Some(Modal::Envoy { unit, to, .. }) = self.modal.take() {
                    self.active = Some(unit);
                    self.attack_to(to)?;
                }
            }
            Action::Say(choice) => self.say(choice)?,
            Action::Intelligence(civ) => self.read_intelligence(civ)?,
            Action::BeginTalks(other) => self.order(Command::BeginTalks { other })?,
            Action::ReplyToTalks(decision, reply) => self.reply_to_talks(decision, reply)?,
            Action::Scenarios => self.open_scenarios()?,
            Action::InspectOriginalSaves => self.open_original_saves()?,
            Action::ScenarioPick(path) => {
                if matches!(self.modal, Some(Modal::OriginalSaves)) {
                    self.inspect_original_save(&path)?;
                } else {
                    self.pick_scenario(&path)?;
                    self.from_gallery = false;
                }
            }
            Action::ScenarioCiv(i) => {
                let held = self.holds_the_answer();
                if let Some(Modal::ScenarioStart(choice)) = &mut self.modal {
                    if i < choice.preflight.civs.len() {
                        if choice.civ != i {
                            choice.leader.forget();
                        }
                        choice.civ = i;
                        choice.given = false;
                        choice.seats = choice.seats.filter(|_| choice.offers_original());
                        choice.settle();
                    }
                }
                if held {
                    self.focus_the_answer();
                }
            }
            Action::AllMaps => {
                if let Some(Modal::ScenarioStart(choice)) = &self.modal {
                    let civ = choice.preflight.civs.get(choice.civ).map(|c| c.civ);
                    let (path, all) = (choice.path.clone(), !choice.all_maps);
                    let page = choice.page;
                    let levels = (choice.difficulty.chosen, choice.barbarians.chosen);
                    let by_hand = choice.level_by_hand;
                    let leader = choice.leader.clone();
                    let opponents = (choice.wants, choice.picked);
                    let seats = (choice.seats, choice.given);
                    let focus = self.focus_button;
                    self.pick_scenario_on(&path, Some(all))?;
                    self.start_box_page(page);
                    self.focus_button = focus;
                    if let Some(Modal::ScenarioStart(choice)) = &mut self.modal {
                        let civs = choice.preflight.civs.iter();
                        let same = civs.map(|c| c.civ).position(|c| Some(c) == civ);
                        choice.civ = same.unwrap_or(choice.civ);
                        // Choices of their own, which the maps do not touch.
                        (choice.difficulty.chosen, choice.barbarians.chosen) = levels;
                        choice.level_by_hand = by_hand;
                        (choice.wants, choice.picked) = opponents;
                        choice.settle();
                        choice.seats = seats.0.filter(|_| choice.offers_original());
                        choice.given = seats.1 && choice.seats.is_some();
                        if same.is_some() {
                            choice.leader.take_from(&leader);
                        }
                    }
                }
            }
            Action::AuthorLevel => {
                if let Some(Modal::ScenarioStart(choice)) = &mut self.modal {
                    choice.level = (choice.level + 1) % choice.levels.len().max(1);
                }
            }
            Action::NextDifficulty => {
                if let Some(Modal::ScenarioStart(choice)) = &mut self.modal {
                    choice.next_difficulty();
                }
            }
            Action::OpenLeader => self.open_leader(),
            Action::LeaderSex(woman) => self.draft_leader(woman),
            Action::NextBarbarians => {
                if let Some(Modal::ScenarioStart(choice)) = &mut self.modal {
                    choice.barbarians.next();
                }
            }
            Action::NextStart => {
                if let Some(Modal::ScenarioStart(choice)) = &mut self.modal {
                    choice.start = scenario::next_file(choice.start, choice.starts);
                }
            }
            Action::NextEvents => {
                if let Some(Modal::ScenarioStart(choice)) = &mut self.modal {
                    choice.lot = scenario::next_file(choice.lot, choice.lots);
                }
            }
            Action::TotppRules => {
                if let Some(Modal::ScenarioStart(choice)) = &mut self.modal {
                    choice.totpp_rules = !choice.totpp_rules;
                }
            }
            Action::StartPage(page) => self.start_box_page(page),
            Action::ScenarioPictures(n) => self.choose_pictures(n),
            Action::AboutScenario => self.read_about()?,
            Action::ReadMe => self.read_the_manual()?,
            Action::Ship => self.open_ship()?,
            Action::ShipOf(civ) => self.open_ship_of(civ)?,
            Action::AskLaunch => self.ask_launch()?,
            Action::PickMusic(track) => self.pick_music(track)?,
            Action::Seats(seat) => {
                self.choose_seat(seat);
                if matches!(seat, seats::Choice::Open | seats::Choice::Back) {
                    self.focus_the_answer();
                }
            }
            Action::WatchScenario => {
                if let Some(Modal::ScenarioStart(choice)) = self.modal.clone() {
                    self.start_watching(&choice)?;
                }
            }
            Action::WatchGame => self.watch_generated()?,
            Action::Watch(key) => self.watch_action(key)?,
            Action::Found => {
                let unit = self.active.ok_or("Select an own settler first")?;
                match self.city_of_active() {
                    Some(city) => self.join(unit, &city)?,
                    None => self.order(Command::BeginFound { unit })?,
                }
            }
            // A pending required choice reopens; with none, the toolbar
            // button shows the Science advisor (current topic and goal)
            // instead of silently doing nothing (#292).
            Action::Research => match self.view().and_then(|v| v.decision) {
                Some(_) => self.required(),
                None => self.open_science()?,
            },
            Action::Rates => self.open_rates()?,
            Action::Help => self.open(Modal::Help),
            Action::Messages => {
                self.notice_unread = false;
                self.open(Modal::Messages);
            }
            Action::DismissNotices => self.notice_unread = false,
            Action::Report(family) => self.open_report(family)?,
            Action::Pedia(section) => self.open_pedia(section)?,
            Action::PediaSection(i) => self.pedia_section(i),
            Action::PediaLink(section, id) => self.pedia_link(section, id)?,
            Action::PediaOrder => self.pedia_order(),
            Action::PediaFor if matches!(self.modal, Some(Modal::Production { .. })) => {
                self.pedia_for_item()?;
            }
            Action::PediaFor => self.pedia_for_research_choice()?,
            Action::ReportFamily(family) => self.report_family(family)?,
            Action::ReportSort(column) => self.report_sort(Some(column)),
            Action::ReportTurn => self.report_turn(),
            Action::Revolution => self.open_revolution()?,
            Action::Retire => self.open_retire()?,
            Action::Science => self.open_science()?,
            Action::GoalList => self.open_goal_list()?,
            Action::ClearGoal => self.set_goal(None)?,
            Action::RateStep(row, delta) => self.rate_step(row, delta)?,
            Action::RateLock(row) => self.rate_lock(row),
            // Cities opens the next own city's window directly; each further
            // click cycles on. Without cities a notice says how to found one
            // (#292: select-and-scroll alone read as a dead button).
            Action::City => {
                let Some(v) = self.whole_view() else {
                    return Ok(());
                };
                if v.cities.is_empty() {
                    self.open(Modal::Notice {
                        title: "Cities",
                        lines: vec![
                            "You have no cities yet.".into(),
                            "Select a settler and press B (or Found) to found one;".into(),
                            "Cities then opens each city's window in turn.".into(),
                        ],
                    });
                    return Ok(());
                }
                let next = v
                    .cities
                    .iter()
                    .position(|e| Some(*e) == self.city)
                    .map_or(0, |i| (i + 1) % v.cities.len().max(1));
                self.city = v.cities.get(next).copied();
                if let Some(c) = self
                    .city
                    .and_then(|e| v.observation.cities.iter().find(|c| c.index == e.slot))
                {
                    let (x, y) = self.show_map_of((c.x, c.y));
                    self.center_on(x, y);
                }
                self.action(Action::OpenCity)?;
            }
            Action::OpenCity => {
                self.refresh();
                self.show_map_of_city();
                let city = self.city.ok_or("No own city to manage")?;
                if !self
                    .view()
                    .is_some_and(|v| v.city_citizens.iter().any(|d| d.index == city.slot))
                {
                    return Err(
                        "This city is not on the first map; its city window is not supported yet"
                            .into(),
                    );
                }
                self.city_open = true;
                self.city_tile = 20;
                self.focus_button = 0;
                self.status = "City inspection. Citizen edits commit immediately.".into();
            }
            Action::RenameCity(city) => {
                let name = self
                    .whole_view()
                    .and_then(|v| {
                        v.observation
                            .cities
                            .into_iter()
                            .find(|c| c.index == city.slot && c.owner == v.observation.civ)
                    })
                    .ok_or("Select an own city first")?
                    .name;
                self.open(Modal::Rename { city });
                self.entry = name;
            }
            Action::CloseCity => {
                self.close_city_production()?;
                self.city_open = false;
                self.focus_button = 0;
                self.status = "Returned to map; accepted city edits remain committed.".into();
                self.report_return_after_city();
            }
            Action::CityPanel(panel) => {
                self.cue(sound::Cue::Look);
                self.city_panel = panel;
                self.city_panel_page = 0;
                self.city_panel_sort = city_panels::CitySort::Listed;
                self.focus_button = 0;
            }
            Action::CityPanelSort(column) => self.city_panel_sort_next(column),
            Action::CityPanelPage(column, by) => self.city_panel_leaf(column, by),
            Action::InspectSale(city, improvement) => {
                let loaded = self.loaded.as_ref().ok_or("No running game")?;
                let preview = loaded.session.preview_sale(city, improvement)?;
                let revision = loaded.session.view().revision;
                self.open(Modal::Sale {
                    city,
                    preview,
                    revision,
                });
            }
            Action::CityStep(delta) => {
                self.cue(sound::Cue::Look);
                self.close_city_production()?;
                let v = self.view().ok_or("No running game")?;
                let at = v
                    .cities
                    .iter()
                    .position(|c| Some(*c) == self.city)
                    .unwrap_or(0) as i32;
                if !v.cities.is_empty() {
                    self.city =
                        Some(v.cities[(at + delta).rem_euclid(v.cities.len() as i32) as usize]);
                }
                self.show_map_of_city();
                self.city_tile = 20;
                self.first_city_pages();
                self.focus_button = 0;
            }
            Action::Worker(city, tile) => {
                self.order(Command::Worker { city, tile })?;
            }
            Action::Specialist(city, slot) => {
                self.order(Command::Specialist { city, slot })?;
            }
            Action::Production(city) => self.open_production(city),
            Action::Improvements(city) => self.open(Modal::Improvements { city }),
            Action::Buy(city) => {
                let v = self.view().ok_or("No running game")?;
                if !v.cities.contains(&city) {
                    return Err("City selection changed".into());
                }
                let quote = v
                    .city_production
                    .iter()
                    .find(|p| p.index == city.slot)
                    .ok_or("Unsupported city")?
                    .hurry?;
                self.open(Modal::Purchase {
                    city,
                    quote,
                    revision: v.revision,
                });
            }
            Action::Choose(id) => self.choice = Some(id),
            Action::Tick(row) => self.tick(row),
            Action::ScriptText(by) => {
                self.turn_script_text(by);
            }
            Action::Slot(name) => self.entry = name,
            Action::Page(delta) => {
                if let Some(Modal::Reading(reading)) = &mut self.modal {
                    reading.turn(delta);
                    self.focus_button = 0;
                    return Ok(());
                }
                if let Some(Modal::Audience(asked)) = &self.modal {
                    let last = asked.pages() - 1;
                    self.page = self.page.saturating_add_signed(delta as isize).min(last);
                    self.focus_button = 0;
                    return Ok(());
                }
                let last = if let Some(Modal::Square { at }) = self.modal {
                    self.square_pages(at) - 1
                } else if matches!(self.modal, Some(Modal::Messages)) {
                    // By lines; a key goes on by nearly all that is in sight.
                    let most = self.notice_log.len().saturating_sub(MESSAGE_ROWS);
                    let by = delta as isize * (MESSAGE_ROWS as isize - 1);
                    self.page = self.page.saturating_add_signed(by).min(most);
                    return Ok(());
                } else if matches!(self.modal, Some(Modal::Science)) {
                    self.science_pages() - 1
                } else if matches!(self.modal, Some(Modal::Load)) {
                    self.save_list.len().saturating_sub(1) / LOAD_ROWS
                } else if matches!(self.modal, Some(Modal::Scenarios | Modal::OriginalSaves)) {
                    self.scenarios.len().saturating_sub(1) / scenario::SCENARIO_ROWS
                } else {
                    self.current_choices().len().saturating_sub(1) / self.rows_to_a_page()
                };
                // A report has no pages of its own: `page` still holds the
                // file list's page, for Back.
                if !matches!(self.modal, Some(Modal::OriginalSaveReport { .. })) {
                    self.page = self.page.saturating_add_signed(delta as isize).min(last)
                }
            }
            Action::Accept if matches!(self.modal, Some(Modal::Reading(_))) => self.read_on(),
            Action::Accept if matches!(self.modal, Some(Modal::Audience(_))) => {
                self.say_the_focused()?
            }
            Action::Accept => {
                let modal = self.modal.clone().ok_or("No dialog to accept")?;
                match self.route_accept(&modal)? {
                    Some(true) => {
                        self.modal = None;
                        self.required();
                        return Ok(());
                    }
                    Some(false) => return Ok(()),
                    None => (),
                }
                match modal {
                    Modal::Improvements { city } => {
                        let id = self.choice.ok_or("Select an improvement explicitly")?;
                        let improvement = u8::try_from(id).map_err(|_| "Invalid improvement")?;
                        let l = self.loaded.as_ref().ok_or("No running game")?;
                        let preview = l.session.preview_sale(city, improvement)?;
                        let revision = l.session.view().revision;
                        self.open(Modal::Sale {
                            city,
                            preview,
                            revision,
                        });
                        return Ok(());
                    }
                    Modal::Purchase {
                        city,
                        quote,
                        revision,
                    } => {
                        if self.view().is_none_or(|v| v.revision != revision) {
                            return Err("The game changed; request a new quote".into());
                        }
                        self.order(Command::Buy { city, quote })?;
                    }
                    Modal::Sale {
                        city,
                        preview,
                        revision,
                    } => {
                        if self.view().is_none_or(|v| v.revision != revision) {
                            return Err("The game changed; request a new quote".into());
                        }
                        self.order(Command::Sell {
                            city,
                            quote: preview.quote,
                        })?;
                    }
                    Modal::Rates { .. }
                    | Modal::Revolution
                    | Modal::Government { .. }
                    | Modal::Science
                    | Modal::Notice { .. }
                    | Modal::Great(_)
                    | Modal::Reading(_)
                    | Modal::Help
                    | Modal::Contacts
                    | Modal::ShipView(_)
                    | Modal::PickMusic
                    | Modal::Talks
                    | Modal::Messages
                    | Modal::Settings
                    | Modal::Options
                    | Modal::CityReports
                    | Modal::Colours
                    | Modal::Scenarios
                    | Modal::ScenarioStart(_)
                    | Modal::WorldSeats
                    | Modal::OriginalSaves
                    | Modal::OriginalSaveReport { .. }
                    | Modal::Report { .. }
                    | Modal::Pedia { .. }
                    | Modal::Retire(_)
                    | Modal::OtherEdition { .. }
                    | Modal::LongMove { .. }
                    | Modal::Ransom { .. }
                    | Modal::Emissary { .. }
                    | Modal::Envoy { .. }
                    | Modal::Audience(_)
                    | Modal::Script(_)
                    | Modal::Learn { .. }
                    | Modal::Ending(_)
                    | Modal::Goal => unreachable!("handled by route_accept"),
                    Modal::Wizard => unreachable!("handled by wizard_action"),
                    Modal::Square { .. } | Modal::Chart => {
                        self.modal = None;
                        return Ok(());
                    }
                    Modal::Quit => {
                        self.write_the_record();
                        self.closed = true;
                        self.modal = None;
                        self.status =
                            "Client closed. Your saved checkpoints remain available.".into();
                        return Ok(());
                    }
                    Modal::NewGame => return self.open_start_screen(),
                    Modal::GoToTurn => return self.accept_turn(),
                    Modal::Together(together::Sheet::Remark) => return self.keep_the_remark(),
                    Modal::Together(_) => self.modal = None,
                    Modal::Rename { city } => {
                        // The original's dialog turns leading blanks into
                        // underscores (`0x4f695b`); trailing ones are dropped.
                        let typed = self.entry.trim_end();
                        let rest = typed.trim_start_matches([' ', '\t']);
                        let name = "_".repeat(typed.len() - rest.len()) + rest;
                        let name = CityName::new(&name)
                            .ok()
                            .filter(CityName::fits_record)
                            .ok_or("A city name has 1 to 15 Latin-1 characters.")?;
                        self.order(Command::RenameCity { city, name })?;
                        self.status = format!("City renamed to {}.", name.as_str());
                    }
                    Modal::Name => {
                        let Some(Decision::Founding { id, .. }) =
                            self.view().and_then(|v| v.decision)
                        else {
                            return Err("Founding decision changed".into());
                        };
                        let name = CityName::new(&self.entry)?;
                        self.modal = None;
                        self.order(Command::NameCity { decision: id, name })?;
                        self.show_new_city();
                        return Ok(());
                    }
                    Modal::Research => {
                        let Some(Decision::Research { id, .. }) =
                            self.view().and_then(|v| v.decision)
                        else {
                            return Err("Research decision changed".into());
                        };
                        self.order(Command::Research {
                            decision: id,
                            advance: self.choice.ok_or("Select a research topic explicitly")?
                                as usize,
                        })?;
                    }
                    Modal::CityUnit { unit } => {
                        match self.choice.ok_or("Choose an order explicitly")? {
                            0 => {
                                self.modal = None;
                                // Activating leaves the city, and any report behind it, for the map.
                                self.report_return = None;
                                self.action(Action::CloseCity)?;
                                self.action(Action::Unit(unit))?;
                            }
                            _ => self.confirm_disband(unit)?,
                        }
                        return Ok(());
                    }
                    Modal::Units { at, units } => {
                        let slot = self.choice.ok_or("Choose a unit explicitly")? as usize;
                        let v = self.view().ok_or("No running game")?;
                        let entity = units
                            .iter()
                            .find(|e| e.slot == slot)
                            .copied()
                            .filter(|e| v.units.contains(e))
                            .filter(|_| {
                                v.observation
                                    .units
                                    .iter()
                                    .any(|u| u.index == slot && (u.x, u.y) == at)
                            })
                            .ok_or("Unit selection changed")?;
                        self.action(Action::Unit(entity))?;
                    }
                    Modal::Airlift { unit, offers } => {
                        let slot = self.choice.ok_or("Choose a destination city explicitly")?;
                        let offer = offers
                            .iter()
                            .find(|o| o.city.slot as i32 == slot)
                            .copied()
                            .ok_or("Airlift destination changed")?;
                        if offer.airlifted {
                            return self.airlift_refusal("airlifted", Some(offer));
                        }
                        let revision = self.view().ok_or("No running game")?.revision;
                        if offer.interceptors > 0 {
                            // Game.txt @ENEMYFIGHTERS: Cancel airlift / Proceed.
                            self.open(Modal::Confirm {
                                command: Command::Airlift {
                                    unit,
                                    city: offer.city,
                                    risk: true,
                                },
                                revision,
                                label: "Enemy fighters are based near our cities. They could \
                                        intercept our air transport mission!"
                                    .into(),
                            });
                            return Ok(());
                        }
                        self.modal = None;
                        self.order(Command::Airlift {
                            unit,
                            city: offer.city,
                            risk: false,
                        })?;
                        // The report the order opened stays up.
                        return Ok(());
                    }
                    Modal::Pillage {
                        unit,
                        entries,
                        gate,
                    } => {
                        let id = self.choice.ok_or("Choose what to destroy explicitly")?;
                        let entry = entries
                            .iter()
                            .copied()
                            .find(|&e| i32::from(e) == id)
                            .ok_or("Pillage choice changed")?;
                        self.modal = None;
                        // The incident question, if any, stays up.
                        return self.pillage_go(unit, entry, gate);
                    }
                    Modal::Caravan {
                        unit,
                        to,
                        city,
                        items,
                    } => {
                        let id = self.choice.ok_or("Choose a caravan option explicitly")?;
                        let item = items
                            .iter()
                            .copied()
                            .find(|&i| i32::from(i) == id)
                            .ok_or("Caravan option changed")?;
                        self.modal = None;
                        return self.order(match item {
                            engine::caravan::HELP_WONDER => Command::HelpWonder { unit, city },
                            engine::caravan::ESTABLISH_ROUTE => {
                                Command::EstablishRoute { unit, city }
                            }
                            _ => Command::Move { unit, to },
                        });
                    }
                    Modal::Diplomat {
                        unit,
                        city,
                        items,
                        greyed,
                    } => {
                        let id = self.choice.ok_or("Choose a mission explicitly")?;
                        let mission = items
                            .iter()
                            .copied()
                            .find(|&i| i32::from(i) == id)
                            .ok_or("Mission changed")?;
                        if greyed.contains(&mission) {
                            return Err("That mission is not available here.".into());
                        }
                        self.modal = None;
                        if mission == engine::diplomat::INCITE_REVOLT {
                            let quote = self
                                .loaded
                                .as_ref()
                                .ok_or("No running game")?
                                .session
                                .preview_incite(unit, city)?;
                            return match quote {
                                Ok(quote) => {
                                    self.choice = None;
                                    self.page = 0;
                                    self.open(Modal::Incite {
                                        unit,
                                        city,
                                        price: quote.price,
                                        twice: quote.twice,
                                    });
                                    Ok(())
                                }
                                Err(why) => Err(incite_refusal(why)),
                            };
                        }
                        if mission == engine::diplomat::PLANT_NUCLEAR {
                            // The yes/no box `0x40cf90` of the handler `0x4a7247`.
                            let revision = self.view().ok_or("No running game")?.revision;
                            self.open(Modal::Confirm {
                                command: Command::DiplomatMission {
                                    unit,
                                    city,
                                    mission,
                                    sure: true,
                                },
                                revision,
                                label: "Plant a nuclear device in this city? The blast \
                                        destroys every unit around it and halves the city."
                                    .into(),
                            });
                            return Ok(());
                        }
                        if mission == engine::diplomat::STEAL_TECHNOLOGY {
                            let session = &self.loaded.as_ref().ok_or("No running game")?.session;
                            let list = session.preview_steal_list(unit, city)?;
                            let (incident, _) = session.preview_steal_questions(unit, city)?;
                            if let Some(list) = list {
                                // The Spy's STEALSPECIFIC list `0x53b26b`. (The original shows
                                // it after the escape pre-check; the engine takes the pick in
                                // the order, so the list is shown first.)
                                if list.is_empty() {
                                    return self.order(Command::StealSpecific {
                                        unit,
                                        city,
                                        advance: 0,
                                        sure: incident,
                                    });
                                }
                                self.choice = None;
                                self.page = 0;
                                self.open(Modal::StealList {
                                    unit,
                                    city,
                                    items: list.into_iter().map(|t| t as u8).collect(),
                                    incident,
                                });
                                return Ok(());
                            }
                        }
                        if mission == engine::diplomat::INDUSTRIAL_SABOTAGE {
                            let session = &self.loaded.as_ref().ok_or("No running game")?.session;
                            let list = session.preview_sabotage_list(unit, city)?;
                            let (incident, _) = session.preview_steal_questions(unit, city)?;
                            if let Some((list, danger)) = list {
                                self.choice = None;
                                self.page = 0;
                                self.open(Modal::SabotageList {
                                    unit,
                                    city,
                                    items: list.into_iter().map(|t| t as u8).collect(),
                                    incident,
                                    danger,
                                });
                                return Ok(());
                            }
                        }
                        if matches!(
                            mission,
                            engine::diplomat::STEAL_TECHNOLOGY
                                | engine::diplomat::INDUSTRIAL_SABOTAGE
                                | engine::diplomat::POISON_WATER
                        ) {
                            let (incident, hard) = self
                                .loaded
                                .as_ref()
                                .ok_or("No running game")?
                                .session
                                .preview_steal_questions(unit, city)?;
                            // STEALHARD is Steal Technology's question only.
                            let hard = hard && mission == engine::diplomat::STEAL_TECHNOLOGY;
                            if incident || hard {
                                // Game.txt INCIDENT / STEALHARD (`0x4a4c7f`, `0x411c20`).
                                let revision = self.view().ok_or("No running game")?.revision;
                                let label = if incident {
                                    "This could cause an international incident. \
                                     Continue anyway?"
                                } else {
                                    "Our agents have already robbed this city. A second \
                                     attempt is much more dangerous. Try anyway?"
                                };
                                self.open(Modal::Confirm {
                                    command: Command::DiplomatMission {
                                        unit,
                                        city,
                                        mission,
                                        sure: true,
                                    },
                                    revision,
                                    label: label.into(),
                                });
                                return Ok(());
                            }
                        }
                        return self.order(Command::DiplomatMission {
                            unit,
                            city,
                            mission,
                            sure: false,
                        });
                    }
                    Modal::StealList {
                        unit,
                        city,
                        items,
                        incident,
                    } => {
                        let id = self.choice.ok_or("Choose a technology explicitly")?;
                        let advance = items
                            .iter()
                            .copied()
                            .find(|&t| i32::from(t) == id)
                            .ok_or("That technology is not offered.")?;
                        self.modal = None;
                        if incident {
                            // Game.txt INCIDENT (`0x4a4c7f`).
                            let revision = self.view().ok_or("No running game")?.revision;
                            self.open(Modal::Confirm {
                                command: Command::StealSpecific {
                                    unit,
                                    city,
                                    advance,
                                    sure: true,
                                },
                                revision,
                                label: "This could cause an international incident. \
                                        Continue anyway?"
                                    .into(),
                            });
                            return Ok(());
                        }
                        return self.order(Command::StealSpecific {
                            unit,
                            city,
                            advance,
                            sure: false,
                        });
                    }
                    Modal::SabotageList {
                        unit,
                        city,
                        items,
                        incident,
                        danger,
                    } => {
                        let id = self.choice.ok_or("Choose an improvement explicitly")?;
                        let target = items
                            .iter()
                            .copied()
                            .find(|&t| i32::from(t) == id)
                            .ok_or("That improvement is not offered.")?;
                        self.modal = None;
                        let command = |sure| Command::SabotageSpecific {
                            unit,
                            city,
                            target,
                            sure,
                        };
                        // Game.txt INCIDENT (`0x4a4c7f`); the box `0x5d6744` of improvement 1
                        // or a pick of 8 (the engine takes both answers as one `sure`).
                        let label = if incident {
                            Some("This could cause an international incident. Continue anyway?")
                        } else if danger || target == 8 {
                            Some("This sabotage is very dangerous. Try anyway?")
                        } else {
                            None
                        };
                        if let Some(label) = label {
                            let revision = self.view().ok_or("No running game")?.revision;
                            self.open(Modal::Confirm {
                                command: command(true),
                                revision,
                                label: label.into(),
                            });
                            return Ok(());
                        }
                        return self.order(command(false));
                    }
                    Modal::Incite {
                        unit,
                        city,
                        price,
                        twice,
                    } => {
                        let pick = self.choice.ok_or("Choose how to pay explicitly")?;
                        if pick != 1 && !(pick == 2 && twice) {
                            return Err("That payment is not offered.".into());
                        }
                        let _ = price;
                        self.modal = None;
                        return self.order(Command::InciteRevolt {
                            unit,
                            city,
                            choice: pick as u8,
                        });
                    }
                    Modal::SpyUnit { unit, to } => {
                        let pick = self.choice.ok_or("Choose what the Spy does explicitly")?;
                        self.modal = None;
                        if pick == 1 {
                            return self.order(Command::BribeUnit {
                                unit,
                                to,
                                sabotage: true,
                            });
                        }
                        return self.offer_bribe(unit, to);
                    }
                    Modal::Bribe { unit, to, .. } => {
                        let pick = self.choice.ok_or("Choose whether to pay explicitly")?;
                        self.modal = None;
                        if pick != 1 {
                            self.status = "No bribe is paid.".into();
                            return Ok(());
                        }
                        return self.order(Command::BribeUnit {
                            unit,
                            to,
                            sabotage: false,
                        });
                    }
                    Modal::Crossing { unit, .. } => {
                        let map = self.choice.ok_or("Choose a map first")? as usize;
                        self.modal = None;
                        return self.order(Command::Cross { unit, map });
                    }
                    Modal::CityTransport { unit, cities } => {
                        let slot = self.choice.ok_or("Choose a city first")?;
                        let city = cities.iter().find(|c| c.0.slot as i32 == slot);
                        let city = city.ok_or("That city is not on the list")?.0;
                        self.modal = None;
                        return self.order(Command::CityTransport { unit, city });
                    }
                    Modal::Ship(asked) => {
                        let decision = asked.decision();
                        return self.answer_ship(decision);
                    }
                    Modal::Transporter { unit, .. } => {
                        let pick = self.choice.ok_or("Choose a map first")?;
                        self.modal = None;
                        return self.order(Command::BuildTransporter {
                            unit,
                            map: (pick & 15) as usize,
                            kind: (pick >> 4) as u8,
                        });
                    }
                    Modal::FindCity => {
                        let slot = self.choice.ok_or("Choose a city first")?;
                        let at = self
                            .whole_view()
                            .and_then(|v| {
                                v.observation
                                    .cities
                                    .iter()
                                    .find(|c| c.index as i32 == slot)
                                    .map(|c| (c.x, c.y, c.name.clone()))
                            })
                            .ok_or("That city is no longer known")?;
                        self.modal = None;
                        let (x, y) = self.show_map_of((at.0, at.1));
                        self.center_on(x, y);
                        self.status = format!("Showing {}.", at.2);
                        return Ok(());
                    }
                    Modal::GoTo { unit, list } => {
                        let slot = self.choice.ok_or("Choose a destination city explicitly")?;
                        let offer = list
                            .offers
                            .iter()
                            .find(|o| o.city.slot as i32 == slot)
                            .copied()
                            .ok_or("Go To destination changed")?;
                        self.modal = None;
                        self.order_whole(Command::GoTo { unit, to: offer.at })?;
                        return Ok(());
                    }
                    Modal::Production { city } => {
                        let item = self.choice.ok_or("Choose something to build first.")? as i8;
                        self.change_production(city, item)?;
                        if matches!(self.modal, Some(Modal::Switch { .. })) {
                            return Ok(());
                        }
                    }
                    Modal::Switch { city, quote, .. } => self.set_production(city, quote)?,
                    Modal::Confirm {
                        command, revision, ..
                    } => {
                        if self.view().is_none_or(|v| v.revision != revision) {
                            return Err("The game changed; inspect the action again".into());
                        }
                        let airlift = matches!(command, Command::Airlift { .. });
                        if airlift {
                            self.modal = None;
                        }
                        self.order(command)?;
                        if airlift || matches!(self.modal, Some(Modal::Notice { .. })) {
                            // Keep the order's result notice open after confirmation.
                            return Ok(());
                        }
                    }
                    Modal::Save => self.save_game()?,
                    Modal::Load => {
                        let name = self.entry.clone();
                        self.load_game(&name)?;
                    }
                }
                self.modal = None;
                self.required();
            }
            Action::Cancel if matches!(self.modal, Some(Modal::Reading(_))) => self.stop_reading(),
            Action::Cancel => {
                if matches!(self.modal, Some(Modal::Talks)) {
                    let Some(Decision::Talks { id, stage, .. }) =
                        self.view().and_then(|v| v.decision)
                    else {
                        return Err("The conversation changed".into());
                    };
                    let reply = if stage == TalksStage::Proposal {
                        TalksReply::Back
                    } else {
                        TalksReply::Leave
                    };
                    return self.reply_to_talks(id, reply);
                }
                if let Some(Modal::LongMove { unit, .. }) = self.modal {
                    // 0x550d73: any other answer than Yes clears the orders.
                    return self.answer_long_move(unit, false);
                }
                if let Some(Modal::Ransom { decision, .. }) = self.modal {
                    return self.answer_ransom(decision, false);
                }
                if let Some(Modal::Emissary { decision, .. }) = self.modal {
                    return self.answer_emissary(decision, false);
                }
                if matches!(self.modal, Some(Modal::Audience(_))) {
                    return self.say(0);
                }
                if self.route_cancel() {
                    return Ok(());
                }
                let restore_required = matches!(self.modal, Some(Modal::Save | Modal::Load))
                    || matches!(self.modal, Some(Modal::Notice { title, .. }) if title == news::GOLDEN_AGE_TITLE);
                let production_cancel = matches!(self.modal, Some(Modal::Production { .. }));
                if matches!(self.modal, Some(Modal::Name)) {
                    if let Some(Decision::Founding { id, .. }) =
                        self.view().and_then(|v| v.decision)
                    {
                        self.order(Command::CancelFound { decision: id })?;
                    }
                }
                self.modal = None;
                if restore_required {
                    self.required();
                }
                self.status = match self.view().and_then(|v| v.decision) {
                    Some(Decision::Research { .. }) => {
                        "Research is still required; reopen with Research."
                    }
                    Some(Decision::Founding { .. }) => "City naming remains pending.",
                    Some(Decision::Government { .. }) => "A government choice remains pending.",
                    Some(Decision::Rates { .. }) => "A rate review remains pending.",
                    Some(Decision::ShipPart { .. }) => {
                        "A part of the spaceship remains to be chosen."
                    }
                    Some(Decision::Talks { .. }) => "A conversation remains pending.",
                    Some(Decision::Ransom { .. }) => "The barbarians wait for your answer.",
                    Some(Decision::Emissary { .. }) => "An emissary waits for your answer.",
                    Some(Decision::Audience { .. }) => "An audience waits for your answer.",
                    Some(Decision::Script { .. }) => "The scenario waits for your answer.",
                    None if production_cancel => {
                        "Production selection cancelled; existing item unchanged."
                    }
                    None => "Cancelled.",
                }
                .into();
            }
            Action::Together(what) => self.together_does(what)?,
            Action::Recorder(key) => self.panel_does(key),
            Action::Knower(n, what) => {
                let side = match &self.modal {
                    Some(Modal::ScenarioStart(choice)) => choice.knowers().get(n).and_then(|p| {
                        let mut civs = choice.preflight.civs.iter();
                        civs.position(|c| c.civ == p.civ)
                    }),
                    _ => None,
                };
                let side = side.ok_or("This side is not in this start of the scenario")?;
                self.action(Action::ScenarioCiv(side))?;
                self.action(Action::Begin(match what {
                    brief::Knower::Play => front::Way::Together,
                    brief::Knower::Watch => front::Way::Watch,
                }))?;
            }
            Action::Begin(way) => {
                self.begin_this_way(way)?;
                self.modal = self
                    .modal
                    .take()
                    .filter(|m| !matches!(m, Modal::ScenarioStart(_)));
                self.required();
            }
            Action::End if self.proposes_the_end() => self.together_does(together::Do::Yes)?,
            Action::End => {
                let v = self.whole_view().ok_or("Start a game first")?;
                if v.phase != Phase::Human {
                    return Err("The game is not waiting for human orders".into());
                }
                if let Some(decision) = &v.decision {
                    let why = format!("The turn cannot end yet: {}", still_asked(decision));
                    self.required();
                    self.status = why;
                    return Ok(());
                }
                if v.observation
                    .units
                    .iter()
                    .any(|u| u.owner == v.observation.civ && u.moves_left > 0)
                {
                    self.open(Modal::Confirm {
                        command: Command::EndTurn,
                        revision: v.revision,
                        label: "End your turn with movable units?".into(),
                    })
                } else {
                    self.order(Command::EndTurn)?;
                }
            }
            Action::Wait => {
                let after = self.active;
                if let Some(unit) = after.filter(|&actor| {
                    self.loaded
                        .as_ref()
                        .is_some_and(|loaded| loaded.session.can_wait_in_saved_view(actor))
                }) {
                    self.order(Command::Wait { unit })?;
                } else {
                    self.active = None;
                    self.schedule_unit(after, false);
                }
            }
            Action::Skip => {
                self.order(Command::Skip {
                    unit: self.active.ok_or("Select an own unit first")?,
                })?;
            }
            Action::Fortify => {
                self.order(Command::Fortify {
                    unit: self.active.ok_or("Select an own unit first")?,
                })?;
            }
            Action::Sentry => {
                self.order(Command::Sentry {
                    unit: self.active.ok_or("Select an own unit first")?,
                })?;
            }
            Action::Disband => {
                let unit = self.active.ok_or("Select an own unit first")?;
                self.confirm_disband(unit)?;
            }
            Action::CityUnit(unit) => {
                if !self.view().is_some_and(|v| v.units.contains(&unit)) {
                    return Err("Unit selection changed".into());
                }
                self.open(Modal::CityUnit { unit });
            }
            Action::HomeCity => {
                self.order(Command::SetHomeCity {
                    unit: self.active.ok_or("Select an own unit first")?,
                })?;
            }
            Action::Unload => {
                self.order(Command::Unload {
                    unit: self.active.ok_or("Select an own unit first")?,
                })?;
            }
            Action::GoTo => {
                // The original's G is a list of cities (`0x5493c7`, #623).
                let unit = self.active.ok_or("Select an own unit first")?;
                let list = self
                    .loaded
                    .as_ref()
                    .ok_or("Start a game first")?
                    .session
                    .preview_goto_cities(unit, false)?;
                if list.offers.is_empty() {
                    // The original cancels silently with nothing to list.
                    self.status = "No city for this unit to go to.".into();
                    return Ok(());
                }
                self.choice = None;
                self.page = 0;
                self.open(Modal::GoTo { unit, list });
            }
            Action::FindCity => {
                let any = self
                    .whole_view()
                    .is_some_and(|v| !v.observation.cities.is_empty());
                if self.loaded.is_none() {
                    return Err("Start a game first".into());
                }
                if !any {
                    self.status = "No city is known yet.".into();
                    return Ok(());
                }
                self.choice = None;
                self.page = 0;
                self.open(Modal::FindCity);
            }
            Action::HiddenTerrain => {
                if self.loaded.is_none() {
                    return Err("Start a game first".into());
                }
                // Game.txt @HIDDENTERRAIN: "Close this box when finished viewing."
                self.open(Modal::Notice {
                    title: HIDDEN_TERRAIN_TITLE,
                    lines: vec!["Close this box when finished viewing.".into()],
                });
            }
            Action::GoToAll => {
                if let Some(Modal::GoTo { unit, list }) = self.modal.clone() {
                    let all = !list.show_all;
                    let list = self
                        .loaded
                        .as_ref()
                        .ok_or("No running game")?
                        .session
                        .preview_goto_cities(unit, all)?;
                    self.choice = None;
                    self.page = 0;
                    if list.offers.is_empty() {
                        self.status = "No city for this unit to go to.".into();
                        return Ok(());
                    }
                    self.modal = Some(Modal::GoTo { unit, list });
                }
            }
            Action::GoToTile => {
                if let Some(Modal::GoTo { unit, .. }) = self.modal.take() {
                    self.goto_pick = Some(unit);
                    self.status = "Go To: click the destination tile (Esc cancels).".into();
                }
            }
            Action::Paradrop => {
                let unit = self.active.ok_or("Select an own unit first")?;
                let preview = self
                    .loaded
                    .as_ref()
                    .ok_or("Start a game first")?
                    .session
                    .preview_paradrop(unit);
                match preview {
                    Ok(range) => {
                        self.paradrop_pick = Some(unit);
                        self.status = format!(
                            "Paradrop: click an empty land tile within {range} squares (Esc cancels)."
                        );
                    }
                    Err(reason) => return self.paradrop_refusal(reason),
                }
            }
            Action::Pillage => {
                let unit = self.active.ok_or("Select an own unit first")?;
                let preview = self
                    .loaded
                    .as_ref()
                    .ok_or("Start a game first")?
                    .session
                    .preview_pillage(unit);
                match preview {
                    Ok(p) if p.entries.len() >= 2 => {
                        self.choice = None;
                        self.page = 0;
                        self.open(Modal::Pillage {
                            unit,
                            entries: p.entries,
                            gate: p.gate,
                        });
                    }
                    Ok(p) => return self.pillage_go(unit, 0, p.gate),
                    Err(reason) => return self.pillage_refusal(reason),
                }
            }
            Action::Airlift => {
                let unit = self.active.ok_or("Select an own unit first")?;
                let preview = self
                    .loaded
                    .as_ref()
                    .ok_or("Start a game first")?
                    .session
                    .preview_airlift(unit);
                match preview {
                    Ok(offers) => {
                        self.choice = None;
                        self.page = 0;
                        self.open(Modal::Airlift { unit, offers });
                    }
                    Err(reason) => return self.airlift_refusal(reason, None),
                }
            }
            Action::Job(job) => {
                self.order(Command::TerrainJob {
                    unit: self.active.ok_or("Select an own unit first")?,
                    job,
                })?;
            }
            Action::Automate => {
                self.order(Command::Automate {
                    unit: self.active.ok_or("Select an own unit first")?,
                })?;
            }
            Action::Center => match self.inspect.filter(|_| !self.moving) {
                Some((x, y)) => self.center_on(x, y),
                None => self.center(),
            },
            Action::ZoomReset => self.zoom_to(1., self.anchor()),
            Action::Menu(m) => {
                if self.menu == Some(m) {
                    self.menu = None;
                } else if self.map_surface() || m == 0 && self.menu_over_question() {
                    self.menu = Some(m);
                }
                self.menu_row = None;
            }
            Action::MenuItem(m, row) => self.menu_item(m, row)?,
            Action::ScienceSort => self.science_by_name = !self.science_by_name,
            Action::FullScreen => {
                self.fullscreen = !self.fullscreen;
                self.status = if self.fullscreen {
                    "Full screen: Alt+Enter or View > Window returns to a window."
                } else {
                    "Windowed."
                }
                .into();
            }
            Action::Zoom(f) => {
                self.zoom_to(self.level() + f, self.anchor());
            }
            Action::ZoomSet(f) => {
                self.zoom_to(f, self.anchor());
            }
            Action::Events => {
                self.enhancements.hide_events = !self.enhancements.hide_events;
                let shown = if self.enhancements.hide_events {
                    "hidden; what it tells opens boxes"
                } else {
                    "shown"
                };
                self.status = match storage::save_enhancements(&self.saves, &self.enhancements) {
                    Ok(()) => format!("The list of events is {shown}."),
                    Err(why) => format!("The list of events is {shown} (not saved: {why})."),
                };
            }
            Action::Alone => self.switch_alone()?,
            Action::Grid => {
                self.grid = !self.grid;
                self.status = if self.grid {
                    "Map grid shown (Ctrl+G hides it)."
                } else {
                    "Map grid hidden."
                }
                .into();
            }
            Action::Pan(x, y) => {
                self.pan.0 += x;
                self.pan.1 += y;
                self.keep_near();
            }
            Action::Save => self.open_save()?,
            Action::Load => {
                if self.at_start() {
                    self.gallery_at = self.focus_button;
                }
                self.open_load();
            }
            Action::NewGame => self.open(Modal::NewGame),
            Action::Quit => self.open(Modal::Quit),
            Action::Activate => {
                let v = self.view().ok_or("Start a game first")?;
                let at = if self.moving {
                    self.active.and_then(|e| {
                        v.observation
                            .units
                            .iter()
                            .find(|u| u.index == e.slot)
                            .map(|u| (u.x, u.y))
                    })
                } else {
                    self.inspect
                }
                .ok_or("Inspect an own unit first")?;
                self.select_at(at)?;
            }
            Action::OpenCityAt(at) => {
                let v = self.view().ok_or("Start a game first")?;
                let city = v.observation.cities.iter().find(|c| (c.x, c.y) == at);
                let city = city.and_then(|c| v.cities.iter().find(|e| e.slot == c.index));
                self.city = Some(*city.ok_or("No own city to manage")?);
                self.modal = None;
                self.action(Action::OpenCity)?;
            }
            Action::SquareAt(at) => self.tell_square(at),
            Action::Choice => self.required(),
            Action::GreatNever => self.show_no_great_news()?,
            Action::GreatPlace => self.show_great_place(),
            Action::Unit(unit) => {
                self.clicked = Some(unit);
                if matches!(self.modal, Some(Modal::Square { .. })) {
                    self.modal = None;
                }
                let v = self.view().ok_or("Start a game first")?;
                if !v.units.contains(&unit) {
                    return Err("Unit selection changed".into());
                }
                let standing = v
                    .observation
                    .unit_orders
                    .iter()
                    .any(|&(i, o)| i == unit.slot && !engine::unit_orders::awaits_orders(o))
                    || v.automated.contains(&unit.slot);
                if standing && v.phase == Phase::Human && v.decision.is_none() {
                    // Choosing the unit to act is the original's "Clear
                    // orders." (Unit Information choice 1).
                    self.order(Command::ClearOrders { unit })?;
                }
                self.active = Some(unit);
                self.show_map_of_active();
                let v = self.view().ok_or("Start a game first")?;
                let u = v
                    .observation
                    .units
                    .iter()
                    .find(|u| u.index == unit.slot)
                    .ok_or("Unit disappeared")?;
                self.active = Some(unit);
                self.inspect = Some((u.x, u.y));
                self.moving = u.moves_left > 0 && v.phase == Phase::Human && v.decision.is_none();
                self.center();
                self.status = if self.moving {
                    "Unit activated. Moving: keypad, cursor arrows or adjacent terrain click."
                } else {
                    if u.moves_left == 0 {
                        "Unit selected; no moves remaining this turn. Viewing only."
                    } else {
                        "Unit selected for inspection; orders are currently unavailable."
                    }
                }
                .into();
            }
        }
        Ok(())
    }
    fn unit_label(&self, slot: usize) -> Option<String> {
        let u = self
            .whole_view()?
            .observation
            .units
            .into_iter()
            .find(|u| u.index == slot)?;
        let l = self.loaded.as_ref()?;
        l.resources
            .rules
            .unit_names()
            .get(usize::from(u.type_id))
            .map(|n| n.to_string())
    }
    /// The original asks first (Game.txt @DISBAND, 0x547d6b).
    fn confirm_disband(&mut self, unit: Entity) -> Result<(), String> {
        let revision = self.view().ok_or("Start a game first")?.revision;
        let name = self
            .unit_label(unit.slot)
            .unwrap_or_else(|| "this unit".into());
        let others = self
            .loaded
            .as_ref()
            .map_or(0, |l| l.session.lost_with(unit));
        self.open(Modal::Confirm {
            command: Command::Disband { unit },
            revision,
            label: disband_question(&name, others),
        });
        Ok(())
    }
    /// Whether the active unit has the settler role (Rules role 5), whose
    /// F key means Build Fortress rather than Fortify.
    fn active_is_settler(&self) -> bool {
        let (Some(loaded), Some(active)) = (self.loaded.as_ref(), self.active) else {
            return false;
        };
        let v = loaded.session.view();
        v.observation
            .units
            .iter()
            .find(|u| u.index == active.slot)
            .and_then(|u| loaded.resources.rules.unit_role(usize::from(u.type_id)))
            == Some(5)
    }
    fn step(&mut self, dx: i32, dy: i32) -> Result<(), String> {
        let v = self.view().ok_or("Start a game first")?;
        if !self.moving {
            let origin = self
                .inspect
                .or_else(|| {
                    self.active.and_then(|e| {
                        v.observation
                            .units
                            .iter()
                            .find(|u| u.index == e.slot)
                            .map(|u| (u.x, u.y))
                    })
                })
                .ok_or("Inspect a tile first")?;
            let (x, y) = (
                v.observation.wrap_x(i32::from(origin.0) + dx),
                i32::from(origin.1) + dy,
            );
            if x < 0 || y < 0 || x >= i32::from(v.observation.w2) || y >= i32::from(v.observation.h)
            {
                return Err("Inspection cursor reached the map edge".into());
            }
            self.inspect = Some((x as u16, y as u16));
            // Move the inspection cursor across the map; scroll only when its
            // diamond would leave the visible workspace.
            let px = self.pan.0 + f64::from(x) * 32. * self.zoom;
            let py = self.pan.1 + f64::from(y) * 16. * self.zoom;
            let (mx, my, mw, mh) = self.map_rect();
            self.pan.0 +=
                px.clamp(mx + 32. + 32. * self.zoom, mx + mw - 32. - 32. * self.zoom) - px;
            self.pan.1 +=
                py.clamp(my + 50. + 16. * self.zoom, my + mh - 41. - 16. * self.zoom) - py;
            self.status = format!("Viewing ({x}, {y}); A activates an own unit, V changes mode.");
            return Ok(());
        }
        let active = self.active.ok_or("Select an own unit")?;
        let u = v
            .observation
            .units
            .iter()
            .find(|u| u.index == active.slot)
            .ok_or("Unit disappeared")?;
        // Across the seam on a wrapping world (#565); a flat world's edge
        // stays closed.
        let (x, y) = (
            v.observation.wrap_x(i32::from(u.x) + dx),
            i32::from(u.y) + dy,
        );
        if x < 0 || y < 0 || x >= i32::from(v.observation.w2) || y >= i32::from(v.observation.h) {
            return Err("The map edge blocks this move.".into());
        }
        self.move_to((x as u16, y as u16))
    }
    fn move_to(&mut self, to: (u16, u16)) -> Result<(), String> {
        if let Some(modal) = self.active.and_then(|unit| self.envoy_question(unit, to)) {
            self.open(modal);
            return Ok(());
        }
        self.attack_to(to)
    }

    /// The step without the question about an envoy.
    fn attack_to(&mut self, to: (u16, u16)) -> Result<(), String> {
        let v = self.view().ok_or("Start a game first")?;
        let unit = self.active.ok_or("Select an own unit")?;
        let u = v
            .observation
            .units
            .iter()
            .find(|u| u.index == unit.slot)
            .ok_or("Selected unit disappeared")?;
        let domain = self
            .loaded
            .as_ref()
            .unwrap()
            .resources
            .rules
            .unit_domain(u.type_id as usize);
        let ship = domain == Some(2);
        let air = domain == Some(1);
        // A range-0 aircraft (a helicopter) takes cities like a land unit
        // (branch 0x54e6e8, #564).
        let fixed_wing = air
            && self
                .loaded
                .as_ref()
                .unwrap()
                .resources
                .rules
                .unit_range(u.type_id as usize)
                .unwrap_or(0)
                != 0;
        if ship {
            // Steering a ship onto land without an own city (#563).
            let offer = self
                .loaded
                .as_ref()
                .unwrap()
                .session
                .preview_landfall(unit, self.there(to));
            match offer {
                Ok(engine::transport::Landfall::Unit(_)) => {
                    // Game.txt @LANDFALL: Stay With Ships / Make Landfall.
                    self.open(Modal::Confirm {
                        command: Command::Landfall { unit, to },
                        revision: v.revision,
                        label: "Shall we disembark, Sire, and leave the ships behind?".into(),
                    });
                    return Ok(());
                }
                Ok(engine::transport::Landfall::NoMovesLeft) => {
                    return Err(
                        "Our ship cannot enter a land square, and all of the ground \
                                units on board have already moved this turn."
                            .into(),
                    );
                }
                Ok(engine::transport::Landfall::Nobody) => {
                    return Err("A ship cannot enter a land square.".into());
                }
                Err(_) => {}
            }
        }
        // A step onto an ally's city is the original's rest there, no attack
        // and no capture (#564): no confirmation either.
        if self
            .loaded
            .as_ref()
            .unwrap()
            .session
            .preview_rest(unit, self.there(to))
            .unwrap_or(false)
        {
            return self.order(Command::Move { unit, to });
        }
        // A caravan stepping onto one of its own cities meets the Caravan
        // Options menu before the step (#566, `caravan`).
        if let Some((city, items)) = self
            .loaded
            .as_ref()
            .unwrap()
            .session
            .preview_caravan(unit, self.there(to))
            .ok()
            .flatten()
        {
            self.choice = None;
            self.page = 0;
            self.open(Modal::Caravan {
                unit,
                to,
                city,
                items,
            });
            return Ok(());
        }
        // A caravan stepping onto a foreign city establishes the trade route at
        // once, before any attack (#566, `0x54cf62`): no confirmation.
        if self
            .loaded
            .as_ref()
            .unwrap()
            .session
            .preview_caravan_route(unit, self.there(to))
            .unwrap_or(false)
        {
            return self.order(Command::Move { unit, to });
        }
        // A Diplomat or Spy stepping onto a foreign city meets the Spy Options
        // menu instead of an attack (#566, `0x4a53ab`).
        if let Some((city, menu)) = self
            .loaded
            .as_ref()
            .unwrap()
            .session
            .preview_diplomat(unit, self.there(to))
            .ok()
            .flatten()
        {
            self.choice = None;
            self.page = 0;
            self.open(Modal::Diplomat {
                unit,
                city,
                items: menu.items,
                greyed: menu.greyed,
            });
            return Ok(());
        }
        // Onto units in the open it may bribe a lone one, or a Spy sabotage it (#883, `0x4a88c9`).
        if let Some((_, parley)) = self
            .loaded
            .as_ref()
            .unwrap()
            .session
            .preview_parley(unit, self.there(to))
            .ok()
            .flatten()
        {
            if parley.sabotage {
                self.choice = None;
                self.page = 0;
                self.open(Modal::SpyUnit { unit, to });
                return Ok(());
            }
            return self.offer_bribe(unit, to);
        }
        let aboard = v
            .observation
            .seen
            .get(usize::from(u.y) * usize::from(v.observation.w2 / 2) + usize::from(u.x / 2))
            .and_then(|t| t.as_ref())
            .is_some_and(|t| t.terrain & 0x0f == engine::movement::OCEAN_TERRAIN);
        let city = v
            .observation
            .cities
            .iter()
            .find(|c| c.x == to.0 && c.y == to.1 && c.owner != v.observation.civ);
        let enemy = v
            .observation
            .units
            .iter()
            .any(|u| u.x == to.0 && u.y == to.1 && u.owner != v.observation.civ);
        let ocean = v
            .observation
            .seen
            .get(usize::from(to.1) * usize::from(v.observation.w2 / 2) + usize::from(to.0 / 2))
            .and_then(|t| t.as_ref())
            .is_some_and(|t| t.terrain & 0x0f == engine::movement::OCEAN_TERRAIN);
        if enemy && ocean && domain == Some(0) {
            // The original refuses this without a message (#564).
            return Err("Ground units cannot attack at sea.".into());
        }
        let rules = &self.loaded.as_ref().unwrap().resources.rules;
        if enemy && rules.unit_attack(u.type_id as usize) == Some(0) {
            // The game would refuse it without a reason, after the box had asked for it.
            return Err("This unit cannot attack.".into());
        }
        let amphibious = self
            .loaded
            .as_ref()
            .unwrap()
            .resources
            .rules
            .unit_flags(u.type_id as usize)
            .unwrap_or(0)
            & engine::losses::FLAG_AMPHIBIOUS
            != 0;
        if enemy && aboard && domain == Some(0) && !amphibious {
            // Game.txt @AMPHIB, in our words.
            return Err(
                "Ground units must be put ashore before they fight; only Marines attack from a ship."
                    .into(),
            );
        }
        if (ship || fixed_wing) && city.is_some() && !enemy {
            // Game.txt @OCCUPY; a defended city is attacked (#635, #564).
            return Err("Only ground units may occupy an enemy city.".into());
        }
        let capture = city
            .filter(|_| !enemy)
            .and_then(|c| v.known_cities.iter().find(|e| e.slot == c.index));
        let mut command = capture.map_or(Command::Move { unit, to }, |city| Command::Occupy {
            unit,
            city: *city,
        });
        // The diplomatic-incident question a treaty with the civ raises (#564,
        // `treatymove`): an alliance refuses, any other treaty asks.
        let mut question = None;
        self.incident_asked = None;
        let step = self
            .loaded
            .as_ref()
            .unwrap()
            .session
            .preview_step(unit, self.there(to))
            .ok()
            .flatten();
        if let Some(step) = step {
            let act = if step.mask == engine::treatymove::ATTACK_MASK {
                "Attacking them"
            } else {
                "Taking their city"
            };
            match step.gate {
                engine::incident::Gate::Refused(_) => {
                    return Err(format!(
                        "They are our allies. {act} is out of the question."
                    ));
                }
                engine::incident::Gate::Ask(key) => {
                    command = match command {
                        Command::Occupy { unit, city } => Command::OccupySure { unit, city },
                        _ => Command::MoveSure { unit, to },
                    };
                    let native = self.incident_box(key, step.other);
                    self.incident_asked = native.map(|q| (command, q));
                    question = Some(incident_question(key, act));
                }
                engine::incident::Gate::Free => {}
            }
        }
        // The original attacks at once (owner, 2026-12-31: "Needing confirmation for every attack is too much"). It asks
        // before a treaty is broken and before a tired unit fights.
        let tired = enemy && self.is_tired(v.observation.movement_parts, u.moves_left);
        let ours = self.options.ask_attacks && (enemy || capture.is_some());
        if ours || tired || question.is_some() || self.enhancements.confirm_moves {
            self.open(Modal::Confirm {
                command,
                revision: v.revision,
                label: question.unwrap_or_else(|| {
                    if enemy && ship {
                        "Confirm naval attack?"
                    } else if enemy && air {
                        "Confirm air attack?"
                    } else if enemy {
                        "Confirm supported ground attack?"
                    } else if capture.is_some() {
                        "Confirm capture of the undefended city?"
                    } else {
                        "Confirm move?"
                    }
                    .into()
                }),
            });
            Ok(())
        } else {
            self.order(command)
        }
    }
    fn can_open_double_click(&self, first: u64, x: f64, y: f64) -> bool {
        let Some(g) = self.pending_city_click else {
            return false;
        };
        if !self.focused
            || self.city_open
            || !x.is_finite()
            || !y.is_finite()
            || g.first != first
            || (g.x - x).abs() > 6.
            || (g.y - y).abs() > 6.
        {
            return false;
        }
        let Some(v) = self.view() else { return false };
        if v.revision != g.session_revision
            || !v.cities.contains(&g.city)
            || !v.city_citizens.iter().any(|d| d.index == g.city.slot)
        {
            return false;
        }
        match &self.modal {
            None => true,
            Some(Modal::Units { at, .. }) => v
                .observation
                .cities
                .iter()
                .any(|c| c.index == g.city.slot && (c.x, c.y) == *at),
            _ => false,
        }
    }
    /// A square's ground and what is built on it.
    fn square_words(&self, (x, y): (u16, u16)) -> String {
        let Some(v) = self.view() else {
            return String::new();
        };
        let at = usize::from(y) * (usize::from(v.observation.w2) / 2) + usize::from(x) / 2;
        v.observation.seen.get(at).and_then(|t| *t).map_or_else(
            || format!("Unknown tile ({x}, {y})"),
            |t| {
                let name = self.ground_words(t.terrain, (x, y));
                let imp = v.observation.improvements.get(at).copied().unwrap_or(0);
                format!(
                    "{name} ({x}, {y}){}{}{}{}",
                    if t.river { " · river" } else { "" },
                    if t.road { " · road" } else { "" },
                    if t.rail { " · railroad" } else { "" },
                    improvement_words(imp)
                )
            },
        )
    }
    /// The tile at a place of the map: that of the unit or own city whose picture is there, else the ground's.
    fn square_under(&self, v: &HumanView, x: f64, y: f64) -> Option<(u16, u16)> {
        let logical = (
            (x - self.pan.0) / (32. * self.zoom),
            (y - self.pan.1) / (16. * self.zoom),
        );
        let mut best = None;
        for row in (logical.1.round() as i32 - 1)..=(logical.1.round() as i32 + 1) {
            if row < 0 || row >= i32::from(v.observation.h) {
                continue;
            }
            let col = ((logical.0 - f64::from(row & 1)) / 2.).round() as i32 * 2 + (row & 1);
            let w2 = i32::from(v.observation.w2);
            // On a wrapping world a click on a seam copy names the real tile.
            let tile_col = if v.observation.wraps {
                col.rem_euclid(w2)
            } else {
                col
            };
            if tile_col < 0 || tile_col >= w2 {
                continue;
            }
            // Beside a world that fits whole there is nothing to click.
            let at = |col: i32| self.pan.0 + f64::from(col) * 32. * self.zoom;
            if !self
                .copies(&v.observation, at(tile_col))
                .iter()
                .any(|px| (px - at(col)).abs() < 1.)
            {
                continue;
            }
            let distance = (logical.0 - f64::from(col)).abs() + (logical.1 - f64::from(row)).abs();
            if distance <= 1.0 && best.is_none_or(|(_, _, d)| distance < d) {
                best = Some((tile_col as u16, row as u16, distance));
            }
        }
        if let Some(u) = self.hit_unit(v, x, y) {
            return Some((u.x, u.y));
        } else if let Some(c) = self.hit_own_city(v, x, y) {
            return Some((c.x, c.y));
        }
        best.map(|(x, y, _): (u16, u16, f64)| (x, y))
    }
    fn map_click(&mut self, x: f64, y: f64, id: u64, drag: bool) -> Result<(), String> {
        let v = self.view().ok_or("Start a game first")?;
        let pointer = (x, y);
        let best = self.square_under(&v, x, y);
        if let Some(unit) = self.paradrop_pick.take() {
            // Paradrop pick (#564): the clicked tile is the landing target.
            let (x, y) = best.ok_or("Paradrop needs a tile on the map")?;
            self.inspect = Some((x, y));
            return self.paradrop_to(unit, (x, y));
        }
        if let Some(unit) = self.goto_pick.take() {
            // Go To pick (#562): the clicked tile is the destination.
            let (x, y) = best.ok_or("Go To needs a tile on the map")?;
            self.inspect = Some((x, y));
            return self.order(Command::GoTo { unit, to: (x, y) });
        }
        // A drag released on the unit's own tile has nowhere to walk: it
        // stays a click there (engine policy; the original's step finder
        // answers no route and clears the orders).
        let own_tile = self
            .active
            .and_then(|e| v.observation.units.iter().find(|u| u.index == e.slot))
            .map(|u| (u.x, u.y));
        if drag && self.moving && own_tile.is_some() && self.options.mouse_move && best != own_tile
        {
            if let Some(unit) = self.active {
                // The original's map drag (`0x40e83b`): the released tile is
                // the destination, with one step at once. No target check
                // beyond the map: the step finder answers for an unreachable
                // one by clearing the orders.
                let (x, y) = best.ok_or("Go To needs a tile on the map")?;
                self.inspect = Some((x, y));
                return self.order(Command::GoTo { unit, to: (x, y) });
            }
        }
        if let Some((x, y)) = best {
            self.inspect = Some((x, y));
            self.status = self.square_words((x, y));
            let own_city = v
                .observation
                .cities
                .iter()
                .find(|c| c.owner == v.observation.civ && (c.x, c.y) == (x, y))
                .and_then(|c| v.cities.iter().find(|e| e.slot == c.index))
                .copied();
            // As the original's click handler (static `0x40e3b6`): beside the waiting unit it is a step, into an own city
            // too; elsewhere it opens an own city, else takes an own unit in hand, else centres.
            let beside = self.moving
                && self.options.mouse_move
                && own_tile.is_some_and(|from| adjacent(&v.observation, from, (x, y)));
            let own_unit = (v.observation.units.iter())
                .any(|u| u.owner == v.observation.civ && (u.x, u.y) == (x, y));
            if let Some(city) = own_city {
                self.city = Some(city);
            }
            if let Some(city) = own_city.filter(|_| !beside && !self.watching()) {
                self.action(Action::OpenCity)?;
                // The second press of a double click is that, and no click in the window that has opened.
                self.pending_city_click = Some(CityClick {
                    first: id,
                    city,
                    x: pointer.0,
                    y: pointer.1,
                    session_revision: v.revision,
                });
            } else if own_unit && own_city.is_none() {
                self.select_at((x, y))?;
            } else if beside {
                self.move_to((x, y))?;
            } else if self.moving {
                self.center_on(x, y);
            }
        }
        Ok(())
    }
    fn current_choices(&self) -> Vec<(i32, String)> {
        let Some(l) = &self.loaded else {
            return Vec::new();
        };
        let v = l.session.view();
        if let Some(choices) = self.route_choices(&v) {
            return choices;
        }
        match &self.modal {
            Some(Modal::Research) => {
                if let Some(Decision::Research {
                    available, default, ..
                }) = v.decision
                {
                    available
                        .into_iter()
                        .map(|id| {
                            let mark = if default == Some(id) {
                                " (suggested)"
                            } else {
                                ""
                            };
                            (id as i32, format!("{}{mark}", self.tech_name(id)))
                        })
                        .collect()
                } else {
                    Vec::new()
                }
            }
            Some(Modal::CityUnit { unit }) => {
                let words = self.whole_view();
                let words = words.and_then(|v| self.unit_words(&v, unit.slot));
                let name = words.map_or_else(|| "the unit".into(), |w| w.title());
                vec![
                    (0, format!("Activate {name} and close city screen")),
                    (1, format!("Disband {name}")),
                ]
            }
            Some(Modal::Units { at, units }) => v
                .observation
                .units
                .iter()
                .filter(|u| {
                    (u.x, u.y) == self.there(*at)
                        && units
                            .iter()
                            .any(|e| e.slot == u.index && v.units.contains(e))
                })
                .filter_map(|u| {
                    let words = self.unit_words(&v, u.index)?;
                    Some((u.index as i32, words.title()))
                })
                .collect(),
            Some(Modal::Caravan { items, .. }) => items
                .iter()
                .map(|&i| (i32::from(i), caravan_label(i).to_string()))
                .collect(),
            Some(Modal::Pillage { entries, .. }) => entries
                .iter()
                .map(|&e| (i32::from(e), pillage_label(e).to_string()))
                .collect(),
            Some(Modal::StealList { items, .. } | Modal::Learn { items, .. }) => items
                .iter()
                .map(|&t| (i32::from(t), self.tech_name(usize::from(t))))
                .collect(),
            Some(Modal::SabotageList { items, .. }) => items
                .iter()
                .map(|&t| {
                    (
                        i32::from(t),
                        if t == 0 {
                            "Production".to_string()
                        } else {
                            self.item_name(-(t as i8))
                        },
                    )
                })
                .collect(),
            Some(Modal::SpyUnit { .. }) => {
                vec![(0, "Bribe Unit".into()), (1, "Sabotage Unit".into())]
            }
            Some(Modal::Bribe { price, .. }) => {
                vec![(0, "Forget it.".into()), (1, format!("Pay {price} gold."))]
            }
            Some(Modal::Incite { price, twice, .. }) => {
                let mut rows = vec![(1, format!("Incite a revolt for {price} gold"))];
                if *twice {
                    rows.push((
                        2,
                        format!(
                            "Pay {} gold: no diplomatic incident",
                            price.wrapping_add(*price)
                        ),
                    ));
                }
                rows
            }
            Some(Modal::Diplomat { items, greyed, .. }) => items
                .iter()
                .map(|&i| {
                    let label = diplomat_label(i);
                    let label = if greyed.contains(&i) {
                        format!("{label} (not available)")
                    } else {
                        label.to_string()
                    };
                    (i32::from(i), label)
                })
                .collect(),
            Some(Modal::Crossing { ways, .. }) => (ways.iter())
                .filter(|w| w.1)
                .map(|w| (w.0 as i32, self.map_name(w.0)))
                .collect(),
            Some(Modal::Transporter { entries, .. }) => entries.clone(),
            Some(Modal::Ship(asked)) => asked.entries.clone(),
            Some(Modal::CityTransport { cities, .. }) => (cities.iter())
                .map(|(city, label)| (city.slot as i32, label.clone()))
                .collect(),
            Some(Modal::FindCity) => {
                let mut cities: Vec<_> = v.observation.cities.iter().collect();
                cities.sort_by_cached_key(|c| (c.name.to_lowercase(), c.index));
                (cities.into_iter())
                    .map(|c| (c.index as i32, self.city_row(&v, c)))
                    .collect()
            }
            Some(Modal::GoTo { list, .. }) => list
                .offers
                .iter()
                .map(|o| {
                    let name = v
                        .observation
                        .cities
                        .iter()
                        .find(|c| c.index == o.city.slot)
                        .map_or_else(|| format!("City {}", o.city.slot), |c| c.name.clone());
                    let (map, _) = engine::several_maps::split(o.at);
                    let mut label = goto_label(&name, o.marks);
                    if map != self.map_shown {
                        label += &format!(" — {}", self.map_name(map));
                    }
                    (o.city.slot as i32, label)
                })
                .collect(),
            Some(Modal::Airlift { offers, .. }) => offers
                .iter()
                .map(|o| {
                    let name = v
                        .observation
                        .cities
                        .iter()
                        .find(|c| c.index == o.city.slot)
                        .map_or_else(|| format!("City {}", o.city.slot), |c| c.name.clone());
                    let note = if o.airlifted {
                        " · already airlifted this turn"
                    } else if o.interceptors > 0 {
                        " · enemy fighters near"
                    } else {
                        ""
                    };
                    (o.city.slot as i32, format!("{name}{note}"))
                })
                .collect(),
            Some(Modal::Production { city }) => (self.production_rows(&v, *city).into_iter())
                .map(|id| (i32::from(id), self.item_name(id)))
                .collect(),
            Some(Modal::Improvements { city }) => v
                .city_production
                .iter()
                .find(|p| p.index == city.slot && v.cities.contains(city))
                .map(|p| {
                    p.improvements
                        .iter()
                        .map(|(id, quote)| {
                            (
                                i32::from(*id),
                                match quote {
                                    Ok(q) => format!(
                                        "{} · refund {} gold",
                                        self.item_name(-(*id as i8)),
                                        q.income
                                    ),
                                    Err(why) => format!("{} · {why}", self.item_name(-(*id as i8))),
                                },
                            )
                        })
                        .collect()
                })
                .unwrap_or_default(),
            _ => Vec::new(),
        }
    }
    /// What a bribe of the unit on `to` costs, or why there is none (Game.txt @DESERT, @DESERT2,
    /// @INCORRUPTIBLE). The original says nothing where the bribe is out of the question.
    fn offer_bribe(&mut self, unit: Entity, to: (u16, u16)) -> Result<(), String> {
        use engine::bribe::Deal;
        let session = &self.loaded.as_ref().ok_or("No running game")?.session;
        let (type_id, parley) = session
            .preview_parley(unit, self.there(to))?
            .ok_or("There is no foreign unit any more.")?;
        let name = self.item_name(type_id as i8);
        match parley.deal {
            Deal::NotAlone => Err("Only a unit alone on its square can be bribed.".into()),
            Deal::NotForSale => Err(format!("{name} cannot be bribed.")),
            Deal::Incorruptible => {
                self.open(Modal::Notice {
                    title: "Civ Rules: Democracy and Bribes",
                    lines: vec!["The armed forces of a Democracy cannot be bribed.".into()],
                });
                Ok(())
            }
            Deal::Price { gold, affordable } => {
                let label = format!("{name} will desert for {gold} gold.");
                self.choice = None;
                self.page = 0;
                self.open(if affordable {
                    Modal::Bribe {
                        unit,
                        to,
                        price: gold,
                        label,
                    }
                } else {
                    Modal::Notice {
                        title: "Intelligence Advisor",
                        lines: vec![label, "We cannot pay that.".into()],
                    }
                });
                Ok(())
            }
        }
    }
    fn item_name(&self, item: i8) -> String {
        let Some(l) = &self.loaded else {
            return String::new();
        };
        if let Some(unit) = engine::scripts::unit_in_item(item) {
            l.resources
                .rules
                .unit_names()
                .get(unit)
                .unwrap_or(&"Unknown unit")
                .to_string()
        } else {
            l.resources
                .rules
                .section("IMPROVE")
                .and_then(|s| s.rows.get((-i32::from(item)) as usize))
                .and_then(|r| r.first())
                .cloned()
                .unwrap_or_else(|| format!("Improvement {}", -i32::from(item)))
        }
    }
    fn tech_name(&self, id: usize) -> String {
        if let Some(l) = &self.loaded {
            if l.resources.profile == "Open demo + Isotrident" {
                if let Some(name) = DEMO_TECH_NAMES.get(id) {
                    return (*name).into();
                }
            }
            if let Some(tech) = l.resources.rules.tech_defs().get(id) {
                return tech.name.clone();
            }
        }
        format!("Advance {id}")
    }

    fn entry_meta(&self) -> Option<Entry> {
        if self.at_start() {
            if self.stage == gallery::Stage::Gallery {
                return self.folder_entry();
            }
            let (value, x, y, w) = match self.editing.as_str() {
                "home" => (&self.home, 100., 146., 824.),
                "seed" => (&self.seed, 690., 274., 234.),
                _ => return None,
            };
            return Some(Entry {
                id: self.editing.clone(),
                value: value.clone(),
                x: x + self.dx(),
                y,
                w,
                h: 34.,
                all: false,
            });
        }
        match self.modal {
            Some(Modal::Wizard) if self.wizard.as_ref().is_some_and(|w| w.step().is_typed()) => {
                Some(Entry {
                    id: format!("dialog-{}", self.modal_id),
                    value: self.entry.clone(),
                    x: 212. + self.dx(),
                    y: self.wizard.as_ref().map_or(230., |w| w.places().rows + 30.),
                    w: 600.,
                    h: 42.,
                    all: false,
                })
            }
            Some(
                Modal::Name
                | Modal::Rename { .. }
                | Modal::GoToTurn
                | Modal::Save
                | Modal::Load
                | Modal::Together(together::Sheet::Remark),
            ) => Some(Entry {
                all: matches!(self.modal, Some(Modal::Save | Modal::Load)),
                id: format!("dialog-{}", self.modal_id),
                value: self.entry.clone(),
                x: 212. + self.dx(),
                y: match self.modal {
                    Some(Modal::Load) => 152.,
                    _ => 230.,
                },
                w: 600.,
                h: match self.modal {
                    Some(Modal::Load) => 34.,
                    _ => 42.,
                },
            }),
            Some(Modal::ScenarioStart(ref choice)) if choice.page == brief::Page::Leader => {
                Some(Entry {
                    id: format!("dialog-{}", self.modal_id),
                    value: self.entry.clone(),
                    x: choice.across().0 + 32. + self.dx(),
                    y: 230.,
                    w: 600.,
                    h: 42.,
                    all: false,
                })
            }
            _ => None,
        }
    }
    /// Every button of the current screen. Dialogs, the city window and setup
    /// keep their 1024-wide layout and are centred on a wider stage (#321).
    fn buttons(&self) -> Vec<Button> {
        let mut b = self.screen_buttons();
        if self.centred() {
            let dx = self.dx();
            for button in &mut b {
                button.x += dx;
            }
        }
        b
    }
    /// Whether View > Show Hidden Terrain's box is open.
    fn hidden_terrain(&self) -> bool {
        matches!(&self.modal, Some(Modal::Notice { title, .. }) if *title == HIDDEN_TERRAIN_TITLE)
    }
    /// Its place, before a wide stage's centring: small and in the map's lower right corner, so that
    /// the land can be seen. Game.txt gives it `@width=250`, `@x=-4` and `@y=-4`; that a negative
    /// place counts from the right and the bottom edge is our reading.
    fn hidden_terrain_rect(&self) -> (f64, f64, f64, f64) {
        let ((mx, my, mw, mh), (w, h)) = (self.map_rect(), (250., 104.));
        (mx + mw - w - 4. - self.dx(), my + mh - h - 4., w, h)
    }
    /// Whether the game on the screen has come to its end.
    fn is_over(&self) -> bool {
        self.view().is_some_and(|v| {
            matches!(
                v.phase,
                Phase::GameOver | Phase::Eliminated | Phase::TurnLimit
            )
        })
    }
    /// A window of a list or a form, before a wide stage's centring.
    fn window_of(&self, modal: &Modal) -> (f64, f64, f64, f64) {
        if ledger::Page::of(modal).is_some() || matches!(modal, Modal::Pedia { .. }) {
            return ledger::WINDOW;
        }
        if self.whole_page() {
            return (-self.dx(), 0., self.stage_w, 768.);
        }
        let (x, w) = match modal {
            Modal::ScenarioStart(choice) if !choice.seats_open => choice.across(),
            Modal::ShipView(view) => view.across(),
            Modal::Production { .. } => production::ACROSS,
            _ => (180., 664.),
        };
        let (y, h) = match modal {
            Modal::Production { .. } => production::DOWN,
            Modal::Wizard => (self.wizard.as_ref()).map_or((105., 550.), |w| w.places().down()),
            _ => (105., 550.),
        };
        (x, y, w, h)
    }
    /// The open box or window, where it is on the stage.
    fn box_rect(&self) -> Option<(f64, f64, f64, f64)> {
        let modal = self.modal.as_ref()?;
        if let Some(rect) = self.asked_rect() {
            return Some(rect);
        }
        if let Modal::Square { at } = modal {
            return Some(self.square_rect(*at));
        }
        if matches!(modal, Modal::Chart) {
            return Some(self.large_rect());
        }
        let (x, y, w, h) = if self.hidden_terrain() {
            self.hidden_terrain_rect()
        } else {
            self.window_of(modal)
        };
        Some((x + self.dx(), y, w, h))
    }
    fn screen_buttons(&self) -> Vec<Button> {
        if let Some(Modal::Square { at }) = self.modal {
            return self.square_buttons(at);
        }
        if matches!(self.modal, Some(Modal::Chart)) {
            return self.large_screen_buttons();
        }
        if let Some(buttons) = self.sheet_buttons() {
            return buttons;
        }
        let mut b = Vec::new();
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
        if matches!(self.modal, Some(Modal::Wizard)) {
            return self.wizard_buttons();
        }
        if self.hidden_terrain() {
            let (x, y, ..) = self.hidden_terrain_rect();
            let label = "Close [Enter]".into();
            add(x + 16., y + 66., 218., 28., label, Action::Accept);
            return b;
        }
        if let Some(modal) = &self.modal {
            let keys_y = match modal {
                Modal::Production { .. } => production::ACCEPT_Y,
                _ => 595.,
            };
            // The ten reports have a frame of their own; the last two buttons are Enter's and Esc's, as everywhere.
            if let Some(page) = ledger::Page::of(modal) {
                let mut buttons = self.ledger_buttons(page);
                let accept = buttons.pop();
                buttons.extend(self.route_buttons(modal));
                buttons.extend(self.report_buttons());
                buttons.extend(accept);
                buttons.push(self.ledger_close());
                return self.asking_buttons(buttons);
            }
            match modal {
                Modal::Production { .. } => {
                    for rb in self.production_buttons() {
                        add(rb.x, rb.y, rb.w, rb.h, rb.label, rb.action);
                    }
                }
                Modal::Units { .. } => {
                    for rb in self.stack_buttons() {
                        add(rb.x, rb.y, rb.w, rb.h, rb.label, rb.action);
                    }
                }
                Modal::Research
                | Modal::Goal
                | Modal::Government { .. }
                | Modal::CityUnit { .. }
                | Modal::Airlift { .. }
                | Modal::GoTo { .. }
                | Modal::FindCity
                | Modal::Crossing { .. }
                | Modal::Transporter { .. }
                | Modal::Ship(_)
                | Modal::CityTransport { .. }
                | Modal::Caravan { .. }
                | Modal::Diplomat { .. }
                | Modal::Incite { .. }
                | Modal::SpyUnit { .. }
                | Modal::Bribe { .. }
                | Modal::StealList { .. }
                | Modal::Learn { .. }
                | Modal::SabotageList { .. }
                | Modal::Pillage { .. }
                | Modal::Improvements { .. } => {
                    let choices = self.current_choices();
                    // Page buttons only when the list is longer than a page (#284).
                    let paged = choices.len() > 12;
                    for (row, (id, label)) in choices
                        .into_iter()
                        .skip(self.page * 12)
                        .take(12)
                        .enumerate()
                    {
                        add(
                            212.,
                            170. + row as f64 * 29.,
                            600.,
                            27.,
                            format!(
                                "{} {label}",
                                if self.choice == Some(id) {
                                    "●"
                                } else {
                                    "○"
                                }
                            ),
                            Action::Choose(id),
                        );
                    }
                    if paged {
                        add(212., 529., 120., 28., "Previous".into(), Action::Page(-1));
                        add(352., 529., 120., 28., "Next page".into(), Action::Page(1));
                    }
                    if let Modal::GoTo { list, .. } = modal {
                        // Game.txt @GOTO's one button, a toggle.
                        let label = if list.show_all {
                            "● All Players"
                        } else {
                            "○ All Players"
                        };
                        add(492., 529., 150., 28., label.into(), Action::GoToAll);
                        add(
                            652.,
                            529.,
                            160.,
                            28.,
                            "Pick on map".into(),
                            Action::GoToTile,
                        );
                    }
                }
                Modal::Load => {
                    for b in self.load_buttons() {
                        add(b.x, b.y, b.w, b.h, b.label, b.action);
                    }
                }
                _ => (),
            }
            for rb in self
                .route_buttons(modal)
                .into_iter()
                .chain(self.report_buttons())
                .chain(self.pedia_buttons())
                .chain(self.scenario_buttons(modal))
                .chain(self.ending_buttons(modal))
                .chain(match modal {
                    Modal::ShipView(view) => self.ship_view_buttons(view),
                    Modal::Audience(asked) => self.audience_buttons(asked),
                    Modal::Great(news) => self.great_buttons(news),
                    _ => Vec::new(),
                })
                .chain(self.script_buttons(modal))
            {
                add(rb.x, rb.y, rb.w, rb.h, rb.label, rb.action);
            }
            if matches!(
                modal,
                Modal::Name
                    | Modal::Research
                    | Modal::Government { .. }
                    | Modal::Learn { .. }
                    | Modal::Talks
                    | Modal::LongMove { .. }
                    | Modal::Ransom { .. }
                    | Modal::Emissary { .. }
                    | Modal::Envoy { .. }
                    | Modal::Audience(_)
                    | Modal::Script(_)
            ) || matches!(
                modal,
                Modal::Rates {
                    review: Some(_),
                    ..
                }
            ) {
                add(622., 120., 190., 30., "Save game".into(), Action::Save);
                // Required government/rate decisions cannot be dismissed, so a
                // saved checkpoint must stay loadable from them.
                if matches!(modal, Modal::Research) {
                    add(
                        480.,
                        120.,
                        134.,
                        30.,
                        "Civilopedia".into(),
                        Action::PediaFor,
                    );
                }
                if !matches!(modal, Modal::Name | Modal::Research) {
                    add(480., 120., 134., 30., "Load game".into(), Action::Load);
                }
            }
            // A scenario's start box has its own.
            let own = matches!(modal, Modal::ScenarioStart(choice) if !choice.seats_open);
            if !own
                && !matches!(modal,Modal::Purchase {quote,..} if quote.price > quote.treasury)
                && !matches!(
                    modal,
                    Modal::Scenarios
                        | Modal::OriginalSaves
                        | Modal::OriginalSaveReport { .. }
                        | Modal::Talks
                        | Modal::ShipView(_)
                        | Modal::Retire(_)
                        | Modal::OtherEdition { .. }
                        | Modal::Switch { .. }
                        | Modal::LongMove { .. }
                        | Modal::Ransom { .. }
                        | Modal::Emissary { .. }
                        | Modal::Envoy { .. }
                        | Modal::Audience(_)
                        | Modal::Script(_)
                        | Modal::Ending(_)
                )
            {
                add(
                    212.,
                    keys_y,
                    240.,
                    40.,
                    match modal {
                        Modal::Rates { review: None, .. } => "Apply [Enter]",
                        Modal::Rates { .. } => "Apply rates [Enter]",
                        Modal::Revolution => "Yes, revolt [Enter]",
                        Modal::GoToTurn => "Go [Enter]",
                        Modal::Reading(r) if !r.last() => "Next [Enter]",
                        Modal::Reading(_) => "Close [Enter]",
                        Modal::Science
                        | Modal::Notice { .. }
                        | Modal::Great(_)
                        | Modal::Help
                        | Modal::Contacts
                        | Modal::PickMusic
                        | Modal::Messages
                        | Modal::Settings
                        | Modal::CityReports
                        | Modal::Colours
                        | Modal::Options => "Close [Enter]",
                        Modal::Report { .. } => "Open city [Enter]",
                        // Game.txt @FINDCITY's button.
                        Modal::FindCity => "Zoom To City [Enter]",
                        Modal::Pedia { reading: false, .. } => "Read [Enter]",
                        Modal::Pedia {
                            back: Some(back), ..
                        } if back.modal.is_none() => "Close [Enter]",
                        Modal::Pedia {
                            back: Some(back), ..
                        } if matches!(back.modal, Some(Modal::Pedia { .. })) => {
                            "To the page before [Enter]"
                        }
                        Modal::Pedia {
                            back: Some(back), ..
                        } if matches!(back.modal, Some(Modal::Production { .. })) => {
                            "Back to the list [Enter]"
                        }
                        Modal::Pedia { back: Some(_), .. } => "Back to research [Enter]",
                        Modal::Pedia { .. } => "Back to list [Enter]",
                        Modal::ScenarioStart(choice) if choice.seats_open => match choice.given {
                            true => "Watch [Enter]",
                            false => "Done [Enter]",
                        },
                        Modal::WorldSeats => "Watch [Enter]",
                        // Game.txt @LANDFALL's choices (#563).
                        Modal::Confirm {
                            command: Command::Landfall { .. },
                            ..
                        } => "Make Landfall [Enter]",
                        // Game.txt @ENEMYFIGHTERS' choices (#564).
                        Modal::Confirm {
                            command:
                                Command::Airlift { .. }
                                | Command::Paradrop { .. }
                                | Command::Pillage { .. },
                            ..
                        } => "Proceed [Enter]",
                        Modal::Save => "Save [Enter]",
                        Modal::Load => "Load [Enter]",
                        _ => "Accept [Enter]",
                    }
                    .into(),
                    Action::Accept,
                );
            }
            if matches!(modal, Modal::Reading(r) if !r.first()) {
                add(462., 595., 90., 40., "Back [←]".into(), Action::Page(-1));
            }
            if matches!(modal, Modal::GoToTurn) {
                let (matters, end) = (watch::Key::Matters, watch::Key::End);
                let label = "To the next thing that matters [N outside this box]";
                add(212., 400., 600., 40., label.into(), Action::Watch(matters));
                let label = "To the end of the scenario [End outside this box]";
                add(212., 450., 600., 40., label.into(), Action::Watch(end));
            }
            // A required government choice has no cancel button (owner decision).
            if !own
                && !matches!(
                    modal,
                    Modal::Government { .. }
                        | Modal::Learn { .. }
                        | Modal::Talks
                        | Modal::ShipView(_)
                        | Modal::Retire(_)
                        | Modal::OtherEdition { .. }
                        | Modal::Switch { .. }
                        | Modal::LongMove { .. }
                        | Modal::Ransom { .. }
                        | Modal::Emissary { .. }
                        | Modal::Envoy { .. }
                        | Modal::Audience(_)
                        | Modal::Script(_)
                        | Modal::Ending(_)
                )
            {
                add(
                    572.,
                    keys_y,
                    240.,
                    40.,
                    match modal {
                        Modal::Confirm {
                            command: Command::Landfall { .. },
                            ..
                        } => "Stay With Ships [Esc]",
                        Modal::Confirm {
                            command: Command::Airlift { .. },
                            ..
                        } => "Cancel airlift [Esc]",
                        Modal::Confirm {
                            command: Command::Paradrop { .. },
                            ..
                        } => "Cancel drop [Esc]",
                        Modal::Confirm {
                            command: Command::Pillage { .. },
                            ..
                        } => "Cancel pillage [Esc]",
                        Modal::Rates { review: None, .. } => "Discard [Esc]",
                        Modal::Rates { .. } => "Reset split [Esc]",
                        Modal::Goal
                        | Modal::ScenarioStart(_)
                        | Modal::WorldSeats
                        | Modal::OriginalSaveReport { .. } => "Back [Esc]",
                        Modal::Scenarios | Modal::OriginalSaves => "Close [Esc]",
                        Modal::Science
                        | Modal::Notice { .. }
                        | Modal::Great(_)
                        | Modal::Reading(_)
                        | Modal::Help
                        | Modal::Contacts
                        | Modal::PickMusic
                        | Modal::Messages
                        | Modal::Settings
                        | Modal::CityReports
                        | Modal::Colours
                        | Modal::Options
                        | Modal::Report { .. }
                        | Modal::Pedia { reading: false, .. } => "Close [Esc]",
                        Modal::Pedia { .. } => "Back [Esc]",
                        _ => "Cancel [Esc]",
                    }
                    .into(),
                    Action::Cancel,
                );
            }
            // The Civilopedia has the window of the reports.
            if matches!(modal, Modal::Pedia { .. }) {
                for b in &mut b {
                    match b.action {
                        Action::Accept => (b.x, b.y, b.h) = (ledger::LEFT, ledger::KEYS_Y, 36.),
                        Action::Cancel => {
                            let x = ledger::LEFT + ledger::WIDE - 240.;
                            (b.x, b.y, b.h) = (x, ledger::KEYS_Y, 36.);
                        }
                        _ => (),
                    }
                }
            }
            return self.asking_buttons(b);
        }
        if self.city_open {
            return self.city_buttons();
        }
        if self.loaded.is_none() {
            return match self.stage {
                gallery::Stage::Gallery => self.gallery_buttons(),
                _ => self.page_buttons(),
            };
        }
        if self.filming() {
            return b;
        }
        // Decision 0009 / #439: every map-screen command lives in the menu
        // bar; the top band keeps the stack under the cursor, the end-of-turn
        // slot and the overview's scroll keys.
        if let Some(v) = self.view() {
            for cb in self.band_buttons(&v) {
                add(cb.x, cb.y, cb.w, cb.h, cb.label, cb.action);
            }
            let panel = self.teller_buttons().into_iter();
            for cb in panel.chain(self.plan_buttons()) {
                add(cb.x, cb.y, cb.w, cb.h, cb.label, cb.action);
            }
        }
        if self.notice_overlay() {
            let (_, (x, y, w, h)) = self.notice_overlay_rect();
            add(
                x + 16.,
                y + h - 38.,
                170.,
                28.,
                "Open messages".into(),
                Action::Messages,
            );
            add(
                x + w - 136.,
                y + h - 38.,
                120.,
                28.,
                "Dismiss".into(),
                Action::DismissNotices,
            );
        }
        for mb in self.menu_buttons() {
            add(mb.x, mb.y, mb.w, mb.h, mb.label, mb.action);
        }
        // The last, so that Enter begins with none of them.
        let small = self
            .view()
            .map_or_else(Vec::new, |v| self.overview_buttons(&v));
        for cb in small {
            add(cb.x, cb.y, cb.w, cb.h, cb.label, cb.action);
        }
        b
    }
    /// The others move, or a watched game goes on: an adapter sends ticks. A frame says it as well, for much more work.
    #[cfg(any(test, feature = "desktop"))]
    fn ticks(&self) -> bool {
        if self.watching() {
            return self.watch_running();
        }
        if self.program_ticks() || self.great_news_passes() {
            return true;
        }
        self.opponent_work_running() && self.view().is_some_and(|v| v.phase == Phase::Opponents)
    }
    pub fn frame(&self) -> Frame {
        self.paint_by_scheme();
        if self.closed {
            return Frame {
                page: self.page_colours(),
                revision: self.revision,
                phase: "Closed".into(),
                advancing: false,
                city_click: None,
                turn: None,
                draws: vec![
                    rect(0., 0., self.stage_w, 768., style::bg()),
                    text(
                        100. + self.dx(),
                        200.,
                        "Client closed. Launch again to resume a saved checkpoint.",
                        style::TYPE_TITLE,
                        style::text_bright(),
                    ),
                ],
                entry: None,
                status: self.status.clone(),
                assets: "none".into(),
                width: self.stage_w,
                fullscreen: self.fullscreen,
                watching: false,
                ticks: false,
                plays_on: false,
                typing: false,
                film: false,
                alone: false,
                wait: 0,
                play: None,
                gone: 0,
                tips: Vec::new(),
                lit: Vec::new(),
                route: Vec::new(),
                sounds: Vec::new(),
                drums: None,
                volume: 0,
                music: None,
                music_volume: 0,
                hand: None,
            };
        }
        let mut draws = vec![rect(0., 0., self.stage_w, 768., style::bg())];
        let title: String = self.loaded.as_ref().map_or_else(
            || "ToT Engine".to_string(),
            |l| {
                let scenario = l
                    .resources
                    .profile
                    .strip_prefix(crate::resources::SCENARIO_PROFILE)
                    .map(|p| {
                        let file = p.rsplit('/').next().unwrap_or(p);
                        let stem = file.rsplit_once('.').map_or(file, |(s, _)| s);
                        // Whose game it is; nobody's when it is watched.
                        let own = l.session.view().observation.civ;
                        let people = l.session.names_of(own).plural;
                        if self.watching() || people.is_empty() {
                            format!("ToT Engine — {stem}")
                        } else {
                            format!("ToT Engine — {stem} · {people}")
                        }
                    });
                let tribe = self.tribe_name();
                let name = if let Some(name) = &scenario {
                    name.as_str()
                } else if let Some(tribe) = &tribe {
                    tribe.as_str()
                } else if l.resources.profile.starts_with("Open demo") {
                    "ToT Engine — Open demo / Isotrident"
                } else if l.resources.isotrident.is_some() {
                    "ToT Engine — ToT rules / Isotrident"
                } else {
                    "ToT Engine — Original rules"
                };
                // The current round in the title keeps the turn visible
                // through opponent phases (#283).
                // Scenario dates read as the original writes them (#330).
                self.title_line(name)
            },
        );
        // Layout B (#310/#314): with a game loaded the title sits at the right
        // end of the menu bar, over the map and the city window alike; setup
        // keeps the large title.
        let map_screen = self.loaded.is_some();
        let view = self.view();
        if let Some(v) = &view {
            if self.filming() && !self.city_open {
                draws.push(rect(0., 0., self.stage_w, 768., style::inset()));
                self.map_draw(&mut draws, v);
                if !self.watching() {
                    draws.push(Draw::MapEnd);
                }
                self.watch_draw(&mut draws, v);
            } else {
                // Decision 0009 / #439: the original's top band over a
                // full-width map. The band replaces the provisional right
                // column; the map's stone surround stays visible at the
                // edges.
                draws.push(style::stone(
                    (
                        0.,
                        self.frame_top() - 4.,
                        self.stage_w,
                        768. - self.frame_top() + 4.,
                    ),
                    "panel-mid",
                ));
                let (mx, my, mw, mh) = self.map_rect();
                draws.push(rect(mx, my, mw, mh, style::unseen()));
                draws.push(rect(mx, my, mw, 1., style::band_edge()));
                draws.push(rect(mx, my, 1., mh, style::band_edge()));
                draws.push(rect(mx, my + mh - 1., mw, 1., style::rim()));
                draws.push(rect(mx + mw - 1., my, 1., mh, style::rim()));
                draws.push(rect(mx + 1., my + 1., mw - 2., 1., style::unseen_edge()));
                self.map_draw(&mut draws, v);
                if !self.watching() {
                    draws.push(Draw::MapEnd);
                }
                self.watch_draw(&mut draws, v);
                if self.watching_map() {
                    self.frame_draw(&mut draws);
                } else if self.alone() {
                    self.edge_draw(&mut draws, v);
                } else {
                    self.band_draw(&mut draws, v);
                }
                self.bars_draw(&mut draws, v);
                self.dock_draw(&mut draws);
                self.teller_draw(&mut draws);
                self.side_draw(&mut draws, v);
                self.plan_draw(&mut draws);
                self.strip_draw(&mut draws, v);
                if self.city_open {
                    // Decision 0009 / #439: the original's city window floats over the map screen. The map stays in view
                    // around it, darkened; the window covers the band's lower part, and stone stands beside it there, on
                    // a line of the band's text, so that no half prompt peeks out.
                    draws.push(style::stone(
                        (
                            0.,
                            city::CITY_TOP,
                            self.band_end(),
                            self.frame_top() - city::CITY_TOP,
                        ),
                        "panel-mid",
                    ));
                    let (top, w) = (chrome::MENU_H, self.stage_w);
                    draws.push(rect(0., top, w, 768. - top, style::veil()));
                    let start = draws.len();
                    self.city_draw(&mut draws, v);
                    shift(&mut draws[start..], self.city_dx());
                }
                self.menu_bar_draw(&mut draws, &title);
            }
        } else if self.modal.is_some() {
            self.backdrop(&mut draws);
        } else if self.stage == gallery::Stage::Gallery {
            self.gallery_draws(&mut draws);
        } else {
            self.page_draws(&mut draws);
        }
        let modal_start = draws.len();
        if let (true, Some(Modal::Notice { title, lines })) = (self.hidden_terrain(), &self.modal) {
            let (x, y, w, h) = self.hidden_terrain_rect();
            style::modal(&mut draws, x, y, w, h, self.loaded.is_some());
            draws.push(text(
                x + 16.,
                y + 10.,
                title,
                style::TYPE_BODY,
                style::text_bright(),
            ));
            for line in lines {
                draws.push(text(
                    x + 16.,
                    y + 38.,
                    line,
                    style::TYPE_SMALL,
                    style::text(),
                ));
            }
        } else if self.asking_draw(&mut draws)
            || self.told_square_draw(&mut draws)
            || self.large_draw(&mut draws)
            || self.sheet_draw(&mut draws)
        {
        } else if let Some(modal) = &self.modal {
            let page = ledger::Page::of(modal);
            let (x, y, w, h) = self.window_of(modal);
            style::modal(&mut draws, x, y, w, h, self.loaded.is_some());
            let wizard_title = self.wizard.as_ref().map(|w| w.title()).unwrap_or_default();
            let title: String = match modal {
                // Game.txt @GOTO: the title names the unit.
                Modal::GoTo { unit, .. } => {
                    let name = self
                        .view()
                        .and_then(|v| {
                            v.observation
                                .units
                                .iter()
                                .find(|u| u.index == unit.slot)
                                .map(|u| self.item_name(u.type_id as i8))
                        })
                        .unwrap_or_else(|| "this unit".into());
                    format!("Select Destination for {name}")
                }
                _ => match modal {
                    // It has a frame of its own.
                    Modal::Together(_) => "",
                    Modal::Name => "Name your city",
                    Modal::Rename { .. } => "Rename city",
                    Modal::GoToTurn => "Go to a turn",
                    Modal::Research => "Choose research",
                    Modal::Rates { review: None, .. } => "Tax, luxury and science rates",
                    Modal::Rates { .. } => "Review your rates",
                    Modal::Revolution => "Revolution",
                    Modal::Government { .. } => "Choose a government",
                    Modal::Science => "Science advisor",
                    Modal::Notice { title, .. } => title,
                    Modal::Great(news) => &news.title,
                    Modal::Reading(_) => "Message",
                    Modal::Help => "Keys",
                    Modal::Contacts => "Foreign Minister",
                    // Game.txt @PICKMUSICTOT.
                    Modal::PickMusic => "Select Music",
                    Modal::Talks => "Peace talks",
                    Modal::Messages => "Messages",
                    Modal::Settings => "Enhancements (optional, off by default)",
                    Modal::Options => "Game options",
                    Modal::CityReports => "City report options",
                    Modal::Colours => "Colours",
                    Modal::Report { .. } => "Reports",
                    Modal::Pedia { .. } => "Civilopedia",
                    Modal::Goal => "Choose a research goal",
                    Modal::Production { .. } => "Choose production",
                    Modal::Improvements { .. } => "Improvements — select a building to sell",
                    Modal::Purchase { .. } => "Confirm purchase",
                    Modal::Sale { .. } => "Confirm improvement sale",
                    Modal::CityUnit { .. } => "Unit Information",
                    Modal::Units { .. } => "Activate a unit",
                    Modal::Airlift { .. } => "Select Target City For Airlift",
                    Modal::GoTo { .. } => "Select Destination",
                    // Game.txt @FINDCITY's title.
                    Modal::Crossing { .. } => "Destination Map",
                    Modal::Transporter { .. } => "Transporter Destination",
                    Modal::Ship(asked) => &asked.title,
                    // They draw their own.
                    Modal::ShipView(_) | Modal::Square { .. } | Modal::Chart => "",
                    // Game.txt @TRANSPORTERSELECT.
                    Modal::CityTransport { .. } => "Select Target City For Transport",
                    Modal::FindCity => "Where in the heck is . . .",
                    // Game.txt @CARAVANMENU.
                    Modal::Caravan { .. } => "Caravan Options",
                    // Game.txt @SPYMENU's title.
                    Modal::Diplomat { .. } => "Spy Options",
                    Modal::Incite { .. } => "Incite a Revolt",
                    Modal::SpyUnit { .. } => "Spy Options",
                    Modal::Bribe { label, .. } => label,
                    Modal::StealList { .. } => "Which technology should we steal?",
                    Modal::Learn { .. } => "Choose an advance",
                    Modal::SabotageList { .. } => "Which improvement should we sabotage?",
                    // Game.txt @PILLAGEWHAT.
                    Modal::Pillage { .. } => "What should we destroy?",
                    Modal::Confirm { label, .. } => label,
                    Modal::Save => "Save game",
                    Modal::Load => "Load game",
                    Modal::Scenarios => "Open scenario (experimental)",
                    Modal::ScenarioStart(choice) if choice.seats_open => "Who plays whom",
                    Modal::WorldSeats => "Who plays whom",
                    // Drawn with the rest of the box.
                    Modal::ScenarioStart(_) => "",
                    Modal::OriginalSaves => "Inspect ToT save / scenario",
                    Modal::OriginalSaveReport { .. } => "ToT save inspection",
                    Modal::NewGame => "Start a new game? Unsaved progress will be lost.",
                    Modal::Quit => "Close client? Save first if you want to resume.",
                    Modal::Wizard => &wizard_title,
                    Modal::Retire(question)
                    | Modal::OtherEdition { question, .. }
                    | Modal::Switch { question, .. }
                    | Modal::LongMove { question, .. }
                    | Modal::Ransom { question, .. }
                    | Modal::Emissary { question, .. }
                    | Modal::Envoy { question, .. } => &question.title,
                    Modal::Script(asked) => &asked.title,
                    Modal::Audience(asked) => &asked.title,
                    Modal::Ending(screen) => screen.title,
                }
                .to_string(),
            };
            let typed = format!("You typed: {} · Backspace takes a letter back", self.typed);
            let (left, top) = match modal {
                Modal::Production { .. } => (production::LEFT, production::DOWN.0 + 20.),
                Modal::Wizard => (
                    212.,
                    self.wizard.as_ref().map_or(125., |w| w.places().title),
                ),
                Modal::Pedia { .. } => (ledger::LEFT, ledger::TITLE_Y),
                _ => (212., 125.),
            };
            match page {
                Some(page) => self.ledger_draws(page, &mut draws),
                None => draws.push(text(
                    left,
                    top,
                    &title,
                    style::TYPE_TITLE,
                    style::text_bright(),
                )),
            }
            if matches!(modal, Modal::Rename { .. }) {
                draws.push(text(
                    212.,
                    200.,
                    "New city name (up to 15 characters):",
                    style::TYPE_SMALL,
                    style::text(),
                ));
            }
            if matches!(modal, Modal::GoToTurn) {
                for (i, line) in self.turn_box_lines().iter().enumerate() {
                    let y = if i == 0 { 200. } else { 262. + 24. * i as f64 };
                    draws.push(text(212., y, line, style::TYPE_SMALL, style::text()));
                }
            }
            self.wizard_draws(&mut draws);
            self.route_draws(modal, &mut draws);
            self.report_draws(&mut draws);
            self.pedia_draws(&mut draws);
            if let (Modal::Production { city }, Some(item)) = (modal, self.choice) {
                self.production_choice_draws(&mut draws, *city, item as i8);
            }
            if matches!(
                modal,
                Modal::Research
                    | Modal::Production { .. }
                    | Modal::CityUnit { .. }
                    | Modal::Units { .. }
                    | Modal::Airlift { .. }
                    | Modal::GoTo { .. }
                    | Modal::FindCity
                    | Modal::Crossing { .. }
                    | Modal::Transporter { .. }
                    | Modal::Ship(_)
                    | Modal::CityTransport { .. }
                    | Modal::Caravan { .. }
                    | Modal::Diplomat { .. }
                    | Modal::Incite { .. }
                    | Modal::SpyUnit { .. }
                    | Modal::Bribe { .. }
                    | Modal::StealList { .. }
                    | Modal::SabotageList { .. }
                    | Modal::Pillage { .. }
                    | Modal::Improvements { .. }
            ) {
                draws.push(text(
                    left,
                    top + 26.,
                    match modal {
                        Modal::Production { .. } => {
                            "Arrow keys select · Enter builds it · H explains it · Esc changes nothing"
                        }
                        _ if self.is_list_of_cities() && self.typed.is_empty() => {
                            "Type the first letters, or select with the arrow keys · Enter accepts · Esc closes"
                        }
                        _ if self.is_list_of_cities() => &typed,
                        _ => "Arrow keys select · Enter accepts · Esc closes",
                    },
                    style::TYPE_SMALL,
                    style::text(),
                ));
            }
        }
        if self.modal.is_some() {
            shift(&mut draws[modal_start..], self.dx());
        }
        if self.notice_overlay() {
            let (lines, (x, y, w, h)) = self.notice_overlay_rect();
            style::modal(&mut draws, x, y, w, h, self.loaded.is_some());
            let more = self
                .notice_log
                .iter()
                .filter(|(t, _)| Some(*t) == self.notice_turn)
                .count()
                .saturating_sub(lines.len());
            draws.push(text(
                x + 16.,
                y + 12.,
                &format!("Turn {} — new messages", self.notice_turn.unwrap_or(0)),
                style::TYPE_BODY,
                style::text_bright(),
            ));
            for (i, line) in lines.iter().enumerate() {
                draws.push(text(
                    x + 16.,
                    y + 42. + i as f64 * 20.,
                    line,
                    style::TYPE_SMALL,
                    style::text(),
                ));
            }
            if more > 0 {
                draws.push(text(
                    x + 200.,
                    y + 12.,
                    &format!("+{more} more in the log"),
                    style::TYPE_SMALL,
                    style::text_dim(),
                ));
            }
        }
        let buttons = self.buttons();
        // Beside the large map the keys stay as they are, though it has to be closed first.
        let large = matches!(self.modal, Some(Modal::Chart));
        let mut behind = Vec::new();
        if let (true, Some(v)) = (large, &view) {
            behind = self.band_buttons(v);
            // The panel below the small map draws its own in any case ([`teller`]).
            let (x, y, w, h) = self.large_rect();
            behind.retain(|b| b.x >= x + w || b.x + b.w <= x || b.y >= y + h || b.y + b.h <= y);
        }
        // One label size per button row (#283): if any label in a row would
        // clip at body size, the whole row uses the small step, so a toolbar
        // never mixes two sizes.
        let row_size = |y: f64| {
            (behind.iter().chain(&buttons))
                .filter(|o| (o.y - y).abs() < 1. && !matches!(o.action, Action::QuickStart))
                .map(|o| style::button_label_size(&o.label, o.w))
                .min()
                .unwrap_or(style::TYPE_BODY)
        };
        let behind = behind.iter().map(|b| (usize::MAX, b));
        for (i, b) in behind.chain(buttons.iter().enumerate()) {
            let drawn = self.in_gallery() || self.whole_page();
            if matches!(b.action, Action::Menu(_) | Action::MenuItem(..)) || drawn {
                continue;
            }
            if matches!(b.action, Action::Slot(_)) {
                self.load_row(b, i == self.focus_button, &mut draws);
                continue;
            }
            // The row at the small map draws its own symbols, wherever it stands.
            let switch = matches!(b.action, Action::Overview(_) | Action::NextMap);
            if switch {
                if i == self.focus_button && self.tabbed {
                    ledger::outline(&mut draws, (b.x, b.y, b.w, b.h), style::gold());
                }
                continue;
            }
            // A scheme's card is a picture of it ([`colours`]).
            if matches!(b.action, Action::Scheme(_)) {
                continue;
            }
            // The box of a square draws its rows itself, with the units' pictures.
            if matches!(
                (&self.modal, &b.action),
                (Some(Modal::Square { .. }), Action::Unit(_))
            ) {
                continue;
            }
            // The band draws its own keys and prompts (decision 0009, #439):
            // generic button chrome would put provisional boxes over the
            // original's frame. Dialogs keep their own buttons: several sit
            // inside the band's y range (Save game, Civilopedia).
            if map_screen
                && (self.modal.is_none() || large)
                && !self.city_open
                && !self.watching_map()
                && b.y >= chrome::MENU_H
                && !self.alone()
                && b.y < chrome::MENU_H + self.band()
                && b.x < self.band_end()
            {
                // The band paints its own keys, so give the focused one a
                // visible ring; otherwise Tab moves through invisible focus.
                if i == self.focus_button {
                    for (rx, ry, rw, rh) in [
                        (b.x, b.y, b.w, 2.),
                        (b.x, b.y + b.h - 2., b.w, 2.),
                        (b.x, b.y, 2., b.h),
                        (b.x + b.w - 2., b.y, 2., b.h),
                    ] {
                        draws.push(rect(rx, ry, rw, rh, style::gold()));
                    }
                }
                continue;
            }
            // The page has drawn its links itself.
            if matches!(b.action, Action::PediaLink(..)) {
                if i == self.focus_button {
                    ledger::outline(&mut draws, (b.x, b.y, b.w, b.h), style::gold());
                }
                continue;
            }
            // A specialist's face stands in the strip already ([`city`]).
            if matches!(b.action, Action::Specialist(..)) {
                if i == self.focus_button {
                    ledger::outline(&mut draws, (b.x, b.y, b.w, b.h), style::gold());
                }
                continue;
            }
            if self.draws_its_keys() {
                continue;
            }
            if self.draws_itself(b) {
                if i == self.focus_button && self.tabbed {
                    ledger::outline(&mut draws, (b.x, b.y, b.w, b.h), style::gold());
                }
                continue;
            }
            let primary = matches!(b.action, Action::QuickStart);
            let focused = i == self.focus_button;
            let fill = if primary {
                if focused {
                    style::primary_focus()
                } else {
                    style::primary()
                }
            } else if focused {
                style::select()
            } else {
                style::quiet_key()
            };
            style::button(&mut draws, b.x, b.y, b.w, b.h, fill, focused);
            if self.loaded.is_some() {
                draws.push(style::stone(
                    (b.x + 2., b.y + 2., b.w - 4., b.h - 4.),
                    "chrome",
                ));
            }
            let size = if primary {
                style::TYPE_DISPLAY
            } else if matches!(b.action, Action::ReportSort(_)) {
                // Column headers match the table cells beneath them.
                style::TYPE_SMALL
            } else {
                row_size(b.y)
            };
            // In the middle of a low key.
            let middle = (b.h / 2. - 7.).clamp(0., 7.);
            let (behind_picture, down) = match (&self.modal, &b.action) {
                (Some(Modal::Production { .. }), Action::Choose(_)) => (production::NAME, middle),
                (Some(Modal::Units { .. }), Action::Choose(_)) => (units::NAME, 2.),
                _ => (7., middle),
            };
            draws.push(text(
                b.x + behind_picture,
                // A smaller label keeps the same visual centre.
                b.y + down + f64::from(style::TYPE_BODY.saturating_sub(size)) / 2.,
                &b.label,
                size,
                if primary {
                    style::on_primary()
                } else {
                    style::text_field()
                },
            ));
        }
        // What the rows of the list have beside their names lies on their keys.
        if let (Some(Modal::Production { city }), Some(v)) = (&self.modal, &view) {
            let start = draws.len();
            self.production_draws(&mut draws, v, *city);
            shift(&mut draws[start..], self.dx());
        }
        if let (Some(Modal::Units { .. }), Some(v)) = (&self.modal, &view) {
            let start = draws.len();
            self.stack_draws(&mut draws, v);
            shift(&mut draws[start..], self.dx());
        }
        if map_screen && !self.filming() {
            self.menu_draw(&mut draws, &buttons, self.focus_button);
        }
        if let Some(e) = self.entry_meta() {
            draws.push(rect(e.x - 1., e.y - 1., e.w + 2., e.h + 2., style::gold()));
            draws.push(rect(e.x, e.y, e.w, e.h, style::field()));
            draws.push(text(
                e.x + 7.,
                e.y + 10.,
                &e.value,
                style::TYPE_TITLE,
                style::text_field(),
            ));
        }
        // Clear turn-transition feedback (#283): while the opponents run, a
        // framed strip over the map says so; the title bar carries the round.
        let watching = self.watching();
        let advancing = if watching {
            self.watch_running()
        } else {
            self.opponent_work_running()
        };
        // Decision 0009: the original has no bottom status bar. The client's
        // one-line feedback stays, as map text over the stone surround.
        // What helps on the start screen helps in none of its boxes.
        let hint = self.status == gallery::HINT
            && (self.modal.is_some() || self.in_gallery() && !self.catalogue().installed);
        if !self.filming() && !self.alone() && !hint {
            // Up to the column at the right, which has words of its own at that height.
            let side = self.side().filter(|_| self.loaded.is_some());
            let room = side.map_or(self.stage_w - 30., |s| s.0 - 8.) - 30.;
            draws.push(text(
                30.,
                744.,
                &ledger::cut(&self.feedback(), style::TYPE_SMALL, room),
                style::TYPE_SMALL,
                style::gold(),
            ));
        }
        let (play, gone) = self.playing().unzip();
        let (mut tips, route) =
            view.as_ref()
                .map_or_else(Default::default, |v| match self.city_open {
                    true => (self.city_tips(v), Vec::new()),
                    false => self.map_tips(v),
                });
        tips.extend(view.as_ref().map_or_else(Vec::new, |v| self.panel_tips(v)));
        tips.extend(
            view.as_ref()
                .map_or_else(Vec::new, |v| self.overview_tips(v)),
        );
        tips.extend(self.recorder_tips());
        Frame {
            page: self.page_colours(),
            city_click: self.pending_city_click.map(|g| g.first),
            turn: view.as_ref().map(|v| v.observation.turn),
            revision: self.revision,
            advancing,
            // The adapters send ticks while others move; a watched game's telling is that too.
            phase: if watching && advancing {
                "Opponents".into()
            } else {
                view.map_or_else(|| "Setup".into(), |v| format!("{:?}", v.phase))
            },
            draws,
            entry: self.entry_meta(),
            status: self.status.clone(),
            assets: self.assets_shown(),
            width: self.stage_w,
            fullscreen: self.fullscreen,
            watching,
            ticks: self.program_ticks() || self.great_news_passes(),
            plays_on: self.program_plays_on(),
            typing: self.in_gallery() && self.entry_meta().is_none(),
            film: self.filming(),
            alone: self.alone(),
            wait: match watching {
                true => self.watch_wait(),
                false => self
                    .move_wait()
                    .max(self.program_wait())
                    .max(match advancing {
                        true => self.teller_wait(),
                        false => 0,
                    }),
            },
            play,
            gone: gone.unwrap_or(0),
            tips,
            lit: self.lit(),
            route,
            sounds: self.cues(),
            drums: self.drums(),
            volume: self.loudness(),
            music: self.piece(),
            music_volume: self.music_loudness(),
            hand: self.hand(),
        }
    }
    /// "West Romans: May 430, turn 1 of 111". A watched game is a round ahead of what is told, and says what is told.
    fn title_line(&self, name: &str) -> String {
        let Some(v) = self.view() else {
            return name.to_string();
        };
        let (date, turn) = self
            .told_date()
            .unwrap_or_else(|| (self.date_label(&v.observation), v.observation.turn));
        if date.is_none() && turn <= 0 {
            return name.to_string();
        }
        let date = date.map_or_else(String::new, |d| format!("{d}, "));
        let last = self.last_turn().filter(|last| *last >= turn);
        let last = last.map_or_else(String::new, |last| format!(" of {last}"));
        format!("{name}: {date}turn {turn}{last}")
    }
    /// Whether anything is still built before the game's deadline ([`HumanSession::cities_work_again`]).
    pub(super) fn cities_work_again(&self) -> bool {
        (self.loaded.as_ref()).is_none_or(|l| l.session.cities_work_again())
    }

    fn purchase_lines(&self, quote: &engine::city_production::HurryQuote) -> Vec<String> {
        [
            format!("Buy {}", self.item_name(quote.item)),
            format!("Cost: {} gold · treasury: {}", quote.price, quote.treasury),
            if quote.treasury >= quote.price {
                format!("Treasury after purchase: {}", quote.treasury - quote.price)
            } else {
                format!(
                    "Need {} more gold",
                    i64::from(quote.price) - i64::from(quote.treasury)
                )
            },
            format!("Shields: {} → {}", quote.stored, quote.required),
            if self.cities_work_again() {
                "The item completes during the next production phase."
            } else {
                "This is the last turn: it will not be built any more."
            }
            .into(),
            if quote.price > quote.treasury {
                "Insufficient treasury. Purchase is unavailable."
            } else {
                "Confirm to pay and fill the shield box."
            }
            .into(),
        ]
        .into()
    }

    fn sale_lines(&self, preview: &engine::city_production::SalePreview) -> Vec<String> {
        let (q, a, b) = (preview.quote, preview.before, preview.after);
        [
            format!(
                "Sell {} · refund {} gold",
                self.item_name(-(q.improvement as i8)),
                q.income
            ),
            format!("Treasury: {} → {}", q.treasury, q.treasury + q.income),
            "Removes this city's building and its effects.".into(),
            format!(
                "Food surplus: {:+} → {:+} · shields: {} → {}",
                a.food_surplus, b.food_surplus, a.net_shields, b.net_shields
            ),
            format!(
                "Tax: {} → {} · science: {} → {}",
                a.taxes, b.taxes, a.science, b.science
            ),
            format!(
                "Luxury: {} → {} · upkeep: {} → {}",
                a.luxuries, b.luxuries, a.upkeep, b.upkeep
            ),
            format!(
                "Happy: {} → {} · unhappy: {} → {}",
                a.happy, b.happy, a.unhappy, b.unhappy
            ),
            "Single-city sale. One improvement sale per turn.".into(),
        ]
        .into()
    }

    fn feedback(&self) -> String {
        let scripts = |l: &Loaded| l.session.scripts_are_next();
        if self.opponent_work_running() && self.loaded.as_ref().is_some_and(scripts) {
            return "The scenario's own script is working …".into();
        }
        if let Some(said) = words::sentence(&self.status) {
            return said.into();
        }
        match self.status.as_str() {
            "moved" => "Unit moved".into(),
            "movement exhausted" => {
                "Too little movement left for that square: the unit stays and its turn is over."
                    .into()
            }
            "submarine found" => {
                "A submarine lies there: the unit stops. Move again to attack it.".into()
            }
            "goto-zone" => "The unit stops: a rival's zone of control bars the way.".into(),
            s if s.starts_with("wonder-helped ") => {
                let mut f = s.split_whitespace().skip(1);
                let (added, left) = (f.next().unwrap_or("0"), f.next().unwrap_or("0"));
                if left == "0" {
                    format!("The caravan adds {added} shields: the wonder has all it needs.")
                } else {
                    format!("The caravan adds {added} shields; {left} more are needed.")
                }
            }
            s if s.starts_with("route-established ") => {
                let gold = s.split_whitespace().nth(1).unwrap_or("0");
                if gold == "0" {
                    "Trade route established.".into()
                } else {
                    format!("Trade route established. Revenue: {gold} gold.")
                }
            }
            s if s.starts_with("bribed ") => {
                let f: Vec<&str> = s.split_whitespace().skip(1).collect();
                let name = f.first().and_then(|t| t.parse().ok()).unwrap_or(0);
                let mut text = format!(
                    "{} joins us for {} gold.",
                    self.item_name(name),
                    f.get(1).unwrap_or(&"0")
                );
                if f.get(2) == Some(&"0") {
                    text += " Our envoy stays where it is.";
                }
                text
            }
            s if s.starts_with("unit-sabotaged ") => {
                let f: Vec<&str> = s.split_whitespace().skip(1).collect();
                let name = f.first().and_then(|t| t.parse().ok()).unwrap_or(0);
                let end = if f.get(1) == Some(&"1") {
                    "Our unit is lost."
                } else {
                    "Our Spy escaped to the nearest city."
                };
                format!("{} sabotaged. {end}", self.item_name(name))
            }
            s if s.starts_with("mission-done ") => {
                let mut f = s.split_whitespace().skip(1);
                let mission = f.next().and_then(|m| m.parse().ok()).unwrap_or(0);
                let used_up = f.next() == Some("1");
                let detail: Vec<&str> = f.collect();
                if mission == engine::diplomat::INCITE_REVOLT {
                    return match detail.as_slice() {
                        ["declined"] => "Incite a Revolt cancelled.".into(),
                        ["incite-prevented", ..] => "Nothing came of the attempt.".into(),
                        ["incited", paid, escaped] => {
                            let what = format!("The city revolts and joins us for {paid} gold");
                            if *escaped == "1" {
                                format!("{what}. Our Spy escaped to the nearest city.")
                            } else {
                                format!("{what}. Our unit is lost.")
                            }
                        }
                        _ => s.into(),
                    };
                }
                if mission == engine::diplomat::PLANT_NUCLEAR {
                    return match detail.as_slice() {
                        ["declined"] => "Plant Nuclear Device cancelled.".into(),
                        ["caught"] => "Our agent was caught before the device was planted.".into(),
                        ["planted", killed, cities, war] => {
                            let mut text = format!(
                                "The device detonates: {killed} units are destroyed and \
                                 {cities} cities are hit."
                            );
                            if *war == "1" {
                                text += " Every civilization is now at war with us.";
                            }
                            text
                        }
                        _ => s.into(),
                    };
                }
                if mission == engine::diplomat::POISON_WATER {
                    return match detail.as_slice() {
                        ["declined"] => "Poison Water Supply cancelled.".into(),
                        ["poisoned", escaped] => {
                            let what = "The city's water supply is poisoned";
                            if *escaped == "1" {
                                format!("{what}. Our Spy escaped to the nearest city.")
                            } else {
                                format!("{what}. Our unit is lost.")
                            }
                        }
                        _ => s.into(),
                    };
                }
                if mission == engine::diplomat::INDUSTRIAL_SABOTAGE {
                    return match detail.as_slice() {
                        ["declined"] => "Industrial Sabotage cancelled.".into(),
                        ["sabotaged", target, escaped] => {
                            let target: usize = target.parse().unwrap_or(0);
                            let what = if target == 0 {
                                "The city's production is wrecked".to_string()
                            } else if target == engine::sabotage::NO_DAMAGE {
                                "Nothing was damaged".to_string()
                            } else {
                                format!("{} is destroyed", self.item_name(-(target as i8)))
                            };
                            if *escaped == "1" {
                                format!("{what}. Our Spy escaped to the nearest city.")
                            } else {
                                format!("{what}. Our unit is lost.")
                            }
                        }
                        _ => s.into(),
                    };
                }
                if mission == engine::diplomat::STEAL_TECHNOLOGY {
                    return match detail.as_slice() {
                        ["declined"] => "Steal Technology cancelled.".into(),
                        ["nothing-to-steal"] => {
                            "They have no technology we lack. Our unit stays and loses a move."
                                .into()
                        }
                        ["foiled", _] => {
                            "Espionage attempt foiled by an enemy agent. Our unit is exhausted."
                                .into()
                        }
                        ["caught"] => "Our agent was caught before the attempt and is lost.".into(),
                        ["list-empty", escaped] => {
                            if *escaped == "1" {
                                "There is nothing to steal. Our Spy escaped to the nearest city."
                                    .into()
                            } else {
                                "There is nothing to steal. Our unit is lost.".into()
                            }
                        }
                        ["stolen", advance, escaped] => {
                            let name = advance
                                .parse::<usize>()
                                .ok()
                                .and_then(|a| {
                                    let l = self.loaded.as_ref()?;
                                    l.resources.rules.tech_defs().get(a).map(|t| t.name.clone())
                                })
                                .unwrap_or_else(|| "a technology".into());
                            if *escaped == "1" {
                                format!("We stole {name}. Our Spy escaped to the nearest city.")
                            } else {
                                format!("We stole {name}. Our unit is lost.")
                            }
                        }
                        _ => s.into(),
                    };
                }
                let what = if mission == engine::diplomat::ESTABLISH_EMBASSY {
                    "Embassy established."
                } else {
                    "City investigated."
                };
                if used_up {
                    format!("{what} Our unit is used up.")
                } else {
                    what.into()
                }
            }
            s if s.starts_with("unloaded ") => "The units aboard are awake.".into(),
            s if s.starts_with("disbanded ") => match s.split_whitespace().nth(1) {
                None | Some("0") => "The unit is disbanded.".into(),
                Some(shields) => {
                    format!("The unit is disbanded; the city gains {shields} shields.")
                }
            },
            s if s.starts_with("home-city-set ") => {
                let slot = s.split_whitespace().nth(1).and_then(|n| n.parse().ok());
                let v = self.whole_view();
                let city = v.and_then(|v| {
                    let mut all = v.observation.cities.into_iter();
                    all.find(|c| Some(c.index) == slot)
                });
                match city {
                    Some(city) => format!("{} is the unit's home city now.", city.name),
                    None => "The unit has a new home city.".into(),
                }
            }
            s if s.starts_with("rested ") => {
                "Our unit rests in the allied city: its movement is spent and it repairs.".into()
            }
            "citizens-set" => "The citizens work as you say.".into(),
            "prod-set" => "The city builds it from now on.".into(),
            "production-closed" => "Back on the map.".into(),
            "production-bought" if !self.cities_work_again() => {
                "It is paid for, but this is the last turn: it will not be built.".into()
            }
            "production-bought" => "It is paid for and will be done next turn.".into(),
            s if s.starts_with("improvement-sold ") => "The building is sold.".into(),
            "research-set" => "Our scientists begin their work.".into(),
            "rates-set" => "The new rates are in force.".into(),
            "government-set" => "Government changed.".into(),
            "revolution-started" => "The old government has fallen. Anarchy has begun.".into(),
            "ended" => "Your turn has ended; the others move.".into(),
            "skipped" => "The unit stays where it is this turn.".into(),
            "envoy-sent-home" => "Their envoy is sent home.".into(),
            s if s.starts_with("joined-city ") => {
                let mut f = s
                    .split_whitespace()
                    .skip(1)
                    .filter_map(|n| n.parse::<usize>().ok());
                let (city, size) = (f.next().unwrap_or(0), f.next().unwrap_or(0));
                let cities = self.whole_view().map(|v| v.observation.cities);
                let city = cities.into_iter().flatten().find(|c| c.index == city);
                let name = city.map_or_else(|| "the city".into(), |c| c.name);
                format!("Our settlers join {name}, which has size {size} now.")
            }
            "crossed" => format!("The unit is in the {} now.", self.map_name(self.map_shown)),
            s if s.starts_with("founded ") => "City founded".into(),
            s if s.starts_with("attack won") => "You won the battle".into(),
            s if s.starts_with("attack lost") => "You lost the battle".into(),
            s if s.starts_with("occupied ") && s.ends_with(" 1") => "The city is destroyed.".into(),
            s if s.starts_with("occupied ") => "The city is ours.".into(),
            s => s.into(),
        }
    }
    fn map_draw(&self, draws: &mut Vec<Draw>, v: &HumanView) {
        let o = &v.observation;
        let (mx, my, mw, mh) = self.map_rect();
        let point = |x: u16, y: u16| {
            (
                self.pan.0 + f64::from(x) * 32. * self.zoom,
                self.pan.1 + f64::from(y) * 16. * self.zoom,
            )
        };
        let mut ground = ground::Ground::of(
            self,
            v,
            (self.zoom, self.zoom),
            self.hidden_terrain(),
            self.grid,
        );
        if !self.watching() {
            ground.level = (self.level() - 1.) / ZOOM_STEP;
        }
        let bare = ground.bare;
        draws.push(Draw::Map {
            x: mx,
            y: my,
            w: mw,
            h: mh,
        });
        for (i, tile) in o.seen.iter().enumerate() {
            if tile.is_none() {
                continue;
            }
            let y = (i / (usize::from(o.w2) / 2)) as u16;
            let x = ((i % (usize::from(o.w2) / 2)) * 2) as u16 + (y & 1);
            let (px0, py) = point(x, y);
            for px in self.copies(o, px0) {
                // A film's map fills the window to its edges, which cut the outer tiles.
                // So does the window's edge in a person's own game: whatever reaches into it is there, a
                // mountain from below by its height as well.
                let whole = self.filming() || self.watching_map();
                let out = if whole {
                    (128., 112., 144.)
                } else {
                    (32., 16., 48.)
                };
                let [side, top, foot] = [out.0, out.1, out.2].map(|o| o * self.zoom + self.reach());
                let across = mx - side..mx + mw + side;
                let down = my - top..my + mh + foot;
                if !across.contains(&px) || !down.contains(&py) {
                    continue;
                }
                self.tile_draw(draws, &ground, (i, x, y), (px, py));
            }
        }
        // A watched game shows its own stage.
        let bare = bare || self.watching();
        if !bare {
            self.marks_draw(draws, v);
        }
        if !self.watching() {
            self.mark_draw(draws, v);
            self.forecast_at_the_cursor(draws, v);
            self.arrow_draw(draws);
        }
        let cursor = if self.moving { None } else { self.inspect };
        if let Some((x, y)) = cursor {
            let (px0, py) = point(x, y);
            for px in self.copies(o, px0) {
                if !self.in_view(px, py) {
                    continue;
                }
                draws.push(Draw::Cursor {
                    x: px,
                    y: py,
                    w: 64. * self.zoom,
                    h: 32. * self.zoom,
                    color: if self.moving {
                        style::gold()
                    } else {
                        style::text()
                    }
                    .into(),
                    blink: self.focused && self.modal.is_none() && v.phase == Phase::Human,
                });
            }
        }
    }

    /// Screen x positions of a map point at `px` (#565): itself, and on a
    /// wrapping world one world width to each side, so the seam joins.
    pub(super) fn copies(&self, o: &engine::player::Observation, px: f64) -> Vec<f64> {
        if o.wraps {
            let width = f64::from(o.w2) * 32. * self.zoom;
            let (mx, _, mw, _) = self.map_rect();
            if width < mw {
                // The whole world fits: once, around the middle of the map.
                let left = mx + (mw - width) / 2.;
                return vec![left + (px - left).rem_euclid(width)];
            }
            vec![px - width, px, px + width]
        } else {
            vec![px]
        }
    }
}
/// Moves draws right by `dx` (#321: centring 1024-wide screens).
/// The diplomatic-incident question the original's check asks for `act` (a
/// phrase starting a sentence), by its Game.txt key (#564).
fn incident_question(key: &str, act: &str) -> String {
    match key {
        "ANNOYPEACE" => format!("We have a peace treaty with them. {act} would break it. Go on?"),
        "ANNOYVASSAL" => {
            format!("They are our vassal state. {act} would end that arrangement. Go on?")
        }
        "ANNOYCEASE" => format!("We have a cease-fire with them. {act} would end it. Go on?"),
        _ => format!("{act} would be an act of aggression. Go on?"),
    }
}

/// The original's road pieces on `Terrain1` (#568), in sheet order: pieces 1..8
/// point NE, E, SE, S, SW, W, NW, N (measured, evidence README §Improvement
/// overlays); piece 0 is the hub. Offsets are in this client's stored tile
/// coordinates, where a full tile east is two columns.
const ROAD_PIECES: [(i32, i32); 8] = [
    (1, -1),
    (2, 0),
    (1, 1),
    (0, 2),
    (-1, 1),
    (-2, 0),
    (-1, -1),
    (0, -2),
];

/// Where each of an ocean tile's four coast diamonds (up, down, left, right)
/// sits in the 64 x 32 tile.
const COAST_PLACES: [(f64, f64); 4] = [(16., 0.), (16., 16.), (0., 8.), (32., 8.)];

/// The neighbours (stored offsets) whose land sets bits 0, 1 and 2 of each
/// coast diamond's picture index, in the order up, down, left, right. Measured
/// from the markers of `Terrain2`'s coastline legend (evidence README
/// §Improvement overlays): up reads NW, N, NE; down SE, S, SW; left SW, W, NW;
/// right NE, E, SE.
const COAST_NEIGHBOURS: [[(i32, i32); 3]; 4] = [
    [(-1, -1), (0, -2), (1, -1)],
    [(1, 1), (0, 2), (-1, 1)],
    [(-1, 1), (-2, 0), (-1, -1)],
    [(1, -1), (2, 0), (1, 1)],
];

/// The picture index (0..8) of each coast diamond of the ocean tile `(x, y)`:
/// a neighbour is land when it is seen and not ocean. Presentation policy for
/// unseen neighbours (taken as water).
fn coast_cells(
    (w2, h, wraps): (u16, u16, bool),
    seen: &[Option<engine::player::TileView>],
    x: i32,
    y: i32,
) -> [usize; 4] {
    let columns = usize::from(w2) / 2;
    let mut cells = [0; 4];
    for (cell, neighbours) in cells.iter_mut().zip(COAST_NEIGHBOURS) {
        for (bit, (dx, dy)) in neighbours.iter().enumerate() {
            let mut nx = x + dx;
            if wraps {
                nx = nx.rem_euclid(i32::from(w2));
            }
            let ny = y + dy;
            if nx < 0 || nx >= i32::from(w2) || ny < 0 || ny >= i32::from(h) {
                continue;
            }
            let land = seen
                .get(ny as usize * columns + nx as usize / 2)
                .copied()
                .flatten()
                .is_some_and(|n| n.terrain != 10);
            if land {
                *cell |= 1 << bit;
            }
        }
    }
    cells
}

/// The river mouths drawn on the ocean tile `(x, y)` (#568): one per diagonal
/// neighbour (0 NE, 1 SE, 2 SW, 3 NW, the order of `Terrain2`'s four mouth
/// pictures) that is a river on land, where the river runs into the sea.
/// Placement is presentation policy; the pictures' directions are measured.
fn river_mouths(
    (w2, h, wraps): (u16, u16, bool),
    seen: &[Option<engine::player::TileView>],
    x: i32,
    y: i32,
) -> Vec<usize> {
    let columns = usize::from(w2) / 2;
    let mut mouths = Vec::new();
    for (k, (dx, dy)) in [(1, -1), (1, 1), (-1, 1), (-1, -1)].iter().enumerate() {
        let mut nx = x + dx;
        if wraps {
            nx = nx.rem_euclid(i32::from(w2));
        }
        let ny = y + dy;
        if nx < 0 || nx >= i32::from(w2) || ny < 0 || ny >= i32::from(h) {
            continue;
        }
        let river = seen
            .get(ny as usize * columns + nx as usize / 2)
            .copied()
            .flatten()
            .is_some_and(|n| n.river && n.terrain != 10);
        if river {
            mouths.push(k);
        }
    }
    mouths
}

impl Client {
    /// The picture over a tile's ground, and its height ([`Atlas::overlay`]).
    pub(super) fn overlay(
        &self,
        terrain: u8,
        joined: usize,
        variant: u32,
    ) -> Option<(String, f64)> {
        let loaded = self.loaded.as_ref()?;
        loaded.atlas.overlay(terrain, joined, variant)
    }
}

/// The river picture for tile `(x, y)` (#568): `Terrain2`'s sixteen river
/// cells are indexed by the diagonal neighbours the river runs into, bit 0 NE,
/// bit 1 SE, bit 2 SW, bit 3 NW (measured from the sheet's "tile connections"
/// diagrams, evidence README §Improvement overlays); a neighbour counts when
/// it has a river or is ocean. That connection rule is presentation policy.
fn river_piece(
    (w2, h, wraps): (u16, u16, bool),
    seen: &[Option<engine::player::TileView>],
    x: i32,
    y: i32,
) -> usize {
    let joins = |n: &engine::player::TileView| n.river || n.terrain == 10;
    diagonals((w2, h, wraps), seen, x, y, joins)
}

/// What a tile's ground shows of its four diagonal neighbours (static `0x4654ba..0x46559f` and `0x4661b9..0x46642e`,
/// native `tools/ground_edges_check.py`).
#[derive(Debug, Default, PartialEq, Eq)]
struct Edges {
    /// Appended to the ground's name ([`atlas::Atlas::picture`]): empty, or `~` and the neighbours' grounds.
    ground: String,
    /// The unexplored neighbours: north-east 1, south-east 2, south-west 4, north-west 8.
    dark: usize,
}

impl Edges {
    /// A neighbour with the same ground gives no edge, nor does the end of the map; the sea has its coast instead of
    /// edges, but the unexplored covers it too. The original looks at the true map: under an unexplored neighbour's dots
    /// lies its true ground, and is covered. Here nothing of it is told (client policy).
    fn of(
        grid: (u16, u16, bool),
        seen: &[Option<engine::player::TileView>],
        x: i32,
        y: i32,
        terrain: u8,
        level: f64,
    ) -> Self {
        let mut out = Self::default();
        // `0x4656b3`; the unexplored from one level nearer on (`0x4661b9`).
        if level < -4. {
            return out;
        }
        let mut kinds: [Option<u8>; 4] = [None; 4];
        for (k, kind) in kinds.iter_mut().enumerate() {
            match diagonal(grid, seen, x, y, k) {
                None => {}
                Some(None) => out.dark |= usize::from(level > -4.) << k,
                Some(Some(n)) => *kind = Some(n.terrain).filter(|&t| t != terrain),
            }
        }
        if terrain != 10 && kinds.iter().any(Option::is_some) {
            out.ground.push('~');
            for (k, kind) in kinds.into_iter().enumerate() {
                if k > 0 {
                    out.ground.push('.');
                }
                match kind {
                    Some(10) => out.ground.push_str(atlas::SEA),
                    Some(t) => out.ground.push_str(&t.to_string()),
                    None => {}
                }
            }
        }
        out
    }
}

/// The neighbour of `(x, y)` to the north-east (0), south-east, south-west or north-west (3): `None` past the end of the
/// map, `Some(None)` when nobody has seen it.
fn diagonal(
    (w2, h, wraps): (u16, u16, bool),
    seen: &[Option<engine::player::TileView>],
    x: i32,
    y: i32,
    k: usize,
) -> Option<Option<engine::player::TileView>> {
    let (dx, dy) = [(1, -1), (1, 1), (-1, 1), (-1, -1)][k];
    let (w2, ny) = (i32::from(w2), y + dy);
    let nx = if wraps {
        (x + dx).rem_euclid(w2)
    } else {
        x + dx
    };
    if nx < 0 || nx >= w2 || ny < 0 || ny >= i32::from(h) {
        return None;
    }
    let at = ny as usize * (w2 as usize / 2) + nx as usize / 2;
    seen.get(at).copied()
}

/// The diagonal neighbours of `(x, y)` that are known and `join` it: north-east 1, south-east 2, south-west 4,
/// north-west 8, as the original numbers its pictures (static, `0x46549f..0x4655c8`).
fn diagonals(
    grid: (u16, u16, bool),
    seen: &[Option<engine::player::TileView>],
    x: i32,
    y: i32,
    join: impl Fn(&engine::player::TileView) -> bool,
) -> usize {
    (0..4)
        .filter(|&k| {
            diagonal(grid, seen, x, y, k)
                .flatten()
                .is_some_and(|n| join(&n))
        })
        .fold(0, |mask, k| mask | 1 << k)
}

/// Sprite names for the road and railroad drawn on tile `(x, y)`: a piece per
/// neighbour it connects to, the hub when it connects to none. A neighbour
/// connects by a road or railroad, or is a city; a railroad draws its own
/// piece toward railroads and cities and the road piece toward the rest.
/// This connection rule is presentation policy (the sheet's pieces are
/// measured, the original's draw routine is not decoded). A city tile draws
/// nothing: the city covers it.
fn road_pieces(
    (w2, h, wraps): (u16, u16, bool),
    seen: &[Option<engine::player::TileView>],
    cities: &std::collections::BTreeSet<(i32, i32)>,
    x: i32,
    y: i32,
    tile: &engine::player::TileView,
) -> Vec<String> {
    if !(tile.road || tile.rail) || cities.contains(&(x, y)) {
        return Vec::new();
    }
    let columns = usize::from(w2) / 2;
    let mut pieces = Vec::new();
    for (k, (dx, dy)) in ROAD_PIECES.iter().enumerate() {
        let mut nx = x + dx;
        if wraps {
            nx = nx.rem_euclid(i32::from(w2));
        }
        let ny = y + dy;
        if nx < 0 || nx >= i32::from(w2) || ny < 0 || ny >= i32::from(h) {
            continue;
        }
        let city = cities.contains(&(nx, ny));
        let neighbour = seen
            .get(ny as usize * columns + nx as usize / 2)
            .copied()
            .flatten();
        let (road, rail) = neighbour.map_or((false, false), |n| (n.road || n.rail, n.rail));
        if tile.rail && (rail || city) {
            pieces.push(format!("rail-{}", k + 1));
        } else if road || rail || city {
            pieces.push(format!("road-{}", k + 1));
        }
    }
    if pieces.is_empty() {
        pieces.push(format!("{}-0", if tile.rail { "rail" } else { "road" }));
    }
    pieces
}

fn shift(draws: &mut [Draw], dx: f64) {
    if dx == 0. {
        return;
    }
    for d in draws {
        match d {
            Draw::Tile { x, .. }
            | Draw::Rect { x, .. }
            | Draw::Text { x, .. }
            | Draw::Words { x, .. }
            | Draw::Sprite { x, .. }
            | Draw::UnitSprite { x, .. }
            | Draw::Piece { x, .. }
            | Draw::Dot { x, .. }
            | Draw::Cursor { x, .. } => *x += dx,
            Draw::Line { x, x2, .. } => {
                *x += dx;
                *x2 += dx;
            }
            Draw::Map { .. } | Draw::MapEnd => {}
        }
    }
}
fn rect(x: f64, y: f64, w: f64, h: f64, color: &str) -> Draw {
    Draw::Rect {
        x,
        y,
        w,
        h,
        color: color.into(),
    }
}
fn text(x: f64, y: f64, s: &str, size: u32, color: &str) -> Draw {
    // Authors wrote on Windows: its quotation marks and dashes are no letters of Latin-1, as which the files are read.
    let letter = |c: char| match c {
        '\u{80}'..='\u{9f}' => crate::resources::readme::windows_letter(c as u8),
        c => c,
    };
    Draw::Text {
        x,
        y,
        text: s.chars().map(letter).collect(),
        color: color.into(),
        size,
    }
}

/// One of the eight squares around `from`, across the seam of a round world too.
fn adjacent(o: &engine::player::Observation, from: (u16, u16), to: (u16, u16)) -> bool {
    ROAD_PIECES.iter().any(|&(dx, dy)| {
        o.wrap_x(i32::from(from.0) + dx) == i32::from(to.0)
            && i32::from(from.1) + dy == i32::from(to.1)
    })
}
#[cfg(test)]
mod tests;

/// Words for a tile's terrain improvements (tile byte +1) in the inspect
/// line; roads and railroads have their own words.
fn improvement_words(imp: u8) -> String {
    let mut words = String::new();
    match imp & 0x0c {
        0x0c => words.push_str(" · farmland"),
        0x04 => words.push_str(" · irrigation"),
        0x08 => words.push_str(" · mine"),
        _ => {}
    }
    if imp & 0x02 == 0 && imp & 0x40 != 0 {
        words.push_str(" · fortress");
    }
    if imp & 0x42 == 0x42 {
        words.push_str(" · airbase");
    }
    if imp & 0x80 != 0 && imp & 0x02 == 0 {
        words.push_str(" · pollution");
    }
    words
}
