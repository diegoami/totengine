//! Shared resumable human turn driver. No window or transport owns scheduling.
//!
//! Generated surface games and versioned experimental imports. Research choices are delivered after the
//! atomic round; later cities bank science while the completed target is empty.
//! Views and polling never execute orders or consume either game RNG.
use std::collections::BTreeMap;

use tot_kit::Rules;

use crate::ai::BuiltInAi;
use crate::newgame::NewGameConfig;
use crate::player::{CityName, Game, Observation, Order, OrderResult, ACTION_CAP};
use crate::production::Built;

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
    Skip {
        unit: Entity,
    },
    /// Defer a ready unit in the checked saved-view selection context.
    Wait {
        unit: Entity,
    },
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

/// Only the human's own round results are retained. No spectator event feed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    Grew(usize),
    Starved(usize),
    CityDestroyed(usize),
    UnitDisbanded(usize),
    Production(usize, Built),
    Discovery(usize),
    Revolution,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HumanView {
    pub revision: u64,
    pub phase: Phase,
    pub game_over: Option<crate::events::EventGameOver>,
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
    pub units: Vec<Entity>,
    pub cities: Vec<Entity>,
    /// Identities only for cities present in the filtered observation.
    pub known_cities: Vec<Entity>,
    pub production_choices: Vec<(Entity, Vec<i8>)>,
    /// (visible unit slot, current HP, maximum HP), filtered before transport.
    pub unit_health: Vec<(usize, u32, u32)>,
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

/// Owns the game and opponent policies. Adapters cannot bypass recording or
/// supply their own Player for the human. Retry receipts live for this session;
/// changed payloads with a reused request ID are rejected, never reexecuted.
pub struct HumanSession {
    view_cache: std::cell::RefCell<Option<(u64, HumanView)>>,
    known_tiles: Vec<Option<crate::player::TileView>>,
    known_cities: BTreeMap<usize, (u32, crate::player::CityView)>,
    origin: Origin,
    initializer: Option<ScenarioInitializer>,
    // Shared execution rules. A version-specific continuation reads the
    // checkpoint's original recipe from the initializer.
    knowledge_recipe: ScenarioKnowledgeRecipe,
    saved_initial: Option<SavedInitialView>,
    saved_move_state: Option<tot_kit::SaveFile>,
    staged_round: Option<StagedRound>,
    game: Game,
    human: u8,
    /// The opponents' policy (#261); recorded in checkpoints.
    policy: crate::campaign::AiPolicy,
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
    /// Event TEXT boxes for the human since its last turn ended (#326).
    event_texts: Vec<String>,
    event_serial: u64,
    /// Entries of the event engine's text log already examined.
    event_cursor: usize,
    journal: Vec<Operation>,
}

/// Where a session's initial state comes from; recorded in checkpoints.
#[derive(Debug, Clone)]
enum Origin {
    Generated(NewGameConfig),
    /// Experimental scenario entry (decision 0008, 2026-11-18).
    Scenario(ScenarioOrigin),
}

impl Origin {
    fn descriptor(&self) -> String {
        match self {
            Self::Generated(config) => config.descriptor(),
            Self::Scenario(s) => format!(
                "scenario {} {} {:016x} {}",
                crate::scenario::hex(s.path.as_bytes()),
                s.len,
                s.fingerprint,
                s.seed
            ),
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
}

impl ScenarioOrigin {
    /// Parses a checkpoint `setup` value written for a scenario session.
    pub fn parse(setup: &str) -> Option<Self> {
        let mut f = setup.strip_prefix("scenario ")?.split(' ');
        let path = String::from_utf8(crate::scenario::unhex(f.next()?)?).ok()?;
        let len = f.next()?.parse().ok()?;
        let fingerprint = u64::from_str_radix(f.next()?, 16).ok()?;
        let seed = f.next()?.parse().ok()?;
        f.next().is_none().then_some(Self {
            path,
            len,
            fingerprint,
            seed,
        })
    }
}

#[derive(Debug, Clone, Copy)]
enum Operation {
    Input(Request),
    Advance(usize),
}

impl HumanSession {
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
        if !(1..=config.civilizations).contains(&human) {
            return Err("human civilization is outside the generated setup".into());
        }
        let game = Game::generated_human(config, rules, human)?;
        let seed = u64::from(config.gameplay_seed);
        Self::with_game(
            game,
            Origin::Generated(config),
            human,
            policy,
            seed,
            1..=config.civilizations,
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
        )
    }

    fn scenario_with_knowledge(
        input: ScenarioInput<'_>,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        projection: Option<crate::saved_knowledge::SavedMapKnowledge>,
        recipe: ScenarioKnowledgeRecipe,
    ) -> Result<Self, String> {
        let ScenarioInput {
            path,
            snapshot: save,
            rules,
            events,
        } = input;
        if path.is_empty() || path.len() > 1024 {
            return Err("scenario path must be 1–1024 bytes".into());
        }
        let (game, resumed) = if projection.is_some() {
            Game::scenario_human_with_initial_sight(path, save, seed, rules, events, human, false)?
        } else {
            Game::scenario_human(path, save, seed, rules, events, human)?
        };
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
        });
        let initial = match projection {
            Some(p) => InitialKnowledge::Saved(p, recipe),
            None => InitialKnowledge::Engine { resumed },
        };
        Self::with_game(game, origin, human, policy, seed, 1..=7, initial)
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
        if input.snapshot.len() > 16 * 1024 * 1024 {
            return Err("scenario snapshot exceeds 16 MiB".into());
        }
        let saved = tot_kit::parse_sav(input.snapshot).map_err(|e| e.to_string())?;
        let recipe = if crate::scenario::saved_view_blocker(
            &saved,
            &input.rules,
            input.events.as_ref().map(|e| &e.file),
            human,
        )
        .is_none()
        {
            ScenarioKnowledgeRecipe::SavedInitialThenEngineV1
        } else {
            ScenarioKnowledgeRecipe::EngineSightV1
        };
        Self::scenario_initialized_recipe(input, human, policy, seed, dependencies, recipe)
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

    /// Extend the experimental replay through slot 6's witnessed turn-52 Wait
    /// and Skip after the four covered inputs.
    pub fn scenario_initialized_saved_naval_allocation_v22(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV22,
        )
    }

    /// Extend the experimental replay through the witnessed turn-52 civ-5
    /// attack after the human's all-Skip path.
    pub fn scenario_initialized_saved_naval_allocation_v23(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV23,
        )
    }

    /// Extend the experimental replay through the witnessed turn-52 civ-6
    /// founding after the human's all-Skip path.
    pub fn scenario_initialized_saved_naval_allocation_v24(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV24,
        )
    }

    /// Extend the experimental replay through the witnessed turn-52 civ-7
    /// field-stack arrival.
    pub fn scenario_initialized_saved_naval_allocation_v25(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV25,
        )
    }

    /// Extend the experimental replay through the annual movement refresh
    /// into turn 53 and the checked opening focus.
    pub fn scenario_initialized_saved_naval_allocation_v26(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV26,
        )
    }

    /// Extend the experimental replay through Wait and Skip on the
    /// two checked turn-53 field-stack units.
    pub fn scenario_initialized_saved_naval_allocation_v27(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV27,
        )
    }

    /// Extend the experimental replay through Wait and Skip on
    /// turn-53 slot 18 after the field-stack units.
    pub fn scenario_initialized_saved_naval_allocation_v28(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV28,
        )
    }

    /// Extend the experimental replay through Wait and Skip on
    /// turn-53 slot 9 after the first three units.
    pub fn scenario_initialized_saved_naval_allocation_v29(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV29,
        )
    }

    /// Extend the experimental replay through Wait and Skip on
    /// turn-53 slot 6 and its selector reset.
    pub fn scenario_initialized_saved_naval_allocation_v30(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV30,
        )
    }

    /// Extend the experimental replay through the turn-53 civ-7
    /// stack arrival.
    pub fn scenario_initialized_saved_naval_allocation_v31(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV31,
        )
    }

    /// Extend the experimental replay through the turn-53 civ-7
    /// westward movement exhaustion.
    pub fn scenario_initialized_saved_naval_allocation_v32(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV32,
        )
    }

    /// Extend the experimental replay through the turn-54 annual
    /// movement refresh.
    pub fn scenario_initialized_saved_naval_allocation_v33(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV33,
        )
    }

    /// Extend the experimental replay through civ 2’s turn-54 founding.
    pub fn scenario_initialized_saved_naval_allocation_v34(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV34,
        )
    }

    /// Extend the experimental replay through turn-54 focus and field stack input.
    pub fn scenario_initialized_saved_naval_allocation_v35(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV35,
        )
    }

    /// Extend the experimental replay through the remaining human turn-54 inputs.
    pub fn scenario_initialized_saved_naval_allocation_v36(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV36,
        )
    }

    /// Extend the experimental replay through civ 5’s turn-54 founding.
    pub fn scenario_initialized_saved_naval_allocation_v37(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV37,
        )
    }

    /// Extend the experimental replay through civ 7’s turn-54 westward stack arrival.
    pub fn scenario_initialized_saved_naval_allocation_v38(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV38,
        )
    }

    /// Extend the experimental replay through the turn-55 annual update and opening orders.
    pub fn scenario_initialized_saved_naval_allocation_v39(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV39,
        )
    }

    /// Extend the experimental replay through the remaining turn-55 orders and selector reset.
    pub fn scenario_initialized_saved_naval_allocation_v40(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV40,
        )
    }

    /// Extend the experimental replay through civ 7’s turn-55 southward stack arrival.
    pub fn scenario_initialized_saved_naval_allocation_v41(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV41,
        )
    }

    /// Extend the experimental replay through civ 7’s second turn-55 southward stack arrival.
    pub fn scenario_initialized_saved_naval_allocation_v42(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV42,
        )
    }

    /// Extend the experimental replay through the turn-56 visible naval arrival and annual refresh.
    pub fn scenario_initialized_saved_naval_allocation_v43(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV43,
        )
    }

    /// Extend the experimental replay through the turn-56 human opening and its first ready-unit chain.
    pub fn scenario_initialized_saved_naval_allocation_v44(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV44,
        )
    }

    /// Extend the experimental replay through civ 7’s turn-56 northward city entry.
    pub fn scenario_initialized_saved_naval_allocation_v45(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV45,
        )
    }

    /// Extend the experimental replay through civ 7’s turn-56 southward stack arrival.
    pub fn scenario_initialized_saved_naval_allocation_v46(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV46,
        )
    }

    /// Extend the experimental replay through civ 7’s turn-56 eastward stack transfer.
    pub fn scenario_initialized_saved_naval_allocation_v47(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV47,
        )
    }

    /// Extend the experimental replay through the turn-57 annual movement refresh.
    pub fn scenario_initialized_saved_naval_allocation_v48(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV48,
        )
    }

    /// Extend the experimental replay through the turn-57 human discovery and research choice.
    pub fn scenario_initialized_saved_naval_allocation_v49(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV49,
        )
    }

    /// Extend the experimental replay through the turn-57 opening after research.
    pub fn scenario_initialized_saved_naval_allocation_v50(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV50,
        )
    }

    /// Extend the experimental replay through the turn-57 western stack transfer.
    pub fn scenario_initialized_saved_naval_allocation_v51(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV51,
        )
    }

    /// Extend the experimental replay through the turn-57 founding.
    pub fn scenario_initialized_saved_naval_allocation_v52(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV52,
        )
    }

    /// Extend the experimental replay through the turn-57 stack reinforcement.
    pub fn scenario_initialized_saved_naval_allocation_v53(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV53,
        )
    }

    /// Extend the experimental replay through the turn-58 annual refresh.
    pub fn scenario_initialized_saved_naval_allocation_v54(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV54,
        )
    }

    /// Extend the experimental replay through the turn-58 civ-2 stack arrival.
    pub fn scenario_initialized_saved_naval_allocation_v55(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV55,
        )
    }

    /// Extend the experimental replay through the turn-58 human opening.
    pub fn scenario_initialized_saved_naval_allocation_v56(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV56,
        )
    }

    /// Extend the experimental replay through the turn-58 civ-5 city entry.
    pub fn scenario_initialized_saved_naval_allocation_v57(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV57,
        )
    }

    /// Extend the experimental replay through the turn-58 civ-7 stack arrival.
    pub fn scenario_initialized_saved_naval_allocation_v58(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV58,
        )
    }

    /// Extend the experimental replay through the turn-59 annual refresh.
    pub fn scenario_initialized_saved_naval_allocation_v59(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV59,
        )
    }

    /// Extend the experimental replay through the turn-59 civ-2 founding.
    pub fn scenario_initialized_saved_naval_allocation_v60(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV60,
        )
    }

    /// Extend the experimental replay through the turn-59 human opening.
    pub fn scenario_initialized_saved_naval_allocation_v61(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV61,
        )
    }

    /// Extend the experimental replay through the turn-59 civ-5 movement exhaustion.
    pub fn scenario_initialized_saved_naval_allocation_v62(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV62,
        )
    }

    /// Extend the experimental replay through the turn-59 civ-6 founding.
    pub fn scenario_initialized_saved_naval_allocation_v63(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV63,
        )
    }

    /// Extend the experimental replay through the turn-59 civ-7 stack arrival.
    pub fn scenario_initialized_saved_naval_allocation_v64(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV64,
        )
    }

    /// Extend the experimental replay through the turn-60 annual refresh.
    pub fn scenario_initialized_saved_naval_allocation_v65(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV65,
        )
    }

    /// Extend the experimental replay through the turn-60 civ-2 city entry.
    pub fn scenario_initialized_saved_naval_allocation_v66(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV66,
        )
    }

    /// Extend the experimental replay through the turn-60 human opening.
    pub fn scenario_initialized_saved_naval_allocation_v67(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV67,
        )
    }

    /// Extend the experimental replay through the turn-60 civ-5 movement pair.
    pub fn scenario_initialized_saved_naval_allocation_v68(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV68,
        )
    }

    /// Extend the experimental replay through the turn-60 civ-6 city entry.
    pub fn scenario_initialized_saved_naval_allocation_v69(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV69,
        )
    }

    /// Extend the experimental replay through the turn-60 civ-7 city entry.
    pub fn scenario_initialized_saved_naval_allocation_v70(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV70,
        )
    }

    /// Extend the experimental replay through the turn-60 civ-7 stack arrival.
    pub fn scenario_initialized_saved_naval_allocation_v71(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV71,
        )
    }

    /// Extend the experimental replay through the turn-61 annual refresh.
    pub fn scenario_initialized_saved_naval_allocation_v72(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV72,
        )
    }

    /// Extend the experimental replay through the turn-61 civ-2 city entry.
    pub fn scenario_initialized_saved_naval_allocation_v73(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV73,
        )
    }

    /// Extend the experimental replay through the turn-61 human opening.
    pub fn scenario_initialized_saved_naval_allocation_v74(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV74,
        )
    }

    /// Extend the experimental replay through the turn-61 civ-5 founding.
    pub fn scenario_initialized_saved_naval_allocation_v75(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV75,
        )
    }

    /// Extend the experimental replay through the turn-61 civ-5 eastward join.
    pub fn scenario_initialized_saved_naval_allocation_v76(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV76,
        )
    }

    /// Extend the experimental replay through the turn-61 civ-7 westward refusal.
    pub fn scenario_initialized_saved_naval_allocation_v77(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV77,
        )
    }

    /// Extend the experimental replay through the turn-61 civ-7 eastward transfer.
    pub fn scenario_initialized_saved_naval_allocation_v78(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV78,
        )
    }

    /// Extend the experimental replay through the turn-61 civ-7 eastward refusal.
    pub fn scenario_initialized_saved_naval_allocation_v79(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV79,
        )
    }

    /// Extend the experimental replay through the turn-62 annual refresh.
    pub fn scenario_initialized_saved_naval_allocation_v80(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV80,
        )
    }

    /// Extend the experimental replay through the turn-62 civ-2 southwestward arrival.
    pub fn scenario_initialized_saved_naval_allocation_v81(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV81,
        )
    }

    /// Extend the experimental replay through the turn-62 human opening.
    pub fn scenario_initialized_saved_naval_allocation_v82(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV82,
        )
    }

    /// Extend the experimental replay through the turn-62 civ-5 northeastward join.
    pub fn scenario_initialized_saved_naval_allocation_v83(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV83,
        )
    }

    /// Extend the experimental replay through the turn-62 civ-7 westward transfer.
    pub fn scenario_initialized_saved_naval_allocation_v84(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV84,
        )
    }

    /// Extend the experimental replay through the turn-62 civ-7 westward refusal.
    pub fn scenario_initialized_saved_naval_allocation_v85(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV85,
        )
    }

    /// Extend the experimental replay through the turn-62 civ-7 eastward transfer.
    pub fn scenario_initialized_saved_naval_allocation_v86(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV86,
        )
    }

    /// Extend the experimental replay through the turn-63 annual refresh.
    pub fn scenario_initialized_saved_naval_allocation_v87(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV87,
        )
    }

    /// Extend the experimental replay through the turn-63 civ-2 southward arrival.
    pub fn scenario_initialized_saved_naval_allocation_v88(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV88,
        )
    }

    /// Extend the experimental replay through the turn-63 human opening.
    pub fn scenario_initialized_saved_naval_allocation_v89(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV89,
        )
    }

    /// Extend the experimental replay through the turn-63 civ-5 northward join.
    pub fn scenario_initialized_saved_naval_allocation_v90(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV90,
        )
    }

    /// Extend the experimental replay through the turn-63 civ-6 northward city entry.
    pub fn scenario_initialized_saved_naval_allocation_v91(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV91,
        )
    }

    /// Extend the experimental replay through the turn-63 civ-6 founding.
    pub fn scenario_initialized_saved_naval_allocation_v92(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV92,
        )
    }

    /// Extend the experimental replay through the turn-64 annual naval landing.
    pub fn scenario_initialized_saved_naval_allocation_v93(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV93,
        )
    }

    /// Extend the experimental replay through the turn-64 human opening.
    pub fn scenario_initialized_saved_naval_allocation_v94(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV94,
        )
    }

    /// Extend the experimental replay through the turn-64 civ-5 northeastward exhaustion.
    pub fn scenario_initialized_saved_naval_allocation_v95(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV95,
        )
    }

    /// Extend the experimental replay through the turn-65 annual refresh.
    pub fn scenario_initialized_saved_naval_allocation_v96(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV96,
        )
    }

    /// Extend the experimental replay through the turn-65 human opening.
    pub fn scenario_initialized_saved_naval_allocation_v97(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV97,
        )
    }

    /// Extend the experimental replay through the turn-65 civ-5 northeastward join.
    pub fn scenario_initialized_saved_naval_allocation_v98(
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
            ScenarioKnowledgeRecipe::SavedNavalAllocationV98,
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
        let mut session =
            Self::scenario_with_knowledge(input, human, policy, seed, projection, base_recipe)?;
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
            session.saved_move_state = Some(saved.clone());
        }
        session.initializer = Some(ScenarioInitializer::capture(
            &session,
            &saved,
            dependencies,
            input_events,
            recipe,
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
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV22
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV23
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV24
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV25
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV26
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV27
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV28
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV29
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV30
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV31
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV32
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV33
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV34
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV35
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV36
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV37
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV38
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV39
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV40
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV41
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV42
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV43
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV44
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV45
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV46
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV47
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV48
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV49
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV50
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV51
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV52
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV53
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV54
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV55
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV56
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV57
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV58
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV59
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV60
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV61
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV62
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV63
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV64
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV65
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV66
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV67
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV68
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV69
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV70
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV71
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV72
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV73
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV74
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV75
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV76
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV77
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV78
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV79
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV80
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV81
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV82
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV83
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV84
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV85
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV86
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV87
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV88
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV89
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV90
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV91
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV92
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV93
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV94
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV95
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV96
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV97
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV98
                )
            })
    }

    fn with_game(
        mut game: Game,
        origin: Origin,
        human: u8,
        policy: crate::campaign::AiPolicy,
        seed: u64,
        opponents: std::ops::RangeInclusive<u8>,
        initial: InitialKnowledge,
    ) -> Result<Self, String> {
        let resumed = match &initial {
            InitialKnowledge::Engine { resumed } => *resumed,
            InitialKnowledge::Saved(..) => true,
        };
        let knowledge_recipe = match &initial {
            InitialKnowledge::Saved(_, recipe) => *recipe,
            _ => ScenarioKnowledgeRecipe::EngineSightV1,
        };
        for civ in opponents {
            if civ != human {
                game.players[civ as usize] = match policy {
                    crate::campaign::AiPolicy::AiV1 => {
                        Some(Box::new(crate::ai::AiV1::new(&game.rules, seed, civ)))
                    }
                    crate::campaign::AiPolicy::BuiltIn1 => {
                        Some(Box::new(BuiltInAi::new(&game.rules, seed, civ)?))
                    }
                };
            }
        }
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
        let mut session = Self {
            known_tiles,
            known_cities: BTreeMap::new(),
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
            game,
            human,
            policy,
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
            event_texts: Vec::new(),
            event_serial: 0,
            event_cursor: 0,
            journal: Vec::new(),
        };
        match initial {
            InitialKnowledge::Saved(projection, _) => session.install_saved_view(projection)?,
            InitialKnowledge::Engine { .. } => session.remember(),
        }
        if !resumed {
            // A resumed turn skips the turn-start step (0x474b62..0x474b78).
            session.begin_human_turn();
        }
        session.require_research();
        Ok(session)
    }

    /// The scenario this session started from, if it is a scenario session.
    pub fn scenario_origin(&self) -> Option<&ScenarioOrigin> {
        match &self.origin {
            Origin::Scenario(s) => Some(s),
            Origin::Generated(_) => None,
        }
    }

    pub fn phase(&self) -> Phase {
        if self.game.world.game_over.is_some() {
            Phase::GameOver
        } else if !self.game.world.living_civs().contains(&self.human) {
            Phase::Eliminated
        } else if self.game.world.turn >= 30_001 {
            Phase::TurnLimit
        } else if self.cursor == self.human {
            Phase::Human
        } else {
            Phase::Opponents
        }
    }

    pub fn view(&self) -> HumanView {
        if let Some((_, view)) = self
            .view_cache
            .borrow()
            .as_ref()
            .filter(|(revision, _)| *revision == self.revision)
        {
            return view.clone();
        }
        let view = self.build_view();
        *self.view_cache.borrow_mut() = Some((self.revision, view.clone()));
        view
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

    /// An own-civilization report built from this session's filtered view only.
    /// No journal entry, no randomness, no mutation.
    pub fn report(&self, family: ReportFamily) -> Report {
        reports::build(family, &self.view(), &self.game.rules)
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

    fn build_view(&self) -> HumanView {
        let mut observation =
            self.game
                .world
                .observe(&self.game.rules, self.human, self.last_human.clone());
        observation.seen = self.known_tiles.clone();
        if let Some(initial) = &self.saved_initial {
            observation.units = initial.units.clone();
        }
        observation.cities.retain(|c| c.owner == self.human);
        observation.cities.extend(
            self.known_cities
                .values()
                .filter(|(_, c)| c.owner != self.human)
                .map(|(_, c)| c.clone()),
        );
        observation.cities.sort_by_key(|c| c.index);
        HumanView {
            contacts: diplomacy::known_contacts(&self.game.world, self.human),
            goal: self.goal,
            goal_choices: self.game.world.goal_choices(&self.game.rules, self.human),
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
                .filter(|c| c.owner == self.human)
                .filter_map(|c| {
                    self.game
                        .world
                        .city_production_view(&self.game.rules, self.human, c.index)
                })
                .collect(),
            city_info: observation
                .cities
                .iter()
                .filter(|c| c.owner == self.human)
                .filter_map(|c| {
                    self.game
                        .world
                        .city_info(&self.game.rules, self.human, c.index)
                })
                .collect(),
            city_citizens: observation
                .cities
                .iter()
                .filter(|c| c.owner == self.human)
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
            revision: self.revision,
            phase: self.phase(),
            game_over: self.game.world.game_over,
            decision: self.decision.clone(),
            notices: self.notices.clone(),
            event_texts: self.event_texts.clone(),
            event_serial: self.event_serial,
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
            production_choices: observation
                .cities
                .iter()
                .filter(|c| c.owner == self.human)
                .map(|c| {
                    let items = (-67..=79)
                        .filter(|&item| {
                            self.game.world.can_set_production(
                                &self.game.rules,
                                self.human,
                                c.index,
                                item,
                            )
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

    /// Takes the event TEXT boxes fired since the last call that the human
    /// may see. Runs after every AI step, round and human input, so boxes
    /// fired by opponents wait for the human's turn in order.
    fn collect_event_texts(&mut self) {
        let Some(events) = &self.game.events else {
            return;
        };
        let civ = self.game.world.civ_name(self.human);
        let start = self.event_cursor.min(events.log.len());
        for t in &events.log[start..] {
            if t.shown_to(&civ) {
                self.event_texts.push(t.text.clone());
                self.event_serial += 1;
            }
        }
        self.event_cursor = events.log.len();
    }

    fn remember(&mut self) {
        if self.game.world.game_over.is_some() {
            self.decision = None;
        }
        self.collect_event_texts();
        if self.saved_initial.is_some() {
            return;
        }
        let w = &self.game.world;
        let bit = 1u8 << self.human;
        let mut visible = vec![false; w.map.terrain.len()];
        for i in w.visible_indices(self.human) {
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
        let needs_project = research.target.is_none()
            && self
                .staged_round
                .as_ref()
                .is_none_or(|state| research.progress != 0 || state.research_due);
        if (needs_project || research.free_advances > 0) && !available.is_empty() {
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
        if self.phase() != Phase::Human || self.decision.is_some() {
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
        if self.phase() != Phase::Human {
            return Err("not awaiting human input");
        }
        if self.receipts.len() >= 100_000 {
            return Err("session request limit reached");
        }
        let mut new_decision = None;
        let mut talks = None;
        let mut new_rates_review = false;
        let mut new_goal = None;
        let mut waited = false;
        let order = match (&self.decision, request.command) {
            (None, Command::BeginTalks { other }) => {
                self.check_peace_contact(other)?;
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
            (Some(_), _) => return Err("required decision does not match"),
            (None, Command::Move { unit, to }) => {
                self.unit(unit)?;
                Some(Order::Move {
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
            (None, Command::Occupy { unit, city }) => {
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
                Some(Order::OccupyCity {
                    unit: unit.slot,
                    city: city.slot,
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
            self.next_civ();
        }
        self.remember();
        self.revision += 1;
        self.require_research();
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

    fn next_civ(&mut self) {
        self.cursor += 1;
        self.actions = 0;
        self.last_ai = None;
        if let Some(staged) = &mut self.staged_round {
            staged.pending_city_pass = true;
        }
    }

    /// Each work item is one AI order, skipped civilization, or atomic round.
    /// Clamped to 256 items. Calling while the human is thinking is a no-op.
    /// The round itself is not yet an interruptible city-phase continuation.
    pub fn advance(&mut self, budget: usize) -> usize {
        let mut steps = 0;
        while steps < budget.min(256) && self.phase() == Phase::Opponents {
            if self.cursor == 8 {
                self.close_round();
                self.cursor = 1;
                self.last_human = None;
                if let Some(staged) = &mut self.staged_round {
                    *staged = StagedRound {
                        pending_city_pass: true,
                        ..StagedRound::default()
                    };
                    if self.game.world.game_over.is_none() && self.game.world.turn < 30_001 {
                        self.run_staged_city_pass(0);
                    }
                }
            } else if !self.game.world.living_civs().contains(&self.cursor) {
                self.next_civ();
            } else if self
                .staged_round
                .as_ref()
                .is_some_and(|stage| stage.pending_city_pass)
            {
                self.run_staged_city_pass(self.cursor);
                self.staged_round.as_mut().unwrap().pending_city_pass = false;
            } else if let Some(mut player) = self.game.players[self.cursor as usize].take() {
                let obs =
                    self.game
                        .world
                        .observe(&self.game.rules, self.cursor, self.last_ai.take());
                let order = player.act(&obs);
                let result = if let Some(result) = self.try_saved_opponent_order(self.cursor, order)
                {
                    result
                } else {
                    if !self.keeps_city_view_for_opponent_order(self.cursor, order) {
                        self.finish_saved_movement();
                    }
                    self.game.submit(self.cursor, order)
                };
                self.last_ai = Some(result);
                self.game.players[self.cursor as usize] = Some(player);
                self.actions += 1;
                if order == Order::EndTurn || self.actions >= ACTION_CAP {
                    self.next_civ();
                }
            } else {
                self.next_civ();
            }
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
            self.remember();
            steps += 1;
            self.revision += 1;
            if self.cursor == self.human {
                self.begin_human_turn();
            }
            self.require_research();
        }
        if steps > 0 {
            self.journal.push(Operation::Advance(steps));
        }
        steps
    }

    fn close_round(&mut self) {
        let staged = self.staged_round.is_some();
        let saved_viewer = (self.knowledge_recipe.checked_replay()
            && self.saved_move_state.is_some())
        .then_some(self.human);
        let mut kept_view = false;
        let mut observed_arrival = None;
        let mut arrival_view = None;
        let watches_turn56 = self.game.world.turn == 55
            && self.initializer().is_some_and(|initializer| {
                matches!(
                    initializer.knowledge_recipe,
                    ScenarioKnowledgeRecipe::SavedNavalAllocationV43
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV44
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV45
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV46
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV47
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV48
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV49
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV50
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV51
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV52
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV53
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV54
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV55
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV56
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV57
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV58
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV59
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV60
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV61
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV62
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV63
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV64
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV65
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV66
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV67
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV68
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV69
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV70
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV71
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV72
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV73
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV74
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV75
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV76
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV77
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV78
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV79
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV80
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV81
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV82
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV83
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV84
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV85
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV86
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV87
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV88
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV89
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV90
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV91
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV92
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV93
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV94
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV95
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV96
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV97
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV98
                )
            });
        let watched = matches!(
            self.knowledge_recipe,
            ScenarioKnowledgeRecipe::SavedNavalArrivalV1
                | ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV1
        ) && self.game.world.turn == 47;
        let watches_turn64 = self.game.world.turn == 63
            && self.initializer().is_some_and(|initializer| {
                matches!(
                    initializer.knowledge_recipe,
                    ScenarioKnowledgeRecipe::SavedNavalAllocationV93
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV94
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV95
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV96
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV97
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV98
                )
            });
        let saved = (watched || watches_turn56 || watches_turn64)
            .then(|| self.saved_move_state.clone())
            .flatten();
        let human = self.human;
        let variable_slots =
            self.knowledge_recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV1;
        self.record_turn_notices(true, |game| {
            if staged {
                let (summary, kept) =
                    game.close_staged_turn(saved_viewer, |before, world, arrivals| {
                        observed_arrival = saved.as_ref().and_then(|save| {
                            if watches_turn64 {
                                return crate::scenario::opponent_stack::stage_turn64_naval_arrival(
                                    save, before, world, human, arrivals,
                                );
                            }
                            if watches_turn56 {
                                let (observed, projection) =
                                    crate::scenario::opponent_stack::stage_turn56_naval_arrival(
                                        save, before, world, human, arrivals,
                                    )?;
                                let view =
                                    Self::prepare_saved_view(world, human, projection).ok()?;
                                let tile = world.map.stored_index(60, 6)?;
                                world.map.owner[tile] = 0;
                                crate::scenario::snapshot::apply_saved_observation(
                                    world, &observed,
                                );
                                arrival_view = Some(view);
                                return Some(observed);
                            }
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
                self.saved_move_state = Some(saved);
            }
            if let Some(view) = arrival_view {
                self.set_saved_view(view);
            }
            // The native annual update clears the spent and attempt
            // bytes of every live unit at the witnessed boundaries.
            let turn = self.game.world.turn;
            let refreshes_turn65 = turn == 65
                && self.initializer().is_some_and(|initializer| {
                    matches!(
                        initializer.knowledge_recipe,
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV96
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV97
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV98
                    )
                });
            let refreshes_turn64 = watches_turn64 && turn == 64;
            let refreshes_turn63 = turn == 63
                && self.initializer().is_some_and(|initializer| {
                    matches!(
                        initializer.knowledge_recipe,
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV87
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV88
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV89
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV90
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV91
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV92
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV93
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV94
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV95
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV96
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV97
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV98
                    )
                });
            let refreshes_turn62 = turn == 62
                && self.initializer().is_some_and(|initializer| {
                    matches!(
                        initializer.knowledge_recipe,
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV80
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV81
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV82
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV83
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV84
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV85
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV86
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV87
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV88
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV89
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV90
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV91
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV92
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV93
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV94
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV95
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV96
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV97
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV98
                    )
                });
            let refreshes_turn61 = turn == 61
                && self.initializer().is_some_and(|initializer| {
                    matches!(
                        initializer.knowledge_recipe,
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV72
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV73
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV74
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV75
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV76
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV77
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV78
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV79
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV80
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV81
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV82
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV83
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV84
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV85
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV86
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV87
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV88
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV89
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV90
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV91
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV92
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV93
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV94
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV95
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV96
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV97
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV98
                    )
                });
            let refreshes_turn60 = turn == 60
                && self.initializer().is_some_and(|initializer| {
                    matches!(
                        initializer.knowledge_recipe,
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV65
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV66
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV67
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV68
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV69
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV70
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV71
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV72
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV73
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV74
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV75
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV76
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV77
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV78
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV79
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV80
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV81
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV82
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV83
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV84
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV85
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV86
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV87
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV88
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV89
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV90
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV91
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV92
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV93
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV94
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV95
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV96
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV97
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV98
                    )
                });
            let refreshes_turn59 = turn == 59
                && self.initializer().is_some_and(|initializer| {
                    matches!(
                        initializer.knowledge_recipe,
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV59
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV60
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV61
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV62
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV63
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV64
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV65
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV66
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV67
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV68
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV69
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV70
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV71
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV72
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV73
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV74
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV75
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV76
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV77
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV78
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV79
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV80
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV81
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV82
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV83
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV84
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV85
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV86
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV87
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV88
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV89
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV90
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV91
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV92
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV93
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV94
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV95
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV96
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV97
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV98
                    )
                });
            let refreshes_turn58 = turn == 58
                && self.initializer().is_some_and(|initializer| {
                    matches!(
                        initializer.knowledge_recipe,
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV54
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV55
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV56
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV57
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV58
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV59
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV60
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV61
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV62
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV63
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV64
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV65
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV66
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV67
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV68
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV69
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV70
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV71
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV72
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV73
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV74
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV75
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV76
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV77
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV78
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV79
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV80
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV81
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV82
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV83
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV84
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV85
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV86
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV87
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV88
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV89
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV90
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV91
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV92
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV93
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV94
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV95
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV96
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV97
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV98
                    )
                });
            let refreshes_turn57 = turn == 57
                && self.initializer().is_some_and(|initializer| {
                    matches!(
                        initializer.knowledge_recipe,
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV48
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV49
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV50
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV51
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV52
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV53
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV54
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV55
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV56
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV57
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV58
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV59
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV60
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV61
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV62
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV63
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV64
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV65
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV66
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV67
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV68
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV69
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV70
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV71
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV72
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV73
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV74
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV75
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV76
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV77
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV78
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV79
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV80
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV81
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV82
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV83
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV84
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV85
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV86
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV87
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV88
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV89
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV90
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV91
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV92
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV93
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV94
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV95
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV96
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV97
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV98
                    )
                });
            let refreshes_turn55 = turn == 55
                && self.initializer().is_some_and(|initializer| {
                    matches!(
                        initializer.knowledge_recipe,
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV39
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV40
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV41
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV42
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV43
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV44
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV45
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV46
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV47
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV48
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV49
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV50
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV51
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV52
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV53
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV54
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV55
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV56
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV57
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV58
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV59
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV60
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV61
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV62
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV63
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV64
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV65
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV66
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV67
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV68
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV69
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV70
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV71
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV72
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV73
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV74
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV75
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV76
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV77
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV78
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV79
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV80
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV81
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV82
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV83
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV84
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV85
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV86
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV87
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV88
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV89
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV90
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV91
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV92
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV93
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV94
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV95
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV96
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV97
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV98
                    )
                });
            let refreshes_turn54 = turn == 54
                && self.initializer().is_some_and(|initializer| {
                    matches!(
                        initializer.knowledge_recipe,
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV33
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV34
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV35
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV36
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV37
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV38
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV39
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV40
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV41
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV42
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV43
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV44
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV45
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV46
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV47
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV48
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV49
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV50
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV51
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV52
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV53
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV54
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV55
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV56
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV57
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV58
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV59
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV60
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV61
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV62
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV63
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV64
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV65
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV66
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV67
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV68
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV69
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV70
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV71
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV72
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV73
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV74
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV75
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV76
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV77
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV78
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV79
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV80
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV81
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV82
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV83
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV84
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV85
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV86
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV87
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV88
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV89
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV90
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV91
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV92
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV93
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV94
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV95
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV96
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV97
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV98
                    )
                });
            let refreshes_turn53 = turn == 53
                && self.initializer().is_some_and(|initializer| {
                    matches!(
                        initializer.knowledge_recipe,
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV26
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV27
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV28
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV29
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV30
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV31
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV32
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV33
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV34
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV35
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV36
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV37
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV38
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV39
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV40
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV41
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV42
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV43
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV44
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV45
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV46
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV47
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV48
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV49
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV50
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV51
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV52
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV53
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV54
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV55
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV56
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV57
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV58
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV59
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV60
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV61
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV62
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV63
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV64
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV65
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV66
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV67
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV68
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV69
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV70
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV71
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV72
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV73
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV74
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV75
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV76
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV77
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV78
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV79
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV80
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV81
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV82
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV83
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV84
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV85
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV86
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV87
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV88
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV89
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV90
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV91
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV92
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV93
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV94
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV95
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV96
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV97
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV98
                    )
                });
            if self.knowledge_recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV1
                && (refreshes_turn65
                    || refreshes_turn64
                    || refreshes_turn63
                    || refreshes_turn62
                    || refreshes_turn61
                    || refreshes_turn60
                    || refreshes_turn59
                    || refreshes_turn58
                    || refreshes_turn57
                    || watches_turn56
                    || refreshes_turn55
                    || refreshes_turn54
                    || refreshes_turn53
                    || turn == 50
                    || turn == 52
                        && self.initializer().is_some_and(|initializer| {
                            matches!(
                                initializer.knowledge_recipe,
                                ScenarioKnowledgeRecipe::SavedNavalAllocationV17
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV18
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV19
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV20
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV21
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV22
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV23
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV24
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV25
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV26
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV27
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV28
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV29
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV30
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV31
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV32
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV33
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV34
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV35
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV36
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV37
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV38
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV39
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV40
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV41
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV42
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV43
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV44
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV45
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV46
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV47
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV48
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV49
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV50
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV51
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV52
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV53
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV54
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV55
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV56
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV57
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV58
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV59
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV60
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV61
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV62
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV63
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV64
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV65
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV66
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV67
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV68
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV69
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV70
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV71
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV72
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV73
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV74
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV75
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV76
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV77
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV78
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV79
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV80
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV81
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV82
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV83
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV84
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV85
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV86
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV87
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV88
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV89
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV90
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV91
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV92
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV93
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV94
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV95
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV96
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV97
                                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV98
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
                    .and_then(crate::scenario::opponent_stack::turn51_eastward_record_mut)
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
        }
        self.notices
            .extend(summary.grew.into_iter().filter(own).map(Notice::Grew));
        self.notices
            .extend(summary.famined.into_iter().filter(own).map(Notice::Starved));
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

mod checkpoint;

#[cfg(test)]
mod tests;
