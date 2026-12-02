//! Versioned initialization assertions for experimental scenario checkpoints.
//! A recorded profile is an engine initialization policy, not native admission.
use super::*;
use crate::rng::GameRng;

/// Owned parsed rules/events plus a borrowed immutable input snapshot. This
/// is passed by an adapter after capturing all dependencies in temporary values.
pub struct ScenarioInput<'a> {
    pub path: &'a str,
    pub snapshot: &'a [u8],
    pub rules: Rules,
    pub events: Option<crate::events::EventEngine>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScenarioStartMode {
    SavedRound,
    FreshTurn,
}

/// A reconstruction recipe, not a native-admission capability.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScenarioKnowledgeRecipe {
    EngineSightV1,
    SavedInitialThenEngineV1,
    SavedInitialStagedRoundV1,
    SavedMovementStagedRoundV1,
    SavedCityViewStagedRoundV1,
    SavedOpponentStackV1,
    SavedOpponentCombatV1,
    SavedHumanProductionV1,
    SavedOpponentContactV1,
    SavedOpponentCityCombatV1,
    SavedOpponentHutV1,
    SavedOpponentArmedStackV1,
    SavedOpponentArmedStackV2,
    SavedOpponentZoneV1,
    SavedOpponentFoundingV1,
    SavedOpponentWestwardV1,
    SavedNavalArrivalV1,
    SavedRemoteNavalStackV1,
    SavedNavalAllocationV1,
    SavedNavalAllocationV2,
    SavedNavalAllocationV3,
    SavedNavalAllocationV4,
    SavedNavalAllocationV5,
    SavedNavalAllocationV6,
    SavedNavalAllocationV7,
    SavedNavalAllocationV8,
    SavedNavalAllocationV9,
    SavedNavalAllocationV10,
    SavedNavalAllocationV11,
    SavedNavalAllocationV12,
    SavedNavalAllocationV13,
    SavedNavalAllocationV14,
    SavedNavalAllocationV15,
    SavedNavalAllocationV16,
    SavedNavalAllocationV17,
    SavedNavalAllocationV18,
    SavedNavalAllocationV19,
    SavedNavalAllocationV20,
    SavedNavalAllocationV21,
    SavedNavalAllocationV22,
    SavedNavalAllocationV23,
    SavedNavalAllocationV24,
    SavedNavalAllocationV25,
    SavedNavalAllocationV26,
    SavedNavalAllocationV27,
    SavedNavalAllocationV28,
    SavedNavalAllocationV29,
    SavedNavalAllocationV30,
    SavedNavalAllocationV31,
    SavedNavalAllocationV32,
    SavedNavalAllocationV33,
    SavedNavalAllocationV34,
    SavedNavalAllocationV35,
    SavedNavalAllocationV36,
    SavedNavalAllocationV37,
    SavedNavalAllocationV38,
    SavedNavalAllocationV39,
    SavedNavalAllocationV40,
    SavedNavalAllocationV41,
    SavedNavalAllocationV42,
    SavedNavalAllocationV43,
    SavedNavalAllocationV44,
    SavedNavalAllocationV45,
    SavedNavalAllocationV46,
    SavedNavalAllocationV47,
    SavedNavalAllocationV48,
    SavedNavalAllocationV49,
    SavedNavalAllocationV50,
    SavedNavalAllocationV51,
    SavedNavalAllocationV52,
    SavedNavalAllocationV53,
    SavedNavalAllocationV54,
    SavedNavalAllocationV55,
    SavedNavalAllocationV56,
    SavedNavalAllocationV57,
    SavedNavalAllocationV58,
    SavedNavalAllocationV59,
    SavedNavalAllocationV60,
    SavedNavalAllocationV61,
    SavedNavalAllocationV62,
    SavedNavalAllocationV63,
    SavedNavalAllocationV64,
    SavedNavalAllocationV65,
    SavedNavalAllocationV66,
    SavedNavalAllocationV67,
    SavedNavalAllocationV68,
    SavedNavalAllocationV69,
    SavedNavalAllocationV70,
    SavedNavalAllocationV71,
    SavedNavalAllocationV72,
    SavedNavalAllocationV73,
    SavedNavalAllocationV74,
    SavedNavalAllocationV75,
    SavedNavalAllocationV76,
    SavedNavalAllocationV77,
    SavedNavalAllocationV78,
    SavedNavalAllocationV79,
    SavedNavalAllocationV80,
    SavedNavalAllocationV81,
    SavedNavalAllocationV82,
    SavedNavalAllocationV83,
    SavedNavalAllocationV84,
    SavedNavalAllocationV85,
    SavedNavalAllocationV86,
    SavedNavalAllocationV87,
    SavedNavalAllocationV88,
    SavedNavalAllocationV89,
    SavedNavalAllocationV90,
    SavedNavalAllocationV91,
    SavedNavalAllocationV92,
    SavedNavalAllocationV93,
    SavedNavalAllocationV94,
    SavedNavalAllocationV95,
    SavedNavalAllocationV96,
    SavedNavalAllocationV97,
    SavedNavalAllocationV98,
}

impl ScenarioKnowledgeRecipe {
    /// The continuation revisions share an identical initialized world and
    /// all of the earlier staged behavior. Their checkpoint identities differ.
    pub(super) fn base_recipe(self) -> Self {
        match self {
            Self::SavedNavalAllocationV2
            | Self::SavedNavalAllocationV3
            | Self::SavedNavalAllocationV4
            | Self::SavedNavalAllocationV5
            | Self::SavedNavalAllocationV6
            | Self::SavedNavalAllocationV7
            | Self::SavedNavalAllocationV8
            | Self::SavedNavalAllocationV9
            | Self::SavedNavalAllocationV10
            | Self::SavedNavalAllocationV11
            | Self::SavedNavalAllocationV12
            | Self::SavedNavalAllocationV13
            | Self::SavedNavalAllocationV14
            | Self::SavedNavalAllocationV15
            | Self::SavedNavalAllocationV16
            | Self::SavedNavalAllocationV17
            | Self::SavedNavalAllocationV18
            | Self::SavedNavalAllocationV19
            | Self::SavedNavalAllocationV20
            | Self::SavedNavalAllocationV21
            | Self::SavedNavalAllocationV22
            | Self::SavedNavalAllocationV23
            | Self::SavedNavalAllocationV24
            | Self::SavedNavalAllocationV25
            | Self::SavedNavalAllocationV26
            | Self::SavedNavalAllocationV27
            | Self::SavedNavalAllocationV28
            | Self::SavedNavalAllocationV29
            | Self::SavedNavalAllocationV30
            | Self::SavedNavalAllocationV31
            | Self::SavedNavalAllocationV32
            | Self::SavedNavalAllocationV33
            | Self::SavedNavalAllocationV34
            | Self::SavedNavalAllocationV35
            | Self::SavedNavalAllocationV36
            | Self::SavedNavalAllocationV37
            | Self::SavedNavalAllocationV38
            | Self::SavedNavalAllocationV39
            | Self::SavedNavalAllocationV40
            | Self::SavedNavalAllocationV41
            | Self::SavedNavalAllocationV42
            | Self::SavedNavalAllocationV43
            | Self::SavedNavalAllocationV44
            | Self::SavedNavalAllocationV45
            | Self::SavedNavalAllocationV46
            | Self::SavedNavalAllocationV47
            | Self::SavedNavalAllocationV48
            | Self::SavedNavalAllocationV49
            | Self::SavedNavalAllocationV50
            | Self::SavedNavalAllocationV51
            | Self::SavedNavalAllocationV52
            | Self::SavedNavalAllocationV53
            | Self::SavedNavalAllocationV54
            | Self::SavedNavalAllocationV55
            | Self::SavedNavalAllocationV56
            | Self::SavedNavalAllocationV57
            | Self::SavedNavalAllocationV58
            | Self::SavedNavalAllocationV59
            | Self::SavedNavalAllocationV60
            | Self::SavedNavalAllocationV61
            | Self::SavedNavalAllocationV62
            | Self::SavedNavalAllocationV63
            | Self::SavedNavalAllocationV64
            | Self::SavedNavalAllocationV65
            | Self::SavedNavalAllocationV66
            | Self::SavedNavalAllocationV67
            | Self::SavedNavalAllocationV68
            | Self::SavedNavalAllocationV69
            | Self::SavedNavalAllocationV70
            | Self::SavedNavalAllocationV71
            | Self::SavedNavalAllocationV72
            | Self::SavedNavalAllocationV73
            | Self::SavedNavalAllocationV74
            | Self::SavedNavalAllocationV75
            | Self::SavedNavalAllocationV76
            | Self::SavedNavalAllocationV77
            | Self::SavedNavalAllocationV78
            | Self::SavedNavalAllocationV79
            | Self::SavedNavalAllocationV80
            | Self::SavedNavalAllocationV81
            | Self::SavedNavalAllocationV82
            | Self::SavedNavalAllocationV83
            | Self::SavedNavalAllocationV84
            | Self::SavedNavalAllocationV85
            | Self::SavedNavalAllocationV86
            | Self::SavedNavalAllocationV87
            | Self::SavedNavalAllocationV88
            | Self::SavedNavalAllocationV89
            | Self::SavedNavalAllocationV90
            | Self::SavedNavalAllocationV91
            | Self::SavedNavalAllocationV92
            | Self::SavedNavalAllocationV93
            | Self::SavedNavalAllocationV94
            | Self::SavedNavalAllocationV95
            | Self::SavedNavalAllocationV96
            | Self::SavedNavalAllocationV97
            | Self::SavedNavalAllocationV98 => Self::SavedNavalAllocationV1,
            recipe => recipe,
        }
    }

    pub(super) fn checked_replay(self) -> bool {
        matches!(
            self,
            Self::SavedOpponentCombatV1
                | Self::SavedHumanProductionV1
                | Self::SavedOpponentContactV1
                | Self::SavedOpponentCityCombatV1
                | Self::SavedOpponentHutV1
                | Self::SavedOpponentArmedStackV1
                | Self::SavedOpponentArmedStackV2
                | Self::SavedOpponentZoneV1
                | Self::SavedOpponentFoundingV1
                | Self::SavedOpponentWestwardV1
                | Self::SavedNavalArrivalV1
                | Self::SavedRemoteNavalStackV1
                | Self::SavedNavalAllocationV1
                | Self::SavedNavalAllocationV2
                | Self::SavedNavalAllocationV3
                | Self::SavedNavalAllocationV4
                | Self::SavedNavalAllocationV5
                | Self::SavedNavalAllocationV6
                | Self::SavedNavalAllocationV7
                | Self::SavedNavalAllocationV8
                | Self::SavedNavalAllocationV9
                | Self::SavedNavalAllocationV10
                | Self::SavedNavalAllocationV11
                | Self::SavedNavalAllocationV12
                | Self::SavedNavalAllocationV13
                | Self::SavedNavalAllocationV14
                | Self::SavedNavalAllocationV15
                | Self::SavedNavalAllocationV16
                | Self::SavedNavalAllocationV17
                | Self::SavedNavalAllocationV18
                | Self::SavedNavalAllocationV19
                | Self::SavedNavalAllocationV20
                | Self::SavedNavalAllocationV21
                | Self::SavedNavalAllocationV22
                | Self::SavedNavalAllocationV23
                | Self::SavedNavalAllocationV24
                | Self::SavedNavalAllocationV25
                | Self::SavedNavalAllocationV26
                | Self::SavedNavalAllocationV27
                | Self::SavedNavalAllocationV28
                | Self::SavedNavalAllocationV29
                | Self::SavedNavalAllocationV30
                | Self::SavedNavalAllocationV31
                | Self::SavedNavalAllocationV32
                | Self::SavedNavalAllocationV33
                | Self::SavedNavalAllocationV34
                | Self::SavedNavalAllocationV35
                | Self::SavedNavalAllocationV36
                | Self::SavedNavalAllocationV37
                | Self::SavedNavalAllocationV38
                | Self::SavedNavalAllocationV39
                | Self::SavedNavalAllocationV40
                | Self::SavedNavalAllocationV41
                | Self::SavedNavalAllocationV42
                | Self::SavedNavalAllocationV43
                | Self::SavedNavalAllocationV44
                | Self::SavedNavalAllocationV45
                | Self::SavedNavalAllocationV46
                | Self::SavedNavalAllocationV47
                | Self::SavedNavalAllocationV48
                | Self::SavedNavalAllocationV49
                | Self::SavedNavalAllocationV50
                | Self::SavedNavalAllocationV51
                | Self::SavedNavalAllocationV52
                | Self::SavedNavalAllocationV53
                | Self::SavedNavalAllocationV54
                | Self::SavedNavalAllocationV55
                | Self::SavedNavalAllocationV56
                | Self::SavedNavalAllocationV57
                | Self::SavedNavalAllocationV58
                | Self::SavedNavalAllocationV59
                | Self::SavedNavalAllocationV60
                | Self::SavedNavalAllocationV61
                | Self::SavedNavalAllocationV62
                | Self::SavedNavalAllocationV63
                | Self::SavedNavalAllocationV64
                | Self::SavedNavalAllocationV65
                | Self::SavedNavalAllocationV66
                | Self::SavedNavalAllocationV67
                | Self::SavedNavalAllocationV68
                | Self::SavedNavalAllocationV69
                | Self::SavedNavalAllocationV70
                | Self::SavedNavalAllocationV71
                | Self::SavedNavalAllocationV72
                | Self::SavedNavalAllocationV73
                | Self::SavedNavalAllocationV74
                | Self::SavedNavalAllocationV75
                | Self::SavedNavalAllocationV76
                | Self::SavedNavalAllocationV77
                | Self::SavedNavalAllocationV78
                | Self::SavedNavalAllocationV79
                | Self::SavedNavalAllocationV80
                | Self::SavedNavalAllocationV81
                | Self::SavedNavalAllocationV82
                | Self::SavedNavalAllocationV83
                | Self::SavedNavalAllocationV84
                | Self::SavedNavalAllocationV85
                | Self::SavedNavalAllocationV86
                | Self::SavedNavalAllocationV87
                | Self::SavedNavalAllocationV88
                | Self::SavedNavalAllocationV89
                | Self::SavedNavalAllocationV90
                | Self::SavedNavalAllocationV91
                | Self::SavedNavalAllocationV92
                | Self::SavedNavalAllocationV93
                | Self::SavedNavalAllocationV94
                | Self::SavedNavalAllocationV95
                | Self::SavedNavalAllocationV96
                | Self::SavedNavalAllocationV97
                | Self::SavedNavalAllocationV98
        )
    }
}

/// Captured before any human request or opponent work. All original bytes
/// remain in the private source snapshot/dependencies supplied by the adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenarioInitializer {
    pub source: ScenarioOrigin,
    pub mode: ScenarioStartMode,
    pub knowledge_recipe: ScenarioKnowledgeRecipe,
    pub saved_turn: i16,
    pub multiplayer: u8,
    pub player_civ: u8,
    pub active_civ: u8,
    pub human: u8,
    pub phase: Phase,
    pub cursor: u8,
    pub policy: crate::campaign::AiPolicy,
    pub initial_world: u64,
    pub initial_knowledge: u64,
    pub initial_choice: u64,
    pub input_events: u64,
    pub initial_events: u64,
    pub initial_rng: [u32; 2],
    pub initial_rng_draws: [u64; 2],
    /// Canonical adapter manifest, captured with the bytes it describes.
    pub dependencies: String,
}

impl ScenarioInitializer {
    /// Version 1 remains explicitly experimental while native knowledge and
    /// the faithful entry predicates are incomplete.
    pub const PROFILE: &'static str = "experimental-scenario-v1";
    pub const SAVED_VIEW_PROFILE: &'static str = "experimental-saved-view-v1";

    pub const STAGED_ROUND_PROFILE: &'static str = "experimental-staged-round-v1";

    pub const SAVED_MOVEMENT_PROFILE: &'static str = "experimental-saved-movement-v1";

    pub const SAVED_CITY_VIEW_PROFILE: &'static str = "experimental-saved-city-view-v1";

    pub const SAVED_OPPONENT_STACK_PROFILE: &'static str = "experimental-saved-opponent-stack-v1";

    pub const SAVED_OPPONENT_COMBAT_PROFILE: &'static str = "experimental-saved-opponent-combat-v1";

    pub const SAVED_HUMAN_PRODUCTION_PROFILE: &'static str =
        "experimental-saved-human-production-v1";

    pub const SAVED_OPPONENT_CONTACT_PROFILE: &'static str =
        "experimental-saved-opponent-contact-v1";

    pub const SAVED_OPPONENT_CITY_COMBAT_PROFILE: &'static str =
        "experimental-saved-opponent-city-combat-v1";

    pub const SAVED_OPPONENT_HUT_PROFILE: &'static str = "experimental-saved-opponent-hut-v1";

    pub const SAVED_OPPONENT_ARMED_STACK_PROFILE: &'static str =
        "experimental-saved-opponent-armed-stack-v1";

    pub const SAVED_OPPONENT_ARMED_STACK_V2_PROFILE: &'static str =
        "experimental-saved-opponent-armed-stack-v2";

    pub const SAVED_NAVAL_ALLOCATION_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v1";
    pub const SAVED_NAVAL_ALLOCATION_V2_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v2";
    pub const SAVED_NAVAL_ALLOCATION_V3_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v3";
    pub const SAVED_NAVAL_ALLOCATION_V4_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v4";
    pub const SAVED_NAVAL_ALLOCATION_V5_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v5";
    pub const SAVED_NAVAL_ALLOCATION_V6_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v6";
    pub const SAVED_NAVAL_ALLOCATION_V7_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v7";
    pub const SAVED_NAVAL_ALLOCATION_V8_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v8";
    pub const SAVED_NAVAL_ALLOCATION_V9_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v9";
    pub const SAVED_NAVAL_ALLOCATION_V10_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v10";
    pub const SAVED_NAVAL_ALLOCATION_V11_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v11";
    pub const SAVED_NAVAL_ALLOCATION_V12_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v12";
    pub const SAVED_NAVAL_ALLOCATION_V13_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v13";
    pub const SAVED_NAVAL_ALLOCATION_V14_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v14";
    pub const SAVED_NAVAL_ALLOCATION_V15_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v15";
    pub const SAVED_NAVAL_ALLOCATION_V16_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v16";
    pub const SAVED_NAVAL_ALLOCATION_V17_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v17";
    pub const SAVED_NAVAL_ALLOCATION_V18_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v18";
    pub const SAVED_NAVAL_ALLOCATION_V19_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v19";
    pub const SAVED_NAVAL_ALLOCATION_V20_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v20";
    pub const SAVED_NAVAL_ALLOCATION_V21_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v21";
    pub const SAVED_NAVAL_ALLOCATION_V22_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v22";
    pub const SAVED_NAVAL_ALLOCATION_V23_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v23";
    pub const SAVED_NAVAL_ALLOCATION_V24_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v24";
    pub const SAVED_NAVAL_ALLOCATION_V25_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v25";
    pub const SAVED_NAVAL_ALLOCATION_V26_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v26";
    pub const SAVED_NAVAL_ALLOCATION_V27_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v27";
    pub const SAVED_NAVAL_ALLOCATION_V28_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v28";
    pub const SAVED_NAVAL_ALLOCATION_V29_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v29";
    pub const SAVED_NAVAL_ALLOCATION_V30_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v30";
    pub const SAVED_NAVAL_ALLOCATION_V31_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v31";
    pub const SAVED_NAVAL_ALLOCATION_V32_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v32";
    pub const SAVED_NAVAL_ALLOCATION_V33_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v33";
    pub const SAVED_NAVAL_ALLOCATION_V34_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v34";
    pub const SAVED_NAVAL_ALLOCATION_V35_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v35";
    pub const SAVED_NAVAL_ALLOCATION_V36_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v36";
    pub const SAVED_NAVAL_ALLOCATION_V37_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v37";
    pub const SAVED_NAVAL_ALLOCATION_V38_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v38";
    pub const SAVED_NAVAL_ALLOCATION_V39_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v39";
    pub const SAVED_NAVAL_ALLOCATION_V40_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v40";
    pub const SAVED_NAVAL_ALLOCATION_V41_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v41";
    pub const SAVED_NAVAL_ALLOCATION_V42_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v42";
    pub const SAVED_NAVAL_ALLOCATION_V43_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v43";
    pub const SAVED_NAVAL_ALLOCATION_V44_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v44";
    pub const SAVED_NAVAL_ALLOCATION_V45_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v45";
    pub const SAVED_NAVAL_ALLOCATION_V46_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v46";
    pub const SAVED_NAVAL_ALLOCATION_V47_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v47";
    pub const SAVED_NAVAL_ALLOCATION_V48_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v48";
    pub const SAVED_NAVAL_ALLOCATION_V49_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v49";
    pub const SAVED_NAVAL_ALLOCATION_V50_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v50";
    pub const SAVED_NAVAL_ALLOCATION_V51_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v51";
    pub const SAVED_NAVAL_ALLOCATION_V52_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v52";
    pub const SAVED_NAVAL_ALLOCATION_V53_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v53";
    pub const SAVED_NAVAL_ALLOCATION_V54_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v54";
    pub const SAVED_NAVAL_ALLOCATION_V55_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v55";
    pub const SAVED_NAVAL_ALLOCATION_V56_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v56";
    pub const SAVED_NAVAL_ALLOCATION_V57_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v57";
    pub const SAVED_NAVAL_ALLOCATION_V58_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v58";
    pub const SAVED_NAVAL_ALLOCATION_V59_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v59";
    pub const SAVED_NAVAL_ALLOCATION_V60_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v60";
    pub const SAVED_NAVAL_ALLOCATION_V61_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v61";
    pub const SAVED_NAVAL_ALLOCATION_V62_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v62";
    pub const SAVED_NAVAL_ALLOCATION_V63_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v63";
    pub const SAVED_NAVAL_ALLOCATION_V64_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v64";
    pub const SAVED_NAVAL_ALLOCATION_V65_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v65";
    pub const SAVED_NAVAL_ALLOCATION_V66_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v66";
    pub const SAVED_NAVAL_ALLOCATION_V67_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v67";
    pub const SAVED_NAVAL_ALLOCATION_V68_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v68";
    pub const SAVED_NAVAL_ALLOCATION_V69_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v69";
    pub const SAVED_NAVAL_ALLOCATION_V70_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v70";
    pub const SAVED_NAVAL_ALLOCATION_V71_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v71";
    pub const SAVED_NAVAL_ALLOCATION_V72_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v72";
    pub const SAVED_NAVAL_ALLOCATION_V73_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v73";
    pub const SAVED_NAVAL_ALLOCATION_V74_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v74";
    pub const SAVED_NAVAL_ALLOCATION_V75_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v75";
    pub const SAVED_NAVAL_ALLOCATION_V76_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v76";
    pub const SAVED_NAVAL_ALLOCATION_V77_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v77";
    pub const SAVED_NAVAL_ALLOCATION_V78_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v78";
    pub const SAVED_NAVAL_ALLOCATION_V79_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v79";
    pub const SAVED_NAVAL_ALLOCATION_V80_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v80";
    pub const SAVED_NAVAL_ALLOCATION_V81_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v81";
    pub const SAVED_NAVAL_ALLOCATION_V82_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v82";
    pub const SAVED_NAVAL_ALLOCATION_V83_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v83";
    pub const SAVED_NAVAL_ALLOCATION_V84_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v84";
    pub const SAVED_NAVAL_ALLOCATION_V85_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v85";
    pub const SAVED_NAVAL_ALLOCATION_V86_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v86";
    pub const SAVED_NAVAL_ALLOCATION_V87_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v87";
    pub const SAVED_NAVAL_ALLOCATION_V88_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v88";
    pub const SAVED_NAVAL_ALLOCATION_V89_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v89";
    pub const SAVED_NAVAL_ALLOCATION_V90_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v90";
    pub const SAVED_NAVAL_ALLOCATION_V91_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v91";
    pub const SAVED_NAVAL_ALLOCATION_V92_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v92";
    pub const SAVED_NAVAL_ALLOCATION_V93_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v93";
    pub const SAVED_NAVAL_ALLOCATION_V94_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v94";
    pub const SAVED_NAVAL_ALLOCATION_V95_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v95";
    pub const SAVED_NAVAL_ALLOCATION_V96_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v96";
    pub const SAVED_NAVAL_ALLOCATION_V97_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v97";
    pub const SAVED_NAVAL_ALLOCATION_V98_PROFILE: &'static str =
        "experimental-saved-naval-allocation-v98";
    pub const SAVED_REMOTE_NAVAL_STACK_PROFILE: &'static str =
        "experimental-saved-remote-naval-stack-v1";
    pub const SAVED_NAVAL_ARRIVAL_PROFILE: &'static str = "experimental-saved-naval-arrival-v1";
    pub const SAVED_OPPONENT_WESTWARD_PROFILE: &'static str =
        "experimental-saved-opponent-westward-v1";
    pub const SAVED_OPPONENT_FOUNDING_PROFILE: &'static str =
        "experimental-saved-opponent-founding-v1";
    pub const SAVED_OPPONENT_ZONE_PROFILE: &'static str = "experimental-saved-opponent-zone-v1";

    pub fn schema(&self) -> u8 {
        match self.knowledge_recipe {
            ScenarioKnowledgeRecipe::EngineSightV1 => 1,
            ScenarioKnowledgeRecipe::SavedInitialThenEngineV1 => 2,
            ScenarioKnowledgeRecipe::SavedInitialStagedRoundV1 => 3,
            ScenarioKnowledgeRecipe::SavedMovementStagedRoundV1 => 4,
            ScenarioKnowledgeRecipe::SavedCityViewStagedRoundV1 => 5,
            ScenarioKnowledgeRecipe::SavedOpponentStackV1 => 6,
            ScenarioKnowledgeRecipe::SavedOpponentCombatV1 => 7,
            ScenarioKnowledgeRecipe::SavedHumanProductionV1 => 8,
            ScenarioKnowledgeRecipe::SavedOpponentContactV1 => 9,
            ScenarioKnowledgeRecipe::SavedOpponentCityCombatV1 => 10,
            ScenarioKnowledgeRecipe::SavedOpponentHutV1 => 11,
            ScenarioKnowledgeRecipe::SavedOpponentArmedStackV1 => 12,
            ScenarioKnowledgeRecipe::SavedOpponentArmedStackV2 => 13,
            ScenarioKnowledgeRecipe::SavedOpponentZoneV1 => 14,
            ScenarioKnowledgeRecipe::SavedOpponentFoundingV1 => 15,
            ScenarioKnowledgeRecipe::SavedOpponentWestwardV1 => 16,
            ScenarioKnowledgeRecipe::SavedNavalArrivalV1 => 17,
            ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1 => 18,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV1 => 19,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV2 => 20,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV3 => 21,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV4 => 22,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV5 => 23,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV6 => 24,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV7 => 25,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV8 => 26,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV9 => 27,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV10 => 28,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV11 => 29,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV12 => 30,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV13 => 31,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV14 => 32,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV15 => 33,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV16 => 34,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV17 => 35,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV18 => 36,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV19 => 37,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV20 => 38,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV21 => 39,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV22 => 40,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV23 => 41,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV24 => 42,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV25 => 43,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV26 => 44,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV27 => 45,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV28 => 46,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV29 => 47,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV30 => 48,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV31 => 50,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV32 => 52,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV33 => 53,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV34 => 54,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV35 => 55,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV36 => 56,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV37 => 57,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV38 => 58,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV39 => 59,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV40 => 60,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV41 => 61,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV42 => 62,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV43 => 63,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV44 => 64,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV45 => 65,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV46 => 66,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV47 => 67,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV48 => 68,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV49 => 69,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV50 => 70,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV51 => 71,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV52 => 72,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV53 => 73,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV54 => 74,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV55 => 75,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV56 => 76,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV57 => 77,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV58 => 78,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV59 => 79,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV60 => 80,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV61 => 81,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV62 => 82,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV63 => 83,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV64 => 84,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV65 => 85,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV66 => 86,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV67 => 87,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV68 => 88,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV69 => 89,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV70 => 90,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV71 => 91,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV72 => 92,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV73 => 93,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV74 => 94,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV75 => 95,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV76 => 96,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV77 => 97,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV78 => 98,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV79 => 99,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV80 => 100,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV81 => 101,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV82 => 102,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV83 => 103,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV84 => 104,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV85 => 105,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV86 => 106,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV87 => 107,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV88 => 108,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV89 => 109,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV90 => 110,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV91 => 111,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV92 => 112,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV93 => 113,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV94 => 114,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV95 => 115,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV96 => 116,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV97 => 117,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV98 => 118,
        }
    }
    pub fn profile(&self) -> &'static str {
        match self.knowledge_recipe {
            ScenarioKnowledgeRecipe::EngineSightV1 => Self::PROFILE,
            ScenarioKnowledgeRecipe::SavedInitialThenEngineV1 => Self::SAVED_VIEW_PROFILE,
            ScenarioKnowledgeRecipe::SavedInitialStagedRoundV1 => Self::STAGED_ROUND_PROFILE,
            ScenarioKnowledgeRecipe::SavedMovementStagedRoundV1 => Self::SAVED_MOVEMENT_PROFILE,
            ScenarioKnowledgeRecipe::SavedCityViewStagedRoundV1 => Self::SAVED_CITY_VIEW_PROFILE,
            ScenarioKnowledgeRecipe::SavedOpponentStackV1 => Self::SAVED_OPPONENT_STACK_PROFILE,
            ScenarioKnowledgeRecipe::SavedOpponentCombatV1 => Self::SAVED_OPPONENT_COMBAT_PROFILE,
            ScenarioKnowledgeRecipe::SavedHumanProductionV1 => Self::SAVED_HUMAN_PRODUCTION_PROFILE,
            ScenarioKnowledgeRecipe::SavedOpponentContactV1 => Self::SAVED_OPPONENT_CONTACT_PROFILE,
            ScenarioKnowledgeRecipe::SavedOpponentCityCombatV1 => {
                Self::SAVED_OPPONENT_CITY_COMBAT_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedOpponentHutV1 => Self::SAVED_OPPONENT_HUT_PROFILE,
            ScenarioKnowledgeRecipe::SavedOpponentArmedStackV1 => {
                Self::SAVED_OPPONENT_ARMED_STACK_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedOpponentArmedStackV2 => {
                Self::SAVED_OPPONENT_ARMED_STACK_V2_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedOpponentZoneV1 => Self::SAVED_OPPONENT_ZONE_PROFILE,
            ScenarioKnowledgeRecipe::SavedOpponentFoundingV1 => {
                Self::SAVED_OPPONENT_FOUNDING_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedOpponentWestwardV1 => {
                Self::SAVED_OPPONENT_WESTWARD_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalArrivalV1 => Self::SAVED_NAVAL_ARRIVAL_PROFILE,
            ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1 => {
                Self::SAVED_REMOTE_NAVAL_STACK_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV1 => Self::SAVED_NAVAL_ALLOCATION_PROFILE,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV2 => {
                Self::SAVED_NAVAL_ALLOCATION_V2_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV3 => {
                Self::SAVED_NAVAL_ALLOCATION_V3_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV4 => {
                Self::SAVED_NAVAL_ALLOCATION_V4_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV5 => {
                Self::SAVED_NAVAL_ALLOCATION_V5_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV6 => {
                Self::SAVED_NAVAL_ALLOCATION_V6_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV7 => {
                Self::SAVED_NAVAL_ALLOCATION_V7_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV8 => {
                Self::SAVED_NAVAL_ALLOCATION_V8_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV9 => {
                Self::SAVED_NAVAL_ALLOCATION_V9_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV10 => {
                Self::SAVED_NAVAL_ALLOCATION_V10_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV11 => {
                Self::SAVED_NAVAL_ALLOCATION_V11_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV12 => {
                Self::SAVED_NAVAL_ALLOCATION_V12_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV13 => {
                Self::SAVED_NAVAL_ALLOCATION_V13_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV14 => {
                Self::SAVED_NAVAL_ALLOCATION_V14_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV15 => {
                Self::SAVED_NAVAL_ALLOCATION_V15_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV16 => {
                Self::SAVED_NAVAL_ALLOCATION_V16_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV17 => {
                Self::SAVED_NAVAL_ALLOCATION_V17_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV18 => {
                Self::SAVED_NAVAL_ALLOCATION_V18_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV19 => {
                Self::SAVED_NAVAL_ALLOCATION_V19_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV20 => {
                Self::SAVED_NAVAL_ALLOCATION_V20_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV21 => {
                Self::SAVED_NAVAL_ALLOCATION_V21_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV22 => {
                Self::SAVED_NAVAL_ALLOCATION_V22_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV23 => {
                Self::SAVED_NAVAL_ALLOCATION_V23_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV24 => {
                Self::SAVED_NAVAL_ALLOCATION_V24_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV25 => {
                Self::SAVED_NAVAL_ALLOCATION_V25_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV26 => {
                Self::SAVED_NAVAL_ALLOCATION_V26_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV27 => {
                Self::SAVED_NAVAL_ALLOCATION_V27_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV28 => {
                Self::SAVED_NAVAL_ALLOCATION_V28_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV29 => {
                Self::SAVED_NAVAL_ALLOCATION_V29_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV30 => {
                Self::SAVED_NAVAL_ALLOCATION_V30_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV31 => {
                Self::SAVED_NAVAL_ALLOCATION_V31_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV32 => {
                Self::SAVED_NAVAL_ALLOCATION_V32_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV33 => {
                Self::SAVED_NAVAL_ALLOCATION_V33_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV34 => {
                Self::SAVED_NAVAL_ALLOCATION_V34_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV35 => {
                Self::SAVED_NAVAL_ALLOCATION_V35_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV36 => {
                Self::SAVED_NAVAL_ALLOCATION_V36_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV37 => {
                Self::SAVED_NAVAL_ALLOCATION_V37_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV38 => {
                Self::SAVED_NAVAL_ALLOCATION_V38_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV39 => {
                Self::SAVED_NAVAL_ALLOCATION_V39_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV40 => {
                Self::SAVED_NAVAL_ALLOCATION_V40_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV41 => {
                Self::SAVED_NAVAL_ALLOCATION_V41_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV42 => {
                Self::SAVED_NAVAL_ALLOCATION_V42_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV43 => {
                Self::SAVED_NAVAL_ALLOCATION_V43_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV44 => {
                Self::SAVED_NAVAL_ALLOCATION_V44_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV45 => {
                Self::SAVED_NAVAL_ALLOCATION_V45_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV46 => {
                Self::SAVED_NAVAL_ALLOCATION_V46_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV47 => {
                Self::SAVED_NAVAL_ALLOCATION_V47_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV48 => {
                Self::SAVED_NAVAL_ALLOCATION_V48_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV49 => {
                Self::SAVED_NAVAL_ALLOCATION_V49_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV50 => {
                Self::SAVED_NAVAL_ALLOCATION_V50_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV51 => {
                Self::SAVED_NAVAL_ALLOCATION_V51_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV52 => {
                Self::SAVED_NAVAL_ALLOCATION_V52_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV53 => {
                Self::SAVED_NAVAL_ALLOCATION_V53_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV54 => {
                Self::SAVED_NAVAL_ALLOCATION_V54_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV55 => {
                Self::SAVED_NAVAL_ALLOCATION_V55_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV56 => {
                Self::SAVED_NAVAL_ALLOCATION_V56_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV57 => {
                Self::SAVED_NAVAL_ALLOCATION_V57_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV58 => {
                Self::SAVED_NAVAL_ALLOCATION_V58_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV59 => {
                Self::SAVED_NAVAL_ALLOCATION_V59_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV60 => {
                Self::SAVED_NAVAL_ALLOCATION_V60_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV61 => {
                Self::SAVED_NAVAL_ALLOCATION_V61_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV62 => {
                Self::SAVED_NAVAL_ALLOCATION_V62_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV63 => {
                Self::SAVED_NAVAL_ALLOCATION_V63_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV64 => {
                Self::SAVED_NAVAL_ALLOCATION_V64_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV65 => {
                Self::SAVED_NAVAL_ALLOCATION_V65_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV66 => {
                Self::SAVED_NAVAL_ALLOCATION_V66_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV67 => {
                Self::SAVED_NAVAL_ALLOCATION_V67_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV68 => {
                Self::SAVED_NAVAL_ALLOCATION_V68_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV69 => {
                Self::SAVED_NAVAL_ALLOCATION_V69_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV70 => {
                Self::SAVED_NAVAL_ALLOCATION_V70_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV71 => {
                Self::SAVED_NAVAL_ALLOCATION_V71_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV72 => {
                Self::SAVED_NAVAL_ALLOCATION_V72_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV73 => {
                Self::SAVED_NAVAL_ALLOCATION_V73_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV74 => {
                Self::SAVED_NAVAL_ALLOCATION_V74_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV75 => {
                Self::SAVED_NAVAL_ALLOCATION_V75_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV76 => {
                Self::SAVED_NAVAL_ALLOCATION_V76_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV77 => {
                Self::SAVED_NAVAL_ALLOCATION_V77_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV78 => {
                Self::SAVED_NAVAL_ALLOCATION_V78_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV79 => {
                Self::SAVED_NAVAL_ALLOCATION_V79_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV80 => {
                Self::SAVED_NAVAL_ALLOCATION_V80_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV81 => {
                Self::SAVED_NAVAL_ALLOCATION_V81_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV82 => {
                Self::SAVED_NAVAL_ALLOCATION_V82_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV83 => {
                Self::SAVED_NAVAL_ALLOCATION_V83_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV84 => {
                Self::SAVED_NAVAL_ALLOCATION_V84_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV85 => {
                Self::SAVED_NAVAL_ALLOCATION_V85_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV86 => {
                Self::SAVED_NAVAL_ALLOCATION_V86_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV87 => {
                Self::SAVED_NAVAL_ALLOCATION_V87_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV88 => {
                Self::SAVED_NAVAL_ALLOCATION_V88_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV89 => {
                Self::SAVED_NAVAL_ALLOCATION_V89_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV90 => {
                Self::SAVED_NAVAL_ALLOCATION_V90_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV91 => {
                Self::SAVED_NAVAL_ALLOCATION_V91_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV92 => {
                Self::SAVED_NAVAL_ALLOCATION_V92_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV93 => {
                Self::SAVED_NAVAL_ALLOCATION_V93_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV94 => {
                Self::SAVED_NAVAL_ALLOCATION_V94_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV95 => {
                Self::SAVED_NAVAL_ALLOCATION_V95_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV96 => {
                Self::SAVED_NAVAL_ALLOCATION_V96_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV97 => {
                Self::SAVED_NAVAL_ALLOCATION_V97_PROFILE
            }
            ScenarioKnowledgeRecipe::SavedNavalAllocationV98 => {
                Self::SAVED_NAVAL_ALLOCATION_V98_PROFILE
            }
        }
    }

    pub(super) fn capture(
        session: &HumanSession,
        saved: &tot_kit::SaveFile,
        dependencies: &str,
        input_events: u64,
        recipe: ScenarioKnowledgeRecipe,
    ) -> Self {
        Self {
            source: session.scenario_origin().unwrap().clone(),
            mode: if crate::scenario::resume_blocker(saved, &session.game.rules, session.human)
                .is_none()
            {
                ScenarioStartMode::SavedRound
            } else {
                ScenarioStartMode::FreshTurn
            },
            knowledge_recipe: recipe,
            saved_turn: saved.turn,
            multiplayer: saved.multiplayer,
            player_civ: saved.player_civ,
            active_civ: saved.active_civ,
            human: session.human,
            phase: session.phase(),
            cursor: session.cursor,
            policy: session.policy,
            initial_world: session.game.world.checksum(),
            initial_knowledge: session.knowledge_fingerprint(),
            initial_choice: crate::player::fnv64(format!("{:?}", session.decision).as_bytes()),
            input_events,
            initial_events: session
                .game
                .events
                .as_ref()
                .map_or(0, crate::events::EventEngine::initializer_fingerprint),
            initial_rng: [
                session.game.world.rng.state(),
                session.game.world.combat_rng.state(),
            ],
            initial_rng_draws: [
                session.game.world.rng.draws(),
                session.game.world.combat_rng.draws(),
            ],
            dependencies: dependencies.into(),
        }
    }

    /// Canonical versioned assertions, checked before the operation journal.
    /// Dependencies are hex encoded metadata, not embedded resource bytes.
    pub fn descriptor(&self) -> String {
        let (mode, movement, legacy_knowledge) = match self.mode {
            ScenarioStartMode::SavedRound => (
                "saved-round",
                "saved-thirds-clamp-v1",
                "saved-exploration-engine-sight-v1",
            ),
            ScenarioStartMode::FreshTurn => ("fresh-turn", "fresh-engine-v1", "engine-sight-v1"),
        };
        let (schema, profile, knowledge) = match self.knowledge_recipe {
            ScenarioKnowledgeRecipe::EngineSightV1 => (1, Self::PROFILE, legacy_knowledge),
            ScenarioKnowledgeRecipe::SavedInitialThenEngineV1 => {
                (2, Self::SAVED_VIEW_PROFILE, "saved-initial-then-engine-v1")
            }
            ScenarioKnowledgeRecipe::SavedInitialStagedRoundV1 => (
                3,
                Self::STAGED_ROUND_PROFILE,
                "saved-initial-then-engine-v1",
            ),
            ScenarioKnowledgeRecipe::SavedMovementStagedRoundV1 => (
                4,
                Self::SAVED_MOVEMENT_PROFILE,
                "saved-land-movement-then-engine-v1",
            ),
            ScenarioKnowledgeRecipe::SavedCityViewStagedRoundV1 => (
                5,
                Self::SAVED_CITY_VIEW_PROFILE,
                "saved-land-and-city-view-then-engine-v1",
            ),
            ScenarioKnowledgeRecipe::SavedOpponentStackV1 => (
                6,
                Self::SAVED_OPPONENT_STACK_PROFILE,
                "saved-opponent-stack-then-engine-v1",
            ),
            ScenarioKnowledgeRecipe::SavedOpponentCombatV1 => (
                7,
                Self::SAVED_OPPONENT_COMBAT_PROFILE,
                "saved-opponent-combat-then-engine-v1",
            ),
            ScenarioKnowledgeRecipe::SavedHumanProductionV1 => (
                8,
                Self::SAVED_HUMAN_PRODUCTION_PROFILE,
                "saved-human-production-then-engine-v1",
            ),
            ScenarioKnowledgeRecipe::SavedOpponentContactV1 => (
                9,
                Self::SAVED_OPPONENT_CONTACT_PROFILE,
                "saved-opponent-contact-then-engine-v1",
            ),
            ScenarioKnowledgeRecipe::SavedOpponentCityCombatV1 => (
                10,
                Self::SAVED_OPPONENT_CITY_COMBAT_PROFILE,
                "saved-opponent-city-combat-then-engine-v1",
            ),
            ScenarioKnowledgeRecipe::SavedOpponentHutV1 => (
                11,
                Self::SAVED_OPPONENT_HUT_PROFILE,
                "saved-opponent-hut-then-engine-v1",
            ),
            ScenarioKnowledgeRecipe::SavedOpponentArmedStackV1 => (
                12,
                Self::SAVED_OPPONENT_ARMED_STACK_PROFILE,
                "saved-opponent-armed-stack-then-engine-v1",
            ),
            ScenarioKnowledgeRecipe::SavedOpponentArmedStackV2 => (
                13,
                Self::SAVED_OPPONENT_ARMED_STACK_V2_PROFILE,
                "saved-opponent-armed-stack-then-engine-v2",
            ),
            ScenarioKnowledgeRecipe::SavedOpponentZoneV1 => (
                14,
                Self::SAVED_OPPONENT_ZONE_PROFILE,
                "saved-opponent-zone-then-engine-v1",
            ),
            ScenarioKnowledgeRecipe::SavedOpponentFoundingV1 => (
                15,
                Self::SAVED_OPPONENT_FOUNDING_PROFILE,
                "saved-opponent-founding-then-engine-v1",
            ),
            ScenarioKnowledgeRecipe::SavedOpponentWestwardV1 => (
                16,
                Self::SAVED_OPPONENT_WESTWARD_PROFILE,
                "saved-opponent-westward-then-engine-v1",
            ),
            ScenarioKnowledgeRecipe::SavedNavalArrivalV1 => (
                17,
                Self::SAVED_NAVAL_ARRIVAL_PROFILE,
                "saved-naval-arrival-then-engine-v1",
            ),
            ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1 => (
                18,
                Self::SAVED_REMOTE_NAVAL_STACK_PROFILE,
                "saved-remote-naval-stack-then-engine-v1",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV1 => (
                19,
                Self::SAVED_NAVAL_ALLOCATION_PROFILE,
                "saved-naval-allocation-then-engine-v1",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV2 => (
                20,
                Self::SAVED_NAVAL_ALLOCATION_V2_PROFILE,
                "saved-naval-allocation-then-engine-v2",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV3 => (
                21,
                Self::SAVED_NAVAL_ALLOCATION_V3_PROFILE,
                "saved-naval-allocation-then-engine-v3",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV4 => (
                22,
                Self::SAVED_NAVAL_ALLOCATION_V4_PROFILE,
                "saved-naval-allocation-then-engine-v4",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV5 => (
                23,
                Self::SAVED_NAVAL_ALLOCATION_V5_PROFILE,
                "saved-naval-allocation-then-engine-v5",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV6 => (
                24,
                Self::SAVED_NAVAL_ALLOCATION_V6_PROFILE,
                "saved-naval-allocation-then-engine-v6",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV7 => (
                25,
                Self::SAVED_NAVAL_ALLOCATION_V7_PROFILE,
                "saved-naval-allocation-then-engine-v7",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV8 => (
                26,
                Self::SAVED_NAVAL_ALLOCATION_V8_PROFILE,
                "saved-naval-allocation-then-engine-v8",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV9 => (
                27,
                Self::SAVED_NAVAL_ALLOCATION_V9_PROFILE,
                "saved-naval-allocation-then-engine-v9",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV10 => (
                28,
                Self::SAVED_NAVAL_ALLOCATION_V10_PROFILE,
                "saved-naval-allocation-then-engine-v10",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV11 => (
                29,
                Self::SAVED_NAVAL_ALLOCATION_V11_PROFILE,
                "saved-naval-allocation-then-engine-v11",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV12 => (
                30,
                Self::SAVED_NAVAL_ALLOCATION_V12_PROFILE,
                "saved-naval-allocation-then-engine-v12",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV13 => (
                31,
                Self::SAVED_NAVAL_ALLOCATION_V13_PROFILE,
                "saved-naval-allocation-then-engine-v13",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV14 => (
                32,
                Self::SAVED_NAVAL_ALLOCATION_V14_PROFILE,
                "saved-naval-allocation-then-engine-v14",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV15 => (
                33,
                Self::SAVED_NAVAL_ALLOCATION_V15_PROFILE,
                "saved-naval-allocation-then-engine-v15",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV16 => (
                34,
                Self::SAVED_NAVAL_ALLOCATION_V16_PROFILE,
                "saved-naval-allocation-then-engine-v16",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV17 => (
                35,
                Self::SAVED_NAVAL_ALLOCATION_V17_PROFILE,
                "saved-naval-allocation-then-engine-v17",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV18 => (
                36,
                Self::SAVED_NAVAL_ALLOCATION_V18_PROFILE,
                "saved-naval-allocation-then-engine-v18",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV19 => (
                37,
                Self::SAVED_NAVAL_ALLOCATION_V19_PROFILE,
                "saved-naval-allocation-then-engine-v19",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV20 => (
                38,
                Self::SAVED_NAVAL_ALLOCATION_V20_PROFILE,
                "saved-naval-allocation-then-engine-v20",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV21 => (
                39,
                Self::SAVED_NAVAL_ALLOCATION_V21_PROFILE,
                "saved-naval-allocation-then-engine-v21",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV22 => (
                40,
                Self::SAVED_NAVAL_ALLOCATION_V22_PROFILE,
                "saved-naval-allocation-then-engine-v22",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV23 => (
                41,
                Self::SAVED_NAVAL_ALLOCATION_V23_PROFILE,
                "saved-naval-allocation-then-engine-v23",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV24 => (
                42,
                Self::SAVED_NAVAL_ALLOCATION_V24_PROFILE,
                "saved-naval-allocation-then-engine-v24",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV25 => (
                43,
                Self::SAVED_NAVAL_ALLOCATION_V25_PROFILE,
                "saved-naval-allocation-then-engine-v25",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV26 => (
                44,
                Self::SAVED_NAVAL_ALLOCATION_V26_PROFILE,
                "saved-naval-allocation-then-engine-v26",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV27 => (
                45,
                Self::SAVED_NAVAL_ALLOCATION_V27_PROFILE,
                "saved-naval-allocation-then-engine-v27",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV28 => (
                46,
                Self::SAVED_NAVAL_ALLOCATION_V28_PROFILE,
                "saved-naval-allocation-then-engine-v28",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV29 => (
                47,
                Self::SAVED_NAVAL_ALLOCATION_V29_PROFILE,
                "saved-naval-allocation-then-engine-v29",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV30 => (
                48,
                Self::SAVED_NAVAL_ALLOCATION_V30_PROFILE,
                "saved-naval-allocation-then-engine-v30",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV31 => (
                50,
                Self::SAVED_NAVAL_ALLOCATION_V31_PROFILE,
                "saved-naval-allocation-then-engine-v31",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV32 => (
                52,
                Self::SAVED_NAVAL_ALLOCATION_V32_PROFILE,
                "saved-naval-allocation-then-engine-v32",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV33 => (
                53,
                Self::SAVED_NAVAL_ALLOCATION_V33_PROFILE,
                "saved-naval-allocation-then-engine-v33",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV34 => (
                54,
                Self::SAVED_NAVAL_ALLOCATION_V34_PROFILE,
                "saved-naval-allocation-then-engine-v34",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV35 => (
                55,
                Self::SAVED_NAVAL_ALLOCATION_V35_PROFILE,
                "saved-naval-allocation-then-engine-v35",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV36 => (
                56,
                Self::SAVED_NAVAL_ALLOCATION_V36_PROFILE,
                "saved-naval-allocation-then-engine-v36",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV37 => (
                57,
                Self::SAVED_NAVAL_ALLOCATION_V37_PROFILE,
                "saved-naval-allocation-then-engine-v37",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV38 => (
                58,
                Self::SAVED_NAVAL_ALLOCATION_V38_PROFILE,
                "saved-naval-allocation-then-engine-v38",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV39 => (
                59,
                Self::SAVED_NAVAL_ALLOCATION_V39_PROFILE,
                "saved-naval-allocation-then-engine-v39",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV40 => (
                60,
                Self::SAVED_NAVAL_ALLOCATION_V40_PROFILE,
                "saved-naval-allocation-then-engine-v40",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV41 => (
                61,
                Self::SAVED_NAVAL_ALLOCATION_V41_PROFILE,
                "saved-naval-allocation-then-engine-v41",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV42 => (
                62,
                Self::SAVED_NAVAL_ALLOCATION_V42_PROFILE,
                "saved-naval-allocation-then-engine-v42",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV43 => (
                63,
                Self::SAVED_NAVAL_ALLOCATION_V43_PROFILE,
                "saved-naval-allocation-then-engine-v43",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV44 => (
                64,
                Self::SAVED_NAVAL_ALLOCATION_V44_PROFILE,
                "saved-naval-allocation-then-engine-v44",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV45 => (
                65,
                Self::SAVED_NAVAL_ALLOCATION_V45_PROFILE,
                "saved-naval-allocation-then-engine-v45",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV46 => (
                66,
                Self::SAVED_NAVAL_ALLOCATION_V46_PROFILE,
                "saved-naval-allocation-then-engine-v46",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV47 => (
                67,
                Self::SAVED_NAVAL_ALLOCATION_V47_PROFILE,
                "saved-naval-allocation-then-engine-v47",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV48 => (
                68,
                Self::SAVED_NAVAL_ALLOCATION_V48_PROFILE,
                "saved-naval-allocation-then-engine-v48",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV49 => (
                69,
                Self::SAVED_NAVAL_ALLOCATION_V49_PROFILE,
                "saved-naval-allocation-then-engine-v49",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV50 => (
                70,
                Self::SAVED_NAVAL_ALLOCATION_V50_PROFILE,
                "saved-naval-allocation-then-engine-v50",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV51 => (
                71,
                Self::SAVED_NAVAL_ALLOCATION_V51_PROFILE,
                "saved-naval-allocation-then-engine-v51",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV52 => (
                72,
                Self::SAVED_NAVAL_ALLOCATION_V52_PROFILE,
                "saved-naval-allocation-then-engine-v52",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV53 => (
                73,
                Self::SAVED_NAVAL_ALLOCATION_V53_PROFILE,
                "saved-naval-allocation-then-engine-v53",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV54 => (
                74,
                Self::SAVED_NAVAL_ALLOCATION_V54_PROFILE,
                "saved-naval-allocation-then-engine-v54",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV55 => (
                75,
                Self::SAVED_NAVAL_ALLOCATION_V55_PROFILE,
                "saved-naval-allocation-then-engine-v55",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV56 => (
                76,
                Self::SAVED_NAVAL_ALLOCATION_V56_PROFILE,
                "saved-naval-allocation-then-engine-v56",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV57 => (
                77,
                Self::SAVED_NAVAL_ALLOCATION_V57_PROFILE,
                "saved-naval-allocation-then-engine-v57",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV58 => (
                78,
                Self::SAVED_NAVAL_ALLOCATION_V58_PROFILE,
                "saved-naval-allocation-then-engine-v58",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV59 => (
                79,
                Self::SAVED_NAVAL_ALLOCATION_V59_PROFILE,
                "saved-naval-allocation-then-engine-v59",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV60 => (
                80,
                Self::SAVED_NAVAL_ALLOCATION_V60_PROFILE,
                "saved-naval-allocation-then-engine-v60",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV61 => (
                81,
                Self::SAVED_NAVAL_ALLOCATION_V61_PROFILE,
                "saved-naval-allocation-then-engine-v61",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV62 => (
                82,
                Self::SAVED_NAVAL_ALLOCATION_V62_PROFILE,
                "saved-naval-allocation-then-engine-v62",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV63 => (
                83,
                Self::SAVED_NAVAL_ALLOCATION_V63_PROFILE,
                "saved-naval-allocation-then-engine-v63",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV64 => (
                84,
                Self::SAVED_NAVAL_ALLOCATION_V64_PROFILE,
                "saved-naval-allocation-then-engine-v64",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV65 => (
                85,
                Self::SAVED_NAVAL_ALLOCATION_V65_PROFILE,
                "saved-naval-allocation-then-engine-v65",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV66 => (
                86,
                Self::SAVED_NAVAL_ALLOCATION_V66_PROFILE,
                "saved-naval-allocation-then-engine-v66",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV67 => (
                87,
                Self::SAVED_NAVAL_ALLOCATION_V67_PROFILE,
                "saved-naval-allocation-then-engine-v67",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV68 => (
                88,
                Self::SAVED_NAVAL_ALLOCATION_V68_PROFILE,
                "saved-naval-allocation-then-engine-v68",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV69 => (
                89,
                Self::SAVED_NAVAL_ALLOCATION_V69_PROFILE,
                "saved-naval-allocation-then-engine-v69",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV70 => (
                90,
                Self::SAVED_NAVAL_ALLOCATION_V70_PROFILE,
                "saved-naval-allocation-then-engine-v70",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV71 => (
                91,
                Self::SAVED_NAVAL_ALLOCATION_V71_PROFILE,
                "saved-naval-allocation-then-engine-v71",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV72 => (
                92,
                Self::SAVED_NAVAL_ALLOCATION_V72_PROFILE,
                "saved-naval-allocation-then-engine-v72",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV73 => (
                93,
                Self::SAVED_NAVAL_ALLOCATION_V73_PROFILE,
                "saved-naval-allocation-then-engine-v73",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV74 => (
                94,
                Self::SAVED_NAVAL_ALLOCATION_V74_PROFILE,
                "saved-naval-allocation-then-engine-v74",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV75 => (
                95,
                Self::SAVED_NAVAL_ALLOCATION_V75_PROFILE,
                "saved-naval-allocation-then-engine-v75",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV76 => (
                96,
                Self::SAVED_NAVAL_ALLOCATION_V76_PROFILE,
                "saved-naval-allocation-then-engine-v76",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV77 => (
                97,
                Self::SAVED_NAVAL_ALLOCATION_V77_PROFILE,
                "saved-naval-allocation-then-engine-v77",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV78 => (
                98,
                Self::SAVED_NAVAL_ALLOCATION_V78_PROFILE,
                "saved-naval-allocation-then-engine-v78",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV79 => (
                99,
                Self::SAVED_NAVAL_ALLOCATION_V79_PROFILE,
                "saved-naval-allocation-then-engine-v79",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV80 => (
                100,
                Self::SAVED_NAVAL_ALLOCATION_V80_PROFILE,
                "saved-naval-allocation-then-engine-v80",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV81 => (
                101,
                Self::SAVED_NAVAL_ALLOCATION_V81_PROFILE,
                "saved-naval-allocation-then-engine-v81",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV82 => (
                102,
                Self::SAVED_NAVAL_ALLOCATION_V82_PROFILE,
                "saved-naval-allocation-then-engine-v82",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV83 => (
                103,
                Self::SAVED_NAVAL_ALLOCATION_V83_PROFILE,
                "saved-naval-allocation-then-engine-v83",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV84 => (
                104,
                Self::SAVED_NAVAL_ALLOCATION_V84_PROFILE,
                "saved-naval-allocation-then-engine-v84",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV85 => (
                105,
                Self::SAVED_NAVAL_ALLOCATION_V85_PROFILE,
                "saved-naval-allocation-then-engine-v85",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV86 => (
                106,
                Self::SAVED_NAVAL_ALLOCATION_V86_PROFILE,
                "saved-naval-allocation-then-engine-v86",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV87 => (
                107,
                Self::SAVED_NAVAL_ALLOCATION_V87_PROFILE,
                "saved-naval-allocation-then-engine-v87",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV88 => (
                108,
                Self::SAVED_NAVAL_ALLOCATION_V88_PROFILE,
                "saved-naval-allocation-then-engine-v88",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV89 => (
                109,
                Self::SAVED_NAVAL_ALLOCATION_V89_PROFILE,
                "saved-naval-allocation-then-engine-v89",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV90 => (
                110,
                Self::SAVED_NAVAL_ALLOCATION_V90_PROFILE,
                "saved-naval-allocation-then-engine-v90",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV91 => (
                111,
                Self::SAVED_NAVAL_ALLOCATION_V91_PROFILE,
                "saved-naval-allocation-then-engine-v91",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV92 => (
                112,
                Self::SAVED_NAVAL_ALLOCATION_V92_PROFILE,
                "saved-naval-allocation-then-engine-v92",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV93 => (
                113,
                Self::SAVED_NAVAL_ALLOCATION_V93_PROFILE,
                "saved-naval-allocation-then-engine-v93",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV94 => (
                114,
                Self::SAVED_NAVAL_ALLOCATION_V94_PROFILE,
                "saved-naval-allocation-then-engine-v94",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV95 => (
                115,
                Self::SAVED_NAVAL_ALLOCATION_V95_PROFILE,
                "saved-naval-allocation-then-engine-v95",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV96 => (
                116,
                Self::SAVED_NAVAL_ALLOCATION_V96_PROFILE,
                "saved-naval-allocation-then-engine-v96",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV97 => (
                117,
                Self::SAVED_NAVAL_ALLOCATION_V97_PROFILE,
                "saved-naval-allocation-then-engine-v97",
            ),
            ScenarioKnowledgeRecipe::SavedNavalAllocationV98 => (
                118,
                Self::SAVED_NAVAL_ALLOCATION_V98_PROFILE,
                "saved-naval-allocation-then-engine-v98",
            ),
        };
        format!(
            "initializer {schema} profile {profile} source {} {} {:016x} mode {mode} saved {} {} {} {} human {} phase {:?} cursor {} policy {} seed {} movement {movement} knowledge {knowledge} world {:016x} memory {:016x} choice {:016x} events {:016x} {:016x} rng {:08x} {} {:08x} {} dependencies {} {:016x} {}",
            crate::scenario::hex(self.source.path.as_bytes()), self.source.len,
            self.source.fingerprint, self.saved_turn, self.multiplayer, self.player_civ,
            self.active_civ, self.human, self.phase, self.cursor, self.policy.id(), self.source.seed,
            self.initial_world, self.initial_knowledge, self.initial_choice,
            self.input_events, self.initial_events,
            self.initial_rng[0], self.initial_rng_draws[0], self.initial_rng[1], self.initial_rng_draws[1],
            self.dependencies.len(),
            crate::player::fnv64(self.dependencies.as_bytes()),
            crate::scenario::hex(self.dependencies.as_bytes()),
        )
    }

    pub(super) fn recipe_from_descriptor(line: &str) -> Result<ScenarioKnowledgeRecipe, String> {
        if line.starts_with(&format!("initializer 1 profile {} ", Self::PROFILE)) {
            Ok(ScenarioKnowledgeRecipe::EngineSightV1)
        } else if line.starts_with(&format!(
            "initializer 2 profile {} ",
            Self::SAVED_VIEW_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedInitialThenEngineV1)
        } else if line.starts_with(&format!(
            "initializer 3 profile {} ",
            Self::STAGED_ROUND_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedInitialStagedRoundV1)
        } else if line.starts_with(&format!(
            "initializer 4 profile {} ",
            Self::SAVED_MOVEMENT_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedMovementStagedRoundV1)
        } else if line.starts_with(&format!(
            "initializer 5 profile {} ",
            Self::SAVED_CITY_VIEW_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedCityViewStagedRoundV1)
        } else if line.starts_with(&format!(
            "initializer 6 profile {} ",
            Self::SAVED_OPPONENT_STACK_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedOpponentStackV1)
        } else if line.starts_with(&format!(
            "initializer 7 profile {} ",
            Self::SAVED_OPPONENT_COMBAT_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedOpponentCombatV1)
        } else if line.starts_with(&format!(
            "initializer 8 profile {} ",
            Self::SAVED_HUMAN_PRODUCTION_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedHumanProductionV1)
        } else if line.starts_with(&format!(
            "initializer 9 profile {} ",
            Self::SAVED_OPPONENT_CONTACT_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedOpponentContactV1)
        } else if line.starts_with(&format!(
            "initializer 10 profile {} ",
            Self::SAVED_OPPONENT_CITY_COMBAT_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedOpponentCityCombatV1)
        } else if line.starts_with(&format!(
            "initializer 11 profile {} ",
            Self::SAVED_OPPONENT_HUT_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedOpponentHutV1)
        } else if line.starts_with(&format!(
            "initializer 12 profile {} ",
            Self::SAVED_OPPONENT_ARMED_STACK_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedOpponentArmedStackV1)
        } else if line.starts_with(&format!(
            "initializer 13 profile {} ",
            Self::SAVED_OPPONENT_ARMED_STACK_V2_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedOpponentArmedStackV2)
        } else if line.starts_with(&format!(
            "initializer 14 profile {} ",
            Self::SAVED_OPPONENT_ZONE_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedOpponentZoneV1)
        } else if line.starts_with(&format!(
            "initializer 15 profile {} ",
            Self::SAVED_OPPONENT_FOUNDING_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedOpponentFoundingV1)
        } else if line.starts_with(&format!(
            "initializer 16 profile {} ",
            Self::SAVED_OPPONENT_WESTWARD_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedOpponentWestwardV1)
        } else if line.starts_with(&format!(
            "initializer 17 profile {} ",
            Self::SAVED_NAVAL_ARRIVAL_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalArrivalV1)
        } else if line.starts_with(&format!(
            "initializer 18 profile {} ",
            Self::SAVED_REMOTE_NAVAL_STACK_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1)
        } else if line.starts_with(&format!(
            "initializer 19 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV1)
        } else if line.starts_with(&format!(
            "initializer 20 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V2_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV2)
        } else if line.starts_with(&format!(
            "initializer 21 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V3_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV3)
        } else if line.starts_with(&format!(
            "initializer 22 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V4_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV4)
        } else if line.starts_with(&format!(
            "initializer 23 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V5_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV5)
        } else if line.starts_with(&format!(
            "initializer 24 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V6_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV6)
        } else if line.starts_with(&format!(
            "initializer 25 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V7_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV7)
        } else if line.starts_with(&format!(
            "initializer 26 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V8_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV8)
        } else if line.starts_with(&format!(
            "initializer 27 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V9_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV9)
        } else if line.starts_with(&format!(
            "initializer 28 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V10_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV10)
        } else if line.starts_with(&format!(
            "initializer 29 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V11_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV11)
        } else if line.starts_with(&format!(
            "initializer 30 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V12_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV12)
        } else if line.starts_with(&format!(
            "initializer 31 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V13_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV13)
        } else if line.starts_with(&format!(
            "initializer 32 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V14_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV14)
        } else if line.starts_with(&format!(
            "initializer 33 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V15_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV15)
        } else if line.starts_with(&format!(
            "initializer 34 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V16_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV16)
        } else if line.starts_with(&format!(
            "initializer 35 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V17_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV17)
        } else if line.starts_with(&format!(
            "initializer 36 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V18_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV18)
        } else if line.starts_with(&format!(
            "initializer 37 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V19_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV19)
        } else if line.starts_with(&format!(
            "initializer 38 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V20_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV20)
        } else if line.starts_with(&format!(
            "initializer 39 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V21_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV21)
        } else if line.starts_with(&format!(
            "initializer 40 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V22_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV22)
        } else if line.starts_with(&format!(
            "initializer 41 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V23_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV23)
        } else if line.starts_with(&format!(
            "initializer 42 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V24_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV24)
        } else if line.starts_with(&format!(
            "initializer 43 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V25_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV25)
        } else if line.starts_with(&format!(
            "initializer 44 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V26_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV26)
        } else if line.starts_with(&format!(
            "initializer 45 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V27_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV27)
        } else if line.starts_with(&format!(
            "initializer 46 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V28_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV28)
        } else if line.starts_with(&format!(
            "initializer 47 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V29_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV29)
        } else if line.starts_with(&format!(
            "initializer 48 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V30_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV30)
        } else if line.starts_with(&format!(
            "initializer 50 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V31_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV31)
        } else if line.starts_with(&format!(
            "initializer 52 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V32_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV32)
        } else if line.starts_with(&format!(
            "initializer 53 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V33_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV33)
        } else if line.starts_with(&format!(
            "initializer 54 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V34_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV34)
        } else if line.starts_with(&format!(
            "initializer 55 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V35_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV35)
        } else if line.starts_with(&format!(
            "initializer 56 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V36_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV36)
        } else if line.starts_with(&format!(
            "initializer 57 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V37_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV37)
        } else if line.starts_with(&format!(
            "initializer 58 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V38_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV38)
        } else if line.starts_with(&format!(
            "initializer 59 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V39_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV39)
        } else if line.starts_with(&format!(
            "initializer 60 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V40_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV40)
        } else if line.starts_with(&format!(
            "initializer 61 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V41_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV41)
        } else if line.starts_with(&format!(
            "initializer 62 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V42_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV42)
        } else if line.starts_with(&format!(
            "initializer 63 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V43_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV43)
        } else if line.starts_with(&format!(
            "initializer 64 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V44_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV44)
        } else if line.starts_with(&format!(
            "initializer 65 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V45_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV45)
        } else if line.starts_with(&format!(
            "initializer 66 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V46_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV46)
        } else if line.starts_with(&format!(
            "initializer 67 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V47_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV47)
        } else if line.starts_with(&format!(
            "initializer 68 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V48_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV48)
        } else if line.starts_with(&format!(
            "initializer 69 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V49_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV49)
        } else if line.starts_with(&format!(
            "initializer 70 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V50_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV50)
        } else if line.starts_with(&format!(
            "initializer 71 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V51_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV51)
        } else if line.starts_with(&format!(
            "initializer 72 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V52_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV52)
        } else if line.starts_with(&format!(
            "initializer 73 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V53_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV53)
        } else if line.starts_with(&format!(
            "initializer 74 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V54_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV54)
        } else if line.starts_with(&format!(
            "initializer 75 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V55_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV55)
        } else if line.starts_with(&format!(
            "initializer 76 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V56_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV56)
        } else if line.starts_with(&format!(
            "initializer 77 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V57_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV57)
        } else if line.starts_with(&format!(
            "initializer 78 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V58_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV58)
        } else if line.starts_with(&format!(
            "initializer 79 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V59_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV59)
        } else if line.starts_with(&format!(
            "initializer 80 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V60_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV60)
        } else if line.starts_with(&format!(
            "initializer 81 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V61_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV61)
        } else if line.starts_with(&format!(
            "initializer 82 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V62_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV62)
        } else if line.starts_with(&format!(
            "initializer 83 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V63_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV63)
        } else if line.starts_with(&format!(
            "initializer 84 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V64_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV64)
        } else if line.starts_with(&format!(
            "initializer 85 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V65_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV65)
        } else if line.starts_with(&format!(
            "initializer 86 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V66_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV66)
        } else if line.starts_with(&format!(
            "initializer 87 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V67_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV67)
        } else if line.starts_with(&format!(
            "initializer 88 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V68_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV68)
        } else if line.starts_with(&format!(
            "initializer 89 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V69_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV69)
        } else if line.starts_with(&format!(
            "initializer 90 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V70_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV70)
        } else if line.starts_with(&format!(
            "initializer 91 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V71_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV71)
        } else if line.starts_with(&format!(
            "initializer 92 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V72_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV72)
        } else if line.starts_with(&format!(
            "initializer 93 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V73_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV73)
        } else if line.starts_with(&format!(
            "initializer 94 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V74_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV74)
        } else if line.starts_with(&format!(
            "initializer 95 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V75_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV75)
        } else if line.starts_with(&format!(
            "initializer 96 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V76_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV76)
        } else if line.starts_with(&format!(
            "initializer 97 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V77_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV77)
        } else if line.starts_with(&format!(
            "initializer 98 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V78_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV78)
        } else if line.starts_with(&format!(
            "initializer 99 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V79_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV79)
        } else if line.starts_with(&format!(
            "initializer 100 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V80_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV80)
        } else if line.starts_with(&format!(
            "initializer 101 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V81_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV81)
        } else if line.starts_with(&format!(
            "initializer 102 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V82_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV82)
        } else if line.starts_with(&format!(
            "initializer 103 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V83_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV83)
        } else if line.starts_with(&format!(
            "initializer 104 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V84_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV84)
        } else if line.starts_with(&format!(
            "initializer 105 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V85_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV85)
        } else if line.starts_with(&format!(
            "initializer 106 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V86_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV86)
        } else if line.starts_with(&format!(
            "initializer 107 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V87_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV87)
        } else if line.starts_with(&format!(
            "initializer 108 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V88_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV88)
        } else if line.starts_with(&format!(
            "initializer 109 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V89_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV89)
        } else if line.starts_with(&format!(
            "initializer 110 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V90_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV90)
        } else if line.starts_with(&format!(
            "initializer 111 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V91_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV91)
        } else if line.starts_with(&format!(
            "initializer 112 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V92_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV92)
        } else if line.starts_with(&format!(
            "initializer 113 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V93_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV93)
        } else if line.starts_with(&format!(
            "initializer 114 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V94_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV94)
        } else if line.starts_with(&format!(
            "initializer 115 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V95_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV95)
        } else if line.starts_with(&format!(
            "initializer 116 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V96_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV96)
        } else if line.starts_with(&format!(
            "initializer 117 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V97_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV97)
        } else if line.starts_with(&format!(
            "initializer 118 profile {} ",
            Self::SAVED_NAVAL_ALLOCATION_V98_PROFILE
        )) {
            Ok(ScenarioKnowledgeRecipe::SavedNavalAllocationV98)
        } else {
            Err("unsupported scenario initializer version or profile".into())
        }
    }
}

#[cfg(test)]
mod tests;
