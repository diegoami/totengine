//! Stored initial human observation, followed by disclosed engine play.
use super::*;
use crate::saved_knowledge::SavedMapKnowledge;

pub(super) enum InitialKnowledge {
    Engine { resumed: bool },
    Saved(SavedMapKnowledge, ScenarioKnowledgeRecipe),
}

#[derive(Debug, Clone)]
pub(super) struct SavedInitialView {
    pub units: Vec<crate::player::UnitView>,
}

pub(super) struct PreparedView {
    initial: SavedInitialView,
    tiles: Vec<Option<crate::player::TileView>>,
    cities: BTreeMap<usize, (u32, crate::player::CityView)>,
}

const DEFERRED: u16 = 0x4000;
const TURN51_AND_52_READY_SLOTS: [usize; 5] = [6, 9, 18, 26, 36];

enum WaitDeferrals {
    Set,
    ResetOthers,
    Unchanged,
}

struct SavedFocusCandidate {
    unit: Entity,
    distance: i32,
    deferred: bool,
}

impl HumanSession {
    /// Select a ready unit from a supplied map anchor in the checked
    /// surface context. Deferred units stay available for direct orders.
    pub fn saved_initial_focus(&self, anchor: (u16, u16)) -> Option<Entity> {
        self.saved_focus_candidates(anchor, true)?
            .into_iter()
            .filter(|candidate| !candidate.deferred)
            .min_by_key(|candidate| candidate.distance)
            .map(|candidate| candidate.unit)
    }

    fn saved_focus_candidates(
        &self,
        anchor: (u16, u16),
        allow_checked_stack: bool,
    ) -> Option<Vec<SavedFocusCandidate>> {
        let saved = self.saved_move_state.as_ref()?;
        if !self.knowledge_recipe.checked_replay()
            || self.phase() != Phase::Human
            || self.decision.is_some()
            || (u32::from(anchor.0) + u32::from(anchor.1)) & 1 != 0
        {
            return None;
        }
        let world = &self.game.world;
        world.map.stored_index(anchor.0, anchor.1)?;
        let width = 2 * world.map.stored_w as i32;
        let flat = world.game_flags & 0x8000 != 0;
        let mut candidates = Vec::new();
        for (slot, unit) in world.units.iter().enumerate() {
            if unit.id == 0 || unit.owner != self.human || unit.moves_left == 0 {
                continue;
            }
            let raw = saved.units.get(slot)?;
            if raw.id() != unit.id
                || (raw.owner(), raw.x(), raw.y()) != (unit.owner, unit.x, unit.y)
                || raw.type_id() != unit.type_id
                || raw.map_id() != 0
                || ((raw.stack_prev(), raw.stack_next()) != (-1, -1)
                    && !(allow_checked_stack
                        && (self.saved_city_mate(saved, slot).is_some()
                            || self.checked_field_mate(saved, slot).is_some())))
                || raw.orders() != 255
                || unit.orders != 255
                || unit.is_leader
                || self.game.rules.unit_domain(usize::from(unit.type_id)) != Some(0)
            {
                return None;
            }
            candidates.push(SavedFocusCandidate {
                unit: Entity { slot, id: unit.id },
                distance: crate::placement::diamond_distance(
                    width,
                    flat,
                    i32::from(anchor.0),
                    i32::from(anchor.1),
                    i32::from(unit.x),
                    i32::from(unit.y),
                ),
                deferred: raw.attr() & DEFERRED != 0,
            });
        }
        Some(candidates)
    }

    fn saved_city_mate(&self, saved: &tot_kit::SaveFile, slot: usize) -> Option<usize> {
        if !matches!(
            self.knowledge_recipe,
            ScenarioKnowledgeRecipe::SavedHumanProductionV1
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
            return None;
        }
        let mate = self.saved_stack_mate(saved, slot)?;
        let unit = &saved.units[slot];
        self.game
            .world
            .cities
            .iter()
            .any(|city| {
                city.city_id != 0
                    && city.map_id == 0
                    && (city.owner, city.x, city.y) == (u16::from(unit.owner()), unit.x(), unit.y())
            })
            .then_some(mate)
    }

    fn checked_field_mate(&self, saved: &tot_kit::SaveFile, slot: usize) -> Option<usize> {
        let recipe = self.initializer()?.knowledge_recipe;
        let eligible_turn = match self.game.world.turn {
            52 => matches!(
                recipe,
                ScenarioKnowledgeRecipe::SavedNavalAllocationV18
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
            ),
            53 => matches!(
                recipe,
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
            ),
            54 => matches!(
                recipe,
                ScenarioKnowledgeRecipe::SavedNavalAllocationV35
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
            ),
            55 => matches!(
                recipe,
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
            ),
            56 => matches!(
                recipe,
                ScenarioKnowledgeRecipe::SavedNavalAllocationV44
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
            ),
            57 => self.turn57_opening(),
            58..=65 => self.turn58_through_65_opening(),
            _ => false,
        };
        if self.human != 4 || !eligible_turn {
            return None;
        }
        let (id, mate, mate_id) = match slot {
            26 => (42, 36, 53),
            36 => (53, 26, 42),
            _ => return None,
        };
        let unit = saved.units.get(slot)?;
        let other = saved.units.get(mate)?;
        ((unit.x(), unit.y(), unit.id(), unit.type_id()) == (52, 8, id, 3)
            && (other.id(), other.type_id()) == (mate_id, 3)
            && self.saved_stack_mate(saved, slot) == Some(mate))
        .then_some(mate)
    }

    fn saved_stack_mate(&self, saved: &tot_kit::SaveFile, slot: usize) -> Option<usize> {
        let unit = saved.units.get(slot)?;
        let (neighbor, head) = match (unit.stack_prev(), unit.stack_next()) {
            (-1, next) if next >= 0 => (next as usize, true),
            (prev, -1) if prev >= 0 => (prev as usize, false),
            _ => return None,
        };
        let world = &self.game.world;
        let live = world.units.get(slot)?;
        let other = saved.units.get(neighbor)?;
        let expected = if head {
            (slot as i16, -1)
        } else {
            (-1, slot as i16)
        };
        (unit.id() != 0
            && (live.id, live.owner, live.x, live.y) == (unit.id(), self.human, unit.x(), unit.y())
            && unit.owner() == self.human
            && other.id() != 0
            && (other.owner(), other.x(), other.y(), other.map_id())
                == (unit.owner(), unit.x(), unit.y(), 0)
            && (other.stack_prev(), other.stack_next()) == expected
            && world.units.get(neighbor).is_some_and(|u| {
                (u.id, u.owner, u.x, u.y, u.stack_pos)
                    == (
                        other.id(),
                        unit.owner(),
                        unit.x(),
                        unit.y(),
                        u16::from(head),
                    )
            })
            && world.units[slot].stack_pos == u16::from(!head))
        .then_some(neighbor)
    }

    fn saved_city_stack_move(
        &self,
        saved: &tot_kit::SaveFile,
        slot: usize,
        to: (u16, u16),
        destination: usize,
    ) -> Option<crate::scenario::snapshot::CityStackMove> {
        use crate::scenario::snapshot::CityStackMove;
        if self.turn51_field_arrival(saved, slot, to) {
            return Some(CityStackMove::FieldArrivalFromCity { resident: 26 });
        }
        if let Some(mate) = self.saved_city_mate(saved, slot) {
            return Some(CityStackMove::Departure { mate });
        }
        if !matches!(
            self.knowledge_recipe,
            ScenarioKnowledgeRecipe::SavedOpponentArmedStackV1
                | ScenarioKnowledgeRecipe::SavedOpponentArmedStackV2
                | ScenarioKnowledgeRecipe::SavedOpponentZoneV1
                | ScenarioKnowledgeRecipe::SavedOpponentFoundingV1
                | ScenarioKnowledgeRecipe::SavedOpponentWestwardV1
                | ScenarioKnowledgeRecipe::SavedNavalArrivalV1
                | ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV1
        ) || !saved.maps[0].has_city(destination)
        {
            return None;
        }
        let world = &self.game.world;
        let mover = world.units.get(slot)?;
        let city = world.cities.iter().position(|city| {
            city.city_id != 0
                && (city.owner, city.map_id, city.x, city.y)
                    == (u16::from(self.human), 0, to.0, to.1)
        })?;
        let record = saved.cities.get(city)?;
        if record.city_id() != world.cities[city].city_id
            || (record.owner(), record.map_id(), record.x(), record.y())
                != (u16::from(self.human), 0, to.0, to.1)
            || self
                .game
                .rules
                .unit_attack(usize::from(mover.type_id))
                .is_none_or(|a| a == 0)
        {
            return None;
        }
        let mut occupants = world
            .units
            .iter()
            .enumerate()
            .filter(|(_, unit)| unit.id != 0 && (unit.x, unit.y) == to);
        let (resident, unit) = occupants.next()?;
        let record = saved.units.get(resident)?;
        (occupants.next().is_none()
            && !unit.is_leader
            && (unit.owner, unit.type_id, unit.orders, unit.stack_pos)
                == (self.human, mover.type_id, 255, 0)
            && (
                record.id(),
                record.owner(),
                record.type_id(),
                record.map_id(),
                record.x(),
                record.y(),
            ) == (unit.id, unit.owner, unit.type_id, 0, to.0, to.1)
            && (record.stack_prev(), record.stack_next()) == (-1, -1))
            .then_some(CityStackMove::Arrival { resident })
    }

    fn turn51_field_arrival(&self, saved: &tot_kit::SaveFile, slot: usize, to: (u16, u16)) -> bool {
        let world = &self.game.world;
        if (world.turn, self.human, slot, to) != (51, 4, 36, (52, 8))
            || self.initializer().is_none_or(|initializer| {
                !matches!(
                    initializer.knowledge_recipe,
                    ScenarioKnowledgeRecipe::SavedNavalAllocationV10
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
            || world.combat_rng.state() != 0xb48cb101
        {
            return false;
        }
        // These two recorded departures create the occupied field tile and
        // leave slot 36 as the only unit in its city.
        if !self
            .journal
            .iter()
            .rev()
            .take(2)
            .map(|operation| match operation {
                Operation::Input(request) => match request.command {
                    Command::Move { unit, to } => Some((unit.slot, to)),
                    _ => None,
                },
                _ => None,
            })
            .eq([Some((18, (50, 8))), Some((26, (52, 8)))])
        {
            return false;
        }
        let occupants = |at| {
            world
                .units
                .iter()
                .enumerate()
                .filter(move |(_, unit)| unit.id != 0 && (unit.x, unit.y) == at)
                .map(|(slot, _)| slot)
        };
        if !occupants((53, 9)).eq([36]) || !occupants(to).eq([26]) {
            return false;
        }
        let mover = &world.units[36];
        let resident = &world.units[26];
        let Some(raw_mover) = saved.units.get(36) else {
            return false;
        };
        let Some(raw_resident) = saved.units.get(26) else {
            return false;
        };
        let area = saved.map_header.surface();
        let map = &saved.maps[0];
        let other_ready = world
            .units
            .iter()
            .enumerate()
            .filter(|(i, unit)| {
                *i != slot && unit.id != 0 && unit.owner == self.human && unit.moves_left > 0
            })
            .map(|(i, _)| i);
        let deferred9 = saved.units[9].attr() & DEFERRED != 0;
        let expected_ready: &[usize] = if deferred9 { &[9] } else { &[6, 9] };
        other_ready.eq(expected_ready.iter().copied())
            && (
                mover.id,
                mover.owner,
                mover.type_id,
                mover.moves_left,
                mover.stack_pos,
            ) == (53, 4, 3, 3, 0)
            && (
                resident.id,
                resident.owner,
                resident.type_id,
                resident.moves_left,
                resident.stack_pos,
            ) == (42, 4, 3, 0, 0)
            && (
                raw_mover.id(),
                raw_mover.x(),
                raw_mover.y(),
                raw_mover.orders(),
            ) == (53, 53, 9, 255)
            && (
                raw_resident.id(),
                raw_resident.x(),
                raw_resident.y(),
                raw_resident.orders(),
            ) == (42, 52, 8, 255)
            && raw_mover.raw[6..14] == [0, 0, 3, 4, 0, 0, 0, 0]
            && raw_resident.raw[6..14] == [64, 0, 3, 4, 6, 0, 0, 6]
            && (raw_resident.stack_prev(), raw_resident.stack_next()) == (-1, -1)
            && world.city_at(53, 9) == Some(5)
            && world.cities[5].owner == 4
            && world.city_at(to.0, to.1).is_none()
            && map.tile_fields[2316..2322] == [4, 3, 128, 2, 17, 64]
            && map.tile_fields[2076..2082] == [4, 1, 128, 2, 16, 64]
            && map.visibility[3 * area + 386] == 3
            && map.visibility[3 * area + 346] == 1
    }

    fn saved_wait_candidates(&self, actor: Entity) -> Option<Vec<SavedFocusCandidate>> {
        let unit = self.game.world.units.get(actor.slot)?;
        if unit.id == 0 || unit.id != actor.id || unit.owner != self.human || unit.moves_left == 0 {
            return None;
        }
        let saved = self.saved_move_state.as_ref()?;
        let mate = self.saved_city_mate(saved, actor.slot);
        let candidates = self.saved_focus_candidates((unit.x, unit.y), mate.is_some())?;
        if mate.is_some_and(|slot| {
            !candidates
                .iter()
                .any(|candidate| candidate.unit.slot == slot && !candidate.deferred)
        }) {
            return None;
        }
        Some(candidates)
    }

    // The prepared input probes cover slot 26's first order, then either
    // order on slot 36 after slot 26's Wait or Skip.
    fn checked_field_stack_order(&self, actor: Entity) -> Option<(usize, usize)> {
        let recipe = self.initializer()?.knowledge_recipe;
        let direction = match self.game.world.turn {
            52 => 6,
            53 if matches!(
                recipe,
                ScenarioKnowledgeRecipe::SavedNavalAllocationV27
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
            ) =>
            {
                255
            }
            54 if matches!(
                recipe,
                ScenarioKnowledgeRecipe::SavedNavalAllocationV35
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
            ) =>
            {
                255
            }
            55 if matches!(
                recipe,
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
            ) =>
            {
                255
            }
            56 if matches!(
                recipe,
                ScenarioKnowledgeRecipe::SavedNavalAllocationV44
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
            ) =>
            {
                255
            }
            57 if self.turn57_opening() => 255,
            58..=65 if self.turn58_through_65_opening() => 255,
            _ => return None,
        };
        let saved = self.saved_move_state.as_ref()?;
        let mate = self.checked_field_mate(saved, actor.slot)?;
        let (slots, deferred, next): (&[usize], Option<usize>, usize) =
            match (actor.slot, self.journal.last()?) {
                (26, Operation::Input(request))
                    if self.turn57_opening()
                        && matches!(request.command, Command::Research { advance: 9, .. }) =>
                {
                    (&TURN51_AND_52_READY_SLOTS, None, 36)
                }
                (26, Operation::Advance(_)) => (&TURN51_AND_52_READY_SLOTS, None, 36),
                (36, Operation::Input(request))
                    if matches!(
                        recipe,
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV19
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
                    ) =>
                {
                    let prior = &saved.units[26];
                    match request.command {
                        Command::Wait { unit }
                            if (unit.slot, unit.id) == (26, prior.id())
                                && prior.moves_spent() == 0 =>
                        {
                            (&TURN51_AND_52_READY_SLOTS, Some(26), 18)
                        }
                        Command::Skip { unit }
                            if (unit.slot, unit.id) == (26, prior.id())
                                && (prior.moves_spent(), prior.raw[13]) == (3, 255)
                                && prior.attr() & DEFERRED == 0
                                && self.game.world.units[26].moves_left == 0 =>
                        {
                            (&[6, 9, 18, 36], None, 18)
                        }
                        _ => return None,
                    }
                }
                _ => return None,
            };
        let record = &saved.units[actor.slot];
        let ready = self.saved_focus_candidates((52, 8), true)?;
        if record.moves_spent() != 0
            || record.raw[13] != direction
            || !ready
                .iter()
                .map(|candidate| candidate.unit.slot)
                .eq(slots.iter().copied())
            || !ready.iter().any(|candidate| candidate.unit == actor)
            || !ready
                .iter()
                .filter(|candidate| candidate.deferred)
                .map(|candidate| candidate.unit.slot)
                .eq(deferred)
            || !ready
                .iter()
                .all(|candidate| self.game.world.units[candidate.unit.slot].moves_left == 3)
        {
            return None;
        }
        let selected = ready
            .iter()
            .filter(|candidate| candidate.unit != actor && !candidate.deferred)
            .min_by_key(|candidate| candidate.distance)?;
        (selected.unit.slot == next).then_some((mate, next))
    }

    fn checked_field_follow_on_next(&self, actor: Entity) -> Option<usize> {
        if self.human != 4 {
            return None;
        }
        let recipe = self.initializer()?.knowledge_recipe;
        let (prior_slots, (id, x, y, kind), directions, witnessed_next): (&[usize], _, &[u8], _) =
            match (self.game.world.turn, actor.slot, recipe) {
                (57..=65, 18, _) if self.turn57_opening() || self.turn58_through_65_opening() => {
                    (&[26, 36], (34, 50, 8, 3), &[255], 9)
                }
                (57..=65, 9, _) if self.turn57_opening() || self.turn58_through_65_opening() => {
                    (&[26, 36, 18], (10, 61, 5, 4), &[255], 6)
                }
                (57..=65, 6, _) if self.turn57_opening() || self.turn58_through_65_opening() => {
                    (&[26, 36, 18, 9], (7, 63, 5, 0), &[255], 6)
                }
                (
                    56,
                    18,
                    ScenarioKnowledgeRecipe::SavedNavalAllocationV44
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
                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV98,
                )
                | (
                    55,
                    18,
                    ScenarioKnowledgeRecipe::SavedNavalAllocationV40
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
                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV98,
                )
                | (
                    54,
                    18,
                    ScenarioKnowledgeRecipe::SavedNavalAllocationV36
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
                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV98,
                ) => (&[26, 36], (34, 50, 8, 3), &[255], 9),
                (
                    56,
                    9,
                    ScenarioKnowledgeRecipe::SavedNavalAllocationV44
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
                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV98,
                )
                | (
                    55,
                    9,
                    ScenarioKnowledgeRecipe::SavedNavalAllocationV40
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
                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV98,
                )
                | (
                    54,
                    9,
                    ScenarioKnowledgeRecipe::SavedNavalAllocationV36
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
                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV98,
                ) => (&[26, 36, 18], (10, 61, 5, 4), &[255], 6),
                (
                    56,
                    6,
                    ScenarioKnowledgeRecipe::SavedNavalAllocationV44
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
                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV98,
                )
                | (
                    55,
                    6,
                    ScenarioKnowledgeRecipe::SavedNavalAllocationV40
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
                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV98,
                )
                | (
                    54,
                    6,
                    ScenarioKnowledgeRecipe::SavedNavalAllocationV36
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
                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV98,
                ) => (&[26, 36, 18, 9], (7, 63, 5, 0), &[255], 6),
                (
                    53,
                    6,
                    ScenarioKnowledgeRecipe::SavedNavalAllocationV30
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
                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV98,
                ) => (&[26, 36, 18, 9], (7, 63, 5, 0), &[255], 6),
                (
                    53,
                    9,
                    ScenarioKnowledgeRecipe::SavedNavalAllocationV29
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
                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV98,
                ) => (&[26, 36, 18], (10, 61, 5, 4), &[255], 6),
                (
                    53,
                    18,
                    ScenarioKnowledgeRecipe::SavedNavalAllocationV28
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
                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV98,
                ) => (&[26, 36], (34, 50, 8, 3), &[255], 9),
                (
                    52,
                    18,
                    ScenarioKnowledgeRecipe::SavedNavalAllocationV20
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
                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV98,
                ) => (&[26, 36], (34, 50, 8, 3), &[6], 9),
                (
                    52,
                    9,
                    ScenarioKnowledgeRecipe::SavedNavalAllocationV21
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
                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV98,
                ) => (&[26, 36, 18], (10, 61, 5, 4), &[7], 6),
                (
                    52,
                    6,
                    ScenarioKnowledgeRecipe::SavedNavalAllocationV22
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
                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV98,
                ) => (&[26, 36, 18, 9], (7, 63, 5, 0), &[1, 255], 6),
                _ => return None,
            };
        let start = self.journal.len().checked_sub(prior_slots.len() + 1)?;
        let (opening, inputs) = self.journal[start..].split_first()?;
        match opening {
            Operation::Input(request) if self.turn57_opening() => {
                if !matches!(request.command, Command::Research { advance: 9, .. }) {
                    return None;
                }
            }
            Operation::Advance(_) if !self.turn57_opening() => {}
            _ => return None,
        }
        let saved = self.saved_move_state.as_ref()?;
        self.checked_field_mate(saved, 26)?;
        let record = saved.units.get(actor.slot)?;
        if (record.id(), record.x(), record.y(), record.type_id()) != (id, x, y, kind)
            || record.moves_spent() != 0
            || !directions.contains(&record.raw[13])
        {
            return None;
        }
        let last = actor.slot == 6;
        let mut slots = vec![6];
        if !last {
            slots.push(9);
        }
        if actor.slot == 18 {
            slots.push(18);
        }
        let mut deferred = Vec::new();
        for (&slot, input) in prior_slots.iter().zip(inputs) {
            let Operation::Input(request) = input else {
                return None;
            };
            let prior = &saved.units[slot];
            let unit = Entity {
                slot,
                id: prior.id(),
            };
            match request.command {
                Command::Wait { unit: actor }
                    if actor == unit
                        && prior.moves_spent() == 0
                        && prior.attr() & DEFERRED != 0 =>
                {
                    slots.push(slot);
                    deferred.push(slot);
                }
                Command::Skip { unit: actor }
                    if actor == unit
                        && (prior.moves_spent(), prior.raw[13]) == (3, 255)
                        && prior.attr() & DEFERRED == 0
                        && self.game.world.units[slot].moves_left == 0 => {}
                _ => return None,
            }
        }
        slots.sort_unstable();
        deferred.sort_unstable();
        let ready = self.saved_focus_candidates((x, y), true)?;
        if !ready.iter().map(|candidate| candidate.unit.slot).eq(slots)
            || !ready.iter().any(|candidate| candidate.unit == actor)
            || !ready
                .iter()
                .filter(|candidate| candidate.deferred)
                .map(|candidate| candidate.unit.slot)
                .eq(deferred.iter().copied())
            || !ready
                .iter()
                .all(|candidate| self.game.world.units[candidate.unit.slot].moves_left == 3)
        {
            return None;
        }
        let next = ready
            .iter()
            .filter(|candidate| candidate.unit != actor && (last || !candidate.deferred))
            .min_by_key(|candidate| candidate.distance);
        if last {
            // The witnessed selector reopens the deferred units. If all
            // other units have skipped, Wait leaves the actor selected.
            let expected = [9, 26, 36, 18]
                .into_iter()
                .find(|slot| deferred.contains(slot))
                .unwrap_or(actor.slot);
            let selected = next.map_or(actor.slot, |candidate| candidate.unit.slot);
            return (selected == expected).then_some(expected);
        }
        (next?.unit.slot == witnessed_next).then_some(witnessed_next)
    }

    pub fn can_wait_in_saved_view(&self, actor: Entity) -> bool {
        self.checked_field_stack_order(actor).is_some()
            || self.checked_field_follow_on_next(actor).is_some()
            || self.turn51_wait_plan(actor).is_some()
            || self.saved_wait_candidates(actor).is_some()
    }

    fn turn51_ready_candidates(&self, actor: Entity) -> Option<Vec<SavedFocusCandidate>> {
        let world = &self.game.world;
        if (world.turn, self.human) != (51, 4) {
            return None;
        }
        let unit = world.units.get(actor.slot)?;
        let candidates = self.saved_focus_candidates((unit.x, unit.y), true)?;
        if !candidates
            .iter()
            .map(|candidate| candidate.unit.slot)
            .eq(TURN51_AND_52_READY_SLOTS)
            || !candidates
                .iter()
                .any(|candidate| candidate.unit == actor && !candidate.deferred)
            || candidates
                .iter()
                .any(|candidate| world.units[candidate.unit.slot].moves_left != 3)
        {
            return None;
        }
        Some(candidates)
    }

    fn turn51_wait_plan(&self, actor: Entity) -> Option<(usize, bool)> {
        let recipe = self.initializer()?.knowledge_recipe;
        if !matches!(
            recipe,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV7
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
        ) {
            return None;
        }
        let candidates = self.turn51_ready_candidates(actor)?;
        let deferred = candidates
            .iter()
            .enumerate()
            .fold(0u8, |mask, (i, candidate)| {
                mask | (u8::from(candidate.deferred) << i)
            });
        let witnessed_next = match self.journal.last()? {
            // import-turn51-human.json covers the first Wait at several anchors.
            Operation::Advance(_) if deferred == 0 => match actor.slot {
                6 => 9,
                9 => 6,
                18 => 26,
                26 => 36,
                _ => return None,
            },
            Operation::Input(request)
                if matches!(
                    recipe,
                    ScenarioKnowledgeRecipe::SavedNavalAllocationV8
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
                ) && matches!(request.command, Command::Wait { .. })
                    && self.saved_order_focus() == Some(actor) =>
            {
                // import-turn51-wait-cycle.json covers these states. The bits
                // follow TURN51_AND_52_READY_SLOTS from least to most significant.
                match (actor.slot, deferred) {
                    (6, 0b00010) => 26,
                    (26, 0b00011 | 0b00100) => 36,
                    (36, 0b01011) => 18,
                    (18, 0b11011) => 26,
                    (36, 0b01100) => 9,
                    (9, 0b11100) => 6,
                    (6, 0b11110) => 9,
                    (9, 0b00001) => 26,
                    _ => return None,
                }
            }
            _ => return None,
        };
        let reset = candidates
            .iter()
            .all(|candidate| candidate.unit == actor || candidate.deferred);
        let next = candidates
            .iter()
            .filter(|candidate| candidate.unit != actor && (reset || !candidate.deferred))
            .min_by_key(|candidate| candidate.distance)?
            .unit
            .slot;
        (next == witnessed_next).then_some((next, reset))
    }

    fn turn51_skip_next(&self, slot: usize) -> Option<usize> {
        if !matches!(
            self.initializer()?.knowledge_recipe,
            ScenarioKnowledgeRecipe::SavedNavalAllocationV9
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
        ) {
            return None;
        }
        // import-turn51-skip.json measures the (61,5) choice directly and
        // after Wait on slot 9, which selects slot 6 with slot 9 deferred.
        let (direction, deferred, witnessed_next) = match (slot, self.journal.last()?) {
            (9, Operation::Advance(_)) => (7, None, 6),
            (6, Operation::Input(request)) if matches!(request.command, Command::Wait { unit } if unit.slot == 9) => {
                (1, Some(9), 26)
            }
            _ => return None,
        };
        let record = self.saved_move_state.as_ref()?.units.get(slot)?;
        if record.moves_spent() != 0 || record.raw[13] != direction {
            return None;
        }
        let actor = Entity {
            slot,
            id: self.game.world.units.get(slot)?.id,
        };
        let candidates = self.turn51_ready_candidates(actor)?;
        if !candidates
            .iter()
            .filter(|candidate| candidate.deferred)
            .map(|candidate| candidate.unit.slot)
            .eq(deferred)
        {
            return None;
        }
        let next = candidates
            .iter()
            .filter(|candidate| candidate.unit != actor && !candidate.deferred)
            .min_by_key(|candidate| candidate.distance)?
            .unit
            .slot;
        (next == witnessed_next).then_some(next)
    }

    /// Recover the checked focus after replaying the last selection-changing
    /// order. A Move with movement left keeps its active actor in the client.
    pub fn saved_order_focus(&self) -> Option<Entity> {
        let Some(Operation::Input(request)) = self.journal.last() else {
            return None;
        };
        let actor = match request.command {
            Command::Wait { unit } | Command::Move { unit, .. } | Command::Skip { unit } => unit,
            Command::Research { advance: 9, .. } if self.turn57_opening() => {
                return self.saved_initial_focus((52, 8));
            }
            _ => return None,
        };
        let unit = self.game.world.units.get(actor.slot)?;
        if unit.id != actor.id
            || unit.owner != self.human
            || (!matches!(request.command, Command::Wait { .. }) && unit.moves_left != 0)
        {
            return None;
        }
        self.saved_initial_focus((unit.x, unit.y))
    }

    pub(super) fn stage_saved_wait(&mut self, actor: Entity) -> Result<(), &'static str> {
        if let Some(next) = self
            .checked_field_stack_order(actor)
            .map(|(_, next)| next)
            .or_else(|| self.checked_field_follow_on_next(actor))
        {
            let deferrals = if actor.slot == next {
                WaitDeferrals::Unchanged
            } else if actor.slot == 6 {
                WaitDeferrals::ResetOthers
            } else {
                WaitDeferrals::Set
            };
            return self.stage_wait_with_observation(actor, next, true, deferrals);
        }
        if let Some((next, reset)) = self.turn51_wait_plan(actor) {
            let deferrals = if reset {
                WaitDeferrals::ResetOthers
            } else {
                WaitDeferrals::Set
            };
            return self.stage_wait_with_observation(actor, next, true, deferrals);
        }
        let candidates = self
            .saved_wait_candidates(actor)
            .ok_or("saved wait requires a ready own unit in the checked surface context")?;
        let saved = self
            .saved_move_state
            .as_ref()
            .ok_or("saved wait requires captured unit state")?;
        if let Some(mate) = self.saved_city_mate(saved, actor.slot) {
            return self.stage_wait_with_observation(actor, mate, false, WaitDeferrals::Set);
        }
        let saved = self.saved_move_state.as_mut().unwrap();
        saved.units[actor.slot].raw[7] |= 0x40;
        if !candidates
            .iter()
            .any(|candidate| candidate.unit != actor && !candidate.deferred)
        {
            // The native selector clears deferred flags and searches again
            // when it runs out of candidates. Retain the previous unit's
            // flag on the first retry if another ready unit can take focus.
            let previous = (candidates.len() > 1).then_some(actor.slot);
            clear_saved_deferrals(saved, previous);
        }
        Ok(())
    }

    fn turn56_opening(&self) -> bool {
        self.game.world.turn == 56
            && self.initializer().is_some_and(|init| {
                matches!(
                    init.knowledge_recipe,
                    ScenarioKnowledgeRecipe::SavedNavalAllocationV44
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

    fn turn57_opening(&self) -> bool {
        self.game.world.turn == 57
            && self.human == 4
            && self.game.world.research[4].target == 9
            && self.game.world.combat_rng.state() == 0x792c6113
            && self.initializer().is_some_and(|init| {
                matches!(
                    init.knowledge_recipe,
                    ScenarioKnowledgeRecipe::SavedNavalAllocationV50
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
            && self.saved_move_state.as_ref().is_some_and(|saved| {
                let area = saved.map_header.surface();
                saved.maps[0].visibility.get(3 * area + 270) == Some(&1)
            })
    }

    fn turn58_through_65_opening(&self) -> bool {
        let world = &self.game.world;
        self.human == 4
            && world.research[4].target == 9
            && self.initializer().is_some_and(|init| {
                matches!(
                    (world.turn, world.combat_rng.state(), init.knowledge_recipe),
                    (
                        58,
                        0x57d2c7c7,
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV56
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
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV98,
                    ) | (
                        59,
                        0xdc9d6c79,
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV61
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
                    ) | (
                        60,
                        0x8ac1430d,
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV67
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
                    ) | (
                        61,
                        0x4b4284f6,
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV74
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
                    ) | (
                        62,
                        0x7ffc9d63,
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV82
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
                    ) | (
                        63,
                        0x62b6c5e4,
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV89
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV90
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV91
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV92
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV93
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV94
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV95
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV96
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV97
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV98
                    ) | (
                        64,
                        0x7d62bba2,
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV94
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV95
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV96
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV97
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV98
                    ) | (
                        65,
                        0x50c31f06,
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV97
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV98
                    )
                )
            })
            && self.saved_move_state.as_ref().is_some_and(|saved| {
                let area = saved.map_header.surface();
                saved.maps[0].visibility.get(3 * area + 270) == Some(&1)
            })
    }

    fn stage_wait_with_observation(
        &mut self,
        actor: Entity,
        next: usize,
        allow_remote_barbarians: bool,
        deferrals: WaitDeferrals,
    ) -> Result<(), &'static str> {
        let mut staged = self
            .saved_move_state
            .clone()
            .ok_or("saved wait requires captured unit state")?;
        if !matches!(deferrals, WaitDeferrals::Unchanged) {
            staged.units[actor.slot].raw[7] |= 0x40;
        }
        if matches!(deferrals, WaitDeferrals::ResetOthers) {
            clear_replay_deferrals(&mut staged, Some(actor.slot));
        }
        if allow_remote_barbarians
            && (self.turn56_opening() || self.turn57_opening() || self.turn58_through_65_opening())
        {
            let observed = crate::saved_knowledge::unit_observation_with_turn56_naval_stack(
                &staged,
                &self.game.rules,
                next,
            )
            .map_err(|_| "checked saved wait differs from the native naval sighting")?;
            if next == 9 && self.turn56_opening() {
                self.game.world.map.known_improvements[3][270] = 1;
            }
            self.saved_move_state = Some(observed);
            return Ok(());
        }
        let observed = if allow_remote_barbarians {
            crate::saved_knowledge::unit_observation_with_remote_barbarians(
                &staged,
                &self.game.rules,
                next,
            )
        } else {
            crate::saved_knowledge::unit_observation_after(&staged, &self.game.rules, next, true)
        }
        .map_err(|_| {
            if allow_remote_barbarians {
                "checked saved wait cannot observe the next unit"
            } else {
                "saved city-stack wait cannot observe the next unit"
            }
        })?;
        if observed != staged {
            return Err(if allow_remote_barbarians {
                "checked saved wait changed captured observation"
            } else {
                "saved city-stack wait changed captured observation"
            });
        }
        self.saved_move_state = Some(staged);
        Ok(())
    }

    pub(super) fn reset_saved_deferrals(&mut self) {
        if let Some(saved) = &mut self.saved_move_state {
            clear_saved_deferrals(saved, None);
        }
    }

    fn reset_deferred_focus_after_exhaustion(&mut self, slot: usize) {
        let unit = &self.game.world.units[slot];
        if unit.moves_left != 0 {
            return;
        }
        if let Some(candidates) = self.saved_focus_candidates((unit.x, unit.y), false) {
            if candidates.iter().all(|unit| unit.deferred) {
                let previous = (!candidates.is_empty()).then_some(slot);
                if let Some(saved) = &mut self.saved_move_state {
                    clear_saved_deferrals(saved, previous);
                }
            }
        }
    }

    pub(super) fn install_saved_view(
        &mut self,
        projection: SavedMapKnowledge,
    ) -> Result<(), String> {
        let view = Self::prepare_saved_view(&self.game.world, self.human, projection)?;
        self.set_saved_view(view);
        Ok(())
    }

    pub(super) fn prepare_saved_view(
        world: &crate::WorldState,
        human: u8,
        projection: SavedMapKnowledge,
    ) -> Result<PreparedView, String> {
        if projection.civ != human
            || projection.width != world.map.stored_w
            || projection.height != world.map.stored_h
            || projection.tiles.len() != world.map.terrain.len()
        {
            return Err("saved human projection and world context differ".into());
        }
        let mut units = Vec::new();
        for saved in projection.units {
            let unit = world
                .units
                .get(saved.slot)
                .filter(|u| u.id != 0)
                .ok_or("saved human unit slot differs")?;
            if (unit.owner, unit.type_id, unit.x, unit.y)
                != (saved.owner, saved.type_id, saved.x, saved.y)
            {
                return Err("saved human unit context differs".into());
            }
            units.push(crate::player::UnitView {
                index: saved.slot,
                type_id: saved.type_id,
                owner: saved.owner,
                x: saved.x,
                y: saved.y,
                moves_left: if saved.owner == human {
                    unit.moves_left
                } else {
                    0
                },
                veteran: unit.veteran,
            });
        }
        let mut cities = BTreeMap::new();
        for saved in projection.cities {
            let city = world
                .cities
                .get(saved.slot)
                .filter(|c| c.city_id != 0)
                .ok_or("saved human city slot differs")?;
            if (city.owner, city.x, city.y) != (u16::from(saved.owner), saved.x, saved.y) {
                return Err("saved human city context differs".into());
            }
            cities.insert(
                saved.slot,
                (
                    city.city_id,
                    crate::player::CityView {
                        index: saved.slot,
                        name: saved.name,
                        owner: saved.owner,
                        x: saved.x,
                        y: saved.y,
                        size: u16::from(saved.size),
                        building: None,
                        shield_box: None,
                        output: None,
                    },
                ),
            );
        }
        let tiles = projection
            .tiles
            .iter()
            .enumerate()
            .map(|(i, t)| {
                t.map(|t| crate::player::TileView {
                    terrain: world.map.terrain[i],
                    river: world.map.river[i],
                    special: world.map.special[i],
                    road: t.improvements & 0x10 != 0,
                    rail: t.improvements & 0x20 != 0,
                })
            })
            .collect();
        Ok(PreparedView {
            initial: SavedInitialView { units },
            tiles,
            cities,
        })
    }

    pub(super) fn set_saved_view(&mut self, view: PreparedView) {
        self.known_tiles = view.tiles;
        self.known_cities = view.cities;
        self.saved_initial = Some(view.initial);
        self.collect_event_texts();
    }

    pub(super) fn keep_city_pass_view(
        &mut self,
        before: &crate::WorldState,
        civ: u8,
        summary: &crate::turn::TurnSummary,
    ) -> Result<(), String> {
        let world = &self.game.world;
        let saved = self
            .saved_move_state
            .as_ref()
            .ok_or("saved city view missing")?;
        let human_pass = civ == self.human;
        let turn57_discovery = human_pass
            && world.turn == 57
            && civ == 4
            && self.initializer().is_some_and(|init| {
                matches!(
                    init.knowledge_recipe,
                    ScenarioKnowledgeRecipe::SavedNavalAllocationV49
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
            && summary.discoveries.as_slice() == [(4, 1)];
        if human_pass
            && (!summary.discoveries.is_empty() && !turn57_discovery
                || !summary.events.is_empty()
                || world.free_research[usize::from(civ)] != 0)
        {
            return Err("saved city view requires a human pass without a pending choice".into());
        }
        if world.map != before.map
            || world.diplomacy != before.diplomacy
            || world.wonders[25] != before.wonders[25]
            || world.cities.len() != before.cities.len()
            || world.units.len() < before.units.len()
        {
            return Err("city pass changed saved observation inputs".into());
        }
        let same_city = |a: &crate::City, b: &crate::City| {
            a.name == b.name
                && (a.city_id, a.map_id, a.owner, a.x, a.y, a.known_to)
                    == (b.city_id, b.map_id, b.owner, b.x, b.y, b.known_to)
        };
        if !before
            .cities
            .iter()
            .zip(&world.cities)
            .all(|(a, b)| same_city(a, b))
        {
            return Err("city pass changed a city identity or discovery mask".into());
        }
        let checked_human_birth = human_pass
            && matches!(
                self.knowledge_recipe,
                ScenarioKnowledgeRecipe::SavedHumanProductionV1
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
            );
        let mut births = Vec::new();
        for (slot, unit) in world.units.iter().enumerate() {
            if let Some(old) = before.units.get(slot).filter(|unit| unit.id != 0) {
                if (
                    old.id,
                    old.owner,
                    old.type_id,
                    old.x,
                    old.y,
                    old.damage,
                    old.veteran,
                ) != (
                    unit.id,
                    unit.owner,
                    unit.type_id,
                    unit.x,
                    unit.y,
                    unit.damage,
                    unit.veteran,
                ) {
                    return Err("city pass changed an existing unit".into());
                }
            } else if unit.id != 0 {
                let at = world
                    .map
                    .stored_index(unit.x, unit.y)
                    .ok_or("city birth has invalid coordinates")?;
                let from_city = summary.city_accounts.iter().any(|(slot, _)| {
                    let city = &world.cities[*slot];
                    city.owner == u16::from(civ) && (city.x, city.y) == (unit.x, unit.y)
                });
                let known = self
                    .known_tiles
                    .get(at)
                    .ok_or("city birth is off the saved map")?;
                let covered_birth = if checked_human_birth {
                    known.is_some()
                        && summary.built.as_slice()
                            == [(usize::from(unit.home), crate::production::Built::Unit(slot))]
                        && self.game.rules.unit_domain(usize::from(unit.type_id)) == Some(0)
                        && unit.damage == 0
                        && !unit.veteran
                } else {
                    known.is_none()
                };
                if unit.owner != civ || !from_city || !covered_birth {
                    return Err("city pass created a unit outside the checked birth context".into());
                }
                births.push((slot, at));
            }
        }

        let mut observed = saved.clone();
        let checked_opponent_reset = matches!(
            self.knowledge_recipe,
            ScenarioKnowledgeRecipe::SavedOpponentWestwardV1
                | ScenarioKnowledgeRecipe::SavedNavalArrivalV1
                | ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV1
        ) && (world.turn, civ) == (47, 7);
        let checked_opponent_reset = checked_opponent_reset
            || matches!(
                self.knowledge_recipe,
                ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1
                    | ScenarioKnowledgeRecipe::SavedNavalAllocationV1
            ) && (world.turn, civ) == (48, 2);
        if human_pass || checked_opponent_reset {
            for (slot, unit) in world.units.iter().enumerate() {
                if unit.id == 0 || unit.owner != civ || births.iter().any(|&(born, _)| born == slot)
                {
                    continue;
                }
                let record = observed
                    .units
                    .get_mut(slot)
                    .ok_or("saved turn-start unit missing")?;
                if record.id() != unit.id || record.orders() != unit.orders {
                    return Err("saved unit context changed at turn start".into());
                }
                record.raw[10] = 0;
            }
        }
        let mut updated_world = world.clone();
        if matches!(
            self.knowledge_recipe,
            ScenarioKnowledgeRecipe::SavedOpponentStackV1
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
            crate::scenario::opponent_stack::record_city_births(
                &mut observed,
                &mut updated_world,
                &births,
            )?;
        }
        let human_production_city =
            if let (true, &[(slot, _)]) = (checked_human_birth, births.as_slice()) {
                let after = crate::saved_knowledge::unit_observation_after(
                    &observed,
                    &self.game.rules,
                    slot,
                    true,
                )
                .map_err(|error| error.to_string())?;
                if after != observed {
                    return Err("saved human city birth changed captured observation".into());
                }
                Some(usize::from(updated_world.units[slot].home))
            } else {
                None
            };
        for (slot, _) in &summary.city_accounts {
            updated_world.refresh_city_phase_memory(*slot)?;
            let city = &updated_world.cities[*slot];
            let record = observed
                .cities
                .get_mut(*slot)
                .ok_or("city memory slot missing")?;
            if record.city_id() != city.city_id {
                return Err("city memory reference differs from current city".into());
            }
            record.raw[11] = city.size as u8;
            record.raw[15..23].copy_from_slice(&city.known_sizes);
            if Some(*slot) == human_production_city {
                // The native human production tail at 0x4c748e clears overflow.
                updated_world.cities[*slot].shield_box = 0;
                record.raw[30..32].fill(0);
            }
        }
        if turn57_discovery {
            crate::scenario::snapshot::stage_turn57_discovery(
                before,
                &mut updated_world,
                &mut observed,
                &self.game.rules,
                summary,
            )?;
        }
        let projection = SavedMapKnowledge::read(&observed, self.human)?;
        let prepared = Self::prepare_saved_view(&updated_world, self.human, projection)?;
        self.game.world = updated_world;
        self.saved_move_state = Some(observed);
        self.set_saved_view(prepared);
        Ok(())
    }

    pub(super) fn keeps_city_view_for_opponent_order(&self, civ: u8, order: Order) -> bool {
        if !matches!(
            self.knowledge_recipe,
            ScenarioKnowledgeRecipe::SavedCityViewStagedRoundV1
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
        ) || self.saved_move_state.is_none()
        {
            return false;
        }
        match order {
            Order::SetProduction { .. } | Order::EndTurn | Order::SkipUnit { .. } => true,
            // Choosing a free advance can grant it immediately, affecting
            // units, wonders and the saved context.
            Order::SetResearch { .. } => self.game.world.free_research[usize::from(civ)] == 0,
            _ => false,
        }
    }

    pub(super) fn try_saved_opponent_order(
        &mut self,
        civ: u8,
        order: Order,
    ) -> Option<OrderResult> {
        let Order::FoundCity { unit } = order else {
            return self.try_saved_opponent_move(civ, order);
        };
        if !matches!(
            self.knowledge_recipe,
            ScenarioKnowledgeRecipe::SavedOpponentFoundingV1
                | ScenarioKnowledgeRecipe::SavedOpponentWestwardV1
                | ScenarioKnowledgeRecipe::SavedNavalArrivalV1
                | ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV1
        ) {
            return None;
        }
        let saved = self.saved_move_state.as_ref()?;
        let before = SavedMapKnowledge::read(saved, self.human).ok()?;
        let mut world = self.game.world.clone();
        let latest_witnessed_turn = match self.initializer().map(|init| init.knowledge_recipe) {
            Some(
                ScenarioKnowledgeRecipe::SavedNavalAllocationV92
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV93
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV94
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV95
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV96
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV97
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV98,
            ) => 63,
            Some(
                ScenarioKnowledgeRecipe::SavedNavalAllocationV75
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
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV91,
            ) => 61,
            Some(
                ScenarioKnowledgeRecipe::SavedNavalAllocationV60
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
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV74,
            ) => 59,
            Some(
                ScenarioKnowledgeRecipe::SavedNavalAllocationV52
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV53
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV54
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV55
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV56
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV57
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV58
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV59,
            ) => 57,
            Some(
                ScenarioKnowledgeRecipe::SavedNavalAllocationV34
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
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV51,
            ) => 54,
            Some(
                ScenarioKnowledgeRecipe::SavedNavalAllocationV24
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV25
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV26
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV27
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV28
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV29
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV30
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV31
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV32
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV33,
            ) => 52,
            Some(
                ScenarioKnowledgeRecipe::SavedNavalAllocationV13
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV14
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV15
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV16
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV17
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV18
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV19
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV20
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV21
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV22
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV23,
            ) => 51,
            _ => 50,
        };
        let allow_turn54_civ5 = self.initializer().is_some_and(|initializer| {
            matches!(
                initializer.knowledge_recipe,
                ScenarioKnowledgeRecipe::SavedNavalAllocationV37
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
        let allow_turn59_civ6 = self.initializer().is_some_and(|initializer| {
            matches!(
                initializer.knowledge_recipe,
                ScenarioKnowledgeRecipe::SavedNavalAllocationV63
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
        let (observed, city, tile) = crate::scenario::opponent_founding::stage(
            saved,
            &self.game.rules,
            &mut world,
            civ,
            unit,
            crate::scenario::opponent_founding::FoundingScope {
                latest_turn: latest_witnessed_turn,
                turn54_civ5: allow_turn54_civ5,
                turn59_civ6: allow_turn59_civ6,
            },
        )?;
        let after = SavedMapKnowledge::read(&observed, self.human).ok()?;
        let area = saved.map_header.surface();
        let offset = (usize::from(self.human) - 1) * area;
        let memory = offset..offset + area;
        let prior = &saved.maps[0].visibility[memory.clone()];
        let next = &observed.maps[0].visibility[memory];
        if before.tiles.get(tile)?.is_some()
            || before != after
            || !prior
                .iter()
                .zip(next)
                .enumerate()
                .all(|(i, (&old, &new))| new == if i == tile { (old & !3) | 2 } else { old })
        {
            return None;
        }
        let view = Self::prepare_saved_view(&world, self.human, after).ok()?;
        let result =
            self.game
                .commit_saved_view_order(world, civ, order, OrderResult::Founded(city));
        self.set_saved_view(view);
        self.saved_move_state = Some(observed);
        Some(result)
    }

    pub(super) fn try_saved_opponent_move(&mut self, civ: u8, order: Order) -> Option<OrderResult> {
        if !matches!(
            self.knowledge_recipe,
            ScenarioKnowledgeRecipe::SavedOpponentStackV1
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
            return None;
        }
        let (Some(saved), Order::Move { unit, to }) = (&self.saved_move_state, order) else {
            return None;
        };
        let before = SavedMapKnowledge::read(saved, self.human).ok()?;
        let moving = self.game.world.units.get(unit)?;
        for (x, y) in [(moving.x, moving.y), to] {
            let tile = self.game.world.map.stored_index(x, y)?;
            if before.tiles.get(tile)?.is_some() {
                return None;
            }
        }
        let mut world = self.game.world.clone();
        let is_combat = self.knowledge_recipe.checked_replay()
            && world
                .units
                .iter()
                .any(|u| u.id != 0 && u.owner != civ && (u.x, u.y) == to);
        let mut events = None;
        let city_recipe = matches!(
            self.knowledge_recipe,
            ScenarioKnowledgeRecipe::SavedOpponentCityCombatV1
                | ScenarioKnowledgeRecipe::SavedOpponentHutV1
                | ScenarioKnowledgeRecipe::SavedOpponentArmedStackV1
                | ScenarioKnowledgeRecipe::SavedOpponentArmedStackV2
                | ScenarioKnowledgeRecipe::SavedOpponentZoneV1
                | ScenarioKnowledgeRecipe::SavedOpponentFoundingV1
                | ScenarioKnowledgeRecipe::SavedOpponentWestwardV1
                | ScenarioKnowledgeRecipe::SavedNavalArrivalV1
                | ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1
                | ScenarioKnowledgeRecipe::SavedNavalAllocationV1
        );
        let city_before = world.city_at(to.0, to.1);
        let recipe = self
            .initializer()
            .map(|initializer| initializer.knowledge_recipe);
        let (observed, result) = if is_combat {
            events = self.game.events.clone();
            use crate::scenario::opponent_combat::CombatContext;
            let context = if matches!(
                recipe,
                Some(
                    ScenarioKnowledgeRecipe::SavedNavalAllocationV23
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
            ) {
                CombatContext::Turn52
            } else if matches!(
                recipe,
                Some(
                    ScenarioKnowledgeRecipe::SavedNavalAllocationV12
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
            ) {
                CombatContext::Turn51
            } else if city_recipe {
                CombatContext::StockCity
            } else {
                CombatContext::Land
            };
            let observed = crate::scenario::opponent_combat::stage(
                saved,
                &self.game.rules,
                &mut world,
                events.as_mut(),
                (civ, unit),
                to,
                context,
            )
            .ok()?;
            (observed, OrderResult::Attacked { won: true })
        } else {
            crate::scenario::opponent_stack::stage(
                saved,
                &self.game.rules,
                &mut world,
                civ,
                unit,
                to,
                if recipe == Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV98) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn65Civ5Arrival
                } else if matches!(
                    recipe,
                    Some(
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV95
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV96
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV97
                    )
                ) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn64Civ5Movement
                } else if matches!(
                    recipe,
                    Some(
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV91
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV92
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV93
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV94
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV95
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV96
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV97
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV98
                    )
                ) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn63Civ6Entry
                } else if recipe == Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV90) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn63Civ5Arrival
                } else if matches!(
                    recipe,
                    Some(
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV88
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV89
                    )
                ) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn63Civ2Arrival
                } else if matches!(
                    recipe,
                    Some(
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV86
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV87
                    )
                ) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn62Civ7East
                } else if recipe == Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV85) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn62Civ7FollowOn
                } else if recipe == Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV84) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn62Civ7West
                } else if recipe == Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV83) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn62Civ5Arrival
                } else if matches!(
                    recipe,
                    Some(
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV81
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV82
                    )
                ) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn62Civ2Arrival
                } else if matches!(
                    recipe,
                    Some(
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV79
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV80
                    )
                ) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn61Civ7FollowOn
                } else if recipe == Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV78) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn61Civ7East
                } else if recipe == Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV77) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn61Civ7West
                } else if recipe == Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV76) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn61Civ5Arrival
                } else if matches!(
                    recipe,
                    Some(
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV73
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
                ) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn61Civ2CityEntry
                } else if matches!(recipe, Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV71 | ScenarioKnowledgeRecipe::SavedNavalAllocationV72)) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn60Civ7Arrival
                } else if recipe == Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV70) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn60Civ7CityEntry
                } else if recipe == Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV69) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn60Civ6CityEntry
                } else if recipe == Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV68) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn60Civ5Movement
                } else if matches!(recipe, Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV66 | ScenarioKnowledgeRecipe::SavedNavalAllocationV67)) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn60Civ2CityEntry
                } else if matches!(recipe, Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV64 | ScenarioKnowledgeRecipe::SavedNavalAllocationV65)) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn59Civ7Arrival
                } else if matches!(recipe, Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV62 | ScenarioKnowledgeRecipe::SavedNavalAllocationV63)) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn59Civ5Movement
                } else if matches!(recipe, Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV58 | ScenarioKnowledgeRecipe::SavedNavalAllocationV59 | ScenarioKnowledgeRecipe::SavedNavalAllocationV60 | ScenarioKnowledgeRecipe::SavedNavalAllocationV61)) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn58Civ7Arrival
                } else if recipe == Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV57) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn58CityEntry
                } else if matches!(recipe, Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV55 | ScenarioKnowledgeRecipe::SavedNavalAllocationV56)) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn58Arrival
                } else if matches!(recipe, Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV53 | ScenarioKnowledgeRecipe::SavedNavalAllocationV54)) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn57Reinforcement
                } else if matches!(recipe, Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV51 | ScenarioKnowledgeRecipe::SavedNavalAllocationV52)) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn57West
                } else if matches!(recipe, Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV47 | ScenarioKnowledgeRecipe::SavedNavalAllocationV48 | ScenarioKnowledgeRecipe::SavedNavalAllocationV49 | ScenarioKnowledgeRecipe::SavedNavalAllocationV50)) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn56East
                } else if recipe == Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV46) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn56South
                } else if recipe == Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV45) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn56CityEntry
                } else if matches!(recipe, Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV42 | ScenarioKnowledgeRecipe::SavedNavalAllocationV43 | ScenarioKnowledgeRecipe::SavedNavalAllocationV44)) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn55SecondSouth
                } else if recipe == Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV41) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn55Arrival
                } else if matches!(recipe, Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV38 | ScenarioKnowledgeRecipe::SavedNavalAllocationV39 | ScenarioKnowledgeRecipe::SavedNavalAllocationV40)) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn54Arrival
                } else if matches!(recipe, Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV33 | ScenarioKnowledgeRecipe::SavedNavalAllocationV34 | ScenarioKnowledgeRecipe::SavedNavalAllocationV35 | ScenarioKnowledgeRecipe::SavedNavalAllocationV36 | ScenarioKnowledgeRecipe::SavedNavalAllocationV37)) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn54Entry
                } else if recipe == Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV32) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn53West
                } else if recipe == Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV31) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn53Arrival
                } else if matches!(
                    recipe,
                    Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV25 | ScenarioKnowledgeRecipe::SavedNavalAllocationV26 | ScenarioKnowledgeRecipe::SavedNavalAllocationV27 | ScenarioKnowledgeRecipe::SavedNavalAllocationV28 | ScenarioKnowledgeRecipe::SavedNavalAllocationV29 | ScenarioKnowledgeRecipe::SavedNavalAllocationV30)
                ) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn52Arrival
                } else if matches!(
                    recipe,
                    Some(
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV16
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
                ) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn51Civ7Retries
                } else if recipe == Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV15) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn51Civ7FollowUp
                } else if recipe == Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV14) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn51Civ7
                } else if matches!(
                    recipe,
                    Some(
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV11
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV12
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV13
                    )
                ) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn51Civ5
                } else if matches!(
                    recipe,
                    Some(
                        ScenarioKnowledgeRecipe::SavedNavalAllocationV6
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV7
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV8
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV9
                            | ScenarioKnowledgeRecipe::SavedNavalAllocationV10
                    )
                ) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn51Retries
                } else if recipe == Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV5) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn51East
                } else if recipe == Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV4) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn50Arrival
                } else if recipe == Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV3) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn50Road
                } else if recipe == Some(ScenarioKnowledgeRecipe::SavedNavalAllocationV2) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNavalTurn50
                } else if matches!(
                    self.knowledge_recipe,
                    ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV1
                ) {
                    crate::scenario::opponent_stack::StackMovement::StockRemoteNaval
                } else if matches!(
                    self.knowledge_recipe,
                    ScenarioKnowledgeRecipe::SavedOpponentWestwardV1
                        | ScenarioKnowledgeRecipe::SavedNavalArrivalV1
                ) {
                    crate::scenario::opponent_stack::StackMovement::StockWestward
                } else if matches!(
                    self.knowledge_recipe,
                    ScenarioKnowledgeRecipe::SavedOpponentZoneV1
                        | ScenarioKnowledgeRecipe::SavedOpponentFoundingV1
                ) {
                    crate::scenario::opponent_stack::StackMovement::StockZone
                } else if self.knowledge_recipe
                    == ScenarioKnowledgeRecipe::SavedOpponentArmedStackV2
                {
                    crate::scenario::opponent_stack::StackMovement::StockArmedTurn46
                } else if self.knowledge_recipe
                    == ScenarioKnowledgeRecipe::SavedOpponentArmedStackV1
                {
                    crate::scenario::opponent_stack::StackMovement::StockArmed
                } else if self.knowledge_recipe == ScenarioKnowledgeRecipe::SavedOpponentHutV1 {
                    crate::scenario::opponent_stack::StackMovement::StockHut
                } else if city_recipe
                    || self.knowledge_recipe == ScenarioKnowledgeRecipe::SavedOpponentContactV1
                {
                    crate::scenario::opponent_stack::StackMovement::StockContact
                } else if self.knowledge_recipe.checked_replay() {
                    crate::scenario::opponent_stack::StackMovement::Extended
                } else {
                    crate::scenario::opponent_stack::StackMovement::City
                },
            )
            .ok()?
        };
        let after = SavedMapKnowledge::read(&observed, self.human).ok()?;
        let area = saved.map_header.surface();
        let offset = (usize::from(self.human) - 1) * area;
        let memory = offset..offset + area;
        let prior_memory = &saved.maps[0].visibility[memory.clone()];
        let new_memory = &observed.maps[0].visibility[memory];
        let memory_matches = if city_recipe
            && is_combat
            && city_before.is_some()
            && world.city_at(to.0, to.1).is_none()
        {
            let tile = world.map.stored_index(to.0, to.1)?;
            prior_memory
                .iter()
                .zip(new_memory)
                .enumerate()
                .all(|(i, (&prior, &new))| new == if i == tile { prior & !3 } else { prior })
        } else {
            prior_memory == new_memory
        };
        if before != after || !memory_matches {
            return None;
        }
        let view = Self::prepare_saved_view(&world, self.human, after).ok()?;
        if is_combat {
            self.game.events = events;
        }
        let result = self.game.commit_saved_view_order(world, civ, order, result);
        self.set_saved_view(view);
        self.saved_move_state = Some(observed);
        Some(result)
    }

    pub(super) fn finish_saved_movement(&mut self) {
        if self.saved_move_state.take().is_some() {
            self.saved_initial = None;
        }
    }

    pub(super) fn try_saved_view_order(
        &mut self,
        order: Order,
    ) -> Result<Option<OrderResult>, &'static str> {
        let Some(saved) = &self.saved_move_state else {
            return Ok(None);
        };
        let refused = "the saved-view movement phase cannot resolve that order";
        let checked_replay = self.knowledge_recipe.checked_replay();
        let mut world;
        let mut handled_deferral_reset = false;
        let (observed, result) = match order {
            Order::Move { unit, to } => {
                let index = self
                    .game
                    .world
                    .map
                    .stored_index(to.0, to.1)
                    .ok_or(refused)?;
                if self.known_tiles.get(index).is_none_or(Option::is_none) {
                    return Err(refused);
                }
                world = self.game.world.clone();
                use crate::scenario::snapshot::LandMoveObservation;
                let observation = if matches!(
                    self.knowledge_recipe,
                    ScenarioKnowledgeRecipe::SavedRemoteNavalStackV1
                        | ScenarioKnowledgeRecipe::SavedNavalAllocationV1
                ) {
                    LandMoveObservation::RemoteNaval
                } else if checked_replay {
                    LandMoveObservation::Checked
                } else {
                    LandMoveObservation::Legacy
                };
                let step = crate::scenario::snapshot::stage_saved_land_move(
                    saved,
                    &self.game.rules,
                    &mut world,
                    unit,
                    to,
                    observation,
                    self.saved_city_stack_move(saved, unit, to, index),
                );
                (step, OrderResult::Moved)
            }
            Order::SkipUnit { unit } => {
                let actor = Entity {
                    slot: unit,
                    id: self.game.world.units.get(unit).ok_or(refused)?.id,
                };
                let field_mate = self.checked_field_stack_order(actor).map(|(mate, _)| mate);
                let follow_on = self.checked_field_follow_on_next(actor);
                handled_deferral_reset = unit == 6 && follow_on.is_some();
                world = self.game.world.clone();
                use crate::scenario::snapshot::SavedSkipObservation;
                let observation = if (field_mate.is_some() || follow_on.is_some())
                    && (self.turn56_opening()
                        || self.turn57_opening()
                        || self.turn58_through_65_opening())
                {
                    SavedSkipObservation::Turn56NavalSighting
                } else if field_mate.is_some()
                    || follow_on.is_some()
                    || self.turn51_skip_next(unit).is_some()
                {
                    SavedSkipObservation::Unchanged
                } else {
                    SavedSkipObservation::Ordinary
                };
                let step = crate::scenario::snapshot::stage_saved_unit_skip(
                    saved,
                    &self.game.rules,
                    &mut world,
                    unit,
                    checked_replay,
                    field_mate.or_else(|| self.saved_city_mate(saved, unit)),
                    observation,
                )
                .map(|mut observed| {
                    if handled_deferral_reset {
                        clear_replay_deferrals(&mut observed, None);
                    }
                    observed
                });
                (step, OrderResult::Skipped)
            }
            Order::SetResearch { .. }
                if self.knowledge_recipe == ScenarioKnowledgeRecipe::SavedNavalAllocationV1
                    && matches!(self.decision, Some(Decision::Research { .. }))
                    && self.game.world.free_research[usize::from(self.human)] == 0 =>
            {
                let before = &self.game.world;
                world = before.clone();
                let result = world.apply_order(&self.game.rules, None, self.human, order);
                if result != OrderResult::ResearchSet {
                    return Ok(None);
                }
                let mut updated = saved.clone();
                let civ = usize::from(self.human);
                let turn57_city_tail = (world.turn, civ) == (57, 4)
                    && self.initializer().is_some_and(|init| {
                        matches!(
                            init.knowledge_recipe,
                            ScenarioKnowledgeRecipe::SavedNavalAllocationV49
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
                    && before.research[civ]
                        == (tot_kit::ResearchState {
                            acquired: 2,
                            ..Default::default()
                        })
                    && saved.research[civ] == before.research[civ]
                    && before.map.owner.get(467) == Some(&4)
                    && saved.maps[0].tile_fields.get(2807) == Some(&64)
                    && before.combat_rng.state() == 0xf70ad490
                    && world.combat_rng == before.combat_rng;
                if turn57_city_tail {
                    // The native city callback resumes after choice. Its
                    // witnessed pollution check consumes one draw and changes
                    // no tile, unit or city record for these five choices.
                    world.combat_rng.rand();
                }
                updated.research[civ] = world.research[civ];
                (Ok(updated), result)
            }
            Order::SetRates { .. }
            | Order::QuotedProduction { .. }
            | Order::ToggleWorker { .. }
            | Order::BuyProduction { .. }
                if checked_replay && self.decision.is_none() =>
            {
                let before = &self.game.world;
                world = before.clone();
                let result = world.apply_order(&self.game.rules, None, self.human, order);
                if !matches!(
                    (order, &result),
                    (Order::SetRates { .. }, OrderResult::RatesSet)
                        | (Order::QuotedProduction { .. }, OrderResult::ProductionSet)
                        | (Order::ToggleWorker { .. }, OrderResult::CitizensSet)
                        | (Order::BuyProduction { .. }, OrderResult::ProductionBought)
                ) || world.map != before.map
                    || world.units != before.units
                    || world.cities.len() != before.cities.len()
                    || world.cities.iter().zip(&before.cities).any(|(city, old)| {
                        (city.size, city.known_to, city.known_sizes)
                            != (old.size, old.known_to, old.known_sizes)
                    })
                {
                    return Ok(None);
                }
                let mut updated = saved.clone();
                match order {
                    Order::SetRates { science, tax } => {
                        updated.science_rates[usize::from(self.human)] = science;
                        updated.tax_rates[usize::from(self.human)] = tax;
                    }
                    Order::QuotedProduction { city, .. } | Order::BuyProduction { city, .. } => {
                        let world_city = &world.cities[city];
                        let record = updated.cities.get_mut(city).ok_or(refused)?;
                        if record.city_id() != world_city.city_id {
                            return Err(refused);
                        }
                        record.raw[30..32].copy_from_slice(&world_city.shield_box.to_le_bytes());
                        record.raw[59] = world_city.building as u8;
                        if matches!(order, Order::BuyProduction { .. }) {
                            updated.treasury[usize::from(self.human)] =
                                world.treasury[usize::from(self.human)];
                        }
                    }
                    Order::ToggleWorker { city, .. } => {
                        let world_city = &world.cities[city];
                        let record = updated.cities.get_mut(city).ok_or(refused)?;
                        if record.city_id() != world_city.city_id {
                            return Err(refused);
                        }
                        record.raw[24..28].copy_from_slice(&world_city.specialists.to_le_bytes());
                        record.raw[50..54].copy_from_slice(&world_city.worked.to_le_bytes());
                    }
                    _ => unreachable!(),
                }
                (Ok(updated), result)
            }
            _ => return Ok(None),
        };
        let observed = observed.map_err(|_| refused)?;
        let projection = SavedMapKnowledge::read(&observed, self.human).map_err(|_| refused)?;
        let view = Self::prepare_saved_view(&world, self.human, projection).map_err(|_| refused)?;
        let result = self
            .game
            .commit_saved_view_order(world, self.human, order, result);
        self.set_saved_view(view);
        self.saved_move_state = Some(observed);
        match order {
            Order::SkipUnit { unit } | Order::Move { unit, .. } if !handled_deferral_reset => {
                self.reset_deferred_focus_after_exhaustion(unit);
            }
            _ => {}
        }
        Ok(Some(result))
    }
}

fn clear_replay_deferrals(saved: &mut tot_kit::SaveFile, except: Option<usize>) {
    for slot in TURN51_AND_52_READY_SLOTS {
        if Some(slot) != except {
            saved.units[slot].raw[7] &= !0x40;
        }
    }
}

fn clear_saved_deferrals(saved: &mut tot_kit::SaveFile, except: Option<usize>) {
    for (slot, unit) in saved.units.iter_mut().enumerate() {
        if unit.id() != 0 && Some(slot) != except {
            unit.raw[7] &= !0x40;
        }
    }
}

#[cfg(test)]
mod tests;
