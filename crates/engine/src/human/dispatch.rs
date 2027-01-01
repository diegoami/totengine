//! What a person hears of the computer civs of `original-units-1` while they move (row 9): what an emissary
//! said ([`crate::native_ai::parley`]), attacks on the person's units, cities taken, wars begun. The other
//! policies' sessions report nothing here.
//!
//! News only: it follows from the moves, is not in a checkpoint and is made again when one is replayed.

use super::*;
use crate::diplomat::Detail;
use crate::native_ai::parley::{About, Answer, AudienceChoice, Cause, Question, Said};
use tidings::{Before, Rumours};

mod tidings;

const CEASE_FIRE: u32 = 2;
const PEACE: u32 = 4;
const WAR: u32 = 0x2000;
const EMBASSY: u32 = 0x80;
/// The attack of a nuclear missile.
const NUCLEAR: u32 = 99;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dispatch {
    /// A box of a talk with `civ`, by its key in `Game.txt`; it asked for nothing.
    Spoke {
        civ: u8,
        key: &'static str,
        gold: i32,
        about: About,
    },
    /// Units of `civ` (0: barbarians) attacked at `at`; `kind` is the attacker's type where it is known, `lost`
    /// the types of the person's units that fell.
    Attacked {
        civ: u8,
        kind: Option<u8>,
        at: (u16, u16),
        lost: Vec<u8>,
        /// The attacker won.
        won: bool,
    },
    /// Units of the person's are no more, and nobody fought them: they went with their home town, or a script or an event
    /// took them. The original says nothing.
    Gone {
        town: Option<String>,
        at: (u16, u16),
        lost: Vec<u8>,
    },
    /// `civ` took the city, with `gold` from the treasury, or left nothing of it.
    CityLost {
        civ: u8,
        name: String,
        at: (u16, u16),
        gold: i32,
        razed: bool,
    },
    /// A Diplomat of `civ` was at work in the city; a revolt he raised is a [`Dispatch::CityLost`].
    Mission { civ: u8, city: String, deed: Deed },
    /// `civ` bribed the person's unit that stood at `at` (`@DESERTED`).
    Bribed { civ: u8, kind: u8, at: (u16, u16) },
    /// `civ` attacked without a declaration, whatever the treaty.
    SneakAttack { civ: u8, broke_cease_fire: bool },
    /// An envoy of `civ` bought the city's garrison and people (`@CIVILWAR`). A [`Dispatch::CityLost`] follows.
    Revolt { civ: u8, city: String },
    /// `civ` has an embassy in one of the person's cities now (`@ENEMYEMBASSY`).
    Embassy { civ: u8, city: String },
    /// An envoy of `civ` looked the city over (`@ENEMYINVESTIGATE`).
    Investigated { civ: u8, city: String },
    /// The person's defence shot down a nuclear missile of `civ`'s (`@SDI`).
    NukeStopped { civ: u8, city: String },
    /// A wonder went with a lost city (`@LOSTWONDER`).
    WonderLost { civ: u8, wonder: u8 },
    /// The conqueror of a city took an advance (`@TOOKCIV`).
    AdvanceTaken { civ: u8, advance: u8 },
    /// The person's Partisans rose about a lost city (`@PARTISANS`).
    Partisans { city: String },
    /// `civ` sent the person's envoy home (`@UPYOURS`).
    EnvoyExpelled { civ: u8, kind: u8, at: (u16, u16) },
    /// `civ` destroyed works about a city of the person's. The original says nothing.
    Pillaged { civ: u8, at: (u16, u16) },
    /// A trade route of the person's `city` ended with its other city. The original says nothing.
    TradeEnded { city: String, with: String },
    /// A wonder of another civ (`@STARTWONDER`, `@SWITCHWONDER`, `@ABANDONWONDER`, `@BUILT2`).
    Wonder {
        civ: u8,
        wonder: u8,
        work: Work,
        city: Option<String>,
    },
    /// `@MOVECAPITAL`.
    CapitalMoved { civ: u8, city: String },
    /// `civ` took a city from another (`@CITYCAPTURE2`, to an ally `@CITYWINALLY` and `@CITYLOSEALLY`).
    CityTaken {
        civ: u8,
        from: u8,
        city: String,
        side: Side,
    },
    /// Two other civs' treaties (`@SIGNALLIED`, `@SIGNPEACE`, `@CANCELPEACE`, `@DECLAREWAR`, `@CANCELALLIED`, `@WARENDS`).
    Pact { civ: u8, other: u8, pact: PactNews },
    /// `@DESTROYED`.
    CivDestroyed { civ: u8, by: Option<u8> },
    /// A civ lost its capital and split (`@SCHISM`).
    CivilWar { civ: u8, rebels: u8 },
}

/// What became of a wonder that others build.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Work {
    Begun,
    /// From this wonder to the one told of.
    ChangedFrom(u8),
    GivenUp,
    Built,
}

/// Whose side the person is on where others fight for a city.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    AllyWon,
    AllyLost,
    Others,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PactNews {
    Peace,
    Alliance,
    War,
    PeaceBroken,
    AllianceEnded,
    WarOver,
}

/// What a Diplomat did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Deed {
    Foiled,
    Stole {
        advance: u8,
    },
    /// The improvement gone, or `None` for the city's production.
    Sabotaged {
        improvement: Option<u8>,
    },
    Poisoned,
    Bombed,
}

fn deed(detail: Detail) -> Option<Deed> {
    Some(match detail {
        Detail::Foiled { .. } => Deed::Foiled,
        Detail::Stolen { advance, .. } => Deed::Stole { advance },
        Detail::Sabotaged { target, .. } => Deed::Sabotaged {
            improvement: Some(target).filter(|&t| t != 0),
        },
        Detail::Poisoned { .. } => Deed::Poisoned,
        Detail::Planted { .. } => Deed::Bombed,
        _ => return None,
    })
}

/// What a session keeps of the computer civs' news and of the talk that waits.
#[derive(Clone, Default)]
pub(super) struct Foreign {
    /// Since the person's last turn ended, oldest first, and how many in this session.
    pub(super) dispatches: Vec<Dispatch>,
    pub(super) serial: u64,
    /// The answers given in the talk that waits for one, and how many of its boxes have been told.
    answers: Vec<Answer>,
    told: usize,
    /// The wonders of others the person has heard of.
    rumours: Rumours,
}

/// A unit that is no more: its type, its place and its home.
type Fallen = (u8, (u16, u16), usize);

/// The person's things before a computer civ's order.
struct Watch {
    units: Vec<(usize, u32, u8, (u16, u16))>,
    /// The home of each of these units.
    homes: Vec<usize>,
    cities: Vec<(usize, u32, String, (u16, u16))>,
    gold: i32,
    word: u32,
    before: Before,
}

impl Watch {
    fn new(game: &Game, human: u8, civ: u8) -> Self {
        let world = &game.world;
        let own = |u: &&crate::Unit| u.id != 0 && u.owner == human;
        Watch {
            units: (world.units.iter().enumerate())
                .filter(|(_, u)| own(u))
                .map(|(i, u)| (i, u.id, u.type_id, (u.x, u.y)))
                .collect(),
            homes: (world.units.iter().filter(own))
                .map(|u| usize::from(u.home))
                .collect(),
            cities: (world.cities.iter().enumerate())
                .filter(|(_, c)| c.city_id != 0 && c.owner & 15 == u16::from(human))
                .map(|(i, c)| (i, c.city_id, c.name.clone(), (c.x, c.y)))
                .collect(),
            gold: world.treasury[usize::from(human)],
            word: world.diplomacy[usize::from(human)][usize::from(civ & 7)],
            before: Before::new(game, human),
        }
    }

    /// What came of the order.
    fn report(self, game: &mut Game, human: u8, civ: u8) -> Vec<Dispatch> {
        let attack = |kind: u8| game.rules.unit_attack(usize::from(kind));
        let nuclear = |kind: u8| attack(kind).is_some_and(|a| a >= NUCLEAR);
        let world = &mut game.world;
        let news = world
            .native_ai
            .as_mut()
            .map(|ai| (std::mem::take(&mut ai.blows), std::mem::take(&mut ai.deeds)));
        let (blows, deeds) = news.unwrap_or_default();
        let mut out = Vec::new();
        let now = world.diplomacy[usize::from(human)][usize::from(civ & 7)];
        if civ != 0 && self.word & WAR == 0 && now & WAR != 0 {
            out.push(Dispatch::SneakAttack {
                civ,
                broke_cease_fire: self.word & (CEASE_FIRE | PEACE) == CEASE_FIRE,
            });
        }
        // Type, place and home.
        let mut fallen: Vec<Fallen> = (self.units.iter().zip(&self.homes))
            .filter(|((i, id, ..), _)| world.units.get(*i).is_none_or(|u| u.id != *id))
            .map(|(&(_, _, kind, at), &home)| (kind, at, home))
            .collect();
        for blow in blows.iter().filter(|b| b.rival == human) {
            let (here, rest) = fallen.into_iter().partition(|f| f.1 == blow.at);
            fallen = rest;
            let here: Vec<Fallen> = here;
            let city = self.cities.iter().find(|c| c.3 == blow.at);
            if let Some((_, _, name, _)) = city.filter(|_| !blow.won && nuclear(blow.kind)) {
                out.push(Dispatch::NukeStopped {
                    civ: blow.civ,
                    city: name.clone(),
                });
                continue;
            }
            out.push(Dispatch::Attacked {
                civ: blow.civ,
                kind: Some(blow.kind),
                at: blow.at,
                lost: here.into_iter().map(|f| f.0).collect(),
                won: blow.won,
            });
        }
        for (civ, city, detail) in deeds {
            let name = self.cities.iter().find(|c| c.0 == city);
            let Some(city) = name.map(|(_, _, name, _)| name.clone()) else {
                continue;
            };
            let embassy = |word: u32| word & EMBASSY != 0;
            let word = world.diplomacy[usize::from(civ & 7)][usize::from(human)];
            if matches!(detail, Detail::Incited { .. }) {
                out.push(Dispatch::Revolt { civ, city });
            } else if let Some(deed) = deed(detail) {
                out.push(Dispatch::Mission { civ, city, deed });
            } else if detail == Detail::None {
                // The two missions with nothing more to say.
                let new = embassy(word) && !embassy(self.before.word(civ, human));
                out.push(if new {
                    Dispatch::Embassy { civ, city }
                } else {
                    Dispatch::Investigated { civ, city }
                });
            }
        }
        let gold = (self.gold - world.treasury[usize::from(human)]).max(0);
        // A living unit that is the civ's now was bought, unless it went over with a city.
        let deserted: Vec<Dispatch> = (self.units.iter())
            .filter(|(i, id, ..)| {
                let now = world.units.get(*i).filter(|u| u.id == *id);
                now.is_some_and(|u| u.owner == civ)
            })
            .map(|&(_, _, kind, at)| Dispatch::Bribed { civ, kind, at })
            .collect();
        let mut taken = Vec::new();
        let mut towns = Vec::new();
        for (i, id, name, at) in self.cities {
            let still = world.cities.get(i).filter(|c| c.city_id == id);
            let razed = still.is_none();
            if still.is_some_and(|c| c.owner & 15 == u16::from(human)) {
                continue;
            }
            taken.push(at);
            towns.push((i, name.clone(), at));
            out.extend(
                self.before
                    .wonders_of(i, civ)
                    .into_iter()
                    .filter(|_| !razed),
            );
            out.push(Dispatch::CityLost {
                civ,
                name,
                at,
                gold: if razed { 0 } else { gold },
                razed,
            });
        }
        if taken.is_empty() {
            out.extend(deserted);
            out.extend(self.before.pillaged(world, civ));
        } else {
            out.extend(self.before.after_the_fall(world, human, civ, &taken));
        }
        out.extend(self.before.envoys_sent_home(world, human, civ));
        out.extend(self.before.trade_ended(world, human));
        // Units that stood in a lost city are told with it, those elsewhere that had their home there after it.
        fallen.retain(|f| !taken.contains(&f.1));
        for (town, name, at) in towns {
            let (with, rest) = fallen.into_iter().partition(|f: &Fallen| f.2 == town);
            fallen = rest;
            let with: Vec<Fallen> = with;
            if !with.is_empty() {
                out.push(Dispatch::Gone {
                    town: Some(name),
                    at,
                    lost: with.into_iter().map(|f| f.0).collect(),
                });
            }
        }
        while let Some(&(_, at, _)) = fallen.first() {
            let (lost, rest) = fallen.into_iter().partition(|f: &Fallen| f.1 == at);
            fallen = rest;
            let lost: Vec<Fallen> = lost;
            let lost = lost.into_iter().map(|f| f.0).collect();
            // A nuclear missile falls on the squares about its target too.
            let near = |b: &(u16, u16)| b.0.abs_diff(at.0) + b.1.abs_diff(at.1) <= 4;
            let mut struck = blows.iter().filter(|b| b.rival == human && b.won);
            let missile = struck.find(|b| nuclear(b.kind) && near(&b.at));
            // Barbarians keep no list of their blows.
            out.push(match (missile, civ) {
                (None, 1..) => Dispatch::Gone {
                    town: None,
                    at,
                    lost,
                },
                _ => Dispatch::Attacked {
                    civ,
                    kind: missile.map(|b| b.kind),
                    at,
                    lost,
                    won: true,
                },
            });
        }
        out
    }
}

/// What a due talk came to.
pub(crate) enum Heard {
    /// None is due.
    Nothing,
    Done(u8, Vec<Said>),
    /// It waits for an answer; all that was said so far.
    Asks(u8, Vec<Said>, Question, Option<Vec<AudienceChoice>>),
}

impl Game {
    /// Hold the next talk that is due with these answers. Without the last one nothing has changed.
    pub(crate) fn hear(&mut self, answers: &[Answer]) -> Heard {
        let next = self.world.native_ai.as_ref();
        let Some(&meeting) = next.and_then(|ai| ai.waiting.first()) else {
            return Heard::Nothing;
        };
        let mut world = self.world.clone();
        let (said, open, choices) = world.open_window(&self.rules, meeting, answers);
        if let Some(question) = open {
            return Heard::Asks(meeting.civ, said, question, choices);
        }
        self.world = world;
        let answers = match meeting.cause {
            Cause::Audience => Answer::log(answers),
            _ => Answer::log(answers).replace(',', ""),
        };
        let answers = if answers.is_empty() { "-" } else { &answers };
        // Replayed by the answers alone; the words say what the talk was about.
        let what = match meeting.cause {
            Cause::Meeting => "parley",
            Cause::Audience => "audience",
            Cause::Demand => "demand",
            Cause::Address { .. } => "address",
            Cause::Plea(_) => "plea",
        };
        self.log_line(&format!(
            "Q {} {} {what} {} {answers}",
            self.world.turn, meeting.person, meeting.civ
        ));
        Heard::Done(meeting.civ, said)
    }
}

/// A unit near a civ's city, and the person's city it would go to; without one it stays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Withdrawal {
    pub kind: u8,
    pub at: (u16, u16),
    pub home: Option<String>,
}

/// Why no emissary can be sent ([`HumanSession::audience`]): the opponents of this game have no moods.
pub const NO_SUCH_TALKS: &str = "this game's opponents have no such talks";
/// The scenario's NEGOTIATION events or its scripts do not let the person address this civ (`0x4279fc`).
pub const TALKS_FORBIDDEN: &str = "the scenario forbids talks with this civilization";
/// The opponents of a new game have not moved yet, and know nobody.
pub const NOBODY_HAS_MOVED: &str = "the opponents have not moved yet";
/// Another question comes first.
pub const A_QUESTION_IS_OPEN: &str = "a question is open";

impl HumanSession {
    /// Hold every talk that is due, up to a question. Another decision of the person's comes first.
    pub(super) fn hear_emissaries(&mut self) {
        if self.watch.is_some() {
            // Nobody is there to receive one, nor to be told of attacks.
            return;
        }
        while self.decision.is_none() && self.game.world.game_over.is_none() {
            let (civ, said, open) = match self.game.hear(&self.foreign.answers) {
                Heard::Nothing => return,
                Heard::Done(civ, said) => (civ, said, None),
                Heard::Asks(civ, said, question, choices) => (civ, said, Some((question, choices))),
            };
            let news = said[self.foreign.told.min(said.len())..].to_vec();
            // Where the person answered, the question has been shown.
            let news = news.into_iter().filter(|s| s.yes.is_none());
            for s in news {
                self.tell(Dispatch::Spoke {
                    civ,
                    key: s.key,
                    gold: s.gold,
                    about: s.about,
                });
            }
            if let Some((Question { key, gold, about }, choices)) = open {
                self.foreign.told = said.len();
                let id = self.allocate_decision();
                self.decision = Some(match choices {
                    None => Decision::Emissary {
                        id,
                        civ,
                        key,
                        gold,
                        about,
                    },
                    Some(choices) => Decision::Audience {
                        id,
                        civ,
                        key,
                        gold,
                        about,
                        choices,
                    },
                });
            } else {
                (self.foreign.told, self.foreign.answers) = (0, Vec::new());
            }
        }
    }

    pub(super) fn answer_emissary(&mut self, decision: u64, yes: bool) -> Result<(), &'static str> {
        if !matches!(self.decision, Some(Decision::Emissary { id, .. }) if id == decision) {
            return Err("no such question");
        }
        self.foreign.answers.push(Answer::Said(yes));
        self.decision = None;
        Ok(())
    }

    /// Whether the person can send an emissary to `civ` now ([`Command::Audience`]), and if not, why.
    pub fn audience(&self, civ: u8) -> Result<(), &'static str> {
        let world = &self.game.world;
        if self.watch.is_some() {
            return Err("nobody is there to send an emissary");
        }
        if world.game_over.is_some() {
            return Err("the game is over");
        }
        if civ == self.human {
            return Err("this is the person's own civilization");
        }
        let whole = world.corrections & crate::native_ai::parley::whole::TALKS != 0;
        if !whole || !self.policy_of(civ).runs_the_originals() {
            return Err(NO_SUCH_TALKS);
        }
        if world.native_ai.is_none() {
            return Err(NOBODY_HAS_MOVED);
        }
        if !world.talks_whole() || !world.runs_native_production(civ) {
            return Err(NO_SUCH_TALKS);
        }
        if !world.civ_alive(civ)
            || world.diplomacy[usize::from(self.human)][usize::from(civ)] & 1 == 0
        {
            return Err("no contact with this civilization");
        }
        if self.talks_forbidden(civ) {
            return Err(TALKS_FORBIDDEN);
        }
        if self.decision.is_some() || world.talk_is_due() {
            return Err(A_QUESTION_IS_OPEN);
        }
        Ok(())
    }

    /// The person's units that an open demand of `civ` for their withdrawal means (`VIOLATOR`), and where they would go.
    pub fn troops_in_question(&self, civ: u8) -> Vec<Withdrawal> {
        let world = &self.game.world;
        let units = world.troops_to_withdraw(&self.game.rules, civ, self.human);
        let named = |(unit, home): (usize, Option<usize>)| Withdrawal {
            kind: world.units[unit].type_id,
            at: (world.units[unit].x, world.units[unit].y),
            home: home.map(|city| world.cities[city].name.clone()),
        };
        units.into_iter().map(named).collect()
    }

    /// The name of the city that an emissary speaks of ([`About::city`]).
    pub fn city_named(&self, slot: usize) -> Option<String> {
        let city = self.game.world.cities.get(slot)?;
        (city.city_id != 0).then(|| city.name.clone())
    }

    /// Where the city of a question ([`About::city`]) lies.
    pub fn city_place(&self, slot: usize) -> Option<(u16, u16)> {
        let city = self.game.world.cities.get(slot)?;
        (city.city_id != 0).then_some((city.x, city.y))
    }

    pub(super) fn begin_audience(&mut self, civ: u8) -> Result<(), &'static str> {
        self.audience(civ)?;
        self.game.world.await_audience(self.human, civ);
        Ok(())
    }

    pub(super) fn answer_audience(
        &mut self,
        decision: u64,
        choice: usize,
    ) -> Result<(), &'static str> {
        match &self.decision {
            Some(Decision::Audience { id, choices, .. }) if *id == decision => {
                if choice >= choices.len() {
                    return Err("no such choice");
                }
            }
            _ => return Err("no such question"),
        }
        self.foreign.answers.push(Answer::Chosen(choice));
        self.decision = None;
        Ok(())
    }

    pub(super) fn tell(&mut self, news: Dispatch) {
        self.foreign.dispatches.push(news);
        self.foreign.serial += 1;
    }

    /// Whether this session tells of the computer civs' moves: of all of them, where the original's AI plays any.
    pub(super) fn reports_moves(&self) -> bool {
        self.policy == crate::campaign::AiPolicy::OriginalUnits1
    }

    /// Run a move of `civ`'s and tell of what came of it to the person.
    pub(super) fn watched<T>(&mut self, civ: u8, moves: impl FnOnce(&mut Game) -> T) -> T {
        if self.watch.is_some() {
            let result = moves(&mut self.game);
            // The policy keeps its blows and deeds for a person to hear of.
            if let Some(ai) = self.game.world.native_ai.as_mut() {
                ai.blows.clear();
                ai.deeds.clear();
            }
            return result;
        }
        if !self.reports_moves() {
            return moves(&mut self.game);
        }
        let watch = Watch::new(&self.game, self.human, civ);
        let result = moves(&mut self.game);
        let (human, game) = (self.human, &mut self.game);
        let rumours = &mut self.foreign.rumours;
        let world = watch.before.of_the_world(game, human, civ, false, rumours);
        let own = watch.report(&mut self.game, human, civ);
        for news in own.into_iter().chain(world) {
            self.tell(news);
        }
        result
    }

    /// The turn of `civ` begins: its cities build, its treaties grow older.
    pub(super) fn watched_turn(&mut self, civ: u8) -> bool {
        if self.watch.is_some() || !self.reports_moves() || self.game.world.turn_has_begun(civ) {
            return self.game.begin_turn(civ);
        }
        let before = Before::new(&self.game, self.human);
        let begun = self.game.begin_turn(civ);
        let rumours = &mut self.foreign.rumours;
        let mut news = before.of_the_world(&self.game, self.human, civ, true, rumours);
        news.extend(before.trade_ended(&self.game.world, self.human));
        for news in news {
            self.tell(news);
        }
        begun
    }

    pub(super) fn watched_submit(&mut self, order: Order) -> OrderResult {
        let civ = self.cursor;
        self.seeing(civ, |s| s.watched(civ, |game| game.submit(civ, order)))
    }

    pub(super) fn watched_barbarian_visit(&mut self) -> crate::barbarian_turn::Visit {
        self.seeing(0, |s| s.watched(0, Game::barbarian_visit))
    }
}

#[cfg(test)]
mod tests;
