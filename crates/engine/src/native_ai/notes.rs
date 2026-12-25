//! Live callers of the native AI and plan tables, outside strategy and the unit decision.

use crate::ai_ferry::notes::{plan_clear, plan_note};
use crate::ai_ferry::AiSlot;
use crate::WorldState;

impl WorldState {
    pub(crate) fn with_native_ai_notes(
        &mut self,
        civ: u8,
        update: impl FnOnce(&mut Self, &mut [AiSlot; 48]),
    ) {
        let Some(ai) = self.native_ai.as_ref().filter(|ai| ai.runs_civ(civ)) else {
            return;
        };
        let owner = usize::from(civ);
        let mut notes = ai.tables[owner].notes;
        update(self, &mut notes);
        self.native_ai.as_mut().unwrap().tables[owner].notes = notes;
    }

    fn with_native_plan_notes(&mut self, civ: u8, update: impl FnOnce(&Self, &mut [AiSlot; 16])) {
        let Some(ai) = self.native_ai.as_ref().filter(|ai| ai.runs_civ(civ)) else {
            return;
        };
        let owner = usize::from(civ);
        let mut notes = ai.plans[owner].notes;
        update(self, &mut notes);
        self.native_ai.as_mut().unwrap().plans[owner].notes = notes;
    }

    pub(crate) fn note_city_capture(&mut self, civ: u8, (x, y): (u16, u16)) {
        self.with_native_plan_notes(civ, |world, notes| {
            plan_clear(world, notes, 5, (i32::from(x), i32::from(y)), 4);
        });
    }

    pub(crate) fn note_submarine_contact(&mut self, civ: u8, at: (i32, i32)) {
        self.with_native_plan_notes(civ, |world, notes| {
            plan_clear(world, notes, 0x12, at, 3);
            plan_note(notes, at, 0, 0x12, 2);
        });
    }
}

impl super::NativeAi {
    fn runs_civ(&self, civ: u8) -> bool {
        civ < 8 && self.civs >> civ & 1 != 0
    }
}
