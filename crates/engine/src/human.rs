//! Shared resumable human turn driver. No window or transport owns scheduling.
//!
//! Generated surface games and versioned experimental imports. Research choices are delivered after the
//! atomic round; later cities bank science while the completed target is empty.
//! Views and polling never execute orders or consume either game RNG.
use std::collections::BTreeMap;
use std::sync::Arc;

use tot_kit::Rules;

use crate::campaign::AiPolicy;
use crate::character::{Cast, Sheet};
use crate::lineup::LineUp;
use crate::newgame::NewGameConfig;
#[cfg(test)]
use crate::player::ACTION_CAP;
use crate::player::{CityName, Game, Observation, Order, OrderResult};
use crate::production::Built;
use crate::scripts::Whom;

mod diplomacy;
pub use diplomacy::{ContactRelationship, KnownContact, TalksReply, TalksStage, PEACE_POLICY};
mod reports;
pub use reports::*;
mod initializer;
pub use initializer::{
    ScenarioInitializer, ScenarioInput, ScenarioKnowledgeRecipe, ScenarioStartMode,
};
mod saved_view;
use saved_view::{InitialKnowledge, SavedInitialView};

/// Slot and identity together prevent acting on a reused entity slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entity {
    pub slot: usize,
    pub id: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Human,
    Opponents,
    Eliminated,
    TurnLimit,
    GameOver,
}

/// More orders and answers than any game needs, and as many as a recorded game may hold: a side led by a program gives hundreds a turn.
const MOST_REQUESTS: usize = 1_000_000;

/// Why an order is refused while the game waits for the answer to something else.
pub const OTHER_DECISION: &str = "required decision does not match";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Talks {
        id: u64,
        other: u8,
        stage: TalksStage,
    },
    /// `default` is the first candidate on the path to the research goal
    /// (`0x49c8d4`), when a goal is set; a goal never skips the prompt.
    Research {
        id: u64,
        available: Vec<usize>,
        default: Option<usize>,
    },
    Founding {
        id: u64,
        unit: Entity,
    },
    /// Required after Anarchy ends its wait: choose one of the eligible
    /// governments (`0x5255c4` mode 0). There is no cancel.
    Government {
        id: u64,
        eligible: Vec<u8>,
    },
    /// Required after a government is set (the native setter opens the rate
    /// dialog for a human civ). `opening` is the split the dialog opens with,
    /// `[tax, luxury, science]`; commit with [`Command::ReviewRates`].
    Rates {
        id: u64,
        view: crate::rates::RatesView,
        opening: [u8; 3],
    },
    /// The barbarians ask `gold` to spare one of the person's cities (`RANSOMCITY`, #876). It comes
    /// during their turn, at the head of the round, in games that have [`Command::WakeBarbarians`];
    /// [`HumanSession::phase`] says [`Phase::Human`] until [`Command::AnswerRansom`].
    Ransom {
        id: u64,
        city: Entity,
        gold: i32,
    },
    /// An emissary of `civ` asks something: the key of his box in `Game.txt` and the gold it names (0 for
    /// none). Only against `original-units-1`. It comes when units of the two have met, during the other civs'
    /// moves or the person's own; [`HumanSession::phase`] says [`Phase::Human`] until
    /// [`Command::AnswerEmissary`]. What he said before stands in [`HumanView::dispatches`].
    Emissary {
        id: u64,
        civ: u8,
        key: &'static str,
        gold: i32,
        /// The third civ and the advances the box names.
        about: About,
    },
    /// A list to choose from in an audience that the person asked for ([`Command::Audience`]): the box in `Game.txt`
    /// (`MILITARYUNIT` is ours: the original shows its list of units there), the person's gold as the talk stands (the
    /// world changes when the talk is over), and what there is to choose. The first choice always is to leave it.
    /// Answered by [`Command::AnswerAudience`]; in between the civ may ask as an emissary does.
    Audience {
        id: u64,
        civ: u8,
        key: &'static str,
        gold: i32,
        about: About,
        choices: Vec<AudienceChoice>,
    },
    /// A component or module of the spaceship is ready: which kind it is, of those in `open` ([`crate::spaceship`]: 1
    /// propulsion, 2 fuel, 3 habitation, 4 life support, 5 solar panels). Answered by [`Command::ShipPart`].
    ShipPart {
        id: u64,
        open: Vec<u8>,
    },
    /// A script of the scenario asks something ([`crate::scripts`]). It can come at any time of the round, and
    /// [`HumanSession::phase`] says [`Phase::Human`] until [`Command::AnswerScript`].
    Script {
        id: u64,
        question: crate::scripts::ScriptQuestion,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    BeginTalks {
        other: u8,
    },
    ReplyToTalks {
        decision: u64,
        reply: TalksReply,
    },
    Worker {
        city: Entity,
        tile: u8,
    },
    Specialist {
        city: Entity,
        slot: u8,
    },
    Move {
        unit: Entity,
        to: (u16, u16),
    },
    Occupy {
        unit: Entity,
        city: Entity,
    },
    /// [`Command::Move`] with the yes to the incident question a treaty
    /// raises ([`Human::preview_step`], [`crate::treatymove`]).
    MoveSure {
        unit: Entity,
        to: (u16, u16),
    },
    /// [`Command::Occupy`] with that yes.
    OccupySure {
        unit: Entity,
        city: Entity,
    },
    Production {
        city: Entity,
        item: i8,
    },
    QuotedProduction {
        city: Entity,
        quote: crate::city_production::ProductionChangeQuote,
    },
    CloseProduction {
        city: Entity,
    },
    /// The city window's Rename: a new name the original's record could hold
    /// ([`CityName::fits_record`]).
    RenameCity {
        city: Entity,
        name: CityName,
    },
    Buy {
        city: Entity,
        quote: crate::city_production::HurryQuote,
    },
    Sell {
        city: Entity,
        quote: crate::city_production::SaleQuote,
    },
    BeginFound {
        unit: Entity,
    },
    NameCity {
        decision: u64,
        name: CityName,
    },
    CancelFound {
        decision: u64,
    },
    Research {
        decision: u64,
        advance: usize,
    },
    /// Commit science and tax shares in tenths; luxury is the remainder.
    Rates {
        science: u8,
        tax: u8,
    },
    /// Set or clear the research goal (`0x4a0886`). A goal only steers the
    /// default of the research prompt; it never changes a running project.
    Goal {
        advance: Option<usize>,
    },
    /// Start a voluntary revolution; Anarchy begins at once.
    Revolution,
    /// Resolve [`Decision::Government`].
    Government {
        decision: u64,
        government: u8,
    },
    /// Resolve [`Decision::Rates`] with one validated split.
    ReviewRates {
        decision: u64,
        science: u8,
        tax: u8,
    },
    EndTurn,
    /// Retire (`Ctrl+R`), sent after the player confirms: the game ends with its score.
    Retire,
    /// The yes to "keep playing" after a conquest or the year 2020 ([`crate::victory`]).
    KeepPlaying,
    Skip {
        unit: Entity,
    },
    /// Defer a ready unit in the checked saved-view selection context.
    Wait {
        unit: Entity,
    },
    /// Run the events of the turn a scenario begins on, as the original does before the player's
    /// first turn. Of use once, before anything is played
    /// ([`HumanSession::may_run_opening_events`]). A game without it plays as before.
    OpeningEvents,
    /// Units keep off terrain the scenario's rules close, everybody's, as in the original (`0x54cc29`). Of use
    /// once, at the start of a game ([`HumanSession::may_close_terrain`]). A game without it plays as before.
    CloseTerrain,
    /// Play by the engine's corrections of its rules that came after other games had begun, one bit each
    /// (`air::SPENT_ATTACKERS`). Asked once, at the start of a game ([`HumanSession::ask_corrections`]). A game without
    /// it plays as before.
    Corrections {
        which: u64,
    },
    /// New cities are called after the tribes' lists of `City.txt`, as in the original; `lists` is the mark of the text
    /// that came with the rules. Asked once, at the start of a game ([`HumanSession::ask_city_names`]). A game without
    /// it numbers them as before.
    CityNames {
        lists: u64,
    },
    /// From the next round on the barbarians move, attack and take cities as in the original
    /// ([`crate::barbarian_unit`]). A game without it plays as it did before they could.
    WakeBarbarians,
    /// Resolve [`Decision::Ransom`]: pay, or "Do your worst!".
    AnswerRansom {
        decision: u64,
        pay: bool,
    },
    /// Resolve [`Decision::Script`]: the place of the option, 0 where there is none to choose, and a bit for each box
    /// that is ticked.
    AnswerScript {
        decision: u64,
        option: u16,
        boxes: u64,
    },
    /// The unit the person has in hand waits for its order now: for the scenario's scripts, which are told of it at once.
    /// `chosen`: the person took it, and not the game as the next in the row.
    PickUnit {
        unit: Entity,
        chosen: bool,
    },
    /// A key for the scenario's scripts, by ToTPP's number, with the unit the person has in hand.
    PressKey {
        code: u16,
        unit: Option<Entity>,
    },
    /// Resolve [`Decision::Emissary`]: yes is to receive him, to pay, to take his gold or to sign.
    AnswerEmissary {
        decision: u64,
        yes: bool,
    },
    /// Send an emissary to `civ` ([`HumanSession::audience`] says whether one can).
    Audience {
        civ: u8,
    },
    /// Resolve [`Decision::Audience`] with the index of a choice.
    AnswerAudience {
        decision: u64,
        choice: usize,
    },
    /// Fortify (`F`), [`crate::unit_orders`].
    Fortify {
        unit: Entity,
    },
    /// Sleep (`S`), [`crate::unit_orders`].
    Sentry {
        unit: Entity,
    },
    /// "Clear orders.": wake a unit with a standing order.
    ClearOrders {
        unit: Entity,
    },
    /// Disband (`Shift+D`), sent after the player confirms.
    Disband {
        unit: Entity,
    },
    /// Settlers join the city they stand in (`B` there).
    JoinCity {
        unit: Entity,
    },
    /// Set Home City (`H`) in the city the unit stands in.
    SetHomeCity {
        unit: Entity,
    },
    /// A Settlers/Engineers terrain job ([`crate::terrain_work`]).
    TerrainJob {
        unit: Entity,
        job: u8,
    },
    /// Automate Settler (`K`, [`crate::automate`]): the unit works at once and then at the start of
    /// this person's turns, until an order to it stops it.
    Automate {
        unit: Entity,
    },
    /// Go To a destination over several turns ([`crate::goto`]).
    GoTo {
        unit: Entity,
        to: (u16, u16),
    },
    /// From here on a Go To that walks long asks this person "Continue moving unit?"
    /// ([`crate::goto`]). A client that can show the box sends it once a game; without it,
    /// as in every older checkpoint and for headless callers, the engine answers by itself.
    AskLongMoves,
    /// From here on this person's Go To, and Set Home City outside a city, go round the units
    /// that stand on the map now, as in the original (#803). Without it, as in every older
    /// checkpoint, the route search reads the stored unit bits, which ordinary moves leave stale.
    LiveUnits,
    /// The answer to that box for the unit that waits ([`HumanSession::long_move_question`]).
    LongMove {
        unit: Entity,
        go_on: bool,
    },
    /// To the same place on another map, one of [`HumanSession::ways_across`]; in games on all maps only.
    Cross {
        unit: Entity,
        map: usize,
    },
    /// To another map by the Transporter of the city the unit is in, to one of
    /// [`HumanSession::transporter_cities`].
    CityTransport {
        unit: Entity,
        city: Entity,
    },
    /// Build a transporter, one of [`HumanSession::transporters_to_build`]; in games on all maps only.
    BuildTransporter {
        unit: Entity,
        map: usize,
        kind: u8,
    },
    /// Resolve [`Decision::ShipPart`].
    ShipPart {
        decision: u64,
        kind: u8,
    },
    /// Send the spaceship on its way, as after the original's "Launch CONFIRMED!".
    LaunchShip,
    /// Unload (`U`): wake the sentried cargo in the unit's stack
    /// ([`crate::transport`]).
    Unload {
        unit: Entity,
    },
    /// Send home the lone envoy at `to`, which the original asks when a unit steps at it ([`crate::expel`]).
    Expel {
        unit: Entity,
        to: (u16, u16),
    },
    /// "Make Landfall" after the player chose it: the ship's landfall unit
    /// steps ashore ([`crate::transport`]).
    Landfall {
        unit: Entity,
        to: (u16, u16),
    },
    /// Paradrop (`P`) onto `to` after the player picked the tile
    /// ([`crate::airdrop`]); `sure` answers the incident question a city
    /// under treaty raises ([`crate::incident`], [`HumanSession::preview_incident`]).
    Paradrop {
        unit: Entity,
        to: (u16, u16),
        sure: bool,
    },
    /// Pillage (`Shift+P`, [`crate::pillage`]): `choice` is the menu entry
    /// picked (0 when the tile offers fewer than two), `sure` answers the
    /// incident question ([`HumanSession::preview_pillage`]).
    Pillage {
        unit: Entity,
        choice: u8,
        sure: bool,
    },
    /// Airlift (`L`) to the picked own city; `risk` answers
    /// `ENEMYFIGHTERS` ([`crate::airdrop`]).
    Airlift {
        unit: Entity,
        city: Entity,
        risk: bool,
    },
    /// Help build WONDER from the caravan menu ([`crate::caravan`]).
    HelpWonder {
        unit: Entity,
        city: Entity,
    },
    /// Establish trade route from the Caravan Options menu
    /// ([`crate::trade_route`]).
    EstablishRoute {
        unit: Entity,
        city: Entity,
    },
    /// A Diplomat mission from the Spy Options menu ([`crate::diplomat`]).
    DiplomatMission {
        unit: Entity,
        city: Entity,
        mission: u8,
        /// Yes to the questions Steal Technology asks (`WorldState::steal_questions`).
        sure: bool,
    },
    /// A Spy's Steal Technology with the technology picked from the list
    /// ([`HumanSession::preview_steal_list`]); `sure` as for `DiplomatMission`.
    StealSpecific {
        unit: Entity,
        city: Entity,
        advance: u8,
        sure: bool,
    },
    /// A Spy's Industrial Sabotage with the target picked from the improvement list
    /// ([`HumanSession::preview_sabotage_list`]); 0 is the production.
    SabotageSpecific {
        unit: Entity,
        city: Entity,
        target: u8,
        sure: bool,
    },
    /// Incite a Revolt from its price menu ([`crate::incite`]): 1 pays, 2 pays twice.
    InciteRevolt {
        unit: Entity,
        city: Entity,
        choice: u8,
    },
    /// The own Diplomat or Spy `unit` pays for the one foreign unit on the tile `to` in the open and
    /// steps there, or a Spy sabotages it ([`HumanSession::preview_parley`], [`crate::bribe`]).
    BribeUnit {
        unit: Entity,
        to: (u16, u16),
        sabotage: bool,
    },
}

/// A Caravan Options menu a Go To stopped at: the city, the item ids and
/// the city's tile.
pub type GotoGate = (Entity, Vec<u8>, (u16, u16));

/// What the Pillage command asks before it acts ([`HumanSession::preview_pillage`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PillagePreview {
    /// What the tile holds, in the original's menu order; a pick is asked
    /// for from two entries up (`crate::pillage::menu`).
    pub entries: Vec<u8>,
    /// The incident check's first question, when the nearest city is another
    /// civ's and the civ is a human's.
    pub gate: Option<crate::incident::Gate>,
}

/// One destination Airlift offers: the city, how many interceptors the
/// airlift would meet (`ENEMYFIGHTERS` is asked when above zero) and whether
/// the city has already airlifted this turn (`ALREADYAIRLIFT` after the
/// pick).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AirliftOffer {
    pub city: Entity,
    pub interceptors: u32,
    pub airlifted: bool,
}

/// One city the G list offers (`0x5493c7`, #623): the city and its tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GotoOffer {
    pub city: Entity,
    pub at: (u16, u16),
    /// The item's decoration: polluted tiles around the city (Settlers
    /// only) and an Airport in an own city ([`crate::goto_list::CityMarks`]).
    pub marks: crate::goto_list::CityMarks,
}

/// The G command's list for a unit: the offers in list order and whether
/// "All Players" is set (the owner had no listed city, or asked for it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GotoList {
    pub offers: Vec<GotoOffer>,
    pub show_all: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Request {
    pub civ: u8,
    pub revision: u64,
    pub id: u64,
    pub command: Command,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    pub revision: u64,
    pub phase: Phase,
    pub decision: Option<Decision>,
    pub result: Option<OrderResult>,
}

/// A spaceship as the window shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct ShipSeen {
    pub civ: u8,
    pub ship: tot_kit::SavedShip,
    pub figures: crate::spaceship::Figures,
    /// How many parts of each kind the structurals carry.
    pub carried: [i32; 6],
}

/// Only the human's own round results are retained. No spectator event feed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    Grew(usize),
    Starved(usize),
    CityDestroyed(usize),
    UnitDisbanded(usize),
    /// What an own city has to say of its turn. It words what [`Notice::Starved`] and [`Notice::UnitDisbanded`] count.
    City(usize, crate::city_told::CityTold),
    Production(usize, Built),
    Discovery(usize),
    Revolution,
    /// Pollution on a tile near this own city that the civ has seen (`POLLUTION`).
    Pollution(usize),
    /// This own city's Nuclear Plant melted down (`CHERNOBYL`).
    Meltdown(usize),
    /// The world is about to warm (`FEARWARMING`).
    WarmingFeared,
    /// The world warmed (`GLOBALWARMING`).
    Warmed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HumanView {
    pub revision: u64,
    pub phase: Phase,
    pub game_over: Option<crate::events::EventGameOver>,
    /// The outcome of a finished game ([`crate::victory`]); `None` for a scenario ENDGAME.
    pub ending: Option<crate::victory::Ending>,
    /// The last round close raised the year-2000 warning.
    pub retirement_warning: bool,
    pub observation: Observation,
    /// Contact identities and recorded relationships visible to this seat.
    pub contacts: Vec<KnownContact>,
    pub decision: Option<Decision>,
    pub notices: Vec<Notice>,
    /// Scenario event TEXT boxes shown to the human since its last turn ended
    /// (#326), oldest first; `No Broadcast` boxes only when it triggered them.
    pub event_texts: Vec<String>,
    /// How many event boxes the human has been shown in this session; a
    /// client shows the last `event_serial - seen` of `event_texts`.
    pub event_serial: u64,
    /// What the person has heard of the computer civs since their last turn ended, oldest first, and how much in
    /// this session: a client shows the last `dispatch_serial - seen`.
    pub dispatches: Vec<Dispatch>,
    pub dispatch_serial: u64,
    /// What the person's civ saw of the others' moves since their last turn ended, oldest first, and how much in this
    /// session, as with the dispatches.
    pub sights: Vec<Seen>,
    pub sight_serial: u64,
    pub units: Vec<Entity>,
    /// Slots of the own units marked automated (`K`, [`crate::automate`]).
    pub automated: Vec<usize>,
    pub cities: Vec<Entity>,
    /// Identities only for cities present in the filtered observation.
    pub known_cities: Vec<Entity>,
    /// Those of them that count as objectives, by slot, each as last seen: nothing where the scenario does not decide by
    /// objectives.
    pub objectives: Vec<crate::victory::CityObjective>,
    pub production_choices: Vec<(Entity, Vec<i8>)>,
    /// (visible unit slot, current HP, maximum HP), filtered before transport.
    pub unit_health: Vec<(usize, u32, u32)>,
    /// (own unit slot, the panel's fuel figure) for own units whose type has
    /// a range (#564, [`crate::WorldState::unit_fuel`]).
    pub unit_fuel: Vec<(usize, i32)>,
    /// (own unit slot, its home city slot, `None` for no home) for every own unit, and
    /// (own city slot, the shields it pays for its units, [`crate::WorldState::unit_support`]):
    /// the Defense Minister's support lines (#202).
    pub unit_homes: Vec<(usize, Option<usize>)>,
    pub city_support: Vec<(usize, i32)>,
    /// (own city slot, its trade routes in slot order) for own cities that have any (#566).
    pub city_routes: Vec<(usize, Vec<CityRoute>)>,
    /// (visible unit slot, its place in its tile's stack, 0 = head): the
    /// engine keeps the original's stack order (#563); the map draws the
    /// head, as the original's tile lookup `0x5691ed` returns it.
    pub unit_stack: Vec<(usize, u16)>,
    pub city_citizens: Vec<crate::citizens::CityCitizens>,
    pub city_info: Vec<crate::city_info::CityInfo>,
    pub city_production: Vec<crate::city_production::CityProductionView>,
    pub production_context_city: Option<Entity>,
    /// The human civilization's committed shares and their cap.
    pub rates: Option<crate::rates::RatesView>,
    /// The research goal (one global value in the original), cleared when known.
    pub goal: Option<usize>,
    /// Whether a voluntary revolution may be started now.
    pub revolution_available: bool,
    /// Advances that may be set as the goal (not known, enabled, defined).
    pub goal_choices: Vec<usize>,
    /// While the human civ is in Anarchy: the turn counter at which the
    /// government chooser will next open.
    pub anarchy_choice_turn: Option<i16>,
    /// While a revolution may be started: the turn counter at which the
    /// government chooser would open if it began now.
    pub revolution_choice_turn: Option<i16>,
}

/// One trade route of an own city, with what the original's city window shows of it
/// (`0x4e628c..0x4e6520`, read, not executed; no gate on Trade).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CityRoute {
    /// The first three characters of the partner city's name (`0x4e6323..0x4e632b`). No more of
    /// a possibly unknown foreign city is exposed.
    pub partner: String,
    /// The commodity number; `None` for food (a negative slot, `0x4e6361`).
    pub commodity: Option<u8>,
    /// Trade arrows before corruption ([`crate::WorldState::trade_route_income`]); 0 for food,
    /// which costs the city one food instead.
    pub arrows: i32,
}

/// What a civ and its leader are called.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CivNames {
    pub leader: String,
    pub plural: String,
    pub adjective: String,
    pub female: bool,
}

/// A view that was built for one revision, whole or without what the cities make ([`HumanSession::glance`]).
#[derive(Clone)]
struct Kept {
    revision: u64,
    whole: bool,
    view: Arc<HumanView>,
}

/// Owns the game and opponent policies. Adapters cannot bypass recording or
/// supply their own Player for the human. Retry receipts live for this session;
/// changed payloads with a reused request ID are rejected, never reexecuted.
#[derive(Clone)]
pub struct HumanSession {
    view_cache: std::cell::RefCell<Option<Kept>>,
    known_tiles: Vec<Option<crate::player::TileView>>,
    known_cities: BTreeMap<usize, (u32, crate::player::CityView)>,
    /// What each city was worth as an objective when it was last seen, by slot with the city's id. No checkpoint has it: it
    /// follows from the journal as the cities do.
    seen_worth: BTreeMap<usize, (u32, i32)>,
    origin: Origin,
    initializer: Option<ScenarioInitializer>,
    // Shared execution rules. A version-specific continuation reads the
    // checkpoint's original recipe from the initializer.
    knowledge_recipe: ScenarioKnowledgeRecipe,
    saved_initial: Option<SavedInitialView>,
    /// On the heap: a session is copied by value in many places.
    saved_move_state: Option<Box<tot_kit::SaveFile>>,
    staged_round: Option<StagedRound>,
    /// On the heap: sessions are handed about by value, and debug builds keep each copy on the stack.
    game: Box<Game>,
    human: u8,
    /// The opponents' policy (#261): the one that stands for all of them ([`LineUp::summary`]).
    policy: crate::campaign::AiPolicy,
    /// Who plays each other civ ([`crate::lineup`]); recorded in checkpoints. The person's own seat is nobody's.
    seats: LineUp,
    /// The characters among them that an army of ours plays, a bit each.
    our_armies: u8,
    /// What the characters among them go by, for a checkpoint to find the same again.
    sheet: Option<u64>,
    /// The engine seed the opponents were made with, and the civs living when the session began:
    /// a living civ outside it with no player was born of a civil war and takes `policy`.
    seed: u64,
    initial_living: Vec<u8>,
    revision: u64,
    cursor: u8,
    actions: usize,
    last_ai: Option<OrderResult>,
    last_human: Option<OrderResult>,
    decision: Option<Decision>,
    goal: Option<usize>,
    next_decision: u64,
    receipts: BTreeMap<u64, (Request, Response)>,
    notices: Vec<Notice>,
    /// Of the cities that the notices say are lost.
    lost_names: BTreeMap<usize, String>,
    /// Event TEXT boxes for the human since its last turn ended (#326).
    event_texts: Vec<String>,
    event_serial: u64,
    /// The pictures of the last texts, by the serial each had.
    event_pictures: Vec<(u64, Vec<crate::scripts::ScriptPicture>)>,
    /// News of the computer civs and the talk that waits for an answer.
    foreign: Box<Foreign>,
    sights: Sights,
    /// Battles that a client has not taken yet; not in a checkpoint.
    fights: Vec<crate::fights::Fight>,
    /// Entries of the event engine's text log already examined.
    event_cursor: usize,
    /// Nobody plays: every civ has a computer player ([`HumanSession::watch_scenario`]).
    watch: Option<watch::Watch>,
    /// A checkpoint's inputs are being replayed.
    replaying: bool,
    /// A staged round close found the game over, so the barbarians' city pass has yet to run.
    barbarian_pass_held: bool,
    journal: Vec<Operation>,
}

/// Where a session's initial state comes from; recorded in checkpoints.
#[derive(Debug, Clone)]
enum Origin {
    Generated(Box<NewGameConfig>),
    /// Experimental scenario entry (decision 0008, 2026-11-18).
    Scenario(ScenarioOrigin),
}

impl Origin {
    fn descriptor(&self) -> String {
        match self {
            Self::Generated(config) => config.descriptor(),
            Self::Scenario(s) => {
                format!(
                    "scenario {} {} {:016x} {}",
                    crate::scenario::hex(s.path.as_bytes()),
                    s.len,
                    s.fingerprint,
                    s.seed
                ) + &s.start().words()
            }
        }
    }
}

/// The scenario file an experimental scenario session started from: its
/// install-relative path, size and content fingerprint, and the engine seed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenarioOrigin {
    pub path: String,
    pub len: usize,
    pub fingerprint: u64,
    pub seed: u64,
    /// The game is played on all maps of the file ([`crate::several_maps`]); the word `all-maps` ends its setup.
    pub all_maps: bool,
    /// The level chosen instead of the file's ([`ScenarioStart::difficulty`]); its setup has `difficulty=N` then.
    pub difficulty: Option<u8>,
    /// The same of the barbarians ([`ScenarioStart::barbarians`]): `barbarians=N`.
    pub barbarians: Option<u8>,
    /// Whether the person's leader is a woman, where the file says otherwise ([`ScenarioStart::woman`]): `woman=1` or `0`.
    pub woman: Option<bool>,
    /// The name the person's leader has instead of the file's: `leader=NAME`.
    pub leader: Option<crate::tribes::Name>,
}

/// What a person chooses of a scenario before anything of it is computed. Each choice is a word at the end of the setup
/// line, and one that is not made leaves no trace there.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScenarioStart {
    /// See [`ScenarioOrigin::all_maps`].
    pub all_maps: bool,
    /// 0 Chieftain to 5 Deity, as the original asks for it when a scenario is opened (`0x4186d4..0x41876f`, with the
    /// file's level chosen beforehand); `None` is the file's.
    pub difficulty: Option<u8>,
    /// 0 villages only to 3 raging hordes; `None` is the file's. The original asks it for a new world alone (`0x415d71`)
    /// and leaves a scenario at its file's: this choice is ours, by the owner's wish.
    pub barbarians: Option<u8>,
    /// Whether the person's leader is a woman (`GENDER`, `0x418771`: the bit `0x200` of the civ's word `0x5f68a0`); `None`
    /// is as in the file. The ruler's title goes by it.
    pub woman: Option<bool>,
    /// The leader's name (`NAME`, `0x418993`), up to 23 characters; `None` is the file's.
    pub leader: Option<crate::tribes::Name>,
}

impl From<bool> for ScenarioStart {
    fn from(all_maps: bool) -> Self {
        Self {
            all_maps,
            ..Self::default()
        }
    }
}

/// A setting as a word of the setup line, `name=N`: as it is written, and no other way.
fn setting(word: &str, name: &str, most: u8) -> Option<u8> {
    let digit = word.strip_prefix(name)?.strip_prefix('=')?;
    let level = digit.parse().ok()?;
    (digit.len() == 1 && level <= most).then_some(level)
}

/// The name of a civ's leader in a file, and whether she is a woman: what the original has chosen beforehand.
pub fn filed_leader(sav: &tot_kit::SaveFile, civ: u8) -> (String, bool) {
    let civ = usize::from(civ & 7);
    let names = sav.civ_names.get(civ.wrapping_sub(1));
    let name = names.and_then(|n| n.strings.first().cloned());
    let woman = sav.ai_state.civ_flags[civ] & 0x200 != 0;
    (name.unwrap_or_default(), woman)
}

impl ScenarioStart {
    /// Whether anything but the maps is other than in the file.
    fn chooses(&self) -> bool {
        let levels = self.difficulty.is_some() || self.barbarians.is_some();
        levels || self.woman.is_some() || self.leader.is_some()
    }

    /// The choices at the end of a setup line.
    pub(crate) fn words(self) -> String {
        let maps = if self.all_maps { " all-maps" } else { "" };
        let word = |name: &str, level: Option<u8>| {
            level.map_or_else(String::new, |n| format!(" {name}={n}"))
        };
        let level = word("difficulty", self.difficulty);
        let barbarians = word("barbarians", self.barbarians);
        let woman = word("woman", self.woman.map(u8::from));
        let leader = self.leader.map_or_else(String::new, |name| {
            format!(" leader={}", crate::tribes::encode(name.as_str()))
        });
        format!("{maps}{level}{barbarians}{woman}{leader}")
    }

    /// The same without what the file says itself. Only a scenario's own file can be begun otherwise.
    /// `human`: the person, whose leader it is.
    pub(crate) fn for_file(self, sav: &tot_kit::SaveFile, human: u8) -> Result<Self, String> {
        let (name, woman) = filed_leader(sav, human);
        let start = Self {
            difficulty: self.difficulty.filter(|&d| d != sav.difficulty),
            barbarians: self.barbarians.filter(|&b| b != sav.barbarian_level),
            woman: self.woman.filter(|&w| w != woman),
            leader: self.leader.filter(|n| n.as_str() != name),
            ..self
        };
        if start.difficulty.is_some_and(|d| d > 5) {
            return Err("a difficulty is a number from 0 to 5".into());
        }
        if start.barbarians.is_some_and(|b| b > 3) {
            return Err("the barbarians' level is a number from 0 to 3".into());
        }
        if start.chooses() && !crate::scenario::is_scenario_file(sav) {
            return Err(
                "only a scenario's own file can be begun at another difficulty, with other barbarians or another leader"
                    .into(),
            );
        }
        Ok(start)
    }

    /// Puts what is chosen into a world that has just been read, before anything goes by it.
    pub(crate) fn set_in(self, world: &mut crate::WorldState, human: u8) {
        if let Some(woman) = self.woman {
            let word = &mut world.ai_state.civ_flags[usize::from(human & 7)];
            *word = *word & !0x200 | if woman { 0x200 } else { 0 };
        }
        let entry = world.civs.iter_mut().find(|c| c.id == human);
        if let (Some(name), Some(entry)) = (self.leader, entry) {
            match entry.names.first_mut() {
                Some(first) => *first = name.as_str().into(),
                None => entry.names.push(name.as_str().into()),
            }
        }
        if let Some(level) = self.difficulty {
            world.difficulty = level;
        }
        if let Some(level) = self.barbarians {
            world.seed_word = world.seed_word & 0xff00 | u16::from(level);
        }
    }
}

impl ScenarioOrigin {
    fn start(&self) -> ScenarioStart {
        ScenarioStart {
            all_maps: self.all_maps,
            difficulty: self.difficulty,
            barbarians: self.barbarians,
            woman: self.woman,
            leader: self.leader,
        }
    }

    /// Parses a checkpoint `setup` value written for a scenario session.
    pub fn parse(setup: &str) -> Option<Self> {
        let mut f = setup.strip_prefix("scenario ")?.split(' ');
        let path = String::from_utf8(crate::scenario::unhex(f.next()?)?).ok()?;
        let len = f.next()?.parse().ok()?;
        let fingerprint = u64::from_str_radix(f.next()?, 16).ok()?;
        let seed = f.next()?.parse().ok()?;
        let mut word = f.next();
        let all_maps = word == Some("all-maps");
        if all_maps {
            word = f.next();
        }
        let difficulty = word.and_then(|w| setting(w, "difficulty", 5));
        if difficulty.is_some() {
            word = f.next();
        }
        let barbarians = word.and_then(|w| setting(w, "barbarians", 3));
        if barbarians.is_some() {
            word = f.next();
        }
        let woman = word.and_then(|w| setting(w, "woman", 1));
        if woman.is_some() {
            word = f.next();
        }
        let leader = word.and_then(|w| {
            let written = w.strip_prefix("leader=")?;
            let name = crate::tribes::Name::new(&crate::tribes::decode(written).ok()?).ok()?;
            (crate::tribes::encode(name.as_str()) == written).then_some(name)
        });
        if leader.is_some() {
            word = f.next();
        }
        word.is_none().then_some(Self {
            path,
            len,
            fingerprint,
            seed,
            all_maps,
            difficulty,
            barbarians,
            woman: woman.map(|w| w == 1),
            leader,
        })
    }
}

#[derive(Debug, Clone, Copy)]
enum Operation {
    Input(Request),
    Advance(usize),
}

impl HumanSession {
    /// Whether this person is asked "Continue moving unit?" ([`Command::AskLongMoves`]).
    pub fn asks_long_moves(&self) -> bool {
        self.game.world.asks_long_moves(self.human)
    }
    /// Whether this person's automated units work. In a game that was loaded with some, they begin
    /// with the first [`Command::Automate`].
    pub fn automation_works(&self) -> bool {
        self.game.world.automation_works(self.human)
    }
    /// Whether this person's Go To goes round the live units ([`Command::LiveUnits`]).
    pub fn asks_live_units(&self) -> bool {
        self.game.world.asks_live_units(self.human)
    }
    /// The unit whose Go To waits for the answer to "Continue moving unit?", once no other
    /// decision is open. Until [`Command::LongMove`] answers it, other orders are refused.
    pub fn long_move_question(&self) -> Option<Entity> {
        if self.decision.is_some() || self.phase() != Phase::Human {
            return None;
        }
        let (slot, id) = self.game.world.long_move_question(self.human)?;
        Some(Entity { slot, id })
    }
    /// Next unused canonical input ID, including after checkpoint restoration.
    pub fn next_request_id(&self) -> Result<u64, &'static str> {
        self.receipts
            .keys()
            .next_back()
            .copied()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or("human request IDs exhausted")
    }
    pub fn generated(config: NewGameConfig, rules: Rules, human: u8) -> Result<Self, String> {
        Self::generated_with_policy(config, rules, human, crate::campaign::AiPolicy::BuiltIn1)
    }

    /// `generated` with the opponents' policy (#261). The human seat has no
    /// AI player either way; only the opponents' line-up changes, and the
    /// choice is recorded in checkpoints so replays restore it.
    pub fn generated_with_policy(
        config: NewGameConfig,
        rules: Rules,
        human: u8,
        policy: crate::campaign::AiPolicy,
    ) -> Result<Self, String> {
        Self::generated_with_events(config, rules, None, human, policy)
    }

    /// The same with the `Events.txt` of its kind ([`crate::kinds`]).
    pub fn generated_with_events(
        config: NewGameConfig,
        rules: Rules,
        events: Option<crate::events::EventEngine>,
        human: u8,
        policy: crate::campaign::AiPolicy,
    ) -> Result<Self, String> {
        if AiPolicy::parse(policy.id()).is_err() {
            return Err(crate::campaign::SCENARIOS_ONLY.into());
        }
        let slots = config.slots(&rules)?;
        if !slots.contains(&human) || config.tribe_slot(&rules).is_some_and(|slot| slot != human) {
            return Err("human civilization is outside the generated setup".into());
        }
        let game = Game::generated_human_with_events(config, rules, events, human)?;
        let seed = u64::from(config.gameplay_seed);
        Self::with_game(
            game,
            Origin::Generated(Box::new(config)),
            human,
            policy,
            seed,
            slots,
            InitialKnowledge::Engine { resumed: false },
        )
    }

    /// Experimental scenario entry (decision 0008, 2026-11-18): `path` is the
    /// file's install-relative path (recorded, never read here), `save` its
    /// bytes, `rules`/`events` those beside it. Opponents are every other
    /// civilization 1–7, played by `policy`. Not faithful scenario import:
    /// see [`crate::scenario::preflight`] for the gaps shown to the player.
    pub fn scenario(
        path: &str,
        save: &[u8],
        rules: Rules,
        events: Option<crate::events::EventEngine>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
    ) -> Result<Self, String> {
        Self::scenario_with_knowledge(
            ScenarioInput {
                path,
                snapshot: save,
                rules,
                events,
            },
            human,
            policy,
            seed,
            None,
            ScenarioKnowledgeRecipe::EngineSightV1,
            None,
            false,
        )
    }

    /// `mode`: how the game starts; `None` as before #874, when no scenario's save resumed.
    #[allow(clippy::too_many_arguments)]
    fn scenario_with_knowledge(
        input: ScenarioInput<'_>,
        human: u8,
        lineup: impl Into<LineUp>,
        seed: u64,
        projection: Option<crate::saved_knowledge::SavedMapKnowledge>,
        recipe: ScenarioKnowledgeRecipe,
        mode: Option<ScenarioStartMode>,
        start: impl Into<ScenarioStart>,
    ) -> Result<Self, String> {
        let mut start = start.into();
        let lineup = lineup.into().against(human);
        if start.chooses() {
            let saved = tot_kit::parse_sav(input.snapshot).map_err(|e| e.to_string())?;
            start = start.for_file(&saved, human)?;
        }
        let ScenarioInput {
            path,
            snapshot: save,
            rules,
            events,
        } = input;
        if path.is_empty() || path.len() > 1024 {
            return Err("scenario path must be 1–1024 bytes".into());
        }
        let mode = match mode {
            Some(mode) => mode,
            None => {
                let saved = tot_kit::parse_sav(save).map_err(|e| e.to_string())?;
                if crate::scenario::is_scenario_save(&saved) {
                    ScenarioStartMode::FreshTurn
                } else {
                    crate::scenario::start_mode(&saved, &rules, None, human)
                }
            }
        };
        let (mut game, resumed) = Game::scenario_human_on(
            path,
            save,
            seed,
            rules,
            events,
            human,
            projection.is_none(),
            mode,
            start,
        )?;
        if lineup.has_the_originals() {
            game.take_over_plans(save, resumed)?;
        }
        if lineup.characters() != 0 {
            game.world.cast = Self::shipped_cast(save, lineup)?;
        }
        if projection.is_some() && !resumed {
            return Err("saved initial view requires the saved-round context".into());
        }
        if projection.is_some() && !resumed {
            return Err("saved initial view requires a supported saved-round context".into());
        }
        let origin = Origin::Scenario(ScenarioOrigin {
            path: path.to_string(),
            len: save.len(),
            fingerprint: crate::player::fnv64(save),
            seed,
            all_maps: start.all_maps,
            difficulty: start.difficulty,
            barbarians: start.barbarians,
            woman: start.woman,
            leader: start.leader,
        });
        let initial = match projection {
            Some(p) => InitialKnowledge::Saved(p, recipe),
            None => InitialKnowledge::Engine { resumed },
        };
        Self::with_game(game, origin, human, lineup, seed, 1..=7, initial)
    }

    /// Our characters for these seats of the scenario; each of them must have one.
    fn shipped_cast(save: &[u8], lineup: LineUp) -> Result<Cast, String> {
        let saved = tot_kit::parse_sav(save).map_err(|e| e.to_string())?;
        let sheet = Sheet::shipped(crate::character::scenario_key(&saved));
        let cast = sheet.map_or_else(Cast::default, |s| s.cast);
        let seats = lineup.characters();
        if let Some(civ) = (1..8).find(|&c| seats >> c & 1 != 0 && !cast.has(c)) {
            return Err(format!(
                "there is no character for civilization {civ} of this scenario"
            ));
        }
        Ok(cast.only(seats))
    }

    /// Explicit legacy experimental session with a schema-1 initializer and
    /// format-3 checkpoints. This records a reconstruction policy; it grants
    /// no faithful native-import admission. Dependencies must describe the
    /// same captured bytes used to construct the input, never later rereads.
    pub fn scenario_initialized(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::EngineSightV1,
        )
    }

    /// Current experimental entry: eligible saved-round contexts use a
    /// schema-2 saved initial view. Others retain the schema-1 recipe. Both
    /// remain experimental; subsequent accepted gameplay uses engine fog.
    pub fn scenario_initialized_current(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        let start = ScenarioStart::default();
        Self::scenario_begun(input, human, policy, seed, dependencies, start)
    }

    /// [`Self::scenario_initialized_current`] on all maps of the file ([`crate::several_maps`]); it knows what the engine
    /// sees at the start, not a saved view.
    pub fn scenario_on_all_maps(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_begun(input, human, policy, seed, dependencies, true.into())
    }

    /// Either of them, with what the person has chosen before it begins; `policy` is one for all the others or a [`LineUp`]
    /// of them, whose characters are those we ship for the scenario.
    pub fn scenario_begun(
        input: ScenarioInput<'_>,
        human: u8,
        policy: impl Into<LineUp>,
        seed: u64,
        dependencies: &str,
        start: ScenarioStart,
    ) -> Result<Self, String> {
        if input.snapshot.len() > 16 * 1024 * 1024 {
            return Err("scenario snapshot exceeds 16 MiB".into());
        }
        let blocked = || -> Result<bool, String> {
            let saved = tot_kit::parse_sav(input.snapshot).map_err(|e| e.to_string())?;
            let events = input.events.as_ref().map(|e| &e.file);
            Ok(crate::scenario::saved_view_blocker(&saved, &input.rules, events, human).is_some())
        };
        let recipe = if start.all_maps || blocked()? {
            ScenarioKnowledgeRecipe::EngineSightV1
        } else {
            ScenarioKnowledgeRecipe::SavedInitialThenEngineV1
        };
        Self::scenario_initialized_as(
            input,
            human,
            policy,
            seed,
            dependencies,
            recipe,
            false,
            start,
        )
    }

    /// Explicit opt-in for inspecting a saved round with per-civilization
    /// city work before orders. The normal scenario entry continues to use
    /// its existing recipes. Subsequent visibility and city mechanics use
    /// the engine model, with city passes executed as indivisible work items.
    pub fn scenario_initialized_staged_round(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedInitialStagedRoundV1,
        )
    }

    /// Opt into saved-view movement for ordinary land steps and skips before other
    /// accepted gameplay changes the saved context. City and opponent work
    /// follows the staged engine scheduler.
    pub fn scenario_initialized_saved_movement(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedMovementStagedRoundV1,
        )
    }

    /// Opt into the saved-view movement recipe with guarded city work
    /// and nonspatial opponent orders. Other orders use engine observation.
    pub fn scenario_initialized_saved_city_view(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedCityViewStagedRoundV1,
        )
    }

    /// Opt into guarded opponent moves between unseen land and friendly city stacks.
    pub fn scenario_initialized_saved_opponent_stack(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedOpponentStackV1,
        )
    }

    /// Opt into a guarded unseen opponent battle in the saved-view recipe.
    pub fn scenario_initialized_saved_opponent_combat(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedOpponentCombatV1,
        )
    }

    /// Keep the saved view through a checked human city unit birth.
    pub fn scenario_initialized_saved_human_production(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedHumanProductionV1,
        )
    }

    /// Retain the checked saved view through the witnessed opponent encounter.
    pub fn scenario_initialized_saved_opponent_contact(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedOpponentContactV1,
        )
    }

    /// Retain the checked saved view through the witnessed occupied-city attack.
    pub fn scenario_initialized_saved_opponent_city_combat(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedOpponentCityCombatV1,
        )
    }

    /// Retain the checked saved view through the witnessed opponent hut entry.
    pub fn scenario_initialized_saved_opponent_hut(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedOpponentHutV1,
        )
    }

    /// Retain the checked saved view through the witnessed armed field arrival.
    pub fn scenario_initialized_saved_opponent_armed_stack(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedOpponentArmedStackV1,
        )
    }

    /// Retain saved observation through the second witnessed armed field arrival.
    pub fn scenario_initialized_saved_opponent_armed_stack_v2(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedOpponentArmedStackV2,
        )
    }

    /// Retain saved observation through the witnessed opponent refusal.
    pub fn scenario_initialized_saved_opponent_zone(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedOpponentZoneV1,
        )
    }

    /// Retain saved observation through the witnessed hidden opponent founding.
    pub fn scenario_initialized_saved_opponent_founding(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedOpponentFoundingV1,
        )
    }

    /// Retain saved observation through the checked turn-47 opponent arrival.
    pub fn scenario_initialized_saved_opponent_westward(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedOpponentWestwardV1,
        )
    }

    /// Retain saved observation through the hidden naval arrival at turn close.
    pub fn scenario_initialized_saved_naval_arrival(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedNavalArrivalV1,
        )
    }

    /// Retain saved observation during movement away from the hidden naval stack.
    pub fn scenario_initialized_saved_remote_naval_stack(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1,
        )
    }

    /// Retain saved observation through the checked naval arrival with alternate unit slots.
    pub fn scenario_initialized_saved_naval_allocation(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV1,
        )
    }

    /// Extend the experimental saved view through the witnessed turn-50
    /// departure of civ 5's linked unit into its own city.
    pub fn scenario_initialized_saved_naval_allocation_v2(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV2,
        )
    }

    /// Extend the experimental saved view through civ 7's witnessed road
    /// move and subsequent exhaustion in place.
    pub fn scenario_initialized_saved_naval_allocation_v3(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV3,
        )
    }

    /// Extend the experimental saved view through civ 7's witnessed stack
    /// arrival from the unconnected tile.
    pub fn scenario_initialized_saved_naval_allocation_v4(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV4,
        )
    }

    /// Extend the experimental saved view through civ 2's witnessed
    /// first eastward refusal on turn 51.
    pub fn scenario_initialized_saved_naval_allocation_v5(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV5,
        )
    }

    /// Extend the experimental saved view through civ 2's witnessed
    /// turn-51 retries until its mover exhausts in place.
    pub fn scenario_initialized_saved_naval_allocation_v6(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV6,
        )
    }

    /// Extend the experimental replay through the witnessed first Wait
    /// after the checked turn-51 human entry.
    pub fn scenario_initialized_saved_naval_allocation_v7(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV7,
        )
    }

    /// Extend the experimental replay through the witnessed turn-51
    /// Wait cycle and its deferral resets.
    pub fn scenario_initialized_saved_naval_allocation_v8(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV8,
        )
    }

    /// Extend the experimental replay through the two witnessed
    /// human Skip commands on turn 51.
    pub fn scenario_initialized_saved_naval_allocation_v9(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV9,
        )
    }

    /// Extend the experimental replay through the witnessed turn-51
    /// human departure into the occupied field stack.
    pub fn scenario_initialized_saved_naval_allocation_v10(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV10,
        )
    }

    /// Extend the experimental replay through the witnessed turn-51
    /// civ-5 approach and exhaustion in place.
    pub fn scenario_initialized_saved_naval_allocation_v11(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV11,
        )
    }

    /// Extend the experimental replay through the witnessed turn-51
    /// civ-5 field combat and its captured observation.
    pub fn scenario_initialized_saved_naval_allocation_v12(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV12,
        )
    }

    /// Extend the experimental replay through the witnessed hidden civ-7
    /// founding on turn 51.
    pub fn scenario_initialized_saved_naval_allocation_v13(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV13,
        )
    }

    /// Extend the experimental replay through the witnessed civ-7 field-stack
    /// refusal on turn 51.
    pub fn scenario_initialized_saved_naval_allocation_v14(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV14,
        )
    }

    /// Extend the experimental replay through the witnessed civ-7 slot-42
    /// refusal on turn 51.
    pub fn scenario_initialized_saved_naval_allocation_v15(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV15,
        )
    }

    /// Extend the experimental replay through the witnessed turn-51 slot-33
    /// retries and the engine's handoff to human turn 52.
    pub fn scenario_initialized_saved_naval_allocation_v16(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV16,
        )
    }

    /// Extend the experimental replay with the witnessed saved movement
    /// refresh at the turn-51 round close.
    pub fn scenario_initialized_saved_naval_allocation_v17(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV17,
        )
    }

    /// Extend the experimental replay through the witnessed turn-52 field-stack
    /// focus, Wait and Skip.
    pub fn scenario_initialized_saved_naval_allocation_v18(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV18,
        )
    }

    /// Extend the experimental replay through slot 36's witnessed turn-52 Wait
    /// and Skip after either slot-26 input.
    pub fn scenario_initialized_saved_naval_allocation_v19(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV19,
        )
    }

    /// Extend the experimental replay through slot 18's witnessed turn-52 Wait
    /// and Skip after the two field-stack inputs.
    pub fn scenario_initialized_saved_naval_allocation_v20(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV20,
        )
    }

    /// Extend the experimental replay through slot 9's witnessed turn-52 Wait
    /// and Skip after the three covered inputs.
    pub fn scenario_initialized_saved_naval_allocation_v21(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
    ) -> Result<Self, String> {
        Self::scenario_initialized_recipe(
            input,
            human,
            policy,
            seed,
            dependencies,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV21,
        )
    }

    fn scenario_initialized_recipe(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        dependencies: &str,
        recipe: ScenarioKnowledgeRecipe,
    ) -> Result<Self, String> {
        Self::scenario_initialized_as(
            input,
            human,
            policy,
            seed,
            dependencies,
            recipe,
            false,
            false,
        )
    }

    /// `fresh`: the checkpoint this restores began a scenario's save with a fresh turn, as every
    /// build before #874 did, and goes on so.
    #[allow(clippy::too_many_arguments)]
    fn scenario_initialized_as(
        input: ScenarioInput<'_>,
        human: u8,
        policy: impl Into<LineUp>,
        seed: u64,
        dependencies: &str,
        recipe: ScenarioKnowledgeRecipe,
        fresh: bool,
        start: impl Into<ScenarioStart>,
    ) -> Result<Self, String> {
        let start = start.into();
        if start.all_maps && recipe != ScenarioKnowledgeRecipe::EngineSightV1 {
            return Err("a saved view knows the first map alone".into());
        }
        if !dependencies.starts_with("totengine-scenario-dependencies 1\n")
            || dependencies.len() > 128 * 1024
        {
            return Err("unsupported or oversized scenario dependency manifest".into());
        }
        if input.snapshot.len() > 16 * 1024 * 1024 {
            return Err("scenario snapshot exceeds 16 MiB".into());
        }
        if input
            .events
            .as_ref()
            .is_some_and(|e| !e.pristine_initializer_input())
        {
            return Err(
                "scenario initializer needs pristine event input, not a running event engine"
                    .into(),
            );
        }
        let input_events = input
            .events
            .as_ref()
            .map_or(0, crate::events::EventEngine::initializer_fingerprint);
        let saved = tot_kit::parse_sav(input.snapshot).map_err(|e| e.to_string())?;
        let base_recipe = recipe.base_recipe();
        if matches!(
            base_recipe,
            ScenarioKnowledgeRecipe::SavedInitialStagedRoundV1
                | ScenarioKnowledgeRecipe::SavedMovementStagedRoundV1
                | ScenarioKnowledgeRecipe::SavedCityViewStagedRoundV1
                | ScenarioKnowledgeRecipe::SavedOpponentStackV1
                | ScenarioKnowledgeRecipe::SavedOpponentCombatV1
                | ScenarioKnowledgeRecipe::SavedHumanProductionV1
                | ScenarioKnowledgeRecipe::SavedOpponentContactV1
                | ScenarioKnowledgeRecipe::SavedOpponentCityCombatV1
                | ScenarioKnowledgeRecipe::SavedOpponentHutV1
                | ScenarioKnowledgeRecipe::SavedOpponentArmedStackV1
                | ScenarioKnowledgeRecipe::SavedOpponentArmedStackV2
                | ScenarioKnowledgeRecipe::SavedOpponentZoneV1
                | ScenarioKnowledgeRecipe::SavedOpponentFoundingV1
                | ScenarioKnowledgeRecipe::SavedOpponentWestwardV1
                | ScenarioKnowledgeRecipe::SavedNavalArrivalV1
                | ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV1
        ) {
            crate::scenario::phase::saved_human_entry(&saved, &input.rules, human)?;
            crate::scenario::snapshot::CheckedSnapshot::read(input.snapshot, &input.rules)?;
            let research = saved.research[usize::from(human)];
            if research.target < 0 && research.progress != 0 {
                return Err(
                    "staged round cannot reconstruct an empty project with saved science".into(),
                );
            }
        }
        let projection = if base_recipe != ScenarioKnowledgeRecipe::EngineSightV1 {
            if let Some(reason) = crate::scenario::saved_view_blocker(
                &saved,
                &input.rules,
                input.events.as_ref().map(|e| &e.file),
                human,
            ) {
                return Err(format!(
                    "saved-view initializer context is unsupported: {reason}"
                ));
            }
            Some(crate::saved_knowledge::SavedMapKnowledge::read(
                &saved, human,
            )?)
        } else {
            None
        };
        let mode = if fresh && crate::scenario::is_scenario_save(&saved) {
            ScenarioStartMode::FreshTurn
        } else {
            crate::scenario::start_mode(
                &saved,
                &input.rules,
                input.events.as_ref().map(|e| &e.file),
                human,
            )
        };
        let mut session = Self::scenario_with_knowledge(
            input,
            human,
            policy,
            seed,
            projection,
            base_recipe,
            Some(mode),
            start,
        )?;
        if matches!(
            base_recipe,
            ScenarioKnowledgeRecipe::SavedMovementStagedRoundV1
                | ScenarioKnowledgeRecipe::SavedCityViewStagedRoundV1
                | ScenarioKnowledgeRecipe::SavedOpponentStackV1
                | ScenarioKnowledgeRecipe::SavedOpponentCombatV1
                | ScenarioKnowledgeRecipe::SavedHumanProductionV1
                | ScenarioKnowledgeRecipe::SavedOpponentContactV1
                | ScenarioKnowledgeRecipe::SavedOpponentCityCombatV1
                | ScenarioKnowledgeRecipe::SavedOpponentHutV1
                | ScenarioKnowledgeRecipe::SavedOpponentArmedStackV1
                | ScenarioKnowledgeRecipe::SavedOpponentArmedStackV2
                | ScenarioKnowledgeRecipe::SavedOpponentZoneV1
                | ScenarioKnowledgeRecipe::SavedOpponentFoundingV1
                | ScenarioKnowledgeRecipe::SavedOpponentWestwardV1
                | ScenarioKnowledgeRecipe::SavedNavalArrivalV1
                | ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV1
        ) {
            session.saved_move_state = Some(Box::new(saved.clone()));
        }
        session.initializer = Some(ScenarioInitializer::capture(
            &session,
            &saved,
            dependencies,
            input_events,
            recipe,
            mode,
        ));
        Ok(session)
    }

    pub fn initializer(&self) -> Option<&ScenarioInitializer> {
        self.initializer.as_ref()
    }

    fn turn51_eastward_replay(&self) -> bool {
        self.game.world.turn == 51
            && self.initializer().is_some_and(|initializer| {
                matches!(
                    initializer.knowledge_recipe,
                    ScenarioKnowledgeRecipe::SavedNavalAllocationV5
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV6
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV7
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV8
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV9
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV10
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV11
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV12
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV13
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV14
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV15
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV16
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV17
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV18
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV19
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV20
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV21
                )
            })
    }

    /// Whether a scenario's start with `original-units-1` is refused for want of the file's plans.
    #[cfg(test)]
    pub(crate) fn begins_without_plans(game: Game) -> bool {
        let origin = Origin::Scenario(ScenarioOrigin {
            path: "made.scn".into(),
            len: 0,
            fingerprint: 0,
            seed: 7,
            all_maps: false,
            difficulty: None,
            barbarians: None,
            woman: None,
            leader: None,
        });
        let initial = InitialKnowledge::Engine { resumed: false };
        let policy = crate::campaign::AiPolicy::OriginalUnits1;
        Self::with_game(game, origin, 1, policy, 7, 1..=7, initial)
            .is_err_and(|why| why.contains("take_over_plans"))
    }

    fn with_game(
        mut game: Game,
        origin: Origin,
        human: u8,
        lineup: impl Into<LineUp>,
        seed: u64,
        opponents: impl IntoIterator<Item = u8>,
        initial: InitialKnowledge,
    ) -> Result<Self, String> {
        let seats = lineup.into().against(human);
        let policy = seats.summary();
        let resumed = match &initial {
            InitialKnowledge::Engine { resumed } => *resumed,
            InitialKnowledge::Saved(..) => true,
        };
        let knowledge_recipe = match &initial {
            InitialKnowledge::Saved(_, recipe) => *recipe,
            _ => ScenarioKnowledgeRecipe::EngineSightV1,
        };
        if policy == crate::campaign::AiPolicy::OriginalUnits1
            && matches!(origin, Origin::Scenario(_))
            && game.world.native_ai.is_none()
        {
            // It would play, but not from the plans in the file.
            return Err("original-units-1 begins a scenario with Game::take_over_plans".into());
        }
        if policy == crate::campaign::AiPolicy::OriginalUnits1 {
            // As the original reads it ([`crate::air::UNIT_TABLE`]).
            game.rules.end_unit_table();
        }
        let opponents: Vec<u8> = opponents.into_iter().filter(|&c| c != human).collect();
        // Told apart from its own before anything is played; a person's civ is neither.
        // A character with an army of ours is ours too: the original's AI gives none of its orders.
        let others = (seats.others() | game.world.cast.our_armies()) & !(1 << human);
        if !opponents.is_empty() && seats.has_the_originals() && others != 0 {
            game.world.others_play(others);
        }
        for civ in opponents {
            game.players[usize::from(civ)] = Some(seats.of(civ).player_in(&game, seed, civ)?);
        }
        let our_armies = game.world.cast.our_armies();
        let sheet = game.world.cast.digest();
        let sheet = sheet.map(|cast| crate::player::fnv64(cast.as_bytes()));
        // A resumed save starts from the player's saved knowledge (#197):
        // every tile its visibility bit marks, with the roads and railroads
        // its remembered-improvement array holds (0x10 road, 0x20 railroad),
        // not today's. Tiles in sight are refreshed by `remember` below.
        let known_tiles = {
            let m = &game.world.map;
            let bit = 1u8 << human;
            let remembered = m.known_improvements.get(usize::from(human).wrapping_sub(1));
            (0..m.terrain.len())
                .map(|i| match remembered {
                    Some(r) if resumed && m.visible[i] & bit != 0 => {
                        let b = r.get(i).copied().unwrap_or(0);
                        Some(crate::player::TileView {
                            terrain: m.terrain[i],
                            river: m.river[i],
                            special: m.special[i],
                            road: b & 0x10 != 0,
                            rail: b & 0x20 != 0,
                        })
                    }
                    _ => None,
                })
                .collect()
        };
        let initial_living = game.world.living_civs();
        let mut session = Self {
            seed,
            initial_living,
            known_tiles,
            known_cities: BTreeMap::new(),
            seen_worth: BTreeMap::new(),
            view_cache: std::cell::RefCell::new(None),
            origin,
            initializer: None,
            knowledge_recipe,
            saved_initial: None,
            saved_move_state: None,
            staged_round: matches!(
                knowledge_recipe,
                ScenarioKnowledgeRecipe::SavedInitialStagedRoundV1
                    | ScenarioKnowledgeRecipe::SavedMovementStagedRoundV1
                    | ScenarioKnowledgeRecipe::SavedCityViewStagedRoundV1
                    | ScenarioKnowledgeRecipe::SavedOpponentStackV1
                    | ScenarioKnowledgeRecipe::SavedOpponentCombatV1
                    | ScenarioKnowledgeRecipe::SavedHumanProductionV1
                    | ScenarioKnowledgeRecipe::SavedOpponentContactV1
                    | ScenarioKnowledgeRecipe::SavedOpponentCityCombatV1
                    | ScenarioKnowledgeRecipe::SavedOpponentHutV1
                    | ScenarioKnowledgeRecipe::SavedOpponentArmedStackV1
                    | ScenarioKnowledgeRecipe::SavedOpponentArmedStackV2
                    | ScenarioKnowledgeRecipe::SavedOpponentZoneV1
                    | ScenarioKnowledgeRecipe::SavedOpponentFoundingV1
                    | ScenarioKnowledgeRecipe::SavedOpponentWestwardV1
                    | ScenarioKnowledgeRecipe::SavedNavalArrivalV1
                    | ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1
                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV1
            )
            .then(StagedRound::default),
            game: Box::new(game),
            human,
            policy,
            seats,
            our_armies,
            sheet,
            revision: 0,
            // The original's loader restarts the civ loop at the player
            // (civ2.bak 0x461d5d..0x461d6c): earlier civs have moved.
            cursor: if resumed { human } else { 1 },
            actions: 0,
            last_ai: None,
            last_human: None,
            decision: None,
            goal: None,
            next_decision: 1,
            receipts: BTreeMap::new(),
            notices: Vec::new(),
            lost_names: BTreeMap::new(),
            event_texts: Vec::new(),
            event_serial: 0,
            event_pictures: Vec::new(),
            foreign: Box::default(),
            sights: Sights::default(),
            fights: Vec::new(),
            event_cursor: 0,
            watch: None,
            replaying: false,
            barbarian_pass_held: false,
            journal: Vec::new(),
        };
        match initial {
            InitialKnowledge::Saved(projection, _) => session.install_saved_view(projection)?,
            InitialKnowledge::Engine { .. } => session.remember(),
        }
        if !resumed {
            // A resumed turn skips the turn-start step (0x474b62..0x474b78).
            session.begin_human_turn();
        } else {
            // ...including the owner's order pass: the saved orders stand.
            session.game.world.mark_turn_begun(session.human);
        }
        session.require_choices();
        Ok(session)
    }

    /// The level the game is played at, 0 Chieftain to 5 Deity.
    pub fn difficulty(&self) -> u8 {
        self.game.world.difficulty
    }

    /// The barbarians' level: 0 villages only to 3 raging hordes.
    pub fn barbarian_level(&self) -> u8 {
        self.game.world.seed_word as u8
    }

    /// Who plays each of the other civs; the person's own seat has the rule of the others.
    pub fn seats(&self) -> LineUp {
        self.watch.map_or(self.seats, |w| w.lineup)
    }

    /// Who plays a civ when nobody does it by hand; `None` for the person's own.
    pub fn player_of(&self, civ: u8) -> Option<crate::campaign::AiPolicy> {
        (self.watch.is_some() || civ != self.human).then(|| self.policy_of(civ))
    }

    /// Who plays the civ whose turn it is in the others' moves.
    pub fn moving(&self) -> Option<AiPolicy> {
        let civ = Some(self.cursor).filter(|c| (1..8).contains(c));
        civ.and_then(|civ| self.player_of(civ))
    }

    /// The mark of the characters' settings, for a recorded game to be shown with the same.
    pub fn sheet_mark(&self) -> Option<u64> {
        self.sheet
    }

    /// The policy of the computer civs; the one that stands for all where each has its own.
    pub fn policy(&self) -> crate::campaign::AiPolicy {
        self.policy
    }

    /// The settings of a generated game.
    pub fn new_game(&self) -> Option<&NewGameConfig> {
        match &self.origin {
            Origin::Generated(config) => Some(config),
            Origin::Scenario(_) => None,
        }
    }

    /// The scenario this session started from, if it is a scenario session.
    pub fn scenario_origin(&self) -> Option<&ScenarioOrigin> {
        match &self.origin {
            Origin::Scenario(s) => Some(s),
            Origin::Generated(_) => None,
        }
    }

    /// The human's civilization as an adjective, "Roman"; its plain label in a game without tribes.
    pub fn adjective(&self) -> String {
        let world = &self.game.world;
        let entry = world.civs.iter().find(|c| c.id == self.human);
        entry
            .and_then(|c| c.names.get(2).filter(|n| !n.is_empty()).cloned())
            .unwrap_or_else(|| world.civ_name(self.human))
    }

    /// The name of the person's city that starved away in the turn of the notices.
    pub fn lost_city_name(&self, slot: usize) -> Option<&str> {
        self.lost_names.get(&slot).map(String::as_str)
    }

    /// The row of a civ's leader in `@LEADERS`, in a game whose civs have leaders.
    pub fn leader_row(&self, civ: u8) -> Option<usize> {
        let world = &self.game.world;
        let named = world.civs.iter().find(|c| c.id == civ)?;
        named.names.first().filter(|n| !n.is_empty())?;
        usize::try_from(*world.ai_state.leader_ids.get(usize::from(civ))?).ok()
    }

    /// The title that the person has chosen for a government in a new game of their own ([`crate::tribes::Player::titles`]).
    pub fn own_title(&self, civ: u8, government: u8) -> Option<&str> {
        let Origin::Generated(config) = &self.origin else {
            return None;
        };
        let crate::tribes::Tribes::Player(p) = &config.options.tribes else {
            return None;
        };
        let title = p.titles.get(usize::from(government))?.as_ref();
        title.filter(|_| civ == self.human).map(|t| t.as_str())
    }

    /// What a civ is called: its leader, its plural and its adjective. In a game without tribes they are its
    /// plain label; the barbarians have no leader.
    pub fn names_of(&self, civ: u8) -> CivNames {
        let world = &self.game.world;
        let plural = Some(world.civ_name(civ)).filter(|n| !n.is_empty());
        let plural = plural.unwrap_or_else(|| format!("Civilization {civ}"));
        let entry = world.civs.iter().find(|c| c.id == civ);
        let name = |at: usize, or: &str| {
            entry
                .and_then(|c| c.names.get(at).filter(|n| !n.is_empty()).cloned())
                .unwrap_or_else(|| or.to_string())
        };
        CivNames {
            leader: name(0, &plural),
            adjective: if civ == 0 {
                "Barbarian".into()
            } else {
                name(2, &plural)
            },
            female: world.ai_state.civ_flags[usize::from(civ & 7)] & 0x200 != 0,
            plural,
        }
    }

    /// What the ending screen names the human by: leader, civilization and difficulty.
    pub fn score_names(&self) -> (String, String, u8) {
        let world = &self.game.world;
        let civ = world.civ_name(self.human);
        let leader = world
            .civs
            .iter()
            .find(|c| c.id == self.human)
            .and_then(|c| c.names.first().cloned())
            .unwrap_or_else(|| civ.clone());
        (leader, civ, world.difficulty)
    }

    /// The human's leader and tribe, in a generated game with tribes.
    pub fn tribe(&self) -> Option<(String, String)> {
        let world = &self.game.world;
        let entry = world.civs.iter().find(|c| c.id == self.human)?;
        entry.style?;
        Some((entry.names.first()?.clone(), entry.plural.clone()))
    }

    /// Whether the human's leader is a woman (the original's title lists differ).
    pub fn female_leader(&self) -> bool {
        self.game.world.ai_state.civ_flags[usize::from(self.human)] & 0x200 != 0
    }

    /// The picture of `owner`'s city of `size` at `at`. `None` in a generated game without tribes, whose civs have no style.
    pub fn city_look(
        &self,
        styles: &crate::city_look::CityStyles,
        owner: u8,
        size: u16,
        at: (u16, u16),
    ) -> Option<crate::city_look::CityLook> {
        let (world, rules) = (&self.game.world, &self.game.rules);
        world.city_look(rules, styles, self.human, owner, size, at)
    }

    #[cfg(test)]
    pub(crate) fn game_mut(&mut self) -> &mut crate::player::Game {
        &mut self.game
    }

    /// How many of the human's other units go down with `unit` when it is disbanded: those on a ship's square at sea.
    pub fn lost_with(&self, unit: Entity) -> usize {
        let world = &self.game.world;
        let own = |u: &&crate::Unit| u.id == unit.id && u.owner == self.human;
        let known = world.units.get(unit.slot).filter(own).is_some();
        if known {
            world.lost_with(&self.game.rules, unit.slot).len()
        } else {
            0
        }
    }

    /// The scenario's deadline, once the turn counter has reached it: the board as it stood then,
    /// before that turn's events (#890).
    pub fn deadline(&self) -> Option<&crate::deadline::Deadline> {
        self.game.deadline.as_ref()
    }

    /// The board on which an event or a script has ended the game; `None` while it goes on.
    pub fn ended_board(&self) -> Option<crate::deadline::Deadline> {
        let world = &self.game.world;
        let over = world.game_over.as_ref()?;
        Some(crate::deadline::Deadline {
            turn: over.turn,
            board: Box::new(world.clone()),
        })
    }

    /// Whether [`Command::OpeningEvents`] is of use now: a scenario with events has begun from its
    /// file and nothing has been played. Corrections may have been asked for: an opening event may need one.
    pub fn may_run_opening_events(&self) -> bool {
        let only_corrections = self.journal.iter().all(|op| {
            matches!(op, Operation::Input(request) if matches!(request.command, Command::Corrections { .. }))
        });
        self.staged_round.is_none() && only_corrections && self.game.may_run_opening_events()
    }

    /// Nothing has been played but the opening events, and what a new game asks for before it starts.
    fn may_choose_rules(&self) -> bool {
        self.staged_round.is_none()
            && self.journal.iter().all(|op| {
                matches!(op, Operation::Input(request) if matches!(
                    request.command,
                    Command::OpeningEvents | Command::CloseTerrain | Command::CityNames { .. } | Command::Corrections { .. }
                ))
            })
    }

    /// The mark of the lists new cities can be named from, when a game may still ask for it. A generated game without
    /// tribes has nobody whose list it could be.
    fn may_name_cities(&self) -> Option<u64> {
        let tribes = !matches!(self.origin, Origin::Generated(_)) || self.game.world.has_tribes();
        crate::city_names::mark(&self.game.rules)
            .filter(|_| tribes && self.may_choose_rules() && self.game.world.city_lists.is_none())
    }

    /// The corrections a game may still ask for.
    fn may_correct(&self) -> u64 {
        if self.may_choose_rules() {
            let talks = self.watch.is_none() && self.policy.runs_the_originals();
            let talks = if talks {
                crate::native_ai::parley::whole::TALKS | crate::native_ai::parley::troops::TROOPS
            } else {
                0
            };
            (self.game.useful_corrections() | talks) & !self.game.world.corrections
        } else {
            0
        }
    }

    /// What a new game asks for, but for `unwanted`.
    fn to_ask_for(&self, unwanted: u64) -> u64 {
        let may = self.may_correct() & !unwanted;
        // The original's reading of the events holds in place of the earlier one, which games saved with it still ask for.
        let replaced = match may & crate::events::EVENTS_AS_ORIGINAL {
            0 => 0,
            _ => crate::events::EVENTS_APART,
        };
        may & !replaced
    }

    /// Who plays `civ` when nobody does it by hand.
    fn policy_of(&self, civ: u8) -> crate::campaign::AiPolicy {
        match &self.watch {
            Some(watch) => watch.lineup.of(civ),
            None => match self.seats.of(civ) {
                AiPolicy::Character1 if self.is_an_heir(civ) => match self.our_armies >> civ & 1 {
                    0 => AiPolicy::OriginalUnits1,
                    _ => AiPolicy::BuiltIn2,
                },
                bot => bot,
            },
        }
    }

    /// Whether a character's civ is another than the one it was written for: a new tribe has only the AI under it.
    fn is_an_heir(&self, civ: u8) -> bool {
        self.game.restarts(civ) > 0
            || !self.initial_living.contains(&civ)
            || !self.game.world.cast.has(civ)
    }

    /// The players keep the tables of the rules, which a correction may have changed.
    pub(super) fn seat_players_anew(&mut self) -> Result<(), &'static str> {
        for civ in 1..8u8 {
            if self.game.players[usize::from(civ)].is_some() {
                let player = self.policy_of(civ).player_in(&self.game, self.seed, civ);
                self.game.players[usize::from(civ)] =
                    Some(player.map_err(|_| "no player under the corrected rules")?);
            }
        }
        Ok(())
    }

    /// Asks for [`Command::Corrections`] where these rules need any and nothing has been played.
    pub fn ask_corrections(&mut self) -> Result<(), &'static str> {
        self.ask_corrections_but(0)
    }

    #[cfg(test)]
    pub(crate) fn game_for_tests(&mut self) -> &mut Game {
        &mut self.game
    }

    /// The corrections this game goes by. A recorded game names them, so that a later build plays it by the same ones.
    pub fn corrections_in_force(&self) -> u64 {
        self.game.world.corrections
    }

    /// Whether something can be had from the start whose advance has a name that none has; units go by a rule of their own.
    pub fn nobodys_advance_is_met(&self, unit: bool) -> bool {
        let world = &self.game.world;
        match unit {
            true => world.units_of_nobodys_advance(&self.game.rules),
            false => self.corrections_in_force() & crate::research::MORE_ADVANCES != 0,
        }
    }

    /// Whether this game was begun without the space race.
    pub fn leaves_the_race_out(&self) -> bool {
        self.game.world.leaves_the_race_out()
    }

    /// Whether this game has spaceships ([`crate::spaceship`]).
    pub fn has_ships(&self) -> bool {
        self.game.world.has_ships()
    }

    /// The person's spaceship, and its figures as it stands.
    pub fn ship(&self) -> &tot_kit::SavedShip {
        self.game.world.ship(self.human)
    }

    pub fn ship_figures(&self) -> crate::spaceship::Figures {
        self.game.world.ship_seen(&self.game.rules, self.human)
    }

    /// Every ship that has been begun, by civ, as anybody may look at it (`0x553626`).
    pub fn ships(&self) -> Vec<ShipSeen> {
        let world = &self.game.world;
        if !world.has_ships() {
            return Vec::new();
        }
        let begun = (1..8u8).filter(|&civ| world.ship(civ).flags & crate::spaceship::BEGUN != 0);
        begun
            .map(|civ| {
                let ship = *world.ship(civ);
                let person = world.human_mask & (1 << civ) != 0;
                ShipSeen {
                    civ,
                    ship,
                    figures: world.ship_seen(&self.game.rules, civ),
                    carried: std::array::from_fn(|k| crate::spaceship::carried(&ship, k, person)),
                }
            })
            .collect()
    }

    /// What has happened to anybody's spaceship in this game, the oldest first.
    pub fn ship_news(&self) -> &[crate::spaceship::News] {
        &self.game.world.ship_news
    }

    /// What the person's civilization has lost in battle, by unit type: each type that has losses, and how many (255 at
    /// most, as the original counts).
    pub fn casualties(&self) -> Vec<(u8, u8)> {
        let types = self.game.world.ai_state.casualties[usize::from(self.human)].iter();
        (0u8..).zip(types.copied()).filter(|t| t.1 > 0).collect()
    }

    /// Whether this game follows the rules its scenario asks ToTPP for ([`crate::totpp`]).
    pub fn follows_totpp_rules(&self) -> bool {
        self.game.world.corrections & crate::totpp::ALL_PARTS != 0
    }

    /// The same without those in `unwanted`, which a player may leave out ([`crate::totpp::ALL_PARTS`]).
    pub fn ask_corrections_but(&mut self, unwanted: u64) -> Result<(), &'static str> {
        let which = self.to_ask_for(unwanted);
        if which == 0 {
            return Ok(());
        }
        let request = Request {
            civ: self.human,
            revision: self.view().revision,
            id: self.next_request_id()?,
            command: Command::Corrections { which },
        };
        self.submit(request).map(|_| ())
    }

    /// Asks for [`Command::CityNames`] where the rules came with lists and nothing has been played.
    pub fn ask_city_names(&mut self) -> Result<(), &'static str> {
        let Some(lists) = self.may_name_cities() else {
            return Ok(());
        };
        let request = Request {
            civ: self.human,
            revision: self.view().revision,
            id: self.next_request_id()?,
            command: Command::CityNames { lists },
        };
        self.submit(request).map(|_| ())
    }

    /// The name the original would propose for the person's next city.
    pub fn proposed_city_name(&self) -> Option<String> {
        self.game
            .world
            .next_city_name(&self.game.rules, self.human)?
            .2
    }

    /// Whether [`Command::CloseTerrain`] is of use now: the rules close some terrain, and nothing has been played but
    /// the opening events.
    pub fn may_close_terrain(&self) -> bool {
        self.may_choose_rules()
            && !self.game.world.terrain_closed
            && (0..4).any(|map| crate::terrain_work::closed_terrains(&self.game.rules, map) != 0)
    }

    pub(crate) fn world_maps(&self) -> usize {
        self.game.world.map.maps()
    }

    /// The maps this unit can go to from where it stands ([`Command::Cross`]), in map order, and whether each is open
    /// to it now; or the sentence that says why there is none.
    pub fn ways_across(&self, unit: Entity) -> Result<Vec<(usize, bool)>, &'static str> {
        self.unit(unit)?;
        self.game.world.ways_across(&self.game.rules, unit.slot)
    }

    /// The own cities on other maps the unit can go to by the Transporter of the city it is in, or why it cannot.
    pub fn transporter_cities(&self, unit: Entity) -> Result<Vec<Entity>, &'static str> {
        self.unit(unit)?;
        let w = &self.game.world;
        let list = w.transporter_cities(unit.slot)?.into_iter();
        Ok(list
            .map(|slot| Entity {
                slot,
                id: w.cities[slot].city_id,
            })
            .collect())
    }

    /// Which of the original's three pictures the transporter at x, y of a map has.
    pub fn transporter_kind(&self, map: usize, (x, y): (u16, u16)) -> Option<u8> {
        let sites = &self.game.world.transporters;
        let at = crate::map_transporter::transporter_at(sites, x as i16, y as i16, map as i8)?;
        Some(sites[at].tag as u8 % 3)
    }

    /// The maps this unit can build a transporter to from where it stands, or the sentence that says why there is none.
    pub fn transporters_to_build(
        &self,
        unit: Entity,
    ) -> Result<Vec<crate::crossing::Buildable>, &'static str> {
        self.unit(unit)?;
        let (world, rules) = (&self.game.world, &self.game.rules);
        (world.transporters_to_build(rules, self.human, unit.slot)).map_err(|no| no.message())
    }

    /// Whether units keep off closed terrain in this game ([`Command::CloseTerrain`]).
    pub fn closes_terrain(&self) -> bool {
        self.game.world.terrain_closed
    }

    /// Whether the barbarians have their turn in this game ([`Command::WakeBarbarians`]).
    pub fn barbarians_move(&self) -> bool {
        self.game.barbarians_move()
    }

    /// Whether [`Command::WakeBarbarians`] is of use now: there are barbarian units.
    pub fn may_wake_barbarians(&self) -> bool {
        let w = &self.game.world;
        self.staged_round.is_none()
            && self.phase() == Phase::Human
            && w.units.iter().any(|u| u.id != 0 && u.owner == 0)
    }

    /// The date as the scenario's scripts write it instead of `text`; `None` where they do not. The clients alone ask.
    pub fn date_by_scripts(&self, turn: i16, text: &str) -> Option<String> {
        let turn = i32::from(turn);
        let hook = crate::scripts::Hook::FormattedDate { turn, text };
        match self.game.world.ask_scripts(hook) {
            crate::scripts::Answer::Text(text) => Some(text),
            _ => None,
        }
    }

    /// Whether a script of the scenario is to be told of the unit in hand ([`Command::PickUnit`]).
    pub fn scripts_hear_units(&self) -> bool {
        let host = self.game.world.scripts.host();
        self.watch.is_none() && host.is_some_and(|host| host.hears_units())
    }

    /// The sheets a script has chosen for the ground of a map, winter's or summer's, by the paths it names.
    pub fn ground_pictures(&self, map: usize) -> Option<[String; 2]> {
        self.game.world.scripts.host()?.ground_pictures(map)
    }

    /// Whether a script of the scenario listens to the keys ([`Command::PressKey`]).
    pub fn scripts_hear_keys(&self) -> bool {
        let host = self.game.world.scripts.host();
        self.watch.is_none() && host.is_some_and(|host| host.hears_keys())
    }

    /// Whether the person can have this unit in hand: the original lets go of one without movement (its unit loop `0x473127`,
    /// `tools/ai_human_loop_check.py`), and scripts count on it; Napoléon's guns pay for a shell with movement and never ask
    /// whether there is any. Asked by those who send [`Command::PickUnit`] and [`Command::PressKey`]; the commands
    /// themselves take any unit, as in the games that were saved before.
    pub fn may_be_in_hand(&self, unit: Entity) -> bool {
        self.unit(unit).is_ok() && self.game.world.units[unit.slot].moves_left > 0
    }

    /// The person's unit that is the active one for the scripts, which may have chosen it.
    pub fn unit_of_scripts(&self) -> Option<Entity> {
        let slot = self.game.world.scripts.host()?.held()?;
        let unit = self.game.world.units.get(slot)?;
        let entity = Entity { slot, id: unit.id };
        self.unit(entity).is_ok().then_some(entity)
    }

    /// A script may have changed anything the person sees.
    fn scripts_have_acted(&mut self) {
        self.saved_initial = None;
        self.saved_move_state = None;
    }

    /// Puts what a script asks to the person, if nothing else is put already.
    fn hear_scripts(&mut self) {
        if self.watch.is_some() {
            self.game.answer_scripts_for_nobody();
            return;
        }
        if self.decision.is_none() && self.game.world.game_over.is_none() {
            if let Some(question) = self.game.script_question() {
                let id = self.allocate_decision();
                self.decision = Some(Decision::Script { id, question });
            }
        }
    }

    fn ransom_asked(&self) -> bool {
        matches!(self.decision, Some(Decision::Ransom { .. }))
    }

    /// A question that comes in the middle of the round.
    fn asked_meanwhile(&self) -> bool {
        self.ransom_asked()
            || matches!(
                self.decision,
                Some(
                    Decision::Emissary { .. } | Decision::Audience { .. } | Decision::Script { .. }
                )
            )
    }

    pub fn phase(&self) -> Phase {
        if self.game.world.game_over.is_some() || self.gave_up().is_some() {
            Phase::GameOver
        } else if self.watch.is_some() {
            if self.game.world.turn >= 30_001 {
                Phase::TurnLimit
            } else {
                Phase::Opponents
            }
        } else if !self.game.world.living_civs().contains(&self.human) {
            Phase::Eliminated
        } else if self.game.world.turn >= 30_001 {
            Phase::TurnLimit
        } else if self.cursor == self.human || self.asked_meanwhile() {
            Phase::Human
        } else {
            Phase::Opponents
        }
    }

    pub fn view(&self) -> HumanView {
        HumanView::clone(&self.look())
    }

    /// [`Self::view`], shared and not copied.
    pub fn look(&self) -> Arc<HumanView> {
        self.kept_view(true)
    }

    /// The same for who needs nothing of what the own cities make: their output and economy, `production_choices`, `city_production`, `city_info`,
    /// `city_citizens`, `city_support`, `city_routes` and `goal_choices` may be missing. Those take most of the time of a view, and a program
    /// asks after each of thousands of steps.
    pub fn glance(&self) -> Arc<HumanView> {
        self.kept_view(false)
    }

    fn kept_view(&self, whole: bool) -> Arc<HumanView> {
        let good = |kept: &&Kept| kept.revision == self.revision && (kept.whole || !whole);
        if let Some(kept) = self.view_cache.borrow().as_ref().filter(good) {
            return kept.view.clone();
        }
        let view = Arc::new(self.build_view(whole));
        *self.view_cache.borrow_mut() = Some(Kept {
            revision: self.revision,
            whole,
            view: view.clone(),
        });
        view
    }

    /// How far the game has come in its author's files; `None` where they do not change ([`crate::file_sets`]).
    pub fn way(&self) -> Option<crate::file_sets::Way> {
        self.game.way()
    }

    /// The Rules the game goes by now: scripts write into them, and an author may exchange them ([`crate::file_sets`]).
    pub fn rules_in_force(&self) -> &Rules {
        &self.game.rules
    }

    /// The order log, for what replays it without the players.
    #[doc(hidden)]
    pub fn order_log(&self) -> &str {
        self.game.log()
    }

    /// The whole board, for tools that count what came of a game that somebody has played. No client may show it.
    #[doc(hidden)]
    pub fn whole_board(&self) -> &crate::WorldState {
        &self.game.world
    }

    /// As when a scenario exchanges its Rules during the game.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn edit_rules_for_tests(&mut self, edit: impl FnOnce(&mut Rules)) {
        edit(&mut self.game.rules);
    }

    /// Tests only: a flag of the events of a civ is on, as if one had set it.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn raise_flag_for_tests(&mut self, civ: usize, flag: u32) {
        if let Some(events) = &mut self.game.events {
            events.flags[civ] |= 1 << flag;
        }
    }

    /// Tests only (feature `test-hooks`, which only dev-dependencies enable):
    /// edit the world in place, then refresh the human's sight and the view
    /// as an accepted order does. The edit is not an order, so a checkpoint
    /// taken afterwards does not replay it.
    #[cfg(any(test, feature = "test-hooks"))]
    #[doc(hidden)]
    pub fn edit_world_for_tests(&mut self, edit: impl FnOnce(&mut crate::WorldState, &Rules)) {
        edit(&mut self.game.world, &self.game.rules);
        self.game.world.reveal(&self.game.rules, self.human);
        self.remember();
        self.revision += 1;
    }

    /// All orders so far, and the world.
    #[cfg(test)]
    pub(crate) fn trace_for_tests(&self) -> (&str, u64) {
        (self.game.log(), self.game.world.checksum())
    }

    /// `civ`'s player is gone, and it is born anew.
    #[cfg(test)]
    pub(crate) fn rebirth_for_tests(&mut self, civ: u8) {
        self.game.players[usize::from(civ)] = None;
        self.initial_living.retain(|&c| c != civ);
        self.adopt_new_civ(civ);
    }

    /// The living civs that nobody plays, a person's own left out.
    #[cfg(test)]
    pub(crate) fn unplayed_for_tests(&self) -> Vec<u8> {
        let living = self.game.world.living_civs();
        (living.into_iter().filter(|&c| !self.game.world.is_human(c)))
            .filter(|&c| self.game.players[usize::from(c)].is_none())
            .collect()
    }

    pub fn preview_sale(
        &self,
        city: Entity,
        improvement: u8,
    ) -> Result<crate::city_production::SalePreview, &'static str> {
        self.city(city, true)?;
        self.game
            .world
            .preview_sale(&self.game.rules, self.human, city.slot, improvement)
    }

    /// What steering an own ship onto the land neighbour `to` without an own
    /// city would offer (#563, [`crate::transport::Landfall`]). Reads only
    /// the player's own units.
    pub fn preview_landfall(
        &self,
        ship: Entity,
        to: (u16, u16),
    ) -> Result<crate::transport::Landfall, &'static str> {
        self.unit(ship)?;
        let w = &self.game.world;
        let u = &w.units[ship.slot];
        if self.game.rules.unit_domain(usize::from(u.type_id)) != Some(2) {
            return Err("not a ship");
        }
        w.landfall_at(&self.game.rules, ship.slot, to)
            .ok_or("not a landfall tile")
    }

    /// Whether the Paradrop command (`P`) would enter its target mode for
    /// the own paratrooper `unit` (`PARADROPRULES1/2` otherwise), and the
    /// range a target may lie within (#564, [`crate::airdrop`]).
    pub fn preview_paradrop(&self, unit: Entity) -> Result<i32, &'static str> {
        self.unit(unit)?;
        let w = &self.game.world;
        w.paradrop_ready(&self.game.rules, unit.slot)?;
        Ok(w.paradrop_range(&self.game.rules))
    }

    /// What the diplomatic-incident check asks before the own paratrooper
    /// `unit` drops on `to` (#564, [`crate::incident`]): `None` when the target
    /// is no city under treaty.
    pub fn preview_incident(
        &self,
        unit: Entity,
        to: (u16, u16),
    ) -> Result<Option<crate::incident::Gate>, &'static str> {
        self.unit(unit)?;
        Ok(self
            .game
            .world
            .paradrop_incident(&self.game.rules, unit.slot, to))
    }

    /// Whether the own `unit`'s step onto `to` is a rest in an ally's city
    /// (#564, [`crate::treatymove`]): the unit repairs there and does not move.
    pub fn preview_rest(&self, unit: Entity, to: (u16, u16)) -> Result<bool, &'static str> {
        self.unit(unit)?;
        Ok(self.game.world.would_rest(&self.game.rules, unit.slot, to))
    }

    /// The civ and the kind of the lone envoy at `to` that the own `unit` may send home ([`Command::Expel`]).
    pub fn preview_expel(
        &self,
        unit: Entity,
        to: (u16, u16),
    ) -> Result<Option<(u8, u8)>, &'static str> {
        self.unit(unit)?;
        let world = &self.game.world;
        let envoy = world.envoy_to_expel(&self.game.rules, unit.slot, to);
        Ok(envoy.map(|envoy| (world.units[envoy].owner, world.units[envoy].type_id)))
    }

    /// What the incident check asks before the own `unit` steps onto `to`
    /// (#564, [`crate::treatymove`]): `None` when the step is no attack on
    /// another civ's units or capture of its city, or the unit may not make
    /// it; otherwise the civ and what the check would ask (a
    /// [`crate::incident::Gate::Free`] still ends the treaties of an attack).
    pub fn preview_step(
        &self,
        unit: Entity,
        to: (u16, u16),
    ) -> Result<Option<crate::treatymove::StepIncident>, &'static str> {
        self.unit(unit)?;
        let world = &self.game.world;
        if (world.unseen_ahead(&self.game.rules, self.human, to)).is_some() {
            return Ok(None);
        }
        Ok(world.step_incident(&self.game.rules, unit.slot, to))
    }

    /// The Caravan Options menu the own caravan `unit` would meet stepping
    /// onto `to` ([`crate::caravan`]): the city and the item ids to offer
    /// ("Keep moving" first), or `None` when no menu is shown.
    pub fn preview_caravan(
        &self,
        unit: Entity,
        to: (u16, u16),
    ) -> Result<Option<(Entity, Vec<u8>)>, &'static str> {
        self.unit(unit)?;
        let w = &self.game.world;
        Ok(
            w.human_caravan_menu(&self.game.rules, self.human, unit.slot, to)
                .map(|(city, items)| {
                    (
                        Entity {
                            slot: city,
                            id: w.cities[city].city_id,
                        },
                        items,
                    )
                }),
        )
    }

    /// Whether the own caravan `unit` stepping onto `to` establishes a trade
    /// route there at once, without a menu ([`crate::caravan`]: a foreign
    /// city). The step is then no attack and no capture.
    pub fn preview_caravan_route(
        &self,
        unit: Entity,
        to: (u16, u16),
    ) -> Result<bool, &'static str> {
        self.unit(unit)?;
        Ok(self
            .game
            .world
            .caravan_route_on_step(&self.game.rules, unit.slot, to)
            .is_some())
    }

    /// The Spy Options menu the own Diplomat or Spy `unit` would meet stepping
    /// onto `to` ([`crate::diplomat`]): the foreign city and the menu.
    pub fn preview_diplomat(
        &self,
        unit: Entity,
        to: (u16, u16),
    ) -> Result<Option<(Entity, crate::diplomat::Menu)>, &'static str> {
        self.unit(unit)?;
        let w = &self.game.world;
        let rules = &self.game.rules;
        Ok(w.diplomat_target(rules, unit.slot, to).map(|city| {
            let menu = w.diplomat_menu(rules, self.human, unit.slot, city);
            let id = w.cities[city].city_id;
            (Entity { slot: city, id }, menu)
        }))
    }

    /// What the own Diplomat or Spy `unit` meets stepping onto the units of another civ on `to`,
    /// outside a city ([`crate::bribe`]): the lone unit there, by its type, and what is offered.
    pub fn preview_parley(
        &self,
        unit: Entity,
        to: (u16, u16),
    ) -> Result<Option<(u8, crate::bribe::Parley)>, &'static str> {
        self.unit(unit)?;
        let w = &self.game.world;
        Ok(w.envoy_offer(&self.game.rules, unit.slot, to)
            .map(|p| (w.units[p.target].type_id, p)))
    }

    /// The questions Steal Technology asks the own `unit` at `city` before it starts
    /// ([`crate::steal`]): the INCIDENT question under a treaty, and STEALHARD at a city
    /// stolen from before.
    pub fn preview_steal_questions(
        &self,
        unit: Entity,
        city: Entity,
    ) -> Result<(bool, bool), &'static str> {
        self.unit(unit)?;
        self.city(city, false)?;
        Ok(self.game.world.steal_questions(self.human, city.slot))
    }

    /// The technology list a Spy's Steal Technology opens at `city` (`0x53b26b`,
    /// [`crate::WorldState::steal_list`]): `None` when the mission asks no STEALSPECIFIC
    /// question for this unit (not a Spy, or the city was robbed before).
    pub fn preview_steal_list(
        &self,
        unit: Entity,
        city: Entity,
    ) -> Result<Option<Vec<usize>>, &'static str> {
        self.unit(unit)?;
        self.city(city, false)?;
        let w = &self.game.world;
        if !w.steal_list_applies(self.human, unit.slot, city.slot) {
            return Ok(None);
        }
        let owner = (w.cities[city.slot].owner & 0x0f) as u8;
        Ok(Some(w.steal_list(&self.game.rules, self.human, owner)))
    }

    /// The improvement list a Spy's Industrial Sabotage opens at `city` (`0x4a69b4`,
    /// [`crate::WorldState::sabotage_list`]; 0 is the production) and whether the city has improvement 1: `None` when the mission asks
    /// no such question (not a Spy, or the city has nothing the random search could take).
    pub fn preview_sabotage_list(
        &self,
        unit: Entity,
        city: Entity,
    ) -> Result<Option<(Vec<usize>, bool)>, &'static str> {
        self.unit(unit)?;
        self.city(city, false)?;
        let w = &self.game.world;
        if !w.sabotage_list_applies(self.human, unit.slot, city.slot) {
            return Ok(None);
        }
        // The flag: the city has improvement 1, which asks the danger box too.
        Ok(Some((
            w.sabotage_list(city.slot),
            w.cities[city.slot].has_building(1),
        )))
    }

    /// The price menu Incite a Revolt shows the own `unit` at `city` ([`crate::incite`]): the
    /// price and whether paying twice is offered, or why nothing is.
    pub fn preview_incite(
        &self,
        unit: Entity,
        city: Entity,
    ) -> Result<Result<crate::incite::Quote, crate::incite::Refusal>, &'static str> {
        self.unit(unit)?;
        self.city(city, false)?;
        Ok(self.game.world.incite_quote(unit.slot, city.slot))
    }

    /// What an attack of the own `unit` on the units at `to`, a square beside it, is likely to come to; `None` where it
    /// would not attack there ([`crate::forecast`]).
    pub fn preview_battle(
        &self,
        unit: Entity,
        to: (u16, u16),
    ) -> Option<crate::forecast::Forecast> {
        self.unit(unit).ok()?;
        self.game.world.forecast(&self.game.rules, unit.slot, to)
    }

    /// The Caravan Options menu the own `unit`'s Go To stopped at
    /// ([`crate::goto`]): the city, the items and the city's tile, or `None`.
    pub fn preview_goto_gate(&self, unit: Entity) -> Result<Option<GotoGate>, &'static str> {
        self.unit(unit)?;
        let w = &self.game.world;
        Ok(w.goto_caravan_gate(&self.game.rules, self.human, unit.slot)
            .map(|(city, items, to)| {
                let id = w.cities[city].city_id;
                (Entity { slot: city, id }, items, to)
            }))
    }

    /// Why the own unit cannot be given the order as it stands, for a menu that greys it.
    pub fn order_problem(
        &self,
        unit: Entity,
        order: crate::order_help::UnitOrder,
    ) -> Result<(), &'static str> {
        self.unit(unit)?;
        (self.game.world).order_problem(&self.game.rules, self.human, unit.slot, order)
    }

    /// What the Pillage command (`Shift+P`) offers the own unit `unit`
    /// (#561, [`crate::pillage`]): the refusal it shows, or the menu entries
    /// (a pick is asked for from two entries up) and the incident gate.
    pub fn preview_pillage(&self, unit: Entity) -> Result<PillagePreview, &'static str> {
        self.unit(unit)?;
        let w = &self.game.world;
        let rules = &self.game.rules;
        Ok(PillagePreview {
            entries: w.pillage_menu(rules, unit.slot)?,
            gate: w.pillage_incident(rules, unit.slot),
        })
    }

    /// The destinations the Airlift command (`L`) lists for the own unit
    /// `unit`, or the refusal it shows (#564, [`crate::airdrop`]).
    pub fn preview_airlift(&self, unit: Entity) -> Result<Vec<AirliftOffer>, &'static str> {
        self.unit(unit)?;
        let w = &self.game.world;
        let rules = &self.game.rules;
        Ok(w.airlift_destinations(rules, unit.slot)?
            .into_iter()
            .map(|c| AirliftOffer {
                city: Entity {
                    slot: c,
                    id: w.cities[c].city_id,
                },
                interceptors: w.airlift_interceptors(rules, unit.slot, c),
                airlifted: w.cities[c].flags & crate::airdrop::CITY_AIRLIFTED != 0,
            })
            .collect())
    }

    /// The cities the G command lists for the own unit `unit` (#623,
    /// [`crate::goto_list`]); `show_all` is the dialog's "All Players" button.
    pub fn preview_goto_cities(
        &self,
        unit: Entity,
        show_all: bool,
    ) -> Result<GotoList, &'static str> {
        self.unit(unit)?;
        let w = &self.game.world;
        let list = w.goto_city_list(&self.game.rules, unit.slot, show_all);
        Ok(GotoList {
            offers: list
                .cities
                .into_iter()
                .map(|c| GotoOffer {
                    city: Entity {
                        slot: c,
                        id: w.cities[c].city_id,
                    },
                    at: (w.cities[c].x, w.cities[c].y),
                    marks: w.goto_city_marks(&self.game.rules, unit.slot, c),
                })
                .collect(),
            show_all: list.show_all,
        })
    }

    pub fn preview_production(
        &self,
        city: Entity,
        item: i8,
    ) -> Result<crate::city_production::ProductionChangeQuote, &'static str> {
        self.city(city, true)?;
        self.game
            .world
            .quote_production_change(&self.game.rules, self.human, city.slot, item)
    }

    /// Whether what a city finishes or buys now is still built: not in the last turn before a scenario's deadline, in a game
    /// that works each civ's cities as its turn begins.
    pub fn cities_work_again(&self) -> bool {
        self.game.world.cities_work_again()
    }

    /// In how many turns the city, with so many shields a turn, has `item` when it begins it now (`0x4eb188`): 1 to 999, and `None` where it cannot
    /// build it or it never ends.
    pub fn production_turns(&self, city: Entity, item: i8, net_shields: i32) -> Option<u32> {
        let quote = self.preview_production(city, item).ok()?;
        let cost = i32::from(quote.target_cost?);
        let left = cost - 1 - i32::from(quote.retained);
        Some((left / net_shields.clamp(1, 99) + 1).clamp(1, 999) as u32)
    }

    /// An own-civilization report built from this session's filtered view only.
    /// No journal entry, no randomness, no mutation.
    pub fn report(&self, family: ReportFamily) -> Report {
        reports::build(family, &self.view(), &self.game.rules)
    }

    /// The Defense Minister's support lines: own units by home city and the shields the cities
    /// pay for them. Built from this session's filtered view only; inert like [`Self::report`].
    pub fn defense_support(&self) -> reports::DefenseSupport {
        reports::defense_support(&self.view())
    }

    /// Immutable per-turn consequences of a candidate split for the human civ.
    /// No journal entry, no randomness; the quote never commits anything.
    pub fn preview_rates(
        &self,
        science: u8,
        tax: u8,
    ) -> Result<crate::rates::RatesQuote, &'static str> {
        self.game
            .world
            .rates_quote(&self.game.rules, self.human, science, tax)
    }

    /// The same, with the slots of the cities that would be in disorder and the taxes that these do not credit.
    pub fn preview_rates_of(
        &self,
        science: u8,
        tax: u8,
    ) -> Result<(crate::rates::RatesQuote, Vec<usize>, i32), &'static str> {
        let (world, rules) = (&self.game.world, &self.game.rules);
        world.rates_quote_of(rules, self.human, science, tax)
    }

    fn build_view(&self, whole: bool) -> HumanView {
        let (world, rules, last) = (&self.game.world, &self.game.rules, self.last_human.clone());
        let mut observation = match self.watch {
            Some(_) => world.observe_watched(rules, self.human, last),
            None if whole => world.observe(rules, self.human, last),
            None => world.observe_places(rules, self.human, last),
        };
        observation.seen = self.known_tiles.clone();
        for (i, known) in self.known_tiles.iter().enumerate() {
            if let Some(cell) = observation.improvements.get_mut(i) {
                *cell = if known.is_some() {
                    self.game.world.map.improvements[i]
                } else {
                    0
                };
            }
        }
        if let Some(initial) = &self.saved_initial {
            observation.units = initial.units.clone();
        }
        if self.sees_everything() {
            observation.units = self.everybodys_units();
        }
        observation.cities.retain(|c| c.owner == self.human);
        observation.cities.extend(
            self.known_cities
                .values()
                .filter(|(_, c)| c.owner != self.human)
                .map(|(_, c)| c.clone()),
        );
        observation.cities.sort_by_key(|c| c.index);
        let types = self.game.rules.unit_types();
        // The items beyond the byte's numbers above 0 come last, in games with scripts only.
        let far = if self.game.world.has_scripts() {
            80..types.min(crate::scripts::UNIT_TYPES)
        } else {
            0..0
        };
        let far = far.map(|t| t as i8);
        HumanView {
            ending: self.game.ending(),
            retirement_warning: self.game.retirement_warning(),
            contacts: self.contacts(),
            automated: (self.game.world.units.iter().enumerate())
                .filter(|(_, u)| u.id != 0 && u.owner == self.human && u.automated)
                .map(|(slot, _)| slot)
                .collect(),
            goal: self.goal,
            goal_choices: match whole {
                true => self.game.world.goal_choices(&self.game.rules, self.human),
                false => Vec::new(),
            },
            anarchy_choice_turn: self
                .game
                .world
                .next_government_choice_turn(&self.game.rules, self.human),
            revolution_choice_turn: self
                .game
                .world
                .revolution_choice_turn(&self.game.rules, self.human),
            rates: self.game.world.rates_view(self.human),
            revolution_available: self.phase() == Phase::Human
                && self.decision.is_none()
                && self.game.world.can_start_revolution(self.human),
            production_context_city: self
                .game
                .world
                .production_context_city(self.human)
                .map(|(slot, id)| Entity { slot, id }),
            city_production: observation
                .cities
                .iter()
                .filter(|c| whole && c.owner == self.human)
                .filter_map(|c| {
                    self.game
                        .world
                        .city_production_view(&self.game.rules, self.human, c.index)
                })
                .collect(),
            city_info: observation
                .cities
                .iter()
                .filter(|c| whole && c.owner == self.human)
                .filter_map(|c| {
                    self.game
                        .world
                        .city_info(&self.game.rules, self.human, c.index)
                })
                .collect(),
            city_citizens: observation
                .cities
                .iter()
                .filter(|c| whole && c.owner == self.human)
                .filter_map(|c| {
                    self.game
                        .world
                        .city_citizens(&self.game.rules, self.human, c.index)
                })
                .collect(),
            unit_health: observation
                .units
                .iter()
                .map(|u| {
                    let max = self
                        .game
                        .rules
                        .unit_hits(u.type_id as usize)
                        .unwrap_or(1)
                        .saturating_mul(10);
                    (
                        u.index,
                        max.saturating_sub(u32::from(self.game.world.units[u.index].damage)),
                        max,
                    )
                })
                .collect(),
            unit_fuel: observation
                .units
                .iter()
                .filter(|u| u.owner == self.human)
                .filter_map(|u| {
                    self.game
                        .world
                        .unit_fuel(&self.game.rules, u.index)
                        .map(|fuel| (u.index, fuel))
                })
                .collect(),
            unit_homes: observation
                .units
                .iter()
                .filter(|u| u.owner == self.human)
                .map(|u| {
                    let home = self.game.world.units[u.index].home;
                    (
                        u.index,
                        (home != crate::NO_HOME
                            && usize::from(home) < self.game.world.cities.len())
                        .then_some(usize::from(home)),
                    )
                })
                .collect(),
            city_support: observation
                .cities
                .iter()
                .filter(|c| whole && c.owner == self.human)
                .map(|c| {
                    (
                        c.index,
                        self.game.world.unit_support(&self.game.rules, c.index),
                    )
                })
                .collect(),
            city_routes: observation
                .cities
                .iter()
                .filter(|c| whole && c.owner == self.human)
                .map(|c| (c.index, self.city_routes(c.index)))
                .filter(|(_, routes)| !routes.is_empty())
                .collect(),
            unit_stack: observation
                .units
                .iter()
                .map(|u| (u.index, self.game.world.units[u.index].stack_pos))
                .collect(),
            revision: self.revision,
            phase: self.phase(),
            game_over: self.game.world.game_over,
            decision: self.decision.clone(),
            notices: self.notices.clone(),
            event_texts: self.event_texts.clone(),
            event_serial: self.event_serial,
            dispatches: self.foreign.dispatches.clone(),
            dispatch_serial: self.foreign.serial,
            sights: self.sights.list.clone(),
            sight_serial: self.sights.serial,
            units: self
                .game
                .world
                .units
                .iter()
                .enumerate()
                .filter(|(_, u)| u.id != 0 && u.owner == self.human)
                .map(|(slot, u)| Entity { slot, id: u.id })
                .collect(),
            cities: self
                .game
                .world
                .cities
                .iter()
                .enumerate()
                .filter(|(_, c)| c.city_id != 0 && c.owner & 15 == u16::from(self.human))
                .map(|(slot, c)| Entity {
                    slot,
                    id: c.city_id,
                })
                .collect(),
            known_cities: observation
                .cities
                .iter()
                .map(|c| Entity {
                    slot: c.index,
                    id: if c.owner == self.human {
                        self.game.world.cities[c.index].city_id
                    } else {
                        self.known_cities[&c.index].0
                    },
                })
                .collect(),
            objectives: self.objectives_seen(&observation.cities),
            production_choices: observation
                .cities
                .iter()
                .filter(|c| whole && c.owner == self.human)
                .map(|c| {
                    let items =
                        (-67..=79)
                            .chain(far.clone())
                            .filter(|&item| {
                                // Never a remark of the file, in older games either.
                                crate::scripts::unit_in_item(item).is_none_or(|t| t < types)
                                    && match self.watch {
                                        // Nobody orders here, so no script is asked.
                                        Some(_) => world
                                            .can_build_by_rules(rules, self.human, c.index, item),
                                        None => world
                                            .can_set_production(rules, self.human, c.index, item),
                                    }
                            })
                            .collect();
                    (
                        Entity {
                            slot: c.index,
                            id: self.game.world.cities[c.index].city_id,
                        },
                        items,
                    )
                })
                .collect(),
            observation,
        }
    }

    /// The known cities that count, by what was last seen of them; which wonders stand where is known to all (F7).
    fn objectives_seen(
        &self,
        cities: &[crate::player::CityView],
    ) -> Vec<crate::victory::CityObjective> {
        let w = &self.game.world;
        if !crate::victory::by_objectives(w) {
            return Vec::new();
        }
        let seen = |c: &crate::player::CityView| {
            // A city last seen long ago may be destroyed, and with the last of all its place in the list is gone.
            let id = self.known_cities.get(&c.index).map(|k| k.0);
            let there = w
                .cities
                .get(c.index)
                .filter(|there| c.owner == self.human || id.is_none_or(|id| id == there.city_id));
            let old = self.seen_worth.get(&c.index).filter(|s| Some(s.0) == id);
            let worth = match old {
                Some(&(_, worth)) if c.owner != self.human => worth,
                _ => there.map_or(0, crate::victory::worth),
            };
            let wonders = there.map_or(0, |_| crate::victory::counted_wonders(w, c.index));
            let one = crate::victory::CityObjective {
                city: c.index,
                worth,
                wonders,
            };
            (worth + wonders > 0).then_some(one)
        };
        cities.iter().filter_map(seen).collect()
    }

    /// What each figure of an own city is made of; nothing of the cities of others.
    pub fn city_sources(&self, city: Entity) -> Option<crate::city_sources::CitySources> {
        let there = self.game.world.cities.get(city.slot)?;
        if there.city_id != city.id {
            return None;
        }
        (self.game.world).city_sources(&self.game.rules, self.human, city.slot)
    }

    /// Whether ships can be built in an own city, as the original's list has them ([`WorldState::reaches_open_water`]).
    pub fn city_offers_ships(&self, city: Entity) -> bool {
        let there = self.game.world.cities.get(city.slot);
        let own = |c: &crate::City| c.city_id == city.id && c.owner & 15 == u16::from(self.human);
        there.is_some_and(own) && self.game.world.reaches_open_water(city.slot)
    }

    fn city_routes(&self, index: usize) -> Vec<CityRoute> {
        let w = &self.game.world;
        let city = &w.cities[index];
        let count = city.route_count.clamp(0, 3) as usize;
        if count == 0 {
            return Vec::new();
        }
        let rules = &self.game.rules;
        let arrows = w.trade_route_income(rules, index, w.pre_route_trade(rules, index));
        (0..count)
            .map(|k| CityRoute {
                partner: usize::try_from(city.route_partners[k])
                    .ok()
                    .and_then(|p| w.cities.get(p))
                    .map(|p| p.name.chars().take(3).collect())
                    .unwrap_or_default(),
                commodity: u8::try_from(city.route_commodities[k]).ok(),
                arrows: arrows[k],
            })
            .collect()
    }

    /// The pictures a script wants beside one of the last of [`HumanView::event_texts`]: the one with which
    /// [`HumanView::event_serial`] came to `serial`.
    pub fn pictures_of_event(&self, serial: u64) -> &[crate::scripts::ScriptPicture] {
        let found = self.event_pictures.iter().find(|(s, _)| *s == serial);
        found.map_or(&[], |(_, pictures)| pictures)
    }

    /// How many sounds the scenario's events and scripts have asked for in this session, and the names of the last of
    /// them. They are for the ear alone: no view, order or save has them.
    pub fn scenario_sounds(&self) -> (u64, &[String]) {
        let events = self.game.events.as_ref();
        events.map_or((0, &[]), |e| (e.sounds_made, &e.sounds))
    }

    /// The last piece of music that the scenario's events and scripts have asked for in this session, with its number; for the
    /// ear alone.
    pub fn scenario_music(&self) -> Option<(u64, &crate::events::Music)> {
        let events = self.game.events.as_ref()?;
        events.music.as_ref().map(|(n, music)| (*n, music))
    }

    /// Asks another machine for scripts than the game's own, on a copy of the board that is thrown away: whatever it does,
    /// neither the game nor its random numbers nor its scripts know of it.
    pub fn ask_aside(
        &self,
        host: &dyn crate::scripts::ScriptHost,
        hook: crate::scripts::Hook<'_>,
    ) -> crate::scripts::Answer {
        let mut copy = self.game.world.clone();
        host.call(crate::scripts::Board::Play(&mut copy), hook)
    }

    /// Which of the eight fanfares opens an audience with `civ`, the same all through a game, and its leader's place in
    /// `@LEADERS`, by which the drums are chosen; for the ear alone.
    pub fn audience_music(&self, civ: u8) -> (u8, u8) {
        let w = &self.game.world;
        let leader = w.ai_state.leader_ids.get(usize::from(civ));
        let leader = leader.map_or(0, |id| id.unsigned_abs() % 21);
        (
            (w.map.resource_seed.wrapping_add(civ.into()) % 8) as u8,
            leader as u8,
        )
    }

    /// The person's cities by slot, each with whether it is in disorder and whether it celebrates.
    pub fn city_moods(&self) -> Vec<(usize, bool, bool)> {
        let cities = self.game.world.cities.iter().enumerate();
        cities
            .filter(|(_, c)| c.city_id != 0 && c.owner & 15 == u16::from(self.human))
            .map(|(i, c)| (i, c.flags & 1 != 0, c.flags & 2 != 0))
            .collect()
    }

    /// What the next turn will bring the person's cities, if nothing changes ([`crate::warnings`]).
    pub fn city_warnings(&self) -> Vec<(usize, crate::warnings::Warning)> {
        if self.phase() != Phase::Human || self.watch.is_some() || !self.cities_work_again() {
            return Vec::new();
        }
        self.game.world.city_warnings(&self.game.rules, self.human)
    }

    /// Takes the event TEXT boxes fired since the last call that the human
    /// may see. Runs after every AI step, round and human input, so boxes
    /// fired by opponents wait for the human's turn in order.
    fn collect_event_texts(&mut self) {
        let Some(events) = &self.game.events else {
            return;
        };
        let civ = self.game.world.civ_name(self.human);
        let start = self.event_cursor.min(events.log.len());
        for (at, t) in events.log.iter().enumerate().skip(start) {
            if t.shown_to(&civ) {
                self.event_texts.push(t.text.clone());
                self.event_serial += 1;
                let mut pictured = events.pictures.iter();
                if let Some((_, pictures)) = pictured.find(|(i, _)| *i == at) {
                    if self.event_pictures.len() == crate::scripts::PICTURED {
                        self.event_pictures.remove(0);
                    }
                    self.event_pictures
                        .push((self.event_serial, pictures.clone()));
                }
            }
        }
        self.event_cursor = events.log.len();
    }

    fn remember(&mut self) {
        if self.game.world.game_over.is_some() {
            self.decision = None;
        }
        self.collect_event_texts();
        // A game that has just taken in its other maps.
        let tiles = self.game.world.map.terrain.len();
        self.known_tiles.resize(tiles, None);
        if self.saved_initial.is_some() {
            return;
        }
        if self.sees_everything() {
            return self.remember_everything();
        }
        let w = &self.game.world;
        let bit = 1u8 << self.human;
        let mut visible = vec![false; w.map.terrain.len()];
        for i in w.visible_indices(&self.game.rules, self.human) {
            visible[i] = true;
        }
        let mut newly_known = vec![false; visible.len()];
        for i in 0..visible.len() {
            newly_known[i] = self.known_tiles[i].is_none() && w.map.visible[i] & bit != 0;
            if visible[i] || newly_known[i] {
                self.known_tiles[i] = Some(crate::player::TileView {
                    terrain: w.map.terrain[i],
                    river: w.map.river[i],
                    special: w.map.special[i],
                    road: w.map.road[i],
                    rail: w.map.rail[i],
                });
            }
        }
        self.known_cities.retain(|index, (id, old)| {
            let Some(i) = w.map.stored_index(old.x, old.y) else {
                return false;
            };
            !visible[i]
                || w.cities
                    .get(*index)
                    .is_some_and(|c| c.city_id == *id && c.x == old.x && c.y == old.y)
        });
        for (index, c) in w.cities.iter().enumerate() {
            let Some(i) = w.map.stored_index(c.x, c.y) else {
                continue;
            };
            let was_own = self
                .known_cities
                .get(&index)
                .is_some_and(|(id, old)| *id == c.city_id && old.owner == self.human);
            if c.city_id == 0 {
                if was_own {
                    self.known_cities.remove(&index);
                }
                continue;
            }
            if c.owner & 15 == u16::from(self.human)
                || visible[i]
                || newly_known[i]
                || was_own
                || (c.known_to & bit != 0
                    && self
                        .known_cities
                        .get(&index)
                        .is_none_or(|(id, _)| *id != c.city_id))
            {
                let worth = crate::victory::worth(c);
                self.seen_worth.insert(index, (c.city_id, worth));
                self.known_cities.insert(
                    index,
                    (
                        c.city_id,
                        crate::player::CityView {
                            index,
                            name: c.name.clone(),
                            owner: (c.owner & 15) as u8,
                            x: c.x,
                            y: c.y,
                            size: c.size,
                            building: None,
                            shield_box: None,
                            output: None,
                        },
                    ),
                );
            }
        }
    }

    /// The person's own knowledge follows the edges of a flat world too ([`crate::movement::FLAT_EDGES`]).
    fn forget_over_the_edge(&mut self) {
        let tiles = &self.game.over_the_edge[usize::from(self.human)];
        for &i in tiles {
            if let Some(known) = self.known_tiles.get_mut(i) {
                *known = None;
            }
        }
        let map = &self.game.world.map;
        self.known_cities.retain(|_, (_, city)| {
            let at = map.stored_index(city.x, city.y);
            city.owner == self.human || at.is_none_or(|i| !tiles.contains(&i))
        });
    }

    fn knowledge_fingerprint(&self) -> u64 {
        // Versioned checkpoint consistency, not an authenticity signature.
        let mut data = format!("{:?} {:?}", self.known_tiles, self.known_cities);
        if self.knowledge_recipe == ScenarioKnowledgeRecipe::SavedInitialThenEngineV1 {
            data.push_str(&format!(
                " saved-initial-then-engine-v1 {:?}",
                self.saved_initial
            ));
        }
        if let Some(staged) = &self.staged_round {
            data.push_str(&format!(
                " staged-round-v1 {:?} {} {:?}",
                self.saved_initial, self.cursor, staged
            ));
        }
        if matches!(
            self.knowledge_recipe,
            ScenarioKnowledgeRecipe::SavedMovementStagedRoundV1
                | ScenarioKnowledgeRecipe::SavedCityViewStagedRoundV1
                | ScenarioKnowledgeRecipe::SavedOpponentStackV1
                | ScenarioKnowledgeRecipe::SavedOpponentCombatV1
                | ScenarioKnowledgeRecipe::SavedHumanProductionV1
                | ScenarioKnowledgeRecipe::SavedOpponentContactV1
                | ScenarioKnowledgeRecipe::SavedOpponentCityCombatV1
                | ScenarioKnowledgeRecipe::SavedOpponentHutV1
                | ScenarioKnowledgeRecipe::SavedOpponentArmedStackV1
                | ScenarioKnowledgeRecipe::SavedOpponentArmedStackV2
                | ScenarioKnowledgeRecipe::SavedOpponentZoneV1
                | ScenarioKnowledgeRecipe::SavedOpponentFoundingV1
                | ScenarioKnowledgeRecipe::SavedOpponentWestwardV1
                | ScenarioKnowledgeRecipe::SavedNavalArrivalV1
                | ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV1
        ) {
            data.push_str(if self.saved_move_state.is_some() {
                " saved-land-movement-active"
            } else {
                " saved-land-movement-finished"
            });
        }
        if self.knowledge_recipe.checked_replay() {
            if let Some(saved) = &self.saved_move_state {
                let deferred: Vec<_> = saved
                    .units
                    .iter()
                    .enumerate()
                    .filter_map(|(slot, unit)| {
                        (unit.id() != 0 && unit.attr() & 0x4000 != 0).then_some(slot)
                    })
                    .collect();
                if !deferred.is_empty() {
                    data.push_str(&format!(" saved-wait {deferred:?}"));
                }
            }
        }
        data.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
        })
    }

    /// What the person has to choose before the turn goes on: a project, then what a part of the spaceship becomes.
    fn require_choices(&mut self) {
        self.require_research();
        if self.decision.is_some() || self.phase() != Phase::Human {
            return;
        }
        if let Some(open) = self.game.world.ship_part_to_choose(self.human) {
            let id = self.allocate_decision();
            self.decision = Some(Decision::ShipPart { id, open });
        }
    }

    fn require_research(&mut self) {
        // 0x4a1581: the goal is cleared once that advance is known.
        if let Some(goal) = self.goal {
            if !self
                .game
                .world
                .goal_is_valid(&self.game.rules, self.human, goal)
            {
                self.goal = None;
            }
        }
        if self.phase() != Phase::Human || self.decision.is_some() {
            return;
        }
        let research = self
            .game
            .world
            .observe_research(&self.game.rules, self.human);
        let available = self
            .game
            .world
            .human_research_candidates(&self.game.rules, self.human);
        // With a project in hand a free advance is that one, with the next science.
        let needs_project = research.target.is_none()
            && (research.free_advances > 0
                || self
                    .staged_round
                    .as_ref()
                    .is_none_or(|state| research.progress != 0 || state.research_due));
        if needs_project && !available.is_empty() {
            if let Some(state) = &mut self.staged_round {
                state.research_due = false;
            }
            let id = self.allocate_decision();
            let default = self.goal.and_then(|goal| {
                available
                    .iter()
                    .copied()
                    .find(|&a| crate::WorldState::on_goal_path(&self.game.rules, goal, a))
            });
            self.decision = Some(Decision::Research {
                id,
                available,
                default,
            });
        }
    }

    /// The native government setter opens the rate dialog for a human civ whose
    /// new government is not Anarchy; the engine requires that review.
    fn open_rate_review(&mut self) {
        let Some(view) = self.game.world.rates_view(self.human) else {
            return;
        };
        let opening = crate::rates::open_normalize(view.cap, view.tax, view.science);
        let id = self.allocate_decision();
        self.decision = Some(Decision::Rates { id, view, opening });
    }

    /// The human civ's per-civ turn step (`0x5292d6`, called once when its turn
    /// begins after the round's turn increment): Anarchy asks for a government
    /// at the first turn counter that is a multiple of four, or at once with the
    /// Statue of Liberty.
    fn begin_human_turn(&mut self) {
        if self.phase() != Phase::Human {
            return;
        }
        // The owner's turn-start order pass (`unit_orders`): Fortifying
        // units are Fortified before the human sees the turn.
        let mut plays = false;
        let human = self.human;
        if self.game.world.works_cities_first() && !self.game.world.turn_has_begun(human) {
            self.record_turn_notices(false, |game| {
                plays = game.begin_turn(human);
                game.scripted_city_turn()
            });
        } else {
            plays = self.game.begin_turn(human);
        }
        if !plays || self.decision.is_some() {
            return;
        }
        if self
            .game
            .world
            .resolve_anarchy(&self.game.rules, self.human)
        {
            if self.knowledge_recipe.checked_replay() {
                self.finish_saved_movement();
            }
            let eligible = self
                .game
                .world
                .eligible_governments(&self.game.rules, self.human);
            let id = self.allocate_decision();
            self.decision = Some(Decision::Government { id, eligible });
        }
    }

    fn allocate_decision(&mut self) -> u64 {
        let id = self.next_decision;
        self.next_decision += 1;
        id
    }

    fn unit(&self, entity: Entity) -> Result<(), &'static str> {
        self.game
            .world
            .units
            .get(entity.slot)
            .filter(|u| u.id != 0 && u.id == entity.id && u.owner == self.human)
            .map(|_| ())
            .ok_or("stale or foreign unit")
    }

    fn city(&self, entity: Entity, own: bool) -> Result<(), &'static str> {
        self.game
            .world
            .cities
            .get(entity.slot)
            .filter(|c| {
                c.city_id != 0
                    && c.city_id == entity.id
                    && (!own || c.owner & 15 == u16::from(self.human))
            })
            .map(|_| ())
            .ok_or("stale or foreign city")
    }

    pub fn submit(&mut self, request: Request) -> Result<Response, &'static str> {
        if let Some(why) = self.gave_up() {
            return Err(why);
        }
        // What scripts were asked for the person's eyes must not decide. After a step they need not be asked again for them:
        // what a city may build is asked anew where it is ordered.
        self.game.world.scripts.forget(Whom::Order);
        self.game.world.scripts.asks_for(Whom::Order);
        let answer = self.submit_now(request);
        self.game.world.scripts.asks_for(Whom::Looks);
        let step = matches!(
            request.command,
            Command::Move { .. }
                | Command::MoveSure { .. }
                | Command::GoTo { .. }
                | Command::Skip { .. }
                | Command::Wait { .. }
                | Command::Fortify { .. }
                | Command::Sentry { .. }
        );
        if !step {
            self.game.world.scripts.forget(Whom::Looks);
        }
        let Some(why) = self.gave_up() else {
            return answer;
        };
        self.collect_event_texts();
        self.revision += 1;
        Err(why)
    }

    fn submit_now(&mut self, request: Request) -> Result<Response, &'static str> {
        if self.watch.is_some() {
            return Err("nobody plays this game: it is watched");
        }
        if request.civ != self.human {
            return Err("wrong human owner");
        }
        if let Some((old, response)) = self.receipts.get(&request.id) {
            return if *old == request {
                Ok(response.clone())
            } else {
                Err("request ID already used")
            };
        }
        if request.revision != self.revision {
            return Err("stale session revision");
        }
        if self.ransom_asked()
            && !matches!(
                request.command,
                Command::AnswerRansom { .. } | Command::Retire
            )
        {
            return Err("the barbarians wait for an answer");
        }
        if matches!(self.decision, Some(Decision::Emissary { .. }))
            && !matches!(
                request.command,
                Command::AnswerEmissary { .. } | Command::Retire
            )
        {
            return Err("an emissary waits for an answer");
        }
        if matches!(self.decision, Some(Decision::Audience { .. }))
            && !matches!(
                request.command,
                Command::AnswerAudience { .. } | Command::Retire
            )
        {
            return Err("an audience waits for an answer");
        }
        if matches!(self.decision, Some(Decision::Script { .. }))
            && !matches!(
                request.command,
                // A script can ask as the scenario begins, before all is said that a new game says.
                Command::AnswerScript { .. }
                    | Command::Retire
                    | Command::OpeningEvents
                    | Command::CloseTerrain
                    | Command::CityNames { .. }
            )
        {
            return Err("a script of the scenario waits for an answer");
        }
        if matches!(
            request.command,
            Command::Retire
                | Command::KeepPlaying
                | Command::OpeningEvents
                | Command::CloseTerrain
                | Command::CityNames { .. }
                | Command::Corrections { .. }
                | Command::WakeBarbarians
                | Command::AnswerRansom { .. }
                | Command::AnswerEmissary { .. }
                | Command::Audience { .. }
                | Command::AnswerAudience { .. }
                | Command::AnswerScript { .. }
                | Command::PressKey { .. }
                | Command::PickUnit { .. }
                | Command::AskLongMoves
                | Command::LiveUnits
                | Command::LongMove { .. }
        ) {
            return self.submit_apart(request);
        }
        if self.phase() != Phase::Human {
            return Err("not awaiting human input");
        }
        if self.receipts.len() >= MOST_REQUESTS {
            return Err("session request limit reached");
        }
        if self.long_move_question().is_some()
            && !matches!(
                request.command,
                Command::CloseProduction { .. } | Command::Goal { .. }
            )
        {
            return Err("a unit's long move waits for an answer");
        }
        let mut new_decision = None;
        let mut talks = None;
        let mut new_rates_review = false;
        let mut new_goal = None;
        let mut waited = false;
        let order = match (&self.decision, request.command) {
            (None, Command::BeginTalks { other }) => {
                self.check_talks(other)?;
                talks = Some((other, TalksStage::Topics));
                None
            }
            (
                Some(Decision::Talks { id, other, stage }),
                Command::ReplyToTalks { decision, reply },
            ) if *id == decision => {
                let other = *other;
                let next = match (*stage, reply) {
                    (TalksStage::Topics, TalksReply::PreviewPeace) => Some(TalksStage::Proposal),
                    (TalksStage::Proposal, TalksReply::Back) => Some(TalksStage::Topics),
                    (TalksStage::Proposal, TalksReply::OfferPeace) => {
                        Some(self.offer_peace(other)?)
                    }
                    (_, TalksReply::Leave) => None,
                    _ => return Err("This reply is unavailable in the current conversation"),
                };
                talks = next.map(|stage| (other, stage));
                None
            }
            (_, Command::Goal { advance }) => {
                if let Some(a) = advance {
                    if !self
                        .game
                        .world
                        .goal_is_valid(&self.game.rules, self.human, a)
                    {
                        return Err("not a valid research goal");
                    }
                }
                new_goal = Some(advance);
                None
            }
            (None, Command::RenameCity { city, name }) => {
                self.city(city, true)?;
                if !name.fits_record() {
                    return Err("city name must be at most 15 Latin-1 characters");
                }
                Some(Order::RenameCity {
                    city: city.slot,
                    city_id: city.id,
                    name,
                })
            }
            (_, Command::CloseProduction { city }) => {
                self.city(city, true)?;
                Some(Order::CloseProduction {
                    city: city.slot,
                    city_id: city.id,
                })
            }
            (
                Some(Decision::Research { id, available, .. }),
                Command::Research { decision, advance },
            ) if *id == decision && available.contains(&advance) => {
                Some(Order::SetResearch { advance })
            }
            (
                Some(Decision::Government { id, eligible }),
                Command::Government {
                    decision,
                    government,
                },
            ) if *id == decision && eligible.contains(&government) => {
                new_rates_review = true;
                Some(Order::SetGovernment { government })
            }
            (
                Some(Decision::Rates { id, .. }),
                Command::ReviewRates {
                    decision,
                    science,
                    tax,
                },
            ) if *id == decision => Some(Order::SetRates { science, tax }),
            (Some(Decision::Founding { id, unit }), Command::NameCity { decision, name })
                if *id == decision =>
            {
                self.unit(*unit)?;
                Some(Order::FoundNamedCity {
                    unit: unit.slot,
                    name,
                })
            }
            (Some(Decision::Founding { id, .. }), Command::CancelFound { decision })
                if *id == decision =>
            {
                None
            }
            (Some(Decision::ShipPart { id, open }), Command::ShipPart { decision, kind })
                if *id == decision && open.contains(&kind) =>
            {
                Some(Order::ShipPart { kind })
            }
            (Some(_), _) => return Err(OTHER_DECISION),
            (None, Command::Move { unit, to }) => {
                self.unit(unit)?;
                Some(Order::Move {
                    unit: unit.slot,
                    to,
                })
            }
            (None, Command::MoveSure { unit, to }) => {
                self.unit(unit)?;
                Some(Order::MoveSure {
                    unit: unit.slot,
                    to,
                })
            }
            (None, Command::Wait { unit }) => {
                self.stage_saved_wait(unit)?;
                waited = true;
                None
            }
            (None, Command::Skip { unit }) => {
                self.unit(unit)?;
                Some(Order::SkipUnit { unit: unit.slot })
            }
            (None, Command::Fortify { unit }) => {
                self.unit(unit)?;
                Some(Order::Fortify { unit: unit.slot })
            }
            (None, Command::Sentry { unit }) => {
                self.unit(unit)?;
                Some(Order::Sentry { unit: unit.slot })
            }
            (None, Command::ClearOrders { unit }) => {
                self.unit(unit)?;
                Some(Order::ClearOrders { unit: unit.slot })
            }
            (None, Command::Disband { unit }) => {
                self.unit(unit)?;
                Some(Order::Disband { unit: unit.slot })
            }
            (None, Command::JoinCity { unit }) => {
                self.unit(unit)?;
                Some(Order::JoinCity { unit: unit.slot })
            }
            (None, Command::SetHomeCity { unit }) => {
                self.unit(unit)?;
                Some(Order::SetHomeCity { unit: unit.slot })
            }
            (None, Command::GoTo { unit, to }) => {
                self.unit(unit)?;
                Some(Order::GoTo {
                    unit: unit.slot,
                    to,
                })
            }
            (None, Command::Cross { unit, map }) => {
                self.unit(unit)?;
                Some(Order::Cross {
                    unit: unit.slot,
                    map,
                })
            }
            (None, Command::CityTransport { unit, city }) => {
                self.unit(unit)?;
                self.city(city, true)?;
                Some(Order::CityTransport {
                    unit: unit.slot,
                    city: city.slot,
                })
            }
            (None, Command::BuildTransporter { unit, map, kind }) => {
                self.unit(unit)?;
                Some(Order::BuildTransporter {
                    unit: unit.slot,
                    map,
                    kind,
                })
            }
            (None, Command::LaunchShip) => Some(Order::LaunchShip),
            (None, Command::Unload { unit }) => {
                self.unit(unit)?;
                Some(Order::Unload { unit: unit.slot })
            }
            (None, Command::Expel { unit, to }) => {
                self.unit(unit)?;
                Some(Order::Expel {
                    unit: unit.slot,
                    to,
                })
            }
            (None, Command::Landfall { unit, to }) => {
                self.unit(unit)?;
                Some(Order::Landfall {
                    unit: unit.slot,
                    to,
                })
            }
            (None, Command::Paradrop { unit, to, sure }) => {
                self.unit(unit)?;
                Some(Order::Paradrop {
                    unit: unit.slot,
                    to,
                    sure,
                })
            }
            (None, Command::Pillage { unit, choice, sure }) => {
                self.unit(unit)?;
                Some(Order::Pillage {
                    unit: unit.slot,
                    choice,
                    sure,
                })
            }
            (None, Command::Airlift { unit, city, risk }) => {
                self.unit(unit)?;
                self.city(city, true)?;
                Some(Order::Airlift {
                    unit: unit.slot,
                    city: city.slot,
                    risk,
                })
            }
            (None, Command::HelpWonder { unit, city }) => {
                self.unit(unit)?;
                self.city(city, true)?;
                Some(Order::HelpWonder {
                    unit: unit.slot,
                    city: city.slot,
                })
            }
            (None, Command::EstablishRoute { unit, city }) => {
                self.unit(unit)?;
                self.city(city, true)?;
                Some(Order::EstablishRoute {
                    unit: unit.slot,
                    city: city.slot,
                })
            }
            (
                None,
                Command::DiplomatMission {
                    unit,
                    city,
                    mission,
                    sure,
                },
            ) => {
                self.unit(unit)?;
                self.city(city, false)?;
                Some(Order::DiplomatMission {
                    unit: unit.slot,
                    city: city.slot,
                    mission,
                    sure,
                })
            }
            (
                None,
                Command::StealSpecific {
                    unit,
                    city,
                    advance,
                    sure,
                },
            ) => {
                self.unit(unit)?;
                self.city(city, false)?;
                Some(Order::StealSpecific {
                    unit: unit.slot,
                    city: city.slot,
                    advance,
                    sure,
                })
            }
            (
                None,
                Command::SabotageSpecific {
                    unit,
                    city,
                    target,
                    sure,
                },
            ) => {
                self.unit(unit)?;
                self.city(city, false)?;
                Some(Order::SabotageSpecific {
                    unit: unit.slot,
                    city: city.slot,
                    target,
                    sure,
                })
            }
            (None, Command::InciteRevolt { unit, city, choice }) => {
                self.unit(unit)?;
                self.city(city, false)?;
                Some(Order::InciteRevolt {
                    unit: unit.slot,
                    city: city.slot,
                    choice,
                })
            }
            (None, Command::BribeUnit { unit, to, sabotage }) => {
                self.unit(unit)?;
                Some(Order::BribeUnit {
                    unit: unit.slot,
                    to,
                    sabotage,
                })
            }
            (None, Command::Automate { unit }) => {
                self.unit(unit)?;
                Some(Order::Automate { unit: unit.slot })
            }
            (None, Command::TerrainJob { unit, job }) => {
                self.unit(unit)?;
                Some(Order::TerrainJob {
                    unit: unit.slot,
                    job,
                })
            }
            (
                None,
                command @ (Command::Occupy { unit, city } | Command::OccupySure { unit, city }),
            ) => {
                self.unit(unit)?;
                // Unknown foreign entities cannot be probed through this API.
                if !self
                    .view()
                    .observation
                    .cities
                    .iter()
                    .any(|c| c.index == city.slot)
                {
                    return Err("city is not known");
                }
                self.city(city, false)?;
                Some(if matches!(command, Command::OccupySure { .. }) {
                    Order::OccupySure {
                        unit: unit.slot,
                        city: city.slot,
                    }
                } else {
                    Order::OccupyCity {
                        unit: unit.slot,
                        city: city.slot,
                    }
                })
            }
            (None, Command::Worker { city, tile }) => {
                self.city(city, true)?;
                Some(Order::ToggleWorker {
                    city: city.slot,
                    tile,
                })
            }
            (None, Command::Specialist { city, slot }) => {
                self.city(city, true)?;
                Some(Order::CycleSpecialist {
                    city: city.slot,
                    slot,
                })
            }
            (None, Command::Production { city, item }) => {
                self.city(city, true)?;
                let quote = self.game.world.quote_production_change(
                    &self.game.rules,
                    self.human,
                    city.slot,
                    item,
                )?;
                Some(Order::QuotedProduction {
                    city: city.slot,
                    quote,
                })
            }
            (None, Command::QuotedProduction { city, quote }) => {
                self.city(city, true)?;
                Some(Order::QuotedProduction {
                    city: city.slot,
                    quote,
                })
            }
            (None, Command::Buy { city, quote }) => {
                self.city(city, true)?;
                Some(Order::BuyProduction {
                    city: city.slot,
                    quote,
                })
            }
            (None, Command::Sell { city, quote }) => {
                self.city(city, true)?;
                Some(Order::SellImprovement {
                    city: city.slot,
                    quote,
                })
            }
            (None, Command::BeginFound { unit }) => {
                self.unit(unit)?;
                if let Some(why) = self
                    .game
                    .world
                    .found_city_problem(&self.game.rules, unit.slot)
                {
                    return Err(why);
                }
                new_decision = Some(unit);
                None
            }
            (None, Command::Rates { science, tax }) => Some(Order::SetRates { science, tax }),
            (None, Command::Revolution) => Some(Order::Revolution),
            (None, Command::EndTurn) => Some(Order::EndTurn),
            (None, _) => return Err("no matching decision"),
        };
        let saved_move = order
            .map(|o| self.try_saved_view_order(o))
            .transpose()?
            .flatten();
        let kept_saved_view = waited
            || saved_move.is_some()
            || (self.saved_move_state.is_some() && order == Some(Order::EndTurn));
        let result = if waited {
            Some(OrderResult::Waited)
        } else if saved_move.is_some() {
            saved_move
        } else {
            order
                .map(|o| self.game.submit_checked(self.human, o))
                .transpose()?
        };
        if !matches!(
            request.command,
            Command::CloseProduction { .. } | Command::Goal { .. }
        ) {
            self.decision = new_decision.map(|unit| {
                let id = self.allocate_decision();
                Decision::Founding { id, unit }
            });
            if let Some((other, stage)) = talks {
                self.decision = Some(self.talks_decision(other, stage));
            }
            if new_rates_review {
                self.open_rate_review();
            }
        }
        if let Some(goal) = new_goal {
            self.goal = goal;
            // A pending prompt keeps its candidates; only its default follows the goal.
            if let Some(Decision::Research {
                available, default, ..
            }) = &mut self.decision
            {
                *default = goal.and_then(|g| {
                    available
                        .iter()
                        .copied()
                        .find(|&a| crate::WorldState::on_goal_path(&self.game.rules, g, a))
                });
            }
        }
        if let Some(result) = &result {
            self.last_human = Some(result.clone());
        }
        if talks.is_some_and(|(_, stage)| stage == TalksStage::Accepted)
            || (!kept_saved_view
                && result.is_some()
                && !matches!(request.command, Command::CloseProduction { .. }))
        {
            self.saved_initial = None;
            self.saved_move_state = None;
        }
        if order == Some(Order::EndTurn) {
            // Boxes already shown during this turn are not repeated next turn.
            self.event_texts.clear();
            self.foreign.dispatches.clear();
            self.sights.list.clear();
            self.next_civ();
        }
        self.hear_emissaries();
        self.hear_scripts();
        self.remember();
        self.revision += 1;
        self.require_choices();
        let response = Response {
            revision: self.revision,
            phase: self.phase(),
            decision: self.decision.clone(),
            result,
        };
        self.journal.push(Operation::Input(request));
        self.receipts
            .insert(request.id, (request, response.clone()));
        Ok(response)
    }

    /// The commands that are not orders: retire while the game awaits the human, play on after
    /// an end that allows it, and the box "Continue moving unit?".
    fn submit_apart(&mut self, request: Request) -> Result<Response, &'static str> {
        if self.receipts.len() >= MOST_REQUESTS {
            return Err("session request limit reached");
        }
        // The opening events come before anybody's first turn, an earlier civ's included.
        if !matches!(
            request.command,
            Command::KeepPlaying
                | Command::OpeningEvents
                | Command::CloseTerrain
                | Command::CityNames { .. }
                | Command::Corrections { .. }
        ) && self.phase() != Phase::Human
        {
            return Err("not awaiting human input");
        }
        match request.command {
            Command::Retire => self.game.retire(self.human)?,
            Command::AskLongMoves => self.game.ask_long_moves(self.human)?,
            Command::OpeningEvents => {
                if !self.may_run_opening_events() {
                    return Err("this game has no opening events to run");
                }
                self.game.run_opening_events(self.human)?;
                self.hear_of_the_first_work();
                self.saved_initial = None;
                self.saved_move_state = None;
                // The events may have given an advance; the choice is put anew.
                if matches!(self.decision, Some(Decision::Research { .. })) {
                    self.decision = None;
                }
            }
            Command::LiveUnits => self.game.ask_live_units(self.human)?,
            Command::CloseTerrain => {
                if !self.may_close_terrain() {
                    return Err("this game has begun, or its rules close no terrain");
                }
                self.game.close_terrain(self.human);
            }
            Command::Corrections { which } => {
                if which == 0 || which & !self.may_correct() != 0 {
                    return Err("this game has begun, or its rules have no such correction");
                }
                self.game.correct(self.human, which)?;
                self.seat_players_anew()?;
                if self.hear_of_the_first_work() {
                    // The cities have been worked: what the file showed is over, and the question may be another one.
                    (self.saved_initial, self.saved_move_state) = (None, None);
                    if matches!(self.decision, Some(Decision::Research { .. })) {
                        self.decision = None;
                    }
                }
                if which & crate::movement::FLAT_EDGES != 0 {
                    self.forget_over_the_edge();
                }
                // The first question was put before; now there are more advances to choose from.
                let more = which & crate::research::MORE_ADVANCES != 0;
                if more && matches!(self.decision, Some(Decision::Research { .. })) {
                    self.decision = None;
                }
            }
            Command::CityNames { lists } => {
                if crate::city_names::mark(&self.game.rules) != Some(lists) {
                    return Err(crate::city_names::LISTS_CHANGED);
                }
                if self.may_name_cities().is_none() {
                    return Err("this game has begun, or has no tribes");
                }
                self.game.name_cities(self.human, lists)?;
            }
            Command::WakeBarbarians => {
                if self.staged_round.is_some() {
                    return Err("a staged round has no turn for the barbarians");
                }
                self.game.wake_barbarians(self.human)?;
            }
            Command::AnswerRansom { decision, pay } => {
                if !matches!(self.decision, Some(Decision::Ransom { id, .. }) if id == decision) {
                    return Err("no such ransom");
                }
                // The barbarians' visit goes on: the city may fall now.
                self.seeing(0, |s| s.watched(0, |game| game.answer_ransom(pay)))?;
                self.decision = None;
            }
            Command::AnswerEmissary { decision, yes } => self.answer_emissary(decision, yes)?,
            Command::Audience { civ } => {
                if self.phase() != Phase::Human || self.long_move_question().is_some() {
                    return Err("not awaiting human input");
                }
                self.begin_audience(civ)?;
            }
            Command::AnswerAudience { decision, choice } => {
                self.answer_audience(decision, choice)?;
            }
            Command::AnswerScript {
                decision,
                option,
                boxes,
            } => {
                if !matches!(self.decision, Some(Decision::Script { id, .. }) if id == decision) {
                    return Err("no such question");
                }
                self.game.answer_script(self.human, option, boxes)?;
                self.decision = None;
                self.scripts_have_acted();
            }
            Command::PickUnit { unit, chosen } => {
                if self.cursor != self.human || self.decision.is_some() {
                    return Err("another matter waits first");
                }
                if self.long_move_question().is_some() {
                    return Err("a unit's long move waits for an answer");
                }
                self.unit(unit)?;
                if !self.scripts_hear_units() {
                    return Err("no script of this game hears of units");
                }
                self.game.pick_unit(self.human, unit.slot, chosen)?;
                self.scripts_have_acted();
            }
            Command::PressKey { code, unit } => {
                if self.cursor != self.human || self.decision.is_some() {
                    return Err("another matter waits first");
                }
                if self.long_move_question().is_some() {
                    return Err("a unit's long move waits for an answer");
                }
                if let Some(unit) = unit {
                    self.unit(unit)?;
                }
                self.game
                    .press_key(self.human, code, unit.map(|unit| unit.slot))?;
                self.scripts_have_acted();
            }
            Command::LongMove { unit, go_on } => {
                if self.long_move_question() != Some(unit) {
                    return Err("no unit waits for that answer");
                }
                self.game.answer_long_move(self.human, go_on)?;
                self.saved_initial = None;
                self.saved_move_state = None;
            }
            _ => {
                self.game.play_on(self.human)?;
                self.resume_held_turn();
            }
        }
        self.hear_emissaries();
        self.hear_scripts();
        self.remember();
        self.revision += 1;
        self.require_choices();
        let response = Response {
            revision: self.revision,
            phase: self.phase(),
            decision: self.decision.clone(),
            result: None,
        };
        self.journal.push(Operation::Input(request));
        self.receipts
            .insert(request.id, (request, response.clone()));
        Ok(response)
    }

    /// Run what an end held back, wherever it fell: the barbarians' pass after a round close,
    /// and the human's turn start if the turn has arrived without it. An end inside the
    /// human's own turn held nothing back.
    fn resume_held_turn(&mut self) {
        if std::mem::take(&mut self.barbarian_pass_held) {
            self.run_staged_city_pass(0);
        }
        if self.cursor != self.human || self.game.world.turn_has_begun(self.human) {
            return;
        }
        if self
            .staged_round
            .as_ref()
            .is_some_and(|stage| stage.pending_city_pass)
        {
            self.run_staged_city_pass(self.human);
            self.staged_round.as_mut().unwrap().pending_city_pass = false;
        }
        self.begin_human_turn();
    }

    fn next_civ(&mut self) {
        self.cursor += 1;
        self.actions = 0;
        self.last_ai = None;
        if let Some(staged) = &mut self.staged_round {
            staged.pending_city_pass = true;
        }
    }

    /// Why this game cannot go on, nor be saved, if a script of its scenario never came to an end.
    pub fn gave_up(&self) -> Option<&'static str> {
        self.game.world.scripts.host()?.gave_up()
    }

    /// Each work item is one AI order, skipped civilization, or atomic round.
    /// Clamped to 256 items. Calling while the human is thinking is a no-op.
    /// The round itself is not yet an interruptible city-phase continuation.
    pub fn advance(&mut self, budget: usize) -> usize {
        self.game.world.scripts.asks_for(Whom::Game);
        let steps = self.play_on_for(budget);
        self.game.world.scripts.asks_for(Whom::Looks);
        steps
    }

    fn play_on_for(&mut self, budget: usize) -> usize {
        let mut steps = 0;
        while steps < budget.min(256)
            && self.phase() == Phase::Opponents
            && self.gave_up().is_none()
        {
            self.adopt_new_civ(self.cursor);
            if self.cursor == 8 {
                #[cfg(test)]
                tests::before_round_close(&mut self.game.world);
                if self.watch.is_some() {
                    // Nobody ends a turn here; the last round's boxes have had their time.
                    self.event_texts.clear();
                }
                self.close_round();
                self.cursor = 1;
                self.last_human = None;
                if self.game.barbarians_move() && self.game.world.game_over.is_none() {
                    // The original's round begins with civ 0 (`0x474574`).
                    self.cursor = 0;
                    self.game.begin_barbarians();
                }
                if let Some(staged) = &mut self.staged_round {
                    *staged = StagedRound {
                        pending_city_pass: true,
                        ..StagedRound::default()
                    };
                    if self.game.world.game_over.is_some() {
                        self.barbarian_pass_held = true;
                    } else if self.game.world.turn < 30_001 {
                        self.run_staged_city_pass(0);
                    }
                }
            } else if self.cursor == 0 {
                match self.watched_barbarian_visit() {
                    crate::barbarian_turn::Visit::Acted => {}
                    crate::barbarian_turn::Visit::Over => self.next_civ(),
                    crate::barbarian_turn::Visit::Asks => {
                        let ransom = self.game.ransom_question().unwrap();
                        let id = self.allocate_decision();
                        self.decision = Some(Decision::Ransom {
                            id,
                            city: Entity {
                                slot: ransom.city,
                                id: self.game.world.cities[ransom.city].city_id,
                            },
                            gold: ransom.gold,
                        });
                    }
                }
            } else if !self.game.world.living_civs().contains(&self.cursor)
                || self.game.is_passed_over(self.cursor)
            {
                self.next_civ();
            } else if self
                .staged_round
                .as_ref()
                .is_some_and(|stage| stage.pending_city_pass)
            {
                self.run_staged_city_pass(self.cursor);
                self.staged_round.as_mut().unwrap().pending_city_pass = false;
            } else if let Some(mut player) = self.game.players[self.cursor as usize].take() {
                let tribe = self.game.restarts(self.cursor);
                let cap = player.action_cap();
                // A turn start that loses the civ's last units leaves it no order to give.
                let mut order = Order::EndTurn;
                if self.watched_turn(self.cursor) {
                    self.game.tell_rules(self.cursor, &mut *player);
                    order = match player.blind(self.last_ai.as_ref()) {
                        Some(order) => order,
                        None => {
                            let last = self.last_ai.take();
                            let world = &self.game.world;
                            let rules = &self.game.rules;
                            let events = self.game.events.as_ref();
                            let mut seen =
                                world.observe_for(rules, self.cursor, last, &*player, events);
                            self.game.recall.tell(rules, world, tribe.into(), &mut seen);
                            player.act(&seen)
                        }
                    };
                    let result =
                        if let Some(result) = self.try_saved_opponent_order(self.cursor, order) {
                            result
                        } else {
                            if !self.keeps_city_view_for_opponent_order(self.cursor, order) {
                                self.finish_saved_movement();
                            }
                            self.watched_submit(order)
                        };
                    self.last_ai = Some(result);
                }
                // The turn may have destroyed its own tribe: the new one gets a new player.
                let same_tribe = self.game.restarts(self.cursor) == tribe;
                if same_tribe {
                    self.game.players[self.cursor as usize] = Some(player);
                }
                self.actions += usize::from(order != Order::UnitAi);
                if !same_tribe || order == Order::EndTurn || self.actions >= cap {
                    self.next_civ();
                }
            } else {
                self.next_civ();
            }
            self.game.check_endings();
            if self.cursor == self.human
                && self
                    .staged_round
                    .as_ref()
                    .is_some_and(|stage| stage.pending_city_pass)
                && self.phase() == Phase::Human
            {
                self.run_staged_city_pass(self.human);
                self.staged_round.as_mut().unwrap().pending_city_pass = false;
            }
            if self.cursor != self.human {
                self.hear_emissaries();
                self.hear_scripts();
            }
            self.remember();
            steps += 1;
            self.revision += 1;
            if self.cursor == self.human {
                self.begin_human_turn();
                // What is said as the turn begins is for this turn.
                self.collect_event_texts();
                // Nobody new has come unless the turn's start asks something else first.
                self.hear_emissaries();
                self.hear_scripts();
            }
            self.require_choices();
        }
        if steps > 0 && self.watch.is_none() {
            self.journal.push(Operation::Advance(steps));
        }
        steps
    }

    /// A civ born of a civil war (`WorldState::run_civil_war`) or restarted by a new tribe has
    /// no player: it takes the session's opponent policy, seeded as the others are, when its turn
    /// comes.
    fn adopt_new_civ(&mut self, civ: u8) {
        let c = usize::from(civ);
        if !(1..8).contains(&civ)
            || (civ == self.human && self.watch.is_none())
            || self.game.players[c].is_some()
            || (self.initial_living.contains(&civ) && self.game.restarts(civ) == 0)
            || !self.game.world.living_civs().contains(&civ)
        {
            return;
        }
        if self.watch.is_none() && self.game.world.cast.has(civ) {
            // The settings are another civ's.
            self.game.world.cast.forget(civ);
        }
        self.game.players[c] = self
            .policy_of(civ)
            .player_in(&self.game, self.seed, civ)
            .ok();
    }

    fn close_round(&mut self) {
        let staged = self.staged_round.is_some();
        let saved_viewer = (self.knowledge_recipe.checked_replay()
            && self.saved_move_state.is_some())
        .then_some(self.human);
        let mut kept_view = false;
        let mut observed_arrival = None;
        let watched = matches!(
            self.knowledge_recipe,
            ScenarioKnowledgeRecipe::SavedNavalArrivalV1
                | ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV1
        ) && self.game.world.turn == 47;
        let saved = watched.then(|| self.saved_move_state.clone()).flatten();
        let human = self.human;
        let variable_slots =
            self.knowledge_recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV1;
        self.record_turn_notices(true, |game| {
            if staged {
                let (summary, kept) =
                    game.close_staged_turn(saved_viewer, |before, world, arrivals| {
                        observed_arrival = saved.as_ref().and_then(|save| {
                            crate::scenario::opponent_stack::stage_naval_arrival(
                                save,
                                before,
                                world,
                                human,
                                arrivals,
                                variable_slots,
                            )
                        });
                        observed_arrival.is_some()
                    });
                kept_view = kept;
                summary
            } else {
                game.close_turn()
            }
        });
        if kept_view {
            if let Some(saved) = observed_arrival {
                self.saved_move_state = Some(Box::new(saved));
            }
            // The native annual update clears the spent and attempt
            // bytes of every live unit at the two witnessed boundaries.
            let turn = self.game.world.turn;
            if self.knowledge_recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV1
                && (turn == 50
                    || turn == 52
                        && self.initializer().is_some_and(|initializer| {
                            matches!(
                                initializer.knowledge_recipe,
                                ScenarioKnowledgeRecipe::SavedNavalAllocationV17
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV18
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV19
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV20
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV21
                            )
                        }))
            {
                if let Some(saved) = self.saved_move_state.as_mut() {
                    for unit in &mut saved.units {
                        let id = u32::from_le_bytes(unit.raw[30..34].try_into().unwrap());
                        if 0 < id && id < 0x8000_0000 {
                            unit.raw[10] = 0;
                            unit.raw[16] = 0;
                        }
                    }
                }
            }
            if self.turn51_eastward_replay() {
                if let Some(record) = self
                    .saved_move_state
                    .as_mut()
                    .and_then(|saved| {
                        crate::scenario::opponent_stack::turn51_eastward_record_mut(saved)
                    })
                    .filter(|record| record.moves_spent() == 6 && record.raw[16] == 0)
                {
                    record.raw[10] = 0;
                    record.raw[16] = 0;
                }
            }
            self.reset_saved_deferrals();
        } else {
            self.finish_saved_movement();
        }
    }

    /// The notices of the cities that were worked before the first orders, if they were just now.
    fn hear_of_the_first_work(&mut self) -> bool {
        let worked = self.game.world.scripts.round.has_worked();
        if worked {
            self.record_turn_notices(false, Game::scripted_city_turn);
        }
        worked
    }

    fn record_turn_notices(
        &mut self,
        replace: bool,
        step: impl FnOnce(&mut Game) -> crate::turn::TurnSummary,
    ) {
        let cities: Vec<bool> = self
            .game
            .world
            .cities
            .iter()
            .map(|c| c.city_id != 0 && c.owner & 15 == u16::from(self.human))
            .collect();
        let names: Vec<String> = (self.game.world.cities.iter())
            .map(|c| c.name.clone())
            .collect();
        let units: Vec<bool> = self
            .game
            .world
            .units
            .iter()
            .map(|u| u.id != 0 && u.owner == self.human)
            .collect();
        let summary = step(&mut self.game);
        let own = |k: &usize| cities.get(*k).copied().unwrap_or(false);
        if replace {
            self.notices.clear();
            self.lost_names.clear();
        }
        for &k in summary.destroyed_cities.iter().filter(|k| own(k)) {
            self.lost_names.insert(k, names[k].clone());
        }
        self.notices
            .extend(summary.grew.into_iter().filter(own).map(Notice::Grew));
        self.notices
            .extend(summary.famined.into_iter().filter(own).map(Notice::Starved));
        let told = summary.told.into_iter().filter(|(k, _)| own(k));
        self.notices.extend(told.map(|(k, t)| Notice::City(k, t)));
        self.notices.extend(
            summary
                .destroyed_cities
                .into_iter()
                .filter(own)
                .map(Notice::CityDestroyed),
        );
        self.notices.extend(
            summary
                .disbanded_units
                .into_iter()
                .filter(|k| units.get(*k).copied().unwrap_or(false))
                .map(Notice::UnitDisbanded),
        );
        self.notices.extend(
            summary
                .built
                .into_iter()
                .filter(|(k, _)| own(k))
                .map(|(k, b)| Notice::Production(k, b)),
        );
        self.notices.extend(
            summary
                .discoveries
                .into_iter()
                .filter(|(c, _)| *c == self.human)
                .map(|(_, a)| Notice::Discovery(a)),
        );
        // Then what the city phases polluted and the round close's warming (`crate::pollution`).
        // The original's option that silences `POLLUTION` (bit 0x100 of 0x607642) is not modelled.
        for (city, done) in summary.pollution.into_iter().filter(|(k, _)| own(k)) {
            if done.notice {
                self.notices.push(Notice::Pollution(city));
            }
            if done.meltdown.is_some_and(|m| m.notice) {
                self.notices.push(Notice::Meltdown(city));
            }
        }
        for step in summary.warming.into_iter().filter(|s| s.map == 0) {
            if step.feared {
                self.notices.push(Notice::WarmingFeared);
            }
            if step.warmed.is_some() {
                self.notices.push(Notice::Warmed);
            }
        }
        // GIVETECHNOLOGY gifts from the round's events (#327).
        self.notices
            .extend(summary.events.iter().filter_map(|(_, a)| match a {
                crate::effects::Applied::Advance { civ, advance } if *civ == self.human => {
                    Some(Notice::Discovery(*advance))
                }
                _ => None,
            }));
        if summary.revolutions.contains(&self.human) {
            self.notices.push(Notice::Revolution);
        }
    }
}

mod staged_round;
use staged_round::StagedRound;

mod watch;
pub use watch::{Sight, Standing, WatchStep};

mod finds;
mod panel;
pub use panel::{GroundLook, Stance};
mod draft;
mod foreign;
mod given;
pub use draft::{Attempt, Draft, Unknown};
mod standard;
pub use standard::{Advice, Part, Standard};
mod seen;
pub use finds::Find;
pub use foreign::{ForeignCity, ForeignCiv, ForeignReport, Intelligence};
pub use seen::Seen;
use seen::Sights;

#[cfg(test)]
mod advance_tests;
#[cfg(test)]
pub(crate) mod difficulty_tests;
mod dispatch;
#[cfg(test)]
mod seats_tests;
#[cfg(test)]
mod ship_tests;
#[cfg(test)]
mod troops_tests;
pub use crate::native_ai::parley::{About, AudienceChoice};
use dispatch::Foreign;
pub use dispatch::{Deed, Dispatch, PactNews, Side, Work};
pub use dispatch::{
    Withdrawal, A_QUESTION_IS_OPEN, NOBODY_HAS_MOVED, NO_SUCH_TALKS, TALKS_FORBIDDEN,
};

mod checkpoint;
pub use checkpoint::EXPERIMENTAL_CHANGED;

#[cfg(test)]
mod tests;
