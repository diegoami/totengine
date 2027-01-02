//! Ending a game without the spaceship: the original's final score (`0x486a80`), date limit
//! (`0x473e70`), destroyed-civ test (the head of `0x48bb52`) and civilization rating
//! (`0x42c848..0x42c91e`), ported as pure functions. `tools/victory_check.py` runs the original
//! routines on synthetic worlds; the tests replay its vectors. The spaceship terms are zero.

use tot_kit::{Rules, ScenarioObjectives};

use crate::events::EventGameOver;
use crate::player::Game;
use crate::WorldState;

/// Which installed game's rules to use for the scenario objective tally.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectiveCountRule {
    /// The unpatched Test of Time executable counts standard objectives.
    Original,
    /// ToTPP with MajorObjective enabled gives three points to a major objective
    /// unless its city also has the standard objective flag.
    TotppMajorObjectives,
}

/// The scenario's score verdict from the viewpoint of one civilization.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectiveVerdict {
    DecisiveVictory,
    MarginalVictory,
    Stalemate,
    MarginalDefeat,
    DecisiveDefeat,
}

impl ObjectiveVerdict {
    fn opposite(self) -> Self {
        match self {
            Self::DecisiveVictory => Self::DecisiveDefeat,
            Self::MarginalVictory => Self::MarginalDefeat,
            Self::Stalemate => Self::Stalemate,
            Self::MarginalDefeat => Self::MarginalVictory,
            Self::DecisiveDefeat => Self::DecisiveVictory,
        }
    }

    /// Its number in the original (`0x628b74`): 0 the decisive victory to 4 the decisive defeat.
    pub fn rank(self) -> usize {
        self as usize
    }

    /// What it adds to the score (`0x4870ec..0x487132`).
    pub fn points(self) -> i32 {
        [1000, 750, 500, 250, 0][self.rank()]
    }

    /// Our words for it, for reports and for games without an installation's `Labels.txt`.
    pub fn name(self) -> &'static str {
        [
            "Decisive Victory",
            "Marginal Victory",
            "Stalemate",
            "Marginal Defeat",
            "Decisive Defeat",
        ][self.rank()]
    }
}

/// Objective score for the current board. This score can be inspected
/// while play is in progress or recorded when adjudication actually occurs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObjectiveScore {
    pub turn: i16,
    pub seat: u8,
    pub rule: ObjectiveCountRule,
    pub thresholds: ScenarioObjectives,
    pub own: i32,
    /// The protagonist's tally, or the seat's tally without a protagonist.
    pub deciding: i32,
    pub total: i32,
    pub verdict: ObjectiveVerdict,
}

impl ObjectiveScore {
    /// Whose objectives decide: the protagonist, or the seat itself without one.
    pub fn deciding_civ(&self) -> i16 {
        self.thresholds
            .protagonist()
            .unwrap_or(i16::from(self.seat))
    }

    /// The verdict from the deciding civ's side, as the original's score window words it.
    pub fn deciding_verdict(&self) -> ObjectiveVerdict {
        if self.deciding_civ() == i16::from(self.seat) {
            self.verdict
        } else {
            self.verdict.opposite()
        }
    }
}

/// A city that counts in a scenario that objectives decide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CityObjective {
    pub city: usize,
    /// 1, or 3 for a major one, or 0 where only its wonders count.
    pub worth: i32,
    pub wonders: i32,
}

impl CityObjective {
    /// What it adds to its owner's tally. The original writes it behind the city's name, "OBJECTIVEx3", in the city's window
    /// (`0x4ea961`) and in Find City (`0x40bc28`, `0x40d382`), counted by `0x42fe1c` (static).
    pub fn points(self, rule: ObjectiveCountRule) -> i32 {
        let worth = match self.worth {
            3 if rule != ObjectiveCountRule::TotppMajorObjectives => 0,
            points => points,
        };
        worth + self.wonders
    }
}

/// Whether objectives decide the scenario (`0x607640` & `0x80`, `0x5f5e50` & 2).
pub(crate) fn by_objectives(world: &WorldState) -> bool {
    world.research_settings.flags & 0x80 != 0
        && world.ai_state.scenario_flags.is_some_and(|f| f & 2 != 0)
}

/// The wonders of the city in `slot`, where they count as objectives (`0x42fe4a..0x42fe89`).
pub(crate) fn counted_wonders(world: &WorldState, slot: usize) -> i32 {
    if world.ai_state.scenario_flags.is_none_or(|f| f & 4 == 0) {
        return 0;
    }
    let here = |&&wonder: &&i16| usize::try_from(wonder) == Ok(slot);
    world.wonders.iter().filter(here).count() as i32
}

/// What a scenario's end shows for one seat ([`crate::deadline::Deadline::board`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScenarioResult {
    /// `None` when the scenario does not decide by objectives, or they cannot be counted.
    pub objectives: Option<ObjectiveScore>,
    /// The score the original gives. With objectives it is the verdict's points and ten for each
    /// objective of the seat, twice that if nobody else is left (`0x487164..0x487192`), and no
    /// other part counts.
    pub score: Score,
}

/// The result of `seat` on `board`. `None` when objectives decide and the board has cities the
/// engine does not count. From turn 200 on an ordinary score lacks its peace part, which the board
/// does not hold.
pub fn scenario_result(
    board: &WorldState,
    rules: &Rules,
    seat: u8,
    rule: ObjectiveCountRule,
) -> Option<ScenarioResult> {
    let score = final_score(&score_inputs(board, rules, seat, 0));
    if !by_objectives(board) {
        return Some(ScenarioResult {
            objectives: None,
            score,
        });
    }
    let objectives = objective_score(board, seat, rule)?;
    let points = objectives.verdict.points() + 10 * objectives.own;
    Some(ScenarioResult {
        objectives: Some(objectives),
        score: Score {
            total: if score.bonus > 0 { 2 * points } else { points },
            ..Score::default()
        },
    })
}

fn objective_verdict(
    thresholds: ScenarioObjectives,
    seat: u8,
    tallies: &[i32; 8],
) -> (i32, ObjectiveVerdict) {
    let protagonist = thresholds.protagonist();
    let deciding_civ = protagonist.unwrap_or(i16::from(seat));
    // The original's lookup finds no objectives for an out-of-range protagonist.
    let deciding = usize::try_from(deciding_civ)
        .ok()
        .and_then(|civ| tallies.get(civ))
        .copied()
        .unwrap_or(0);
    let verdict = if deciding >= i32::from(thresholds.decisive_victory) {
        ObjectiveVerdict::DecisiveVictory
    } else if deciding >= i32::from(thresholds.marginal_victory) {
        ObjectiveVerdict::MarginalVictory
    } else if deciding <= i32::from(thresholds.decisive_defeat) {
        ObjectiveVerdict::DecisiveDefeat
    } else if deciding <= i32::from(thresholds.marginal_defeat) {
        ObjectiveVerdict::MarginalDefeat
    } else {
        ObjectiveVerdict::Stalemate
    };
    if protagonist.is_some() && deciding_civ != i16::from(seat) {
        (deciding, verdict.opposite())
    } else {
        (deciding, verdict)
    }
}

/// Scenario score path of `0x486a80` with an explicit objective counting rule.
/// The engine keeps surface cities only. Return no score when the city table
/// has other maps, the objective settings are missing, or the scenario uses
/// ordinary scoring.
pub fn objective_score(
    world: &WorldState,
    seat: u8,
    rule: ObjectiveCountRule,
) -> Option<ObjectiveScore> {
    let options = world.ai_state.scenario_flags?;
    let thresholds = world.scenario_objectives?;
    if seat >= 8 || world.research_settings.flags & 0x80 == 0 || options & 2 == 0 {
        return None;
    }
    if world.cities.iter().any(|city| city.map_id != 0) {
        return None;
    }
    let mut tallies = [0; 8];
    for (slot, city) in world.cities.iter().enumerate() {
        let Some(tally) = tallies.get_mut(usize::from(city.owner)) else {
            continue;
        };
        if city.city_id == 0 {
            continue;
        }
        let one = CityObjective {
            city: slot,
            worth: worth(city),
            wonders: counted_wonders(world, slot),
        };
        *tally += one.points(rule);
    }
    let (deciding, verdict) = objective_verdict(thresholds, seat, &tallies);
    Some(ObjectiveScore {
        turn: world.turn,
        seat,
        rule,
        thresholds,
        own: tallies[usize::from(seat)],
        deciding,
        total: tallies.iter().sum(),
        verdict,
    })
}

/// The cities that count, for tools that see the whole board; none where the scenario does not decide by objectives.
pub fn city_objectives(world: &WorldState) -> Vec<CityObjective> {
    let all = (0..world.cities.len())
        .filter(|&slot| by_objectives(world) && world.cities[slot].city_id != 0);
    let all = all.map(|slot| CityObjective {
        city: slot,
        worth: worth(&world.cities[slot]),
        wonders: counted_wonders(world, slot),
    });
    all.filter(|o| o.worth != 0 || o.wonders != 0).collect()
}

/// What the city counts for as an objective: 1, 3 for a major one as ToTPP has it, else 0.
pub(crate) fn worth(city: &crate::City) -> i32 {
    match city.flags {
        f if f & 0x0400_0000 != 0 => 1,
        f if f & 0x1000_0000 != 0 => 3,
        _ => 0,
    }
}

/// The score weights, the signed bytes `0x5f5ece..0x5f5ed5` (`@COSMIC` rows 22..29). The third
/// is the spaceship's and is not used here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Weights {
    pub citizen: i8,
    pub wonder: i8,
    pub spaceship: i8,
    pub pollution: i8,
    pub peace: i8,
    pub future: i8,
    pub betrayal: i8,
    pub casualty: i8,
}

impl Default for Weights {
    /// The values `0x412a3c` stores before the rules file is read.
    fn default() -> Self {
        Self::from_bytes([1, 20, 1, -10, 1, 5, 0, 0])
    }
}

impl Weights {
    fn from_bytes(w: [i8; 8]) -> Self {
        Self {
            citizen: w[0],
            wonder: w[1],
            spaceship: w[2],
            pollution: w[3],
            peace: w[4],
            future: w[5],
            betrayal: w[6],
            casualty: w[7],
        }
    }

    /// The rules file's weights; a missing or unreadable row keeps the default. The stored byte
    /// is the low byte of the number read.
    pub fn from_rules(rules: &Rules) -> Self {
        let rows = rules.section("COSMIC");
        let default = [1, 20, 1, -10, 1, 5, 0, 0];
        Self::from_bytes(std::array::from_fn(|k| {
            rows.and_then(|s| s.rows.get(22 + k))
                .and_then(|r| r.first())
                .and_then(|f| f.trim().parse::<i32>().ok())
                .map_or(default[k], |v| v as i8)
        }))
    }
}

/// One city slot as the score reads it: live dword `+0x56`, owner `+0x0a`, size `+0x0b`, happy
/// `+0x54`, unhappy `+0x55`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScoreCity {
    pub live: bool,
    pub owner: u8,
    pub size: i8,
    pub happy: i8,
    pub unhappy: i8,
}

/// Everything `0x486a80` reads for the civ `civ`.
#[derive(Clone, Debug)]
pub struct ScoreInputs {
    pub civ: u8,
    /// `0x607648`.
    pub turn: i16,
    /// `0x607664`.
    pub peace_turns: i16,
    /// `0x607640`: bits 4 and 8 scale the conquest bonus.
    pub flags: u16,
    /// `0x607638`: bit `0x100` floors the bonus turn at 250.
    pub options: u16,
    /// `0x607659`.
    pub barbarians: u8,
    /// `0x60765d`: opposing civs at the start.
    pub opponents: u8,
    /// `0x60765a`: civs in play, barbarians included.
    pub alive_mask: u8,
    /// Byte `0x5f68b9` of the civ.
    pub future: u8,
    /// Byte `0x5f68c6` of the civ.
    pub reputation: u8,
    /// Sum of the per-type kill counters `0x5f69d0` of the civ.
    pub kills: i32,
    pub weights: Weights,
    /// City slots in order; the wonders name them by index.
    pub cities: Vec<ScoreCity>,
    /// The 28 wonder slots `0x607736`: a city index, or negative.
    pub wonders: [i16; 28],
    /// Colonists times the ship's chance, and whether it stands in the citizens' place (`0x486be8..0x486c87`).
    pub ship: (i32, bool),
    /// Per map: polluted tiles `0x607794` and those counted in computer cities `0x60778c`.
    pub maps: Vec<(i16, i16)>,
}

/// The parts the score window shows, and the score.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Score {
    pub citizens: i32,
    pub achievements: i32,
    pub pollution: i32,
    pub peace: i32,
    pub future: i32,
    pub barbarians: i32,
    pub casualties: i32,
    pub betrayals: i32,
    /// The colonists of a spaceship; of the first that arrived they are the citizens' part.
    pub ship: i32,
    /// The sum of the parts, floored at zero ("Total Score").
    pub total: i32,
    /// The conquest bonus, zero unless the civ is the only one left ("Bonus Score").
    pub bonus: i32,
}

impl Score {
    /// The final score: the larger of the bonus and the total, not their sum.
    pub fn final_score(&self) -> i32 {
        self.bonus.max(self.total)
    }

    /// Whether the window labels the final line "Bonus Score".
    pub fn is_bonus(&self) -> bool {
        self.bonus > self.total
    }
}

/// `0x486a80`, without the spaceship and without the scenario-objective path.
pub fn final_score(i: &ScoreInputs) -> Score {
    let w = i.weights;
    let own = |c: &&ScoreCity| c.live && c.owner == i.civ;
    let people: i32 = i
        .cities
        .iter()
        .filter(own)
        .map(|c| i32::from(c.size) + i32::from(c.happy) - i32::from(c.unhappy))
        .sum();
    // The wonder loop checks the city's owner only, not whether the slot is live.
    let wonders = i
        .wonders
        .iter()
        .filter(|&&slot| {
            usize::try_from(slot)
                .ok()
                .and_then(|s| i.cities.get(s))
                .is_some_and(|c| c.owner == i.civ)
        })
        .count() as i32;
    let polluted: i32 = i
        .maps
        .iter()
        .map(|&(p, c)| i32::from(p) - i32::from(c))
        .sum();
    let ship = i32::from(w.spaceship) * i.ship.0;
    let (citizens, ship) = match i.ship.1 {
        true => (ship, 0),
        false => (i32::from(w.citizen) * people, ship),
    };
    let achievements = i32::from(w.wonder) * wonders;
    let pollution = i32::from(w.pollution) * polluted;
    let peace = if i.turn >= 200 {
        i32::from(w.peace) * (3 * i32::from(i.peace_turns)).clamp(0, 100)
    } else {
        0
    };
    let future = i32::from(w.future) * i32::from(i.future);
    let barbarians = 25 * i32::from(i.barbarians) - 50;
    let casualties = i32::from(w.casualty) * i.kills;
    let betrayals = i32::from(w.betrayal) * i32::from(i.reputation);
    let total = (citizens
        + ship
        + achievements
        + pollution
        + peace
        + future
        + barbarians
        + casualties
        + betrayals)
        .max(0);
    let only_civ_left = i.alive_mask & 0xfe == 1u8.checked_shl(i.civ.into()).unwrap_or(0);
    let bonus = if only_civ_left {
        let mut turn = i32::from(i.turn);
        if i.options & 0x100 != 0 {
            turn = turn.max(250);
        }
        let mut bonus = 100 * i32::from(i.opponents) + 2 * (570 - turn) + 400;
        if i.flags & 4 != 0 {
            bonus = bonus * 5 / 4;
        }
        if i.flags & 8 != 0 {
            bonus = bonus * 4 / 5;
        }
        bonus
    } else {
        0
    };
    Score {
        citizens,
        achievements,
        pollution,
        peace,
        future,
        barbarians,
        casualties,
        betrayals,
        ship,
        total,
        bonus,
    }
}

/// What the date test does this round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateStep {
    Nothing,
    /// The scenario's limit is five turns away (`SCENARIOENDS`).
    ScenarioWarning,
    /// The scenario's limit is reached (`SCENARIOEND`): the game ends.
    ScenarioEnd,
    /// The year 2000 (`PLANRETIRE`).
    RetireWarning,
    /// The year 2020 (`DORETIRE`): the game ends.
    Retire,
}

impl DateStep {
    pub fn ends(self) -> bool {
        matches!(self, Self::ScenarioEnd | Self::Retire)
    }
}

/// `0x473e70`: `flags` is `0x607640`, `reason` `0x5f46f4`, `limit` the scenario turn limit
/// `0x5f5ea8` (zero: none). On an end the original also sets bit 2 of `flags` and reason 5.
pub fn date_step(flags: u16, reason: u32, limit: i16, turn: i16, year: i16) -> DateStep {
    if flags & 2 != 0 || reason != 0 {
        return DateStep::Nothing;
    }
    if flags & 0x80 != 0 && limit != 0 {
        return if i32::from(turn) == i32::from(limit) - 5 {
            DateStep::ScenarioWarning
        } else if turn == limit {
            DateStep::ScenarioEnd
        } else {
            DateStep::Nothing
        };
    }
    match year {
        2000 => DateStep::RetireWarning,
        2020 => DateStep::Retire,
        _ => DateStep::Nothing,
    }
}

/// What `0x4740f9` does after an end of reason `reason` in a single-player game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AfterEnd {
    /// The score, rating and hall-of-fame windows are shown.
    pub score_windows: bool,
    /// The `KEEPPLAYING` question is asked.
    pub asks: bool,
    /// The game ends for good: a defeat, or the first answer to the question.
    pub quits: bool,
    /// `0x607640` afterwards: bit `0x20` records that the score has been taken.
    pub flags: u16,
}

/// Whether play may go on after an end of reason `reason` in `year`: not after a defeat
/// (reason 4), and after the date limit (5) only in the year 2020.
pub fn asks_to_keep_playing(reason: u32, year: i16) -> bool {
    matches!(reason, 1..=3 | 6) || (reason == 5 && year == 2020)
}

/// `keep` is the answer to the question, where it is asked.
pub fn after_end(reason: u32, year: i16, flags: u16, keep: bool) -> AfterEnd {
    let asks = asks_to_keep_playing(reason, year);
    let closes = asks || reason == 4;
    AfterEnd {
        score_windows: flags & 0x20 == 0,
        asks,
        quits: reason == 4 || (asks && !keep),
        flags: if closes { flags | 0x20 } else { flags },
    }
}

/// The test at the head of `0x48bb52`: civ 0, the owner of a live city and the owner of a live
/// settler (role 5) are not destroyed. `cities` are `(live, owner)`, `units`
/// `(live, owner, role)`.
pub fn civ_destroyed(
    civ: u8,
    cities: impl IntoIterator<Item = (bool, u8)>,
    units: impl IntoIterator<Item = (bool, u8, u8)>,
) -> bool {
    civ != 0
        && !cities.into_iter().any(|(live, owner)| live && owner == civ)
        && !units
            .into_iter()
            .any(|(live, owner, role)| live && owner == civ && role == 5)
}

/// The rating window: `(rating in percent, title index)`. The index picks a line of the
/// `@MALEFAME` or `@FEMALEFAME` list.
pub fn rating(difficulty: u8, score: &Score) -> (i32, u8) {
    const FACTOR: [i32; 6] = [4, 5, 6, 8, 10, 13];
    let rating = FACTOR[usize::from(difficulty).min(5)] * score.final_score() / 100;
    let steps = (1..=24i32).rev().find(|i| i * i / 3 <= rating).unwrap_or(1);
    (rating, (steps - 1) as u8)
}

/// How a game ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// Fewer than two civilizations are left (reason 3).
    Conquest,
    /// The human civilization was destroyed (reason 4).
    Defeat,
    /// The year 2020 (reason 5).
    DateLimit,
    /// The player retired.
    Retired,
    /// The person's spaceship was the first to arrive (reason 1).
    Spaceship,
    /// Another civ's was (reason 2).
    RivalSpaceship,
}

impl Cause {
    /// The original's end reason `0x5f46f4`; retirement does not pass through it.
    pub fn reason(self) -> Option<u32> {
        match self {
            Self::Conquest => Some(3),
            Self::Defeat => Some(4),
            Self::DateLimit => Some(5),
            Self::Retired => None,
            Self::Spaceship => Some(1),
            Self::RivalSpaceship => Some(2),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Conquest => "conquest",
            Self::Defeat => "defeat",
            Self::DateLimit => "date-limit",
            Self::Retired => "retired",
            Self::Spaceship => "spaceship",
            Self::RivalSpaceship => "rival-spaceship",
        }
    }
}

/// The outcome of a game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ending {
    pub cause: Cause,
    pub turn: i16,
    pub year: i16,
    /// The civilization the ending is about: the human, else the conqueror.
    pub civ: Option<u8>,
    /// `None` without such a civilization, and after play went on past an earlier end.
    pub score: Option<Score>,
}

impl Ending {
    /// Whether the original offers to keep playing after this end.
    pub fn may_play_on(&self) -> bool {
        self.cause
            .reason()
            .is_some_and(|r| asks_to_keep_playing(r, self.year))
    }
}

/// What [`Game`] keeps to end a game. None of it is in the save; an order-log or checkpoint
/// replay rebuilds it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EndState {
    ending: Option<Ending>,
    /// Play went on past an end: no further conquest or date end, no further score.
    continued: bool,
    /// The original's `0x607664`; `None` for a game booted from a save, whose count is not
    /// read, so that the score leaves the term out.
    peace_turns: Option<i16>,
    /// Civilizations with a city or a settler when last looked at (bit n = civ n).
    standing: u8,
    /// The scripts of the scenario have been asked about the end that has come.
    told: bool,
    /// The last round close raised the year-2000 warning.
    warning: bool,
    /// The civ whose spaceship has just ended the race, where no event of a scenario has taken it up.
    arrived: Option<u8>,
    /// How often each leader has been taken ([`crate::restart`]).
    leader_uses: [u8; crate::restart::LEADERS],
    /// How often each civ slot has been restarted by a new tribe.
    restarts: [u8; 8],
}

impl EndState {
    #[cfg(test)]
    pub(crate) fn leader_uses_for_tests(&self, leader: usize) -> u8 {
        self.leader_uses[leader]
    }

    #[cfg(test)]
    pub(crate) fn standing_for_tests(&mut self, standing: u8) {
        self.standing = standing;
    }

    #[cfg(test)]
    pub(crate) fn mark_leader_for_tests(&mut self, leader: i16) {
        crate::restart::mark_used(&mut self.leader_uses, leader);
    }

    pub(crate) fn new(world: &WorldState, rules: &Rules) -> Self {
        let standing = standing(world, rules);
        Self {
            standing,
            leader_uses: crate::restart::initial_uses(world, rules, standing),
            ..Self::default()
        }
    }

    /// A new game, whose turns of peace are counted from the start.
    pub(crate) fn generated(world: &WorldState, rules: &Rules) -> Self {
        Self {
            peace_turns: Some(0),
            ..Self::new(world, rules)
        }
    }
}

/// Civilizations the destroyed test would keep: bit n = civ n of 1..7.
fn standing(world: &WorldState, rules: &Rules) -> u8 {
    (1..8u8)
        .filter(|&civ| {
            !civ_destroyed(
                civ,
                world
                    .cities
                    .iter()
                    .map(|c| (c.city_id != 0, (c.owner & 15) as u8)),
                // The role is read from the rules' text: only for this civ's own units.
                world.units.iter().map(|u| {
                    let own = u.id != 0 && u.owner == civ;
                    let settler = own && rules.unit_role(usize::from(u.type_id)) == Some(5);
                    (u.id != 0, u.owner, if settler { 5 } else { 0 })
                }),
            )
        })
        .fold(0, |mask, civ| mask | 1 << civ)
}

/// The score's inputs for `civ` as this engine holds them. The spaceship is not tracked. The pollution is the per-map rows' (`0x486cb3`), which the round close writes:
/// what happened since is not in the score yet.
pub fn score_inputs(world: &WorldState, rules: &Rules, civ: u8, peace_turns: i16) -> ScoreInputs {
    let c = usize::from(civ);
    let in_play = world.living_civs();
    ScoreInputs {
        civ,
        turn: world.turn,
        peace_turns,
        flags: world.research_settings.flags,
        options: world.game_flags,
        barbarians: (world.seed_word & 255) as u8,
        opponents: world.rivals,
        alive_mask: in_play.iter().fold(1, |mask, &civ| mask | 1 << civ),
        future: world.research[c].future,
        reputation: world.ai_state.reputation[c],
        kills: world.casualties(civ),
        ship: world.ship_score(rules, civ),
        weights: Weights::from_rules(rules),
        cities: world
            .cities
            .iter()
            .map(|k| ScoreCity {
                live: k.city_id != 0,
                owner: (k.owner & 15) as u8,
                size: k.size as i8,
                happy: k.happy as i8,
                unhappy: k.unhappy as i8,
            })
            .collect(),
        wonders: world.wonders,
        maps: world
            .warming
            .maps
            .iter()
            .map(|m| (m.polluted, m.tally))
            .collect(),
    }
}

impl Game {
    /// How the game ended; `None` while it is being played.
    pub fn ending(&self) -> Option<Ending> {
        self.world.game_over.and(self.end.ending)
    }

    /// Whether play went on past an end.
    pub fn played_on(&self) -> bool {
        self.end.continued
    }

    /// Whether the last round close raised the year-2000 warning.
    pub fn retirement_warning(&self) -> bool {
        self.end.warning
    }

    /// The score `civ` would have now.
    pub fn score(&self, civ: u8) -> Score {
        final_score(&score_inputs(
            &self.world,
            &self.rules,
            civ,
            self.end.peace_turns.unwrap_or(0),
        ))
    }

    fn human(&self) -> Option<u8> {
        (1..8u8).find(|&c| self.world.human_mask & (1 << c) != 0)
    }

    fn end_game(&mut self, cause: Cause, civ: Option<u8>) {
        let score = civ
            .filter(|_| !self.end.continued)
            .map(|civ| self.score(civ));
        self.end.ending = Some(Ending {
            cause,
            turn: self.world.turn,
            year: self.world.year,
            civ,
            score,
        });
        if matches!(cause, Cause::Conquest | Cause::DateLimit) {
            self.world.research_settings.flags |= 2;
        }
        self.world.game_over = Some(EventGameOver {
            turn: self.world.turn,
            endscreens: true,
        });
    }

    /// How often the slot `civ` has been restarted by a new tribe. A player made for an
    /// earlier tribe is stale once this changes.
    pub(crate) fn restarts(&self, civ: u8) -> u8 {
        self.end.restarts[usize::from(civ & 7)]
    }

    /// The destruction of civilizations (`0x48bb52`): each one that has just lost its last city
    /// and settler loses its units, and a computer civilization is restarted by a new tribe in
    /// its slot ([`crate::restart`]), whose player is dropped. Then the game may be over: the
    /// human's own loss is a defeat, and fewer than two civilizations left a conquest.
    pub(crate) fn check_endings(&mut self) {
        self.look_for_endings();
        self.ask_scripts_of_the_end();
    }

    /// A scenario's scripts can say that the game goes on (ToTPP's onGameEnds, *static*: `0x474137`, once for each end).
    /// A retirement does not pass there. *Policy:* the person's defeat is told and ends the game all the same, because
    /// there is nobody left to play on.
    fn ask_scripts_of_the_end(&mut self) {
        if self.end.told || !self.world.has_scripts() {
            return;
        }
        let Some(over) = self.world.game_over else {
            return;
        };
        let cause = self.end.ending.as_ref().map(|e| e.cause);
        self.end.told = true;
        let reason = match cause {
            Some(cause) => cause.reason(),
            None => Some(6),
        };
        let Some(reason) = reason else {
            return;
        };
        // Scripts are told nothing of a game that is over.
        self.world.game_over = None;
        let ends = self.tell_scripts(crate::scripts::Hook::GameEnds(reason))
            != crate::scripts::Answer::Yes(false);
        if ends || cause == Some(Cause::Defeat) {
            self.world.game_over = Some(over);
            return;
        }
        // An end a script made just now is not asked about: it would be asked for ever.
        self.end.told = self.world.game_over.is_some();
        if cause.is_some() {
            self.end.ending = None;
            self.end.continued = true;
            self.world.research_settings.flags |= 0x20;
        }
    }

    fn look_for_endings(&mut self) {
        let now = standing(&self.world, &self.rules);
        let lost = self.end.standing & !now;
        // A civil war's new civ took a leader.
        for civ in (1..8u8).filter(|c| now & !self.end.standing & (1 << c) != 0) {
            let leader = self.world.ai_state.leader_ids[usize::from(civ)];
            crate::restart::mark_used(&mut self.end.leader_uses, leader);
        }
        self.end.standing = now;
        if lost == 0 {
            return;
        }
        let mut restarted = 0u8;
        for civ in (1..8u8).filter(|c| lost & (1 << c) != 0) {
            let bit = 1u8 << civ;
            // Highest slot first, as the original walks them.
            let units: Vec<usize> = (0..self.world.units.len())
                .rev()
                .filter(|&i| {
                    let u = &self.world.units[i];
                    u.id != 0 && u.owner == civ
                })
                .collect();
            self.world.kill_units(&units);
            crate::restart::forget_cities(&mut self.world, civ);
            let all_ai = self.world.human_mask == 0;
            if self.world.human_mask & bit != 0
                || (all_ai && !crate::restart::RESTART_IN_ALL_AI_GAMES)
            {
                continue;
            }
            crate::restart::hide_map(&mut self.world, civ);
            if crate::restart::restart(&mut self.world, &self.rules, civ, &mut self.end.leader_uses)
            {
                restarted |= bit;
                self.end.restarts[usize::from(civ)] =
                    self.end.restarts[usize::from(civ)].saturating_add(1);
                let slot = usize::from(civ);
                if let Some(player) = self.players.get_mut(slot).and_then(Option::take) {
                    self.heirs[slot] = Some(player.fresh());
                }
            }
        }
        let now = standing(&self.world, &self.rules);
        self.end.standing = now;
        if self.world.game_over.is_some() {
            return;
        }
        match self.human() {
            Some(human) if lost & (1 << human) != 0 => self.end_game(Cause::Defeat, Some(human)),
            human if (now | restarted).count_ones() < 2 && !self.end.continued => {
                let winner = human
                    .filter(|&c| now & (1 << c) != 0)
                    .or_else(|| (1..8).find(|&c| now & (1 << c) != 0));
                self.end_game(Cause::Conquest, winner);
            }
            _ => {}
        }
    }

    /// After a round close that began at `turn`: the peace count, destroyed civilizations,
    /// then the date limit. A scenario's turn limit is not parsed, so scenarios have no date end.
    pub(crate) fn after_round(&mut self, turn: i16) {
        if self.world.turn == turn {
            return;
        }
        if self.world.turn >= 200 {
            self.end.peace_turns = self.end.peace_turns.map(|n| n.saturating_add(1));
        }
        self.end.warning = false;
        self.check_endings();
        if let Some(civ) = self
            .end
            .arrived
            .take()
            .filter(|_| self.world.game_over.is_none())
        {
            let person = self.human();
            let cause = match person == Some(civ) {
                true => Cause::Spaceship,
                false => Cause::RivalSpaceship,
            };
            self.end_game(cause, person.or(Some(civ)));
            self.ask_scripts_of_the_end();
            return;
        }
        let flags = self.world.research_settings.flags;
        if self.world.game_over.is_some() || flags & 0x80 != 0 {
            return;
        }
        match date_step(flags, 0, 0, self.world.turn, self.world.year) {
            DateStep::RetireWarning => self.end.warning = true,
            DateStep::Retire => {
                self.end_game(Cause::DateLimit, self.human());
                self.ask_scripts_of_the_end();
            }
            _ => {}
        }
    }

    /// The first ship of the game that comes in, before the round's events (`0x4740f9`): ALPHACENTAURIARRIVAL takes it up
    /// if the scenario has such an event for it, and the game goes on; else it ends.
    pub(crate) fn receive_a_ship(
        &mut self,
        done: &mut Vec<(crate::events::Effect, crate::effects::Applied)>,
    ) {
        let Some(civ) = self.world.ship_comes_in() else {
            return;
        };
        let parts = self.world.ship(civ).parts;
        let ctx = crate::events::Ctx {
            attacker: Some(self.world.civ_name(civ)),
            size: Some(parts[3].min(parts[4]).into()),
            ..Default::default()
        };
        let effects = match self.events.as_mut() {
            Some(events) => events.fire(crate::events::ARRIVAL, &ctx),
            None => Vec::new(),
        };
        if effects.is_empty() {
            self.end.arrived = Some(civ);
            return;
        }
        let applied = self.world.apply_effects(&self.rules, &effects);
        done.extend(effects.into_iter().zip(applied));
    }

    /// An attack between two civilizations other than the barbarians ends the peace.
    pub(crate) fn break_peace(&mut self) {
        self.end.peace_turns = self.end.peace_turns.map(|_| 0);
    }

    /// Begin `civ`'s turn: its turn-start order pass, which can lose its last units (a Go To that
    /// sinks a ship), then the endings. False when the civ has no turn to play: it is destroyed,
    /// a new tribe has its slot, or the game is over. Such a turn has no order for a replay to
    /// begin it with, so the log gets a line of its own.
    pub(crate) fn begin_turn(&mut self, civ: u8) -> bool {
        if self.world.turn_has_begun(civ) {
            // Every order since then was followed by the check.
            return self.world.game_over.is_none() && self.world.civ_alive(civ);
        }
        // Whatever ran since the last check, a staged city pass for one.
        self.check_endings();
        if self.world.game_over.is_some() || !self.world.civ_alive(civ) {
            return false;
        }
        let tribe = self.restarts(civ);
        self.begin_scripted_turn(civ);
        self.world.begin_civ_turn(&self.rules, civ);
        self.take_the_towns();
        self.check_endings();
        self.change_files(civ);
        let plays = self.world.game_over.is_none()
            && self.restarts(civ) == tribe
            && self.world.civ_alive(civ);
        if !plays {
            self.log
                .push_str(&format!("Q {} {civ} lost-at-start\n", self.world.turn));
        }
        plays
    }

    /// Units whose Go To has brought them to an empty foreign city take it, with all that follows from it.
    pub(crate) fn take_the_towns(&mut self) {
        if self.world.at_gates.is_empty() {
            return;
        }
        self.world.enter_cities(&self.rules, self.events.as_mut());
        self.settle_city_news();
        self.after_scripts();
    }

    /// The player `civ` retires (`0x4bcebd`).
    pub(crate) fn retire(&mut self, civ: u8) -> Result<(), &'static str> {
        if self.world.game_over.is_some() {
            return Err("game over");
        }
        // Already done in a session; a replay has no order to begin the turn with.
        if self.world.works_cities_first() && !self.world.turn_has_begun(civ) {
            self.begin_turn(civ);
        }
        self.world.begin_civ_turn(&self.rules, civ);
        self.log
            .push_str(&format!("Q {} {civ} retire\n", self.world.turn));
        self.end_game(Cause::Retired, Some(civ));
        Ok(())
    }

    /// The yes to "keep playing", offered after a conquest and after the year 2020.
    pub(crate) fn play_on(&mut self, civ: u8) -> Result<(), &'static str> {
        if !self.ending().is_some_and(|e| e.may_play_on()) {
            return Err("play cannot go on");
        }
        self.log
            .push_str(&format!("Q {} {civ} play-on\n", self.world.turn));
        self.end.continued = true;
        self.end.told = false;
        self.world.research_settings.flags |= 0x20;
        self.world.game_over = None;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VECTORS: &str = include_str!("../../../docs/evidence/victory-vectors.txt");

    fn cases(kind: &str) -> Vec<Vec<&'static str>> {
        let found: Vec<Vec<&str>> = VECTORS
            .lines()
            .filter_map(|l| l.strip_prefix(kind)?.strip_prefix(' '))
            .map(|l| l.split(' ').collect())
            .collect();
        assert!(found.len() >= 500, "{kind}: {} cases", found.len());
        found
    }

    fn num<T: std::str::FromStr>(s: &str) -> T
    where
        T::Err: std::fmt::Debug,
    {
        s.parse().unwrap()
    }

    fn nums<T: std::str::FromStr>(s: &str) -> Vec<T>
    where
        T::Err: std::fmt::Debug,
    {
        s.split(',').map(num).collect()
    }

    fn list<T: std::str::FromStr>(s: &str) -> Vec<Vec<T>>
    where
        T::Err: std::fmt::Debug,
    {
        if s == "-" {
            Vec::new()
        } else {
            s.split('+').map(nums).collect()
        }
    }

    #[test]
    fn scenario_objective_verdicts_match_native_vectors() {
        use ObjectiveVerdict::*;

        let vectors = include_str!("../../../docs/evidence/scenario-objectives-vectors.txt");
        let mut world = crate::boot(&crate::tests_support::synthetic_save(), 0);
        let city = world.cities[0].clone();
        world.wonders = [-1; 28];
        let mut seen = 0;
        for line in vectors.lines().filter(|line| !line.starts_with('#')) {
            let (_, native) = line.split_once(" -> ").unwrap();
            let fields: Vec<_> = native.split_whitespace().collect();
            let words: Vec<i16> = nums(fields[1]);
            let tallies: Vec<i32> = nums(fields[2]);
            let expected: Vec<usize> = if fields[3] == "-" {
                Vec::new()
            } else {
                nums(fields[3])
            };
            world.research_settings.flags = num(fields[0]);
            world.ai_state.scenario_flags = Some(words[0] as u16);
            world.scenario_objectives = Some(ScenarioObjectives {
                protagonist_word: words[1],
                decisive_victory: words[2],
                marginal_victory: words[3],
                marginal_defeat: words[4],
                decisive_defeat: words[5],
            });
            world.cities.clear();
            for (civ, &count) in tallies.iter().enumerate() {
                for _ in 0..count {
                    let mut c = city.clone();
                    c.city_id = 1;
                    c.owner = civ as u16;
                    c.flags = 0x0400_0000;
                    world.cities.push(c);
                }
            }
            let verdicts = [
                DecisiveVictory,
                MarginalVictory,
                Stalemate,
                MarginalDefeat,
                DecisiveDefeat,
            ];
            for civ in 0..8 {
                let report = objective_score(&world, civ, ObjectiveCountRule::Original);
                assert_eq!(
                    report.map(|score| score.verdict),
                    expected.get(usize::from(civ)).map(|&i| verdicts[i]),
                    "seat {civ}, {line}"
                );
            }
            seen += 1;
        }
        assert_eq!(seen, 1500);
    }

    #[test]
    fn scenario_objective_tally_counts_live_cities_and_enabled_wonders() {
        let mut world = crate::boot(&crate::tests_support::synthetic_save(), 0);
        let city = world.cities[0].clone();
        world.cities = vec![city; 4];
        for (slot, flags) in [0x0400_0000, 0x1000_0000, 0x0400_0000, 0x0400_0000]
            .into_iter()
            .enumerate()
        {
            let city = &mut world.cities[slot];
            city.owner = 1;
            city.city_id = slot as u32 + 1;
            city.flags = flags;
        }
        world.cities[2].city_id = 0;
        world.cities[3].owner = 2;
        world.wonders = [-1; 28];
        world.wonders[..3].copy_from_slice(&[1, 1, 2]);
        world.research_settings.flags = 0x80;
        world.ai_state.scenario_flags = Some(6);
        world.scenario_objectives = Some(ScenarioObjectives {
            protagonist_word: 1,
            decisive_victory: 7,
            marginal_victory: 6,
            marginal_defeat: 2,
            decisive_defeat: 1,
        });
        let original = objective_score(&world, 1, ObjectiveCountRule::Original).unwrap();
        assert_eq!((original.own, original.deciding, original.total), (3, 3, 4));
        assert_eq!(original.verdict, ObjectiveVerdict::Stalemate);
        let patched = objective_score(&world, 2, ObjectiveCountRule::TotppMajorObjectives).unwrap();
        assert_eq!((patched.own, patched.deciding, patched.total), (1, 6, 7));
        assert_eq!(patched.verdict, ObjectiveVerdict::MarginalDefeat);

        world.ai_state.scenario_flags = Some(2);
        let patched = objective_score(&world, 1, ObjectiveCountRule::TotppMajorObjectives).unwrap();
        assert_eq!((patched.own, patched.deciding, patched.total), (4, 4, 5));
        world.cities[1].flags |= 0x0400_0000;
        let patched = objective_score(&world, 1, ObjectiveCountRule::TotppMajorObjectives).unwrap();
        assert_eq!((patched.own, patched.deciding, patched.total), (2, 2, 3));
        world.cities[0].map_id = 1;
        assert!(objective_score(&world, 1, ObjectiveCountRule::Original).is_none());
    }

    /// The points of `0x4870ec..0x487192`. 840 is what the original's score window showed for West
    /// Rome in a stalemate with 34 objectives (`https://github.com/diegoami/totengine-lab/blob/archive-2026-12/docs-lab/fall-of-rome-pilot.md`).
    #[test]
    fn a_scenario_result_scores_the_verdict_and_the_objectives() {
        let rules = tot_kit::parse_rules("");
        let mut world = crate::boot(&crate::tests_support::synthetic_save(), 0);
        world.cities = vec![world.cities[0].clone(); 35];
        for (slot, city) in world.cities.iter_mut().enumerate() {
            city.owner = if slot < 34 { 1 } else { 2 };
            city.city_id = slot as u32 + 1;
            city.flags = 0x0400_0000;
        }
        world.research_settings.flags = 0x80;
        world.ai_state.scenario_flags = Some(2);
        world.scenario_objectives = Some(ScenarioObjectives {
            protagonist_word: 1,
            decisive_victory: 42,
            marginal_victory: 37,
            marginal_defeat: 31,
            decisive_defeat: 26,
        });
        let result = |w: &WorldState, seat| {
            scenario_result(w, &rules, seat, ObjectiveCountRule::Original).unwrap()
        };
        let rome = result(&world, 1);
        assert_eq!(rome.score.final_score(), 840);
        assert_eq!(rome.objectives.unwrap().deciding_civ(), 1);
        for (threshold, verdict, own, other) in [
            (34, ObjectiveVerdict::DecisiveVictory, 1340, 10),
            (35, ObjectiveVerdict::MarginalVictory, 1090, 260),
        ] {
            let objectives = world.scenario_objectives.as_mut().unwrap();
            objectives.decisive_victory = threshold;
            objectives.marginal_victory = 34;
            let (rome, rival) = (result(&world, 1), result(&world, 2));
            assert_eq!(rome.score.final_score(), own);
            assert_eq!(rival.score.final_score(), other);
            let rival = rival.objectives.unwrap();
            assert_eq!(rival.verdict, verdict.opposite());
            assert_eq!(
                (rival.deciding_civ(), rival.deciding_verdict()),
                (1, verdict)
            );
        }
        // Alone in the world: twice.
        world.units.clear();
        world.cities.pop();
        assert_eq!(result(&world, 1).score.final_score(), 2 * 1090);
        // Without the objectives' bit the score is the ordinary one; other maps' cities are not counted.
        world.cities[0].map_id = 1;
        assert_eq!(
            scenario_result(&world, &rules, 1, ObjectiveCountRule::Original),
            None
        );
        world.ai_state.scenario_flags = Some(0);
        let ordinary = result(&world, 1);
        assert_eq!(ordinary.objectives, None);
        assert_eq!(
            ordinary.score,
            final_score(&score_inputs(&world, &rules, 1, 0))
        );
    }

    /// El Aurens takes 100 for each unit lost, and a file brings its own losses along.
    #[test]
    fn the_score_counts_the_lost() {
        let mut save = crate::tests_support::synthetic_save();
        save.ai_state.casualties[1][3] = 2;
        let mut world = crate::boot(&save, 1);
        let rules = Rules::default();
        let mut unit = world.units[0].clone();
        (unit.owner, unit.type_id) = (1, 5);
        world.count_casualty(&unit);
        assert_eq!((world.casualties(1), world.casualties(2)), (3, 0));
        let mut inputs = score_inputs(&world, &rules, 1, 0);
        inputs.weights.casualty = -100;
        assert_eq!(final_score(&inputs).casualties, -300);
    }

    #[test]
    fn native_victory_scores() {
        for f in cases("score") {
            let w: Vec<i8> = nums(f[12]);
            let inputs = ScoreInputs {
                civ: num(f[0]),
                turn: num(f[1]),
                peace_turns: num(f[2]),
                flags: num(f[3]),
                options: num(f[4]),
                barbarians: num(f[6]),
                opponents: num(f[7]),
                alive_mask: num(f[8]),
                future: num(f[9]),
                ship: (0, false),
                reputation: num(f[10]),
                kills: num(f[11]),
                weights: Weights::from_bytes(w.try_into().unwrap()),
                cities: list::<i16>(f[13])
                    .iter()
                    .map(|c| ScoreCity {
                        live: c[0] != 0,
                        owner: c[1] as u8,
                        size: c[2] as i8,
                        happy: c[3] as i8,
                        unhappy: c[4] as i8,
                    })
                    .collect(),
                wonders: nums::<i16>(f[14]).try_into().unwrap(),
                maps: list::<i16>(f[15]).iter().map(|m| (m[0], m[1])).collect(),
            };
            let s = final_score(&inputs);
            let parts = [
                s.citizens,
                s.achievements,
                s.pollution,
                s.peace,
                s.future,
                s.barbarians,
                s.casualties,
                s.betrayals,
                s.total,
                s.bonus,
            ];
            assert_eq!(parts.to_vec(), nums::<i32>(f[16]), "{f:?}");
        }
    }

    #[test]
    fn native_victory_dates() {
        for f in cases("date") {
            let (flags, reason): (u16, u32) = (num(f[0]), num(f[1]));
            let step = date_step(flags, reason, num(f[2]), num(f[3]), num(f[4]));
            let expected = match f[8] {
                "-" => DateStep::Nothing,
                "SCENARIOENDS" => DateStep::ScenarioWarning,
                "SCENARIOEND" => DateStep::ScenarioEnd,
                "PLANRETIRE" => DateStep::RetireWarning,
                "DORETIRE" => DateStep::Retire,
                other => panic!("box {other}"),
            };
            assert_eq!(step, expected, "{f:?}");
            let after = (num::<u16>(f[6]), num::<u32>(f[7]));
            let want = if step.ends() {
                (flags | 2, 5)
            } else {
                (flags, reason)
            };
            assert_eq!(after, want, "{f:?}");
        }
    }

    #[test]
    fn native_victory_destroyed_civs() {
        for f in cases("destroy") {
            let roles: Vec<u8> = nums(f[2]);
            let destroyed = civ_destroyed(
                num(f[0]),
                list::<u8>(f[1]).iter().map(|c| (c[0] != 0, c[1])),
                list::<u8>(f[3])
                    .iter()
                    .map(|u| (u[0] != 0, u[1], roles[usize::from(u[2])])),
            );
            assert_eq!(destroyed, f[4] == "1", "{f:?}");
        }
    }

    #[test]
    fn native_victory_after_an_end() {
        for f in cases("after") {
            let (reason, year, flags): (u32, i16, u16) = (num(f[0]), num(f[1]), num(f[2]));
            let got = after_end(reason, year, flags, f[3] == "1");
            assert_eq!(got.quits, f[4] == "1", "{f:?}");
            assert_eq!(got.flags, num::<u16>(f[5]), "{f:?}");
            assert_eq!(f[6], "0", "the reason is cleared");
            let screens: Vec<&str> = f[7].split('+').collect();
            for window in ["score", "rating", "fame"] {
                assert_eq!(screens.contains(&window), got.score_windows, "{f:?}");
            }
            assert_eq!(f[8] == "KEEPPLAYING", got.asks, "{f:?}");
        }
    }

    #[test]
    fn native_victory_ratings() {
        for f in cases("rating") {
            let score = Score {
                bonus: num(f[1]),
                total: num(f[2]),
                ..Score::default()
            };
            let got = rating(num(f[0]), &score);
            assert_eq!(got, (num(f[3]), num(f[4])), "{f:?}");
        }
    }

    #[test]
    fn victory_weights_come_from_the_rules() {
        let mut text = String::from("@COSMIC\n");
        for v in [0; 22].into_iter().chain([2, 30, 3, -7, 4, 6, -1, 9]) {
            text.push_str(&format!("{v}\n"));
        }
        let rules = tot_kit::parse_rules(&text);
        assert_eq!(
            Weights::from_rules(&rules),
            Weights::from_bytes([2, 30, 3, -7, 4, 6, -1, 9])
        );
        assert_eq!(
            Weights::from_rules(&tot_kit::parse_rules("")),
            Weights::default()
        );
    }

    #[test]
    fn victory_the_bonus_line_needs_a_larger_bonus() {
        let score = |bonus, total| Score {
            bonus,
            total,
            ..Score::default()
        };
        assert!(score(2, 1).is_bonus());
        assert!(!score(1, 1).is_bonus());
    }
}
