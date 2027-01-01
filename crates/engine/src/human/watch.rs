//! A game nobody plays: every civilization has a computer player and a person looks on.
//!
//! The session is the ordinary one with nobody's seat in it. [`crate::WorldState::human_mask`] is 0, so
//! the rules see computer civs only and nothing is ever asked; [`HumanSession::phase`] stays
//! [`Phase::Opponents`] until the game ends, and no command is accepted. What `human` names here is
//! the civ looked at: whose map, cities and figures the view shows. Changing it, or looking at the
//! whole map, reaches no rule and no random number.
//!
//! A watched game has no checkpoint: the format has no word for it. The same start with the same
//! seed plays the same game again.

use super::*;
use crate::character::{scenario_key, Cast, Sheet};
use crate::lineup::LineUp;
use crate::player::OrderResult;
use crate::victory::{objective_score, ObjectiveCountRule, ObjectiveScore};
use crate::WorldState;

/// How a watched game is looked at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Watch {
    /// The whole map with everything on it, not one civ's knowledge.
    whole: bool,
    pub(super) lineup: LineUp,
}

/// Something to see in one step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sight {
    Moved {
        unit: usize,
        kind: u8,
        owner: u8,
        from: (u16, u16),
        to: (u16, u16),
    },
    /// A unit is gone. `by` is the civ whose move it fell to; `None` when it fell or went by its own
    /// civ's move: in an attack of its own, or used up, disbanded or lost at sea.
    Gone {
        unit: usize,
        kind: u8,
        owner: u8,
        at: (u16, u16),
        by: Option<u8>,
    },
    /// An attack: `defender` is the best unit that fell, or the one that held.
    Battle {
        attacker: (u8, u8),
        defender: (u8, u8),
        from: (u16, u16),
        at: (u16, u16),
        /// The attacker won.
        won: bool,
        /// The defenders that fell.
        fell: usize,
    },
    /// A city was founded (`from` is `None`), taken, or destroyed (`to` is `None`).
    City {
        name: String,
        at: (u16, u16),
        from: Option<u8>,
        to: Option<u8>,
    },
    /// Two civs stand otherwise to each other than before; `by` is the one that moved, if one of them did.
    Pact { by: u8, with: u8, now: Standing },
}

/// How two civs stand to each other, by their treaty word (`crate::treaty_break`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    War,
    CeaseFire,
    Peace,
    Alliance,
}

impl Standing {
    /// By the treaty word of one towards the other ([`WorldState::diplomacy`]).
    pub fn of(word: u32) -> Option<Self> {
        [
            (0x2000, Self::War),
            (8, Self::Alliance),
            (4, Self::Peace),
            (2, Self::CeaseFire),
        ]
        .into_iter()
        .find(|(bit, _)| word & bit != 0)
        .map(|(_, pact)| pact)
    }
}

/// What one step of a watched game did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WatchStep {
    /// The civ that moved, 0 the barbarians; `None` for the end of a round.
    pub civ: Option<u8>,
    /// The step was an attack.
    pub fought: bool,
    pub sights: Vec<Sight>,
}

#[derive(Clone, Copy)]
struct UnitRow {
    id: u32,
    kind: u8,
    owner: u8,
    at: (u16, u16),
    moves: u32,
    damage: u8,
}
type CityRow = (u32, u8, (u16, u16), String);

pub(super) struct Before {
    units: Vec<UnitRow>,
    cities: Vec<CityRow>,
    pacts: [[Option<Standing>; 8]; 8],
}

fn pacts(world: &WorldState) -> [[Option<Standing>; 8]; 8] {
    std::array::from_fn(|a| std::array::from_fn(|b| Standing::of(world.diplomacy[a][b])))
}

impl Before {
    pub(super) fn new(world: &WorldState) -> Self {
        Self {
            units: world
                .units
                .iter()
                .map(|u| UnitRow {
                    id: u.id,
                    kind: u.type_id,
                    owner: u.owner,
                    at: (u.x, u.y),
                    moves: u.moves_left,
                    damage: u.damage,
                })
                .collect(),
            cities: world
                .cities
                .iter()
                .map(|c| (c.city_id, (c.owner & 15) as u8, (c.x, c.y), c.name.clone()))
                .collect(),
            pacts: pacts(world),
        }
    }

    /// The attack of `civ`'s step, read from what it left: the units that fell or were hurt on one
    /// tile, and beside it the unit of the civ that fell, was hurt, moved or spent movement.
    pub(super) fn battle(&self, world: &WorldState, rules: &Rules, civ: u8) -> Option<Sight> {
        let live = |slot: usize, id: u32| world.units.get(slot).filter(|u| u.id == id);
        let units = || self.units.iter().enumerate().filter(|(_, u)| u.id != 0);
        let gone = |(slot, u): &(usize, &UnitRow)| live(*slot, u.id).is_none();
        let changed = |(slot, u): &(usize, &UnitRow)| {
            live(*slot, u.id).is_none_or(|now| {
                (now.x, now.y) != u.at || now.damage != u.damage || now.moves_left < u.moves
            })
        };
        let width = 2 * world.map.stored_w as i32;
        let beside = |a: (u16, u16), b: (u16, u16)| {
            let dx = (i32::from(a.0) - i32::from(b.0)).abs();
            let (dx, dy) = (dx.min(width - dx), (i32::from(a.1) - i32::from(b.1)).abs());
            dx + dy <= 2
        };
        let strength = |u: &UnitRow| {
            let kind = usize::from(u.kind);
            rules.unit_defense(kind).unwrap_or(0) * rules.unit_hits(kind).unwrap_or(1)
        };
        let fallen: Vec<_> = units().filter(|u| u.1.owner != civ && gone(u)).collect();
        if let Some((_, best)) = fallen.iter().max_by_key(|(_, u)| strength(u)) {
            let (_, attacker) = units()
                .filter(|u| u.1.owner == civ && beside(u.1.at, best.at) && changed(u))
                .max_by_key(|(_, u)| rules.unit_attack(usize::from(u.kind)).unwrap_or(0))?;
            return Some(Sight::Battle {
                attacker: (civ, attacker.kind),
                defender: (best.owner, best.kind),
                from: attacker.at,
                at: best.at,
                won: true,
                fell: fallen.iter().filter(|(_, u)| u.at == best.at).count(),
            });
        }
        // Nobody else fell: an attacker did, on a defender that bears a wound.
        let hurt = |slot: usize, u: &UnitRow| live(slot, u.id).is_some_and(|n| n.damage > u.damage);
        units()
            .filter(|u| u.1.owner == civ && gone(u))
            .find_map(|(_, attacker)| {
                let (_, held) = units()
                    .filter(|(_, u)| u.owner != civ && beside(u.at, attacker.at))
                    .filter(|(slot, u)| hurt(*slot, u))
                    .max_by_key(|(_, u)| strength(u))?;
                Some(Sight::Battle {
                    attacker: (civ, attacker.kind),
                    defender: (held.owner, held.kind),
                    from: attacker.at,
                    at: held.at,
                    won: false,
                    fell: 0,
                })
            })
    }

    pub(super) fn compare(&self, world: &WorldState, civ: Option<u8>) -> Vec<Sight> {
        let mut out = Vec::new();
        for (unit, row) in self.units.iter().enumerate() {
            let UnitRow {
                id,
                kind,
                owner,
                at: from,
                ..
            } = *row;
            if id == 0 {
                continue;
            }
            match world.units.get(unit).filter(|u| u.id == id) {
                Some(u) if (u.x, u.y) != from => out.push(Sight::Moved {
                    unit,
                    kind: u.type_id,
                    owner: u.owner,
                    from,
                    to: (u.x, u.y),
                }),
                Some(_) => {}
                None => out.push(Sight::Gone {
                    unit,
                    kind,
                    owner,
                    at: from,
                    by: civ.filter(|&c| c != owner),
                }),
            }
        }
        for slot in 0..self.cities.len().max(world.cities.len()) {
            let old = self.cities.get(slot).filter(|c| c.0 != 0);
            let new = world.cities.get(slot).filter(|c| c.city_id != 0);
            let same = matches!((old, new), (Some(o), Some(n)) if o.0 == n.city_id);
            let to = new.map(|n| (n.owner & 15) as u8);
            if same && old.map(|o| o.1) == to {
                continue;
            }
            if let Some(o) = old.filter(|_| !same) {
                out.push(Sight::City {
                    name: o.3.clone(),
                    at: o.2,
                    from: Some(o.1),
                    to: None,
                });
            }
            if let Some(n) = new {
                out.push(Sight::City {
                    name: n.name.clone(),
                    at: (n.x, n.y),
                    from: old.filter(|_| same).map(|o| o.1),
                    to,
                });
            }
        }
        let now = pacts(world);
        for a in 1..8 {
            for b in a + 1..8 {
                let Some(pact) = now[a][b].filter(|_| now[a][b] != self.pacts[a][b]) else {
                    continue;
                };
                let (a, b) = (a as u8, b as u8);
                let (by, with) = if civ == Some(b) { (b, a) } else { (a, b) };
                out.push(Sight::Pact {
                    by,
                    with,
                    now: pact,
                });
            }
        }
        out
    }
}

impl HumanSession {
    /// A scenario or save that plays itself, looked at from `viewer`'s side. It begins as a
    /// person's game does: with the events of the opening turn, and with barbarians that move.
    pub fn watch_scenario(
        input: ScenarioInput<'_>,
        viewer: u8,
        lineup: impl Into<LineUp>,
        seed: u64,
    ) -> Result<Self, String> {
        Self::watch_scenario_with(input, viewer, lineup, None, seed)
    }

    /// The same on all maps of the file ([`crate::several_maps`]), without the corrections in `unwanted`.
    pub fn watch_on_all_maps(
        input: ScenarioInput<'_>,
        viewer: u8,
        lineup: impl Into<LineUp>,
        sheet: Option<Sheet>,
        seed: u64,
        unwanted: u64,
    ) -> Result<Self, String> {
        Self::watch_scenario_on(
            input,
            viewer,
            lineup.into(),
            sheet,
            seed,
            (unwanted, true.into()),
        )
    }

    /// The same with this sheet of characters for the seats of `character-1`, not our own one for the
    /// scenario ([`Sheet::shipped`]). A seat without settings plays as one of `original-units-1`.
    pub fn watch_scenario_with(
        input: ScenarioInput<'_>,
        viewer: u8,
        lineup: impl Into<LineUp>,
        sheet: Option<Sheet>,
        seed: u64,
    ) -> Result<Self, String> {
        Self::watch_scenario_on(input, viewer, lineup.into(), sheet, seed, (0, false.into()))
    }

    /// The same without the corrections in `unwanted` ([`HumanSession::ask_corrections_but`]).
    pub fn watch_scenario_but(
        input: ScenarioInput<'_>,
        viewer: u8,
        lineup: impl Into<LineUp>,
        sheet: Option<Sheet>,
        seed: u64,
        unwanted: u64,
    ) -> Result<Self, String> {
        Self::watch_scenario_begun(input, viewer, lineup, sheet, seed, (unwanted, false.into()))
    }

    /// The same with what is chosen before a scenario begins ([`super::ScenarioStart`]).
    pub fn watch_scenario_begun(
        input: ScenarioInput<'_>,
        viewer: u8,
        lineup: impl Into<LineUp>,
        sheet: Option<Sheet>,
        seed: u64,
        (unwanted, start): (u64, super::ScenarioStart),
    ) -> Result<Self, String> {
        Self::watch_scenario_on(input, viewer, lineup.into(), sheet, seed, (unwanted, start))
    }

    fn watch_scenario_on(
        input: ScenarioInput<'_>,
        viewer: u8,
        lineup: LineUp,
        sheet: Option<Sheet>,
        seed: u64,
        (unwanted, mut start): (u64, super::ScenarioStart),
    ) -> Result<Self, String> {
        let saved = tot_kit::parse_sav(input.snapshot).map_err(|e| e.to_string())?;
        // Nobody is there to lead.
        (start.woman, start.leader) = (None, None);
        start = start.for_file(&saved, viewer)?;
        let scenario = scenario_key(&saved);
        if sheet.is_some_and(|s| s.scenario != scenario) {
            return Err(format!(
                "the characters are not for this scenario, {scenario:016x}"
            ));
        }
        let sheet = sheet.or_else(|| Sheet::shipped(scenario));
        let cast = sheet.map_or_else(Cast::default, |s| s.cast);
        let mode = crate::scenario::start_mode(
            &saved,
            &input.rules,
            input.events.as_ref().map(|e| &e.file),
            viewer,
        );
        let origin = Origin::Scenario(ScenarioOrigin {
            path: input.path.to_string(),
            len: input.snapshot.len(),
            fingerprint: crate::player::fnv64(input.snapshot),
            seed,
            all_maps: start.all_maps,
            difficulty: start.difficulty,
            barbarians: start.barbarians,
            woman: None,
            leader: None,
        });
        let (mut game, resumed) = Game::scenario_human_on(
            input.path,
            input.snapshot,
            seed,
            input.rules,
            input.events,
            viewer,
            true,
            mode,
            start,
        )?;
        // Every seat's plans are taken over, so nobody may be a person by now.
        game.world.human_mask = 0;
        if lineup.has_the_originals() {
            game.take_over_plans(input.snapshot, resumed)?;
        }
        game.world.cast = cast.only(lineup.characters());
        Self::watch(
            game,
            origin,
            viewer,
            lineup,
            seed,
            1..=7,
            (resumed, unwanted),
        )
    }

    /// A generated game that plays itself.
    pub fn watch_generated(
        config: NewGameConfig,
        rules: Rules,
        viewer: u8,
        lineup: impl Into<LineUp>,
    ) -> Result<Self, String> {
        Self::watch_generated_with_events(config, rules, None, viewer, lineup)
    }

    /// The same with the `Events.txt` of its kind ([`crate::kinds`]).
    pub fn watch_generated_with_events(
        config: NewGameConfig,
        rules: Rules,
        events: Option<crate::events::EventEngine>,
        viewer: u8,
        lineup: impl Into<LineUp>,
    ) -> Result<Self, String> {
        let lineup = lineup.into();
        let slots = config.slots(&rules)?;
        if !slots.contains(&viewer) {
            return Err("the civilization looked at is outside the generated setup".into());
        }
        let game = Game::generated_with_events(config, rules, events)?;
        let seed = u64::from(config.gameplay_seed);
        let origin = Origin::Generated(Box::new(config));
        Self::watch(game, origin, viewer, lineup, seed, slots, (false, 0))
    }

    /// `resumed`: the file's round goes on; `unwanted`: corrections left out.
    fn watch(
        mut game: Game,
        origin: Origin,
        viewer: u8,
        lineup: LineUp,
        seed: u64,
        civs: impl IntoIterator<Item = u8>,
        (resumed, unwanted): (bool, u64),
    ) -> Result<Self, String> {
        game.world.human_mask = 0;
        if lineup.has_the_originals() {
            // Before anybody is seated: the players keep tables of their own.
            game.rules.end_unit_table();
        }
        // Told apart from its own before anything is played.
        if lineup.has_the_originals() && lineup.others() != 0 {
            game.world.others_play(lineup.others());
        }
        for civ in civs {
            game.players[usize::from(civ)] = Some(lineup.of(civ).player_in(&game, seed, civ)?);
        }
        let initial = InitialKnowledge::Engine { resumed };
        // The session's one policy names what plays: the original's AI, if it plays at all.
        let policy = if lineup.has_the_originals() {
            crate::campaign::AiPolicy::OriginalUnits1
        } else {
            lineup.of(viewer)
        };
        let mut session = Self::with_game(game, origin, viewer, policy, seed, [], initial)?;
        session.watch = Some(Watch {
            whole: true,
            lineup,
        });
        // The turn's start may have put a person's question.
        session.decision = None;
        // First of all, for an opening event may need one.
        match session.to_ask_for(unwanted) {
            0 => {}
            which => {
                session.game.correct(viewer, which)?;
                session.seat_players_anew()?;
            }
        }
        if session.game.may_run_opening_events() {
            session.game.run_opening_events(viewer)?;
        }
        // As a new game of a person's asks for it.
        if session.may_close_terrain() {
            session.game.close_terrain(viewer);
        }
        if let Some(lists) = session.may_name_cities() {
            session.game.name_cities(viewer, lists)?;
        }
        if session.game.world.game_over.is_none() {
            session.game.wake_barbarians(viewer)?;
        }
        session.look_again();
        Ok(session)
    }

    /// Who plays whom, in a game nobody plays.
    pub fn lineup(&self) -> Option<LineUp> {
        self.watch.map(|w| w.lineup)
    }

    /// Whether nobody plays this game.
    pub fn is_watched(&self) -> bool {
        self.watch.is_some()
    }

    pub(super) fn sees_everything(&self) -> bool {
        self.watch.is_some_and(|w| w.whole)
    }

    /// The civ a watched game is looked at from; `None` for the whole map.
    pub fn watched_from(&self) -> Option<u8> {
        (!self.sees_everything()).then_some(self.human)
    }

    /// Looks from another side: a civ's own knowledge, or with `None` the whole map, where the
    /// figures stay those of the civ looked at last.
    pub fn watch_from(&mut self, civ: Option<u8>) -> Result<(), &'static str> {
        let watch = self.watch.as_mut().ok_or("this game has a player")?;
        match civ {
            None => watch.whole = true,
            Some(civ) if (1..8).contains(&civ) => {
                watch.whole = false;
                if civ != self.human {
                    self.human = civ;
                    self.notices.clear();
                }
            }
            Some(_) => return Err("no such civilization"),
        }
        self.look_again();
        Ok(())
    }

    /// Rebuilds what the view shows from the world as it is now.
    fn look_again(&mut self) {
        self.known_tiles.fill(None);
        self.known_cities.clear();
        self.remember();
        self.revision += 1;
    }

    /// The civs still in a watched game, with their names; not the barbarians.
    pub fn watched_civs(&self) -> Vec<(u8, String)> {
        let world = &self.game.world;
        let living = world.living_civs().into_iter().filter(|&c| c != 0);
        living.map(|c| (c, self.watched_name(c))).collect()
    }

    /// What a civ is called, "Vandals".
    pub fn watched_name(&self, civ: u8) -> String {
        Some(self.game.world.civ_name(civ))
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| format!("Civilization {civ}"))
    }

    /// Counts the scenario's texts shown so far, as [`HumanView::event_serial`].
    pub fn event_serial(&self) -> u64 {
        self.event_serial
    }

    /// Where to begin looking at a civ: its capital, else a city of it, else a unit.
    pub fn watched_home(&self, civ: u8) -> Option<(u16, u16)> {
        let world = &self.game.world;
        let own = |c: &&crate::City| c.city_id != 0 && c.owner & 15 == u16::from(civ);
        let mut cities = world.cities.iter().filter(own);
        let first = cities.clone().next();
        let city = cities.find(|c| c.has_building(crate::capital::PALACE));
        let city = city.or(first).map(|c| (c.x, c.y));
        let mut units = world.units.iter();
        let unit = units.find(|u| u.id != 0 && u.owner == civ);
        city.or_else(|| unit.map(|u| (u.x, u.y)))
    }

    /// The scenario's objectives as they stand, for whoever they decide for.
    pub fn watched_objectives(&self, rule: ObjectiveCountRule) -> Option<ObjectiveScore> {
        let world = &self.game.world;
        let seat = world.scenario_objectives?.protagonist();
        let seat = seat.and_then(|p| u8::try_from(p).ok());
        objective_score(world, seat.unwrap_or(self.human), rule)
    }

    /// Each civ still in the game, the barbarians last: its cities, and its objectives by `rule` in
    /// a scenario that decides by them.
    pub fn watched_table(&self, rule: ObjectiveCountRule) -> Vec<(u8, usize, Option<i32>)> {
        let world = &self.game.world;
        let mut cities = [0; 16];
        for c in world.cities.iter().filter(|c| c.city_id != 0) {
            cities[usize::from(c.owner & 15)] += 1;
        }
        let wild = cities[0] > 0 || world.units.iter().any(|u| u.id != 0 && u.owner == 0);
        let civs = world.living_civs().into_iter().filter(|&c| c != 0);
        civs.chain(wild.then_some(0))
            .map(|c| {
                let own = objective_score(world, c, rule).map(|o| o.own);
                (c, cities[usize::from(c)], own)
            })
            .collect()
    }

    /// How often the original's AI came to something its port lacks: a value nobody wrote, a place it does not reach, or
    /// a city it could not choose an item for. 0 in every game that is sound.
    pub fn unported_reads(&self) -> u64 {
        let ai = self.game.world.native_ai.as_ref();
        ai.map_or(0, |ai| {
            ai.tally.missing + ai.tally.off_the_map + ai.tally.production_refusals
        })
    }

    /// What [`Self::unported_reads`] counts: names of the port's own, a detail and how often.
    pub fn unported_kinds(&self) -> Vec<(&'static str, u32, u64)> {
        let ai = self.game.world.native_ai.as_ref();
        let gaps = ai.map_or([("", 0, 0); 8], |ai| ai.tally.gaps);
        gaps.into_iter().filter(|g| g.2 > 0).collect()
    }

    /// The whole board of a game nobody plays, for tools that count what the bots do.
    pub fn watched_board(&self) -> Option<&WorldState> {
        self.watch.map(|_| &self.game.world)
    }

    /// Whose move it is, 0 the barbarians' and `None` the end of the round.
    pub fn watched_mover(&self) -> Option<u8> {
        (self.cursor < 8).then_some(self.cursor)
    }

    /// Runs one step: one order of a computer civ, or the end of the round. `None` when the game
    /// is over, or has a player.
    pub fn watch_step(&mut self) -> Option<WatchStep> {
        self.watch?;
        let civ = self.watched_mover();
        let before = Before::new(&self.game.world);
        if self.advance(1) == 0 {
            return None;
        }
        let fought = matches!(
            self.last_ai,
            Some(OrderResult::Attacked { .. } | OrderResult::UnitAi { fought: true, .. })
        );
        Some(self.seen_since(&before, civ, fought))
    }

    fn seen_since(&self, before: &Before, civ: Option<u8>, fought: bool) -> WatchStep {
        let mut sights = before.compare(&self.game.world, civ);
        let battle = civ.and_then(|c| before.battle(&self.game.world, &self.game.rules, c));
        // First, so that what fell and who took the city follow it.
        sights.splice(0..0, battle);
        if !self.sees_everything() {
            sights.retain(|s| self.watcher_sees(s));
        }
        WatchStep {
            civ,
            fought: fought && civ.is_some() && !sights.is_empty(),
            sights,
        }
    }

    /// Looks on at the game of `player`, a session somebody plays, in place of the one this session came with. Both
    /// begin from the same file. The game itself is lent: `player` has it only while [`HumanSession::played_step`] runs,
    /// and plays then as if nobody looked.
    pub fn look_on(&mut self, player: &mut HumanSession) -> Result<(), &'static str> {
        if self.watch.is_none() || player.watch.is_some() {
            return Err("one session looks on, the other plays");
        }
        if self.origin.descriptor() != player.origin.descriptor() {
            return Err("the two games did not begin alike");
        }
        std::mem::swap(&mut self.game, &mut player.game);
        self.cursor = player.cursor;
        self.look_again();
        Ok(())
    }

    /// Lets `act` play on in the session that lends its game, and tells what there was to see: a move of the civ whose
    /// turn it is, or the end of the round.
    pub fn played_step<T>(
        &mut self,
        player: &mut HumanSession,
        act: impl FnOnce(&mut HumanSession) -> T,
    ) -> (T, WatchStep) {
        std::mem::swap(&mut self.game, &mut player.game);
        let civ = if player.phase() == Phase::Human {
            Some(player.human)
        } else {
            player.watched_mover()
        };
        let before = Before::new(&player.game.world);
        let done = act(player);
        std::mem::swap(&mut self.game, &mut player.game);
        if civ.is_none() {
            // The last round's boxes have had their time.
            self.event_texts.clear();
        }
        self.cursor = player.cursor;
        self.remember();
        self.revision += 1;
        let fought = matches!(
            if civ == Some(player.human) {
                &player.last_human
            } else {
                &player.last_ai
            },
            Some(OrderResult::Attacked { .. } | OrderResult::UnitAi { fought: true, .. })
        );
        (done, self.seen_since(&before, civ, fought))
    }

    /// Whether the civ looked at would know of it: its own things, and what happens in its sight.
    pub(super) fn watcher_sees(&self, sight: &Sight) -> bool {
        let me = self.human;
        let near = |at: &(u16, u16)| self.game.world.sees_now(&self.game.rules, me, at.0, at.1);
        let world = &self.game.world;
        match sight {
            Sight::Moved {
                owner,
                from,
                to,
                unit,
                ..
            } => {
                let hidden = world.hides(&self.game.rules, me, *unit);
                *owner == me || near(from) && near(to) && !hidden
            }
            Sight::Gone { owner, at, by, .. } => *owner == me || *by == Some(me) || near(at),
            Sight::Battle {
                attacker,
                defender,
                at,
                ..
            } => attacker.0 == me || defender.0 == me || near(at),
            Sight::Pact { by, with, .. } => *by == me || *with == me,
            Sight::City { at, from, to, .. } => *from == Some(me) || *to == Some(me) || near(at),
        }
    }

    /// Everything on the map, for the view of the whole.
    pub(super) fn remember_everything(&mut self) {
        let w = &self.game.world;
        // Of one length, so that none is looked up by its number: this is done at every step of a watched game.
        let n = self.known_tiles.len();
        let (terrain, river, special) =
            (&w.map.terrain[..n], &w.map.river[..n], &w.map.special[..n]);
        let (road, rail) = (&w.map.road[..n], &w.map.rail[..n]);
        for (i, tile) in self.known_tiles.iter_mut().enumerate() {
            *tile = Some(crate::player::TileView {
                terrain: terrain[i],
                river: river[i],
                special: special[i],
                road: road[i],
                rail: rail[i],
            });
        }
        self.known_cities = (w.cities.iter().enumerate())
            .filter(|(_, c)| c.city_id != 0)
            .map(|(index, c)| {
                let city = crate::player::CityView {
                    index,
                    name: c.name.clone(),
                    owner: (c.owner & 15) as u8,
                    x: c.x,
                    y: c.y,
                    size: c.size,
                    building: None,
                    shield_box: None,
                    output: None,
                };
                (index, (c.city_id, city))
            })
            .collect();
    }

    /// Every unit on the map; of the civ looked at with its movement, as its own view has it.
    pub(super) fn everybodys_units(&self) -> Vec<crate::player::UnitView> {
        (self.game.world.units.iter().enumerate())
            .filter(|(_, u)| u.id != 0)
            .map(|(index, u)| crate::player::UnitView {
                index,
                type_id: u.type_id,
                owner: u.owner,
                x: u.x,
                y: u.y,
                moves_left: if u.owner == self.human {
                    u.moves_left
                } else {
                    0
                },
                veteran: u.veteran,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign::AiPolicy;

    fn generated(viewer: u8) -> HumanSession {
        generated_with(viewer, AiPolicy::BuiltIn1)
    }

    fn generated_with(viewer: u8, bot: AiPolicy) -> HumanSession {
        let rules = tot_kit::parse_rules(&format!(
            "{}\n{}",
            include_str!("../../tests/fixtures/campaign-rules.txt"),
            include_str!("../../tests/fixtures/builtin-settings.txt")
        ));
        let config = NewGameConfig {
            gameplay_seed: 7,
            world: crate::worldgen::WorldConfig {
                seed: 7,
                ..Default::default()
            },
            ..Default::default()
        };
        HumanSession::watch_generated(config, rules, viewer, bot).unwrap()
    }

    #[test]
    fn a_new_treaty_or_war_is_seen_once_with_whose_doing_it_is() {
        let mut s = generated(1);
        let world = &mut s.game.world;
        world.diplomacy[1][2] = 1 | 4;
        world.diplomacy[2][1] = 1 | 4;
        let before = Before::new(world);
        assert!(before.compare(world, Some(2)).is_empty());
        // Other bits of the word are no treaty.
        world.diplomacy[1][2] |= 0x10;
        assert!(before.compare(world, Some(2)).is_empty());
        for (word, now) in [
            (0x2001, Standing::War),
            // War goes before what the word had.
            (0x2005, Standing::War),
            (3, Standing::CeaseFire),
            (9, Standing::Alliance),
        ] {
            world.diplomacy[1][2] = word;
            world.diplomacy[2][1] = word;
            for (mover, by, with) in [(Some(2), 2, 1), (Some(1), 1, 2), (None, 1, 2)] {
                assert_eq!(
                    before.compare(world, mover),
                    [Sight::Pact { by, with, now }]
                );
            }
        }
        let pact = Sight::Pact {
            by: 2,
            with: 1,
            now: Standing::War,
        };
        assert!(s.watcher_sees(&pact));
        s.human = 3;
        assert!(!s.watcher_sees(&pact));
    }

    /// Plays `rounds` rounds; every sight on the way agrees with the world after its step.
    fn play(s: &mut HumanSession, rounds: usize, mut each: impl FnMut(&mut HumanSession, u32)) {
        let mut left = rounds;
        let mut steps = 0;
        while left > 0 {
            let step = s.watch_step().expect("the game goes on");
            for sight in &step.sights {
                let w = &s.game.world;
                match sight {
                    Sight::Moved {
                        unit, owner, to, ..
                    } => {
                        let u = &w.units[*unit];
                        assert_eq!(((u.x, u.y), u.owner), (*to, *owner));
                    }
                    Sight::City { at, to, name, .. } => {
                        let city = w
                            .cities
                            .iter()
                            .find(|c| c.city_id != 0 && (c.x, c.y) == *at);
                        assert_eq!(city.map(|c| (c.owner & 15) as u8), *to, "{name}");
                    }
                    Sight::Gone { .. } => {}
                    Sight::Pact { by, with, now } => {
                        let word = w.diplomacy[usize::from(*by)][usize::from(*with)];
                        assert_ne!(by, with);
                        assert_eq!(Standing::of(word), Some(*now));
                    }
                    Sight::Battle {
                        attacker, defender, ..
                    } => assert_ne!(attacker.0, defender.0),
                }
            }
            steps += 1;
            each(s, steps);
            left -= usize::from(step.civ.is_none());
        }
    }

    /// A person's game goes the same way whether anybody looks on or not, and the onlooker sees all of it.
    #[test]
    fn looking_on_changes_nothing() {
        let config = NewGameConfig {
            gameplay_seed: 7,
            ..Default::default()
        };
        let rules = || {
            tot_kit::parse_rules(concat!(
                include_str!("../../tests/fixtures/campaign-rules.txt"),
                "\n",
                include_str!("../../tests/fixtures/builtin-settings.txt")
            ))
        };
        let played = || HumanSession::generated(config, rules(), 1).unwrap();
        // Walks about, ends its turns, and takes the first of what is asked.
        let act = |s: &mut HumanSession| {
            if s.phase() == Phase::Opponents {
                return assert_eq!(s.advance(1), 1);
            }
            let view = s.view();
            let mut give = |command| {
                let request = Request {
                    civ: 1,
                    revision: s.view().revision,
                    id: s.next_request_id().unwrap(),
                    command,
                };
                s.submit(request).is_ok()
            };
            match view.decision {
                Some(Decision::Research { id, available, .. }) => {
                    let (decision, advance) = (id, available[0]);
                    assert!(give(Command::Research { decision, advance }));
                }
                Some(d) => panic!("{d:?}"),
                None => {
                    // To the first side that will have it, while there is anybody to walk.
                    let walks = view.observation.units.iter();
                    let walks = walks.filter(|u| u.owner == 1 && u.moves_left > 0);
                    let walked = walks.zip(&view.units).any(|(u, &unit)| {
                        let sides = [(2, 0), (1, 1), (0, 2), (1, -1), (-1, 1), (-2, 0)];
                        sides.into_iter().any(|(x, y)| {
                            let to = (u.x.checked_add_signed(x), u.y.checked_add_signed(y));
                            let (Some(x), Some(y)) = to else {
                                return false;
                            };
                            give(Command::Move { unit, to: (x, y) })
                        })
                    });
                    assert!(walked || give(Command::EndTurn));
                }
            }
        };
        let (mut alone, mut seen) = (played(), played());
        let watched = |viewer| {
            HumanSession::watch_generated(config, rules(), viewer, AiPolicy::BuiltIn1).unwrap()
        };
        let mut screen = watched(1);
        assert!(alone.look_on(&mut seen).is_err(), "it has a player");
        assert!(watched(1).look_on(&mut watched(2)).is_err(), "nobody plays");
        let other = NewGameConfig {
            gameplay_seed: 8,
            ..config
        };
        let mut other = HumanSession::generated(other, rules(), 1).unwrap();
        assert!(screen.look_on(&mut other).is_err(), "another game");
        screen.look_on(&mut seen).unwrap();
        let (mut own, mut rounds, mut everybodys) = (0, 0, 0);
        for _ in 0..1200 {
            act(&mut alone);
            let ((), step) = screen.played_step(&mut seen, act);
            assert_eq!(screen.game.world.checksum(), alone.game.world.checksum());
            assert_eq!(screen.watched_mover(), alone.watched_mover());
            rounds += usize::from(step.civ.is_none());
            let walked = |s: &Sight| matches!(s, Sight::Moved { owner: 1, .. });
            own += usize::from(step.civ == Some(1) && step.sights.iter().any(walked));
            everybodys += usize::from(step.civ > Some(1) && !step.sights.is_empty());
        }
        assert!(
            rounds > 5 && own > 0 && everybodys > 5,
            "{rounds} {own} {everybodys}"
        );
        let units = screen.view().observation.units;
        assert!(units.iter().any(|u| u.owner > 1), "the whole map is seen");
    }

    #[test]
    fn a_watched_game_plays_every_civ_and_asks_nothing() {
        let mut s = generated(1);
        let civs = s.watched_civs();
        let own = |s: &HumanSession| {
            let w = &s.game.world;
            civs.iter()
                .map(|(c, _)| {
                    w.cities
                        .iter()
                        .filter(|k| k.city_id != 0 && k.owner == u16::from(*c))
                })
                .map(Iterator::count)
                .collect::<Vec<_>>()
        };
        assert_eq!((s.game.world.human_mask, civs.len()), (0, 5));
        play(&mut s, 25, |s, _| {
            let v = s.view();
            assert_eq!((v.phase, v.decision), (Phase::Opponents, None));
        });
        assert!(own(&s).iter().all(|&n| n > 0), "{:?} cities", own(&s));
        // No command is of use, and none changes anything.
        let (before, revision) = (s.game.world.checksum(), s.view().revision);
        for command in [Command::EndTurn, Command::Retire, Command::Revolution] {
            let id = s.next_request_id().unwrap();
            let refused = s.submit(Request {
                civ: 1,
                revision,
                id,
                command,
            });
            assert!(refused.unwrap_err().contains("watched"));
        }
        assert_eq!(s.game.world.checksum(), before);
    }

    #[test]
    fn the_originals_ai_is_watched_the_same_way() {
        let mut s = generated_with(1, AiPolicy::OriginalUnits1);
        play(&mut s, 25, |s, _| {
            assert_eq!((s.phase(), &s.decision), (Phase::Opponents, &None));
        });
        let ai = s.game.world.native_ai.as_ref().unwrap();
        assert!(ai.blows.is_empty() && ai.deeds.is_empty());
        assert!(s.view().dispatches.is_empty());
        let cities = s.game.world.cities.iter().filter(|c| c.city_id != 0);
        assert!(cities.count() >= 5, "each of the five has founded one");
    }

    /// The game asks for corrections once everybody is seated, and seats them anew: each its own bot, with a unit table
    /// that ends where the original's does.
    #[test]
    fn a_correction_leaves_every_seat_its_own_bot() {
        let text = include_str!("../../tests/fixtures/campaign-rules.txt");
        let (head, tail) = text.split_once("@UNITS\n").unwrap();
        let (table, rest) = tail.split_once("\n@").unwrap();
        let rules = tot_kit::parse_rules(&format!(
            "{head}@UNITS\n{}\n\n; Sound effects\n: Extra1.wav\n\n@{rest}\n{}",
            table.trim_end(),
            include_str!("../../tests/fixtures/builtin-settings.txt")
        ));
        let types = rules.unit_types();
        assert_eq!(rules.unit_names().len(), types + 1);
        let seats = |rule: AiPolicy, other: AiPolicy| {
            let config = NewGameConfig {
                gameplay_seed: 7,
                ..Default::default()
            };
            let lineup = crate::lineup::LineUp::from(rule).with(3, other);
            let mut s = HumanSession::watch_generated(config, rules.clone(), 1, lineup).unwrap();
            assert!(s.game.log().contains(" corrections "));
            assert_eq!(s.game.rules.unit_names().len(), types);
            play(&mut s, 3, |_, _| {});
            // Only the original's AI gives this order.
            (1..8u8)
                .filter(|civ| s.game.log().contains(&format!(" C {civ} unit-ai ")))
                .collect::<Vec<_>>()
        };
        let (own, other) = (AiPolicy::OriginalUnits1, AiPolicy::BuiltIn1);
        let mut all = seats(own, own);
        assert!(all.contains(&1) && all.contains(&3), "{all:?}");
        all.retain(|&civ| civ != 3);
        assert_eq!(seats(own, other), all);
        assert_eq!(seats(other, own), [3]);
    }

    /// Whose eyes one looks through is no part of the game.
    #[test]
    fn looking_from_another_side_changes_nothing_in_the_game() {
        let mut plain = generated(1);
        play(&mut plain, 12, |_, _| {});
        let mut other = generated(3);
        play(&mut other, 12, |s, step| {
            if step % 7 == 0 {
                let civ = (step / 7 % 6) as u8;
                s.watch_from(Some(civ).filter(|c| *c > 0)).unwrap();
            }
        });
        assert_eq!(plain.game.world.checksum(), other.game.world.checksum());
        assert!(other.watch_from(Some(9)).is_err());
    }

    #[test]
    fn a_side_shows_its_own_knowledge_and_the_whole_map_everything() {
        let mut s = generated(1);
        play(&mut s, 12, |_, _| {});
        assert_eq!(s.watched_from(), None);
        let live = |s: &HumanSession| s.game.world.units.iter().filter(|u| u.id != 0).count();
        let whole = s.view().observation;
        assert!(whole.seen.iter().all(Option::is_some));
        assert_eq!(whole.units.len(), live(&s));
        assert!(whole.cities.iter().any(|c| c.owner != 1));

        s.watch_from(Some(2)).unwrap();
        let seen = s.view().observation;
        assert_eq!((s.watched_from(), seen.civ), (Some(2), 2));
        // Exactly what that civ sees by the rules every player has.
        let own = s.game.world.observe(&s.game.rules, 2, None);
        assert_eq!(seen.units, own.units);
        let known = |tiles: &[Option<crate::player::TileView>]| {
            tiles.iter().map(Option::is_some).collect::<Vec<_>>()
        };
        assert_eq!(known(&seen.seen), known(&own.seen));
        assert!(seen.seen.iter().any(Option::is_none));
    }

    /// An attack by hand, won and lost: who, with what, on whom, and where.
    #[test]
    fn a_battle_is_named_from_what_it_left() {
        let mut s = generated(1);
        play(&mut s, 12, |_, _| {});
        let rules = s.game.rules.clone();
        let w = &mut s.game.world;
        let slot = |w: &WorldState, civ: u8| {
            let mut units = w.units.iter();
            units.position(|u| u.id != 0 && u.owner == civ).unwrap()
        };
        let (a, d) = (slot(w, 2), slot(w, 3));
        (w.units[a].x, w.units[a].y, w.units[a].type_id) = (10, 10, 2);
        (w.units[d].x, w.units[d].y, w.units[d].type_id) = (11, 11, 3);
        let before = Before::new(w);
        assert_eq!(before.battle(w, &rules, 2), None);
        let mut won = w.clone();
        won.units[d].id = 0;
        won.units[a].damage += 3;
        let battle = |won, fell| Sight::Battle {
            attacker: (2, 2),
            defender: (3, 3),
            from: (10, 10),
            at: (11, 11),
            won,
            fell,
        };
        assert_eq!(before.battle(&won, &rules, 2), Some(battle(true, 1)));
        let mut lost = w.clone();
        lost.units[a].id = 0;
        // Used up with nobody hurt beside it: no battle.
        assert_eq!(before.battle(&lost, &rules, 2), None);
        lost.units[d].damage += 5;
        assert_eq!(before.battle(&lost, &rules, 2), Some(battle(false, 0)));
    }

    /// The kinds of sights, made by hand, and which of them a side hears of.
    #[test]
    fn a_side_hears_of_its_own_things_and_what_it_sees() {
        let mut s = generated(1);
        play(&mut s, 12, |_, _| {});
        s.watch_from(Some(2)).unwrap();
        let w = &mut s.game.world;
        let slot = |w: &WorldState, civ: u8| {
            let mut units = w.units.iter().enumerate();
            units.find(|(_, u)| u.id != 0 && u.owner == civ).unwrap().0
        };
        let (own, foreign) = (slot(w, 2), slot(w, 3));
        let (home, away) = ((w.units[own].x, w.units[own].y), {
            let u = &w.units[foreign];
            (u.x, u.y)
        });
        assert!(
            !w.sees_now(&tot_kit::parse_rules(""), 2, away.0, away.1),
            "{away:?} lies out of sight"
        );
        let beside = (home.0 + 2, home.1);

        // Far off: nothing. Coming from out of sight: nothing yet. Beside us: seen.
        let mut goes = |from: (u16, u16), to: (u16, u16), unit: usize| {
            let w = &mut s.game.world;
            (w.units[unit].x, w.units[unit].y) = from;
            let before = Before::new(w);
            (w.units[unit].x, w.units[unit].y) = to;
            let sights = before.compare(&s.game.world, Some(3));
            assert_eq!(sights.len(), 1, "{sights:?}");
            let seen = s.watcher_sees(&sights[0]);
            let u = &mut s.game.world.units[unit];
            (u.x, u.y) = if unit == own { home } else { away };
            seen
        };
        assert!(!goes(away, (away.0 + 2, away.1), foreign));
        assert!(!goes(away, home, foreign));
        assert!(goes(beside, home, foreign));
        assert!(goes(home, away, own), "our own, wherever");

        // Losses: ours, and those to us; a stranger's far away not.
        let mut dies = |unit: usize, by: u8| {
            let w = &mut s.game.world;
            let before = Before::new(w);
            let id = std::mem::take(&mut w.units[unit].id);
            let sights = before.compare(&s.game.world, Some(by));
            s.game.world.units[unit].id = id;
            let seen = s.watcher_sees(&sights[0]);
            let Sight::Gone { by, .. } = sights[0] else {
                panic!("{sights:?}")
            };
            (by, seen)
        };
        assert_eq!(dies(own, 3), (Some(3), true));
        assert_eq!(dies(own, 2), (None, true));

        // A city that changes hands, falls to nothing, or rises anew.
        let city = |s: &HumanSession, civ: u16| {
            let mut cities = s.game.world.cities.iter();
            cities
                .position(|c| c.city_id != 0 && c.owner == civ)
                .unwrap()
        };
        let (ours, theirs) = (city(&s, 2), city(&s, 3));
        for (slot, civ, seen) in [(ours, 2, true), (theirs, 3, false)] {
            let before = Before::new(&s.game.world);
            let kept = s.game.world.cities[slot].clone();
            s.game.world.cities[slot].owner = 4;
            let taken = before.compare(&s.game.world, Some(4));
            let ends = |sight: &Sight| match sight {
                Sight::City { from, to, .. } => (*from, *to),
                other => panic!("{other:?}"),
            };
            assert_eq!(ends(&taken[0]), (Some(civ), Some(4)));
            assert_eq!(s.watcher_sees(&taken[0]), seen);
            s.game.world.cities[slot].city_id = 0;
            let razed = before.compare(&s.game.world, Some(4));
            assert_eq!((razed.len(), ends(&razed[0])), (1, (Some(civ), None)));
            let nothing = Before::new(&s.game.world);
            s.game.world.cities[slot] = kept;
            let founded = nothing.compare(&s.game.world, Some(civ));
            assert_eq!((founded.len(), ends(&founded[0])), (1, (None, Some(civ))));
        }
    }

    #[test]
    fn a_game_with_a_player_is_not_watched() {
        let config = NewGameConfig::default();
        let rules = tot_kit::parse_rules(include_str!("../../tests/fixtures/campaign-rules.txt"));
        let mut s = HumanSession::generated_with_policy(config, rules, 1, AiPolicy::AiV1).unwrap();
        assert!(!s.is_watched() && s.watch_step().is_none() && s.watch_from(None).is_err());
    }
}
