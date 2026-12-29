//! `tot-kit` — Civilization II: Test of Time data-format readers and writers.
//!
//! Every reader documents what is *proven* (verified against the local install
//! and recorded in `docs/evidence/`) versus what is still open. Writers must
//! round-trip through the original game before they count as done (T1-8).
//!
//! Provenance: layout findings live in `docs/evidence/README.md`; the external
//! structural spec is Mercator's Apolyton thread (see `docs/plan.md` §7).

mod coverage;
mod events;
mod labels;
mod mp;
pub mod old_save;
mod pedia;
mod rules;
pub mod sav;
pub mod saved_events;

pub use coverage::{MapRecords, TotppSection};
pub use events::{
    parse_events, parse_events_apart, parse_events_as_original, Command, Event, EventError,
    EventFile, Value, LOCATION_MAPS, MODIFIERS,
};
pub use labels::{Labels, MONTH_LABEL};
pub use mp::{parse_mp, parse_mp_file, MpFormat, MpMap};
pub use pedia::{Pedia, PediaEntry, PediaSection};
pub use rules::{
    advance_id, emit_rules, parse_rules, KnownAdvances, RuleSections, Rules, Section, TechDef,
    WonderDef, ADVANCE_IDS, MOST_ADVANCES,
};
pub use sav::{
    civ_names_from, emit_sav, latin1, parse_sav, parse_sav_file, CalendarSettings, CityRecord,
    CivNames, LeaderGroups, MapBlock, MapHeader, ResearchSettings, ResearchState, SavEditor,
    SavError, SaveFile, SavedAiState, SavedShip, SavedWarming, ScenarioObjectives, UnitRecord,
    MAGIC, OFF_CIV_NAMES, OFF_CIV_PROPS, OFF_GAME, OFF_MENU, OFF_TECH, OFF_TRANSPORTERS,
    OFF_TRANSPORT_REL, OFF_UNKNOWN_288, OFF_WONDERS,
};
