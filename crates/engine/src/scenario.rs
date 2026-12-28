//! Experimental scenario entry (decision 0008, owner 2026-11-18).
//!
//! A scenario or classic save is booted into a fresh engine turn for human
//! play. This is **not** admission under `docs/scenario-entry-contract.md`:
//! [`preflight`] lists every gap the engine knows about so the player sees it
//! before starting, and files the decoders cannot frame are rejected.
use crate::WorldState;
use tot_kit::{EventFile, Rules};

pub(crate) mod opponent_combat;
pub(crate) mod opponent_founding;
pub(crate) mod opponent_stack;
pub mod snapshot;

/// Lowercase hex of `bytes` (checkpoint-safe encoding of free text).
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Inverse of [`hex`]; `None` on odd length or a non-hex digit.
pub fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(text.get(i..i + 2)?, 16).ok())
        .collect()
}

impl WorldState {
    /// The civilization still has a unit or a city.
    pub fn civ_alive(&self, civ: u8) -> bool {
        self.units.iter().any(|u| u.id != 0 && u.owner == civ)
            || self
                .cities
                .iter()
                .any(|c| c.city_id != 0 && (c.owner & 0x0F) as u8 == civ)
    }
}

/// One playable civilization of a scenario.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenarioCiv {
    pub civ: u8,
    pub name: String,
    pub units: usize,
    pub cities: usize,
    /// The file marks this civilization as human-played.
    pub human_in_file: bool,
}

/// What the player sees before an experimental scenario starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preflight {
    pub turn: i16,
    pub year: i16,
    /// The starting date as the original computes it (#330); `None` when
    /// the calendar is not located.
    pub date: Option<(i32, crate::calendar::DateStyle)>,
    /// The date the scenario ends on, as the original's briefing prints it (#875); `None`
    /// without a limit of turns.
    pub ends: Option<(i32, crate::calendar::DateStyle)>,
    pub width: usize,
    pub height: usize,
    pub civs: Vec<ScenarioCiv>,
    /// Plain-language gaps, most important first.
    pub gaps: Vec<String>,
}

/// The units and cities that live on other maps than the first.
pub(crate) fn lives_elsewhere(sav: &tot_kit::SaveFile) -> (usize, usize) {
    // Live records only: dead slots carry fill in their map byte.
    let units = (sav.units.iter()).filter(|u| u.map_id() != 0 && u.id() != 0);
    let cities = (sav.cities.iter()).filter(|c| c.map_id() != 0 && c.city_id() != 0);
    (units.count(), cities.count())
}

/// What that means where cities are missing: no city at all on the map that is played, or whose cities are all elsewhere.
fn cities_elsewhere(sav: &tot_kit::SaveFile, world: &crate::WorldState) -> String {
    let has = |civ: u8, played: bool| {
        (sav.cities.iter())
            .any(|c| c.city_id() != 0 && c.owner() as u8 & 15 == civ && (c.map_id() == 0) == played)
    };
    if (1..8).any(|c| has(c, false)) && !(1..8).any(|c| has(c, true)) {
        return ". No city of any civilization stands on the map that is played".into();
    }
    let gone: Vec<&str> = (1..8u8)
        .filter(|&c| has(c, false) && !has(c, true))
        .filter_map(|c| world.civs.iter().find(|v| v.id == c))
        .map(|v| v.plural.trim())
        .collect();
    match gone.split_last() {
        None => String::new(),
        Some((last, [])) => format!(". Without any city here: the {last}"),
        Some((last, others)) => {
            format!(
                ". Without any city here: the {} and the {last}",
                others.join(", the ")
            )
        }
    }
}

/// Triggers the engine fires today (turn loop, battles, captures; NOSCHISM where a computer civ
/// that loses its capital would split in civil war).
pub const FIRED_TRIGGERS: [&str; 12] = [
    "TURN",
    "TURNINTERVAL",
    "RANDOMTURN",
    "UNITKILLED",
    "CITYTAKEN",
    "CHECKFLAG",
    "RECEIVEDTECHNOLOGY",
    "SCENARIOLOADED",
    "NOSCHISM",
    "CITYPRODUCTION",
    "CITYDESTROYED",
    "BRIBEUNIT",
];
/// Actions and modifiers that change the game today.
pub const APPLIED_ACTIONS: [&str; 21] = [
    "ENDGAME",
    "CHANGEMONEY",
    "CREATEUNIT",
    "MOVEUNIT",
    "DESTROYACIVILIZATION",
    "GIVETECHNOLOGY",
    "TAKETECHNOLOGY",
    "CHANGETERRAIN",
    "MAKEAGGRESSION",
    "DELAY",
    "JUSTONCE",
    "FLAG",
    "CONTINUOUS",
    "RANDOMIZE",
    "INCAPITAL",
    "COLLAPSE",
    "NOCOLLAPSE",
    "NEGOTIATOR",
    "MODIFYREPUTATION",
    "BESTOWIMPROVEMENT",
    "ENABLETECHNOLOGY",
];

/// Actions the original knows and this engine does not do.
const KNOWN_TO_THE_ORIGINAL: [&str; 4] =
    ["TRANSPORT", "ENDGAMEOVERRIDE", "DELAYPERFLAG", "ADVTEXT"];
/// Triggers the same, but for NEGOTIATION.
const TRIGGERS_OF_THE_ORIGINAL: [&str; 1] = ["ALPHACENTAURIARRIVAL"];

pub mod phase;

fn summarize(list: &mut Vec<(String, usize)>, key: &str) {
    match list.iter_mut().find(|(k, _)| k == key) {
        Some((_, n)) => *n += 1,
        None => list.push((key.to_string(), 1)),
    }
}

fn counted(list: &[(String, usize)]) -> String {
    list.iter()
        .map(|(k, n)| {
            if *n == 1 {
                k.clone()
            } else {
                format!("{k} ×{n}")
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// Event gaps: triggers that never fire and actions that do nothing.
pub fn event_gaps(events: &EventFile) -> Vec<String> {
    event_gaps_on(events, false)
}

fn event_gaps_on(events: &EventFile, all_maps: bool) -> Vec<String> {
    let mut triggers = Vec::new();
    // Triggers whose game event the engine cannot produce yet.
    let mut missing_feature = Vec::new();
    let mut actions = Vec::new();
    // Words that are nothing to the original either (native: `tools/event_misspelt_check.py`).
    let (mut no_trigger, mut no_action) = (Vec::new(), Vec::new());
    let mut other_map = 0;
    let mut aggression = 0;
    let mut media = 0;
    let mut endings = 0;
    for e in &events.events {
        // Both halves of an @AND event must fire.
        for half in std::iter::once(&e.trigger).chain(&e.and) {
            let t = half.keyword.to_ascii_uppercase();
            // A NEGOTIATION without actions forbids talks and does nothing else; that is done
            // (`crate::negotiation`). Actions would run at a question the engine does not put.
            // Nor is a war on nobody in particular one, in the original neither (`tools/event_rules_check.py`).
            let idle = |a: &tot_kit::Command| {
                let whom = a.param("whom").and_then(|v| v.word());
                a.keyword == "MAKEAGGRESSION"
                    && whom.is_some_and(|w| w.eq_ignore_ascii_case("ANYBODY"))
            };
            if t == "NEGOTIATION" && e.actions.iter().all(idle) {
                continue;
            }
            if !FIRED_TRIGGERS.contains(&t.as_str()) {
                let list = match t.as_str() {
                    "NEGOTIATION" => &mut missing_feature,
                    t if TRIGGERS_OF_THE_ORIGINAL.contains(&t) => &mut triggers,
                    _ => &mut no_trigger,
                };
                summarize(list, &t);
            }
        }
        for a in &e.actions {
            let k = a.keyword.to_ascii_uppercase();
            if !all_maps
                && k == "CHANGETERRAIN"
                && a.param("map").and_then(|v| v.number()).unwrap_or(0) != 0
            {
                other_map += 1;
            }
            if k == "MAKEAGGRESSION" {
                aggression += 1;
            }
            if k == "ENDGAME"
                && a.param("endscreens")
                    .and_then(|v| v.word())
                    .is_some_and(|v| {
                        ["yes", "on", "true"]
                            .iter()
                            .any(|w| v.eq_ignore_ascii_case(w))
                    })
            {
                endings += 1;
            }
            match k.as_str() {
                // Shown to the player since #326.
                "TEXT" => {}
                k if APPLIED_ACTIONS.contains(&k) => {}
                // A file argument (PLAYWAVEFILE's sound) read as a keyword.
                k if k.contains('.') => {}
                // CREATEUNIT's coordinate block.
                "LOCATIONS" | "ENDLOCATIONS" => {}
                // Sounds are the clients' (#322).
                "PLAYCDTRACK" | "DONTPLAYWONDERS" | "PLAYWAVEFILE" => {}
                "PLAYAVIFILE" => media += 1,
                // A trigger, not an action: the original's parser passes over the word here
                // (docs/evidence/no-schism.json).
                "NOSCHISM" => {}
                // Done in a game on all maps (`tools/event_ways_check.py`).
                "TRANSPORT" | "DELAYPERFLAG" if all_maps => {}
                k if KNOWN_TO_THE_ORIGINAL.contains(&k) => summarize(&mut actions, k),
                _ => summarize(&mut no_action, &k),
            }
        }
    }
    let mut gaps = Vec::new();
    if !triggers.is_empty() {
        gaps.push(format!(
            "Events that never fire (trigger not supported): {}",
            counted(&triggers)
        ));
    }
    if !missing_feature.is_empty() {
        gaps.push(format!(
            "Events that never fire because there is no diplomacy yet: {}",
            counted(&missing_feature)
        ));
    }
    if !actions.is_empty() {
        gaps.push(format!(
            "Event actions that do nothing yet: {}",
            counted(&actions)
        ));
    }
    if !no_trigger.is_empty() {
        gaps.push(format!(
            "Events that never happen, in the original neither, for it does not know their trigger: {}",
            counted(&no_trigger)
        ));
    }
    if !no_action.is_empty() {
        gaps.push(format!(
            "Words in the events that the original passes over too, misspelt mostly: {}",
            counted(&no_action)
        ));
    }
    let plural = |n: usize| if n == 1 { "" } else { "s" };
    if other_map > 0 {
        gaps.push(format!(
            "CHANGETERRAIN on maps other than 0 does nothing ({other_map} action{})",
            plural(other_map)
        ));
    }
    if aggression > 0 {
        gaps.push(format!(
            "MAKEAGGRESSION declares war and applies a human party's treaty-break consequences, but the original's notices of them are not shown ({aggression} action{})",
            plural(aggression)
        ));
    }
    if media > 0 {
        gaps.push(format!(
            "Event videos are not played ({media} action{})",
            plural(media)
        ));
    }
    if endings > 0 {
        gaps.push(format!(
            "ENDGAME ends the game, but the original ending and scoring screens are not available ({endings} action{})",
            plural(endings)
        ));
    }
    if !events.unknown_keywords.is_empty() {
        let mut k = events.unknown_keywords.clone();
        k.sort();
        k.dedup();
        gaps.push(format!("Unrecognized event keywords: {}", k.join(", ")));
    }
    gaps
}

/// A file "Save as scenario" wrote (`0x45f9b6` sets flag 0x40, any other save clears it at
/// `0x45fb72`): a new game begins from it.
const SCENARIO_FILE: u16 = 0x40;
/// A scenario being played. The loader sets it for a scenario file too.
const SCENARIO_GAME: u16 = 0x80;

/// The preflight's gap about the opponents. It does not hold for the policy `original-units-1`.
pub const ENGINE_OPPONENTS: &str =
    "Opponents are played by the engine AI, not the original AI's saved plans";

/// A file "Save as scenario" wrote: a new game begins from it.
pub fn is_scenario_file(sav: &tot_kit::SaveFile) -> bool {
    sav.research_settings.flags & SCENARIO_FILE != 0
}

/// The file is a save of a scenario being played, not a scenario file (#874).
pub fn is_scenario_save(sav: &tot_kit::SaveFile) -> bool {
    sav.research_settings.flags & (SCENARIO_FILE | SCENARIO_GAME) == SCENARIO_GAME
}

/// Why a save cannot resume its saved round with `human` as the player (#197, #874;
/// evidence §Saved round position), or `None` when it can. The original's
/// single-player loader (civ2.bak 0x461d10..0x461d6c) restarts its civ loop
/// at the player's civilization, skips that civ's turn-start step and the
/// round's turn-start events, and runs later civilizations as usual. That holds for a
/// scenario being played as for any other save. A scenario file goes through the same loader,
/// but beginning it sets the restart word (`0x4189d4`), so the player's turn-start step does run.
///
/// The events that a scenario's save carries are a question of their own:
/// [`saved_events_blocker`].
pub fn resume_blocker(sav: &tot_kit::SaveFile, rules: &Rules, human: u8) -> Option<String> {
    if sav.research_settings.flags & SCENARIO_FILE != 0 {
        Some(
            "a scenario file begins a new game; only a save of a game holds a turn to resume"
                .into(),
        )
    } else if is_scenario_save(sav) && sav.version != 0x32 {
        Some("the save is in ToTPP's extended format, whose own sections and script state are not read".into())
    } else if sav.multiplayer != 0 {
        Some("multiplayer saves resume at the active civilization, which is not modelled".into())
    } else if sav.player_civ != human || sav.human_mask != 1 << human {
        Some(format!(
            "the file's player is civilization {} (human mask {:#04x})",
            sav.player_civ, sav.human_mask
        ))
    } else if rules.road_multiplier().unwrap_or(3) != 3 {
        Some("its Rules use a road multiplier other than 3, so spent movement does not map onto the engine's thirds".into())
    } else {
        None
    }
}

/// Why the events a scenario's save carries cannot go on in the engine, which plays `events`,
/// the file beside it; `None` when they can. The original goes on with the save's own records
/// (`0x461de7..0x4622db`) and the marks in them. The one-time events that have happened are taken
/// over ([`crate::events::EventEngine`]); what else a record may hold is refused by name.
/// Other saves keep their older rule: their events start anew.
pub fn saved_events_blocker(sav: &tot_kit::SaveFile, events: Option<&EventFile>) -> Option<String> {
    let records = sav.events.as_ref().filter(|_| is_scenario_save(sav))?;
    let events = events.map_or(&[][..], |f| &f.events);
    if records.iter().any(|r| r.trigger == 0) {
        return Some("the save's event flags (@INITFLAG) are not read".into());
    }
    if events.iter().any(|e| e.and.is_some()) {
        return Some("the scenario uses @AND, whose half-met events in a save are not read".into());
    }
    let delays = |e: &tot_kit::Event| {
        e.actions
            .iter()
            .any(|a| a.keyword.eq_ignore_ascii_case("DELAY"))
    };
    if events.iter().any(delays) {
        return Some("the scenario uses DELAY, whose waiting events in a save are not read".into());
    }
    if records.len() != events.len() {
        return Some(format!(
            "the save carries {} events of its own, the scenario's event file {}",
            records.len(),
            events.len()
        ));
    }
    let kind = |e: &tot_kit::Event| tot_kit::saved_events::trigger_bit(&e.trigger.keyword);
    if records
        .iter()
        .zip(events)
        .any(|(r, e)| kind(e) != Some(r.trigger))
    {
        return Some("the save's own events differ from the scenario's event file".into());
    }
    None
}

/// The parts a unit of movement has in a scenario save's spent bytes: 3, or for rules with ToTPP's
/// movement multipliers (`@COSMIC2`, `RoadMultiplier, 1,3` and its like) the least number that all
/// their denominators divide. File evidence: 15 in the installed Fall of Rome autosaves, whose road
/// steps cost 5. `civ2.bak` knows no such rows.
pub(crate) fn movement_unit(rules: &Rules) -> u32 {
    let gcd = |mut a: u32, mut b: u32| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    };
    let rows = rules.section("COSMIC2").map_or(&[][..], |s| &s.rows);
    rows.iter()
        .filter(|r| {
            r.first().is_some_and(|name| {
                ["Road", "Railroad", "River", "Alpine"]
                    .iter()
                    .any(|k| name.trim() == format!("{k}Multiplier"))
            })
        })
        .filter_map(|r| r.get(2)?.trim().parse::<u32>().ok())
        .filter(|n| (1..=60).contains(n))
        .fold(3, |unit, n| unit / gcd(unit, n) * n)
}

/// What a saved spent byte leaves of `full` thirds, in thirds. Engine policy where the parts do not
/// divide: rounded down, but a unit that can still move keeps a third.
pub(crate) fn saved_moves_left(full: u32, spent: u8, unit: u32) -> u32 {
    let left = (full * unit / 3).saturating_sub(u32::from(spent));
    (left * 3 / unit).max(u32::from(left > 0))
}

/// How a game starts from a file: in its saved round, or with a fresh engine turn.
pub(crate) fn start_mode(
    sav: &tot_kit::SaveFile,
    rules: &Rules,
    events: Option<&EventFile>,
    human: u8,
) -> crate::human::ScenarioStartMode {
    if resume_blocker(sav, rules, human).is_none() && saved_events_blocker(sav, events).is_none() {
        crate::human::ScenarioStartMode::SavedRound
    } else {
        crate::human::ScenarioStartMode::FreshTurn
    }
}

/// Eligibility for the experimental saved-initial-view recipe, not native
/// admission. Startup-event contexts keep their existing schema-1 recipe.
pub fn saved_view_blocker(
    sav: &tot_kit::SaveFile,
    rules: &Rules,
    events: Option<&EventFile>,
    human: u8,
) -> Option<String> {
    if !(1..8).contains(&human) {
        return Some("saved view requires a player civilization from 1 to 7".into());
    }
    if let Some(reason) =
        resume_blocker(sav, rules, human).or_else(|| saved_events_blocker(sav, events))
    {
        return Some(reason);
    }
    // Music and wonder films leave the saved view alone.
    let unseen = |a: &tot_kit::Command| {
        ["PLAYCDTRACK", "PLAYWAVEFILE", "DONTPLAYWONDERS", "JUSTONCE"]
            .iter()
            .any(|k| a.keyword.eq_ignore_ascii_case(k))
    };
    if events.is_some_and(|f| {
        f.events.iter().any(|e| {
            std::iter::once(&e.trigger)
                .chain(&e.and)
                .any(|t| t.keyword.eq_ignore_ascii_case("SCENARIOLOADED"))
                && !e.actions.iter().all(unseen)
        })
    }) {
        return Some("startup events keep the legacy experimental view recipe".into());
    }
    let projection = match crate::saved_knowledge::SavedMapKnowledge::read(sav, human) {
        Ok(p) => p,
        Err(e) => return Some(e),
    };
    let own_units = sav
        .units
        .iter()
        .filter(|u| u.id() != 0 && u.owner() == human)
        .count();
    let own_cities = sav
        .cities
        .iter()
        .filter(|c| c.city_id() != 0 && c.owner() == u16::from(human))
        .count();
    if projection.units.iter().filter(|u| u.owner == human).count() != own_units
        || projection
            .cities
            .iter()
            .filter(|c| c.owner == human)
            .count()
            != own_cities
    {
        return Some(
            "stored map knowledge does not show all of the player's own live entities".into(),
        );
    }
    None
}

/// The first line about a file of an older edition (`tot_kit::old_save`).
pub const CONVERTED: &str = "Converted by ToTEngine from an older edition's file, which the original Test of Time refuses. It is played by Test of Time's rules, so the balance can differ";

/// Inspect scenario bytes for experimental entry. `events` is the parsed
/// Events.txt beside it (if any), `events_unreadable` that one exists but did
/// not parse, `lua` that Lua scripts sit beside it.
pub fn preflight(
    save: &[u8],
    rules: &Rules,
    events: Option<&EventFile>,
    events_unreadable: bool,
    lua: bool,
) -> Result<Preflight, String> {
    preflight_on(save, rules, events, events_unreadable, lua, false)
}

/// Whether a game of this file can be played on all its maps ([`crate::several_maps`]): somebody lives on another map
/// than the first.
pub fn has_all_maps(sav: &tot_kit::SaveFile) -> bool {
    let (units, cities) = lives_elsewhere(sav);
    sav.maps.len() > 1 && (units, cities) != (0, 0)
}

fn needs_its_scripts(sav: &tot_kit::SaveFile) -> bool {
    let mut cities = sav.cities.iter().filter(|c| c.city_id() != 0).peekable();
    cities.peek().is_some() && cities.all(|c| c.map_id() != 0)
}

/// [`preflight`] of a game on all maps of the file with `all_maps`: everybody can be taken, and nobody is left out.
pub fn preflight_on(
    save: &[u8],
    rules: &Rules,
    events: Option<&EventFile>,
    events_unreadable: bool,
    lua: bool,
    all_maps: bool,
) -> Result<Preflight, String> {
    let sav = tot_kit::parse_sav(save).map_err(|e| {
        if save.get(10..12) == Some(&[0x33, 0][..]) {
            format!("This file cannot be decoded yet ({e}); this variant of the ToTPP-extended (0x33) layout is not supported yet")
        } else {
            format!("This file cannot be decoded yet ({e})")
        }
    })?;
    if lua && rules.unit_types() > crate::scripts::UNIT_TYPES {
        return Err(crate::scripts::TOO_MANY_TYPES.into());
    }
    let world = if all_maps {
        // Scripts can use maps on which nobody lives.
        if !has_all_maps(&sav) && !(lua && sav.maps.len() > 1) {
            return Err("This scenario cannot be played on more than its first map".into());
        }
        crate::several_maps::boot_all_maps(&sav, 0)
    } else {
        crate::boot(&sav, 0)
    };
    let civs: Vec<ScenarioCiv> = (1..8u8)
        .filter(|&c| world.civ_alive(c))
        .map(|c| ScenarioCiv {
            civ: c,
            name: world
                .civs
                .get(usize::from(c) - 1)
                .map(|v| {
                    if v.plural.trim().is_empty() {
                        v.names.first().cloned().unwrap_or_default()
                    } else {
                        v.plural.clone()
                    }
                })
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(|| format!("Civilization {c}")),
            units: world
                .units
                .iter()
                .filter(|u| u.id != 0 && u.owner == c)
                .count(),
            cities: world
                .cities
                .iter()
                .filter(|k| k.city_id != 0 && (k.owner & 0x0F) as u8 == c)
                .count(),
            human_in_file: world.human_mask & (1 << c) != 0,
        })
        .collect();
    if civs.is_empty() {
        return Err("No civilization has units or cities in this file".into());
    }
    let resumes =
        |civ| resume_blocker(&sav, rules, civ).or_else(|| saved_events_blocker(&sav, events));
    let resume = civs
        .iter()
        .find(|c| resumes(c.civ).is_none())
        .map(|c| c.name.clone());
    let mut gaps = vec![
        match &resume {
            Some(name) => format!(
                "Resumes the saved turn only when you play {name}, the file's player (spent movement kept); any other civilization starts a fresh engine turn"
            ),
            None => {
                let fresh = "Starts a fresh engine turn: every unit gets its full movement again";
                match resumes(sav.player_civ).filter(|_| is_scenario_save(&sav)) {
                    Some(reason) => format!("{fresh}. The saved turn cannot be resumed: {reason}"),
                    None => fresh.to_string(),
                }
            }
        },
        ENGINE_OPPONENTS.to_string(),
    ];
    if sav.maps.len() > 1 {
        let (units, cities) = lives_elsewhere(&sav);
        let what = if all_maps {
            format!(
                "Played on all {} maps. Not there yet: building a passage between them, and leaving a city by its own Transporter",
                sav.maps.len()
            )
        } else if (units, cities) == (0, 0) {
            format!(
                "Only the first of {} maps is played; nobody lives on the others",
                sav.maps.len()
            )
        } else if units == 0 {
            let whose: Vec<String> = (0..8u8)
                .map(|civ| {
                    let there = (sav.cities.iter()).filter(|c| {
                        c.map_id() != 0 && c.city_id() != 0 && c.owner() as u8 & 15 == civ
                    });
                    (world.civ_name(civ), there.count())
                })
                .filter(|(_, n)| *n != 0)
                .map(|(name, n)| format!("{} {n}", name.trim()))
                .collect();
            format!(
                "Only the first of {} maps is played. Without any unit, and left out, on the others: {cities} cit{} ({})",
                sav.maps.len(),
                if cities == 1 { "y" } else { "ies" },
                whose.join(", ")
            )
        } else {
            format!(
                "Only the first of {} maps is played: {units} unit{} and {cities} cit{} on the other maps are left out{}",
                sav.maps.len(),
                if units == 1 { "" } else { "s" },
                if cities == 1 { "y" } else { "ies" },
                cities_elsewhere(&sav, &world),
            )
        };
        gaps.insert(0, what);
    }
    if is_scenario_file(&sav) && world.scenario_limit().is_none() {
        gaps.push("The scenario sets no last turn: nobody is told the result, and it goes on until you stop or an event ends it".into());
    }
    if world.date().is_none() {
        gaps.push(
            "The scenario calendar is not decoded for this file; dates show as turn numbers".into(),
        );
    }
    let human = sav.player_civ;
    if (1..8).contains(&human) && world.civ_alive(human) && resumes(human).is_none() {
        match saved_view_blocker(&sav,rules,events,human) {
            None=>gaps.push("For the file's player: starts from saved map knowledge; later play uses engine visibility/contact rules".into()),
            Some(reason)=>gaps.push(format!("Uses the legacy engine view on load: {reason}; native knowledge/contact continuation is not matched")),
        }
    }
    if lua {
        gaps.push("Its Lua scripts run (experimental)".into());
        if !all_maps && needs_its_scripts(&sav) {
            gaps.insert(1, "Cannot be played as it was meant on the first map alone: every city lies on another map than the armies, and the scenario's Lua scripts join the two".into());
        }
    }
    let rows = crate::totpp::not_followed(rules);
    if !rows.is_empty() {
        gaps.push(format!(
            "The scenario asks ToTPP for rules that are not followed yet: {}",
            rows.join(", ")
        ));
    }
    if events_unreadable {
        gaps.push("Events.txt is present but could not be read; no events run".into());
    }
    if let Some(e) = events {
        gaps.extend(event_gaps_on(e, all_maps));
    }
    let unknown_units = world
        .units
        .iter()
        .filter(|u| u.id != 0 && usize::from(u.type_id) >= rules.unit_names().len())
        .count();
    if unknown_units > 0 {
        gaps.push(format!(
            "{unknown_units} units have types missing from the Rules and cannot move"
        ));
    }
    gaps.push(
        "Diplomacy, spaceflight and other unbuilt features behave as in generated games".into(),
    );
    if tot_kit::old_save::old_number(save).is_some() {
        gaps.insert(0, CONVERTED.into());
    }
    Ok(Preflight {
        turn: world.turn,
        year: world.year,
        date: world.date(),
        ends: world.scenario_limit().and(world.briefing_end()),
        width: world.map.stored_w,
        height: world.map.stored_h,
        civs,
        gaps,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every line of `tools/scenario_objectives_check.py`: the option word, the protagonist and the
    /// thresholds as the original's loader leaves them in memory, from the same 100 bytes. Where it
    /// clears them for want of a scenario, the world says that there are none.
    #[test]
    fn native_scenario_objectives_vectors() {
        let words = |world: &WorldState| {
            world.scenario_objectives.map(|o| {
                let option = world.ai_state.scenario_flags.unwrap() as i16;
                [
                    option,
                    o.protagonist_word,
                    o.decisive_victory,
                    o.marginal_victory,
                    o.marginal_defeat,
                    o.decisive_defeat,
                ]
            })
        };
        let (mut read, mut none, mut without) = (0, 0, 0);
        for line in include_str!("../../../docs/evidence/scenario-objectives-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            let flags: u16 = f[0].parse().unwrap();
            let block: Vec<u8> = (0..100)
                .map(|i| u8::from_str_radix(&f[1][2 * i..2 * i + 2], 16).unwrap())
                .collect();
            let mut bytes = crate::tests_support::synthetic_save_bytes();
            bytes[660..662].copy_from_slice(&flags.to_le_bytes());
            bytes.extend(std::iter::repeat_n(0x5a, 1453 + 60));
            bytes.extend_from_slice(&block);
            let native: Vec<i16> = f[4].split(',').map(|v| v.parse().unwrap()).collect();
            let world = crate::boot(&tot_kit::parse_sav(&bytes).unwrap(), 0);
            if flags & 0xc0 == 0 {
                assert_eq!((words(&world), native), (None, vec![0; 6]), "{line}");
                none += 1;
                continue;
            }
            assert_eq!(words(&world).unwrap().as_slice(), native, "{line}");
            let protagonist = world.scenario_objectives.unwrap().protagonist();
            assert_eq!(protagonist, (native[1] != 0).then_some(native[1]), "{line}");
            without += usize::from(protagonist.is_none());
            read += 1;
            // One byte short, nothing is known; that is not a decoded zero.
            bytes.pop();
            let world = crate::boot(&tot_kit::parse_sav(&bytes).unwrap(), 0);
            assert_eq!(world.scenario_objectives, None, "{line}");
        }
        assert_eq!(read + none, 1500);
        assert!(without > 100 && read - without > 100, "{read} {without}");
    }

    #[test]
    fn hex_round_trips_and_rejects_garbage() {
        let path = "Scenario/Roman Civil Wars/RomCivWars.SCN";
        assert_eq!(unhex(&hex(path.as_bytes())).unwrap(), path.as_bytes());
        assert!(unhex("abc").is_none());
        assert!(unhex("zz").is_none());
    }

    #[test]
    fn event_gaps_name_unsupported_triggers_and_actions() {
        let file = tot_kit::parse_events(
            "@BEGINEVENTS\n@IF\nTURN\nturn=1\n@THEN\nTEXT\nHello\nENDTEXT\n@ENDIF\n\
             @IF\nNEGOTIATION\ntalker=A\ntalkertype=Human\nlistener=B\nlistenertype=Human\n@THEN\nMAKEAGGRESSION\nwho=A\nwhom=B\n@ENDIF\n@ENDEVENTS\n",
        )
        .unwrap();
        let gaps = event_gaps(&file);
        assert!(
            gaps.iter()
                .any(|g| g.contains("no diplomacy") && g.contains("NEGOTIATION")),
            "{gaps:?}"
        );
        // Without actions the clause is a prohibition, which the engine keeps (#870).
        let forbids = event_gaps(
            &tot_kit::parse_events(
                "@IF\nNEGOTIATION\ntalker=A\ntalkertype=Human\nlistener=B\nlistenertype=Human\n@THEN\n@ENDIF\n",
            )
            .unwrap(),
        );
        assert_eq!(forbids, Vec::<String>::new());
        // The clients play sounds (#322), videos not. NOSCHISM is applied (#799): no gap.
        let media = event_gaps(
            &tot_kit::parse_events(
                "@IF\nTURN\nturn=1\n@THEN\nPLAYWAVEFILE\nx.wav\nPLAYAVIFILE\nx.avi\n@ENDIF\n@IF\nNOSCHISM\ndefender=A\n@THEN\n@ENDIF\n",
            )
            .unwrap(),
        );
        assert!(
            media
                .iter()
                .any(|g| g.starts_with("Event videos are not played (1 action)")),
            "{media:?}"
        );
        assert!(!media.iter().any(|g| g.contains("NOSCHISM")), "{media:?}");
        assert!(
            !media
                .iter()
                .any(|g| g.contains("do nothing yet") || g.contains("never fire")),
            "{media:?}"
        );
        assert!(
            gaps.iter()
                .any(|g| g.contains("MAKEAGGRESSION") && g.contains("notices")),
            "{gaps:?}"
        );
        // Flags (#328): FLAG/CHECKFLAG are supported; an @AND half is
        // still reported when its trigger is not.
        let file = tot_kit::parse_events(
            "@INITFLAG\n@IF\nCHECKFLAG\nwho=A\nflag=0\nstate=on\n@AND\nALPHACENTAURIARRIVAL\n\
             race=A\nsize=1\n@THEN\nFLAG\ncontinuous\nflag=1\nstate=on\n@ENDIF\n",
        )
        .unwrap();
        let flag_gaps = event_gaps(&file);
        assert!(
            flag_gaps.iter().any(|g| g.contains("ALPHACENTAURIARRIVAL")),
            "{flag_gaps:?}"
        );
        assert!(
            !flag_gaps
                .iter()
                .any(|g| g.contains("FLAG") || g.contains("CONTINUOUS")),
            "{flag_gaps:?}"
        );
        // Words the original does not know are no gap of ours; those it knows are.
        let misspelt = event_gaps(
            &tot_kit::parse_events(
                "@IF\nNEGOCIATION\ntalker=A\n@THEN\nMAKEAGRESSION\nwho=A\nwhom=B\nTRANSPORT\nHasTriggered\n@ENDIF\n",
            )
            .unwrap(),
        );
        assert_eq!(
            misspelt,
            [
                "Event actions that do nothing yet: TRANSPORT",
                "Events that never happen, in the original neither, for it does not know their trigger: NEGOCIATION",
                "Words in the events that the original passes over too, misspelt mostly: MAKEAGRESSION, HASTRIGGERED",
            ]
        );
        // TEXT boxes are shown (#326): no gap for them.
        assert!(!gaps.iter().any(|g| g.contains("TEXT")), "{gaps:?}");
        assert!(!gaps.iter().any(|g| g.contains("TURN,")), "{gaps:?}");
    }
}
