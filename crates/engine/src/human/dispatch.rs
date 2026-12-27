//! What a person hears of the computer civs of `original-units-1` while they move (row 9): what an emissary
//! said ([`crate::native_ai::parley`]), attacks on the person's units, cities taken, wars begun. The other
//! policies' sessions report nothing here.
//!
//! News only: it follows from the moves, is not in a checkpoint and is made again when one is replayed.

use super::*;
use crate::diplomat::Detail;
use crate::native_ai::parley::{About, Cause, Question, Said};

const CEASE_FIRE: u32 = 2;
const PEACE: u32 = 4;
const WAR: u32 = 0x2000;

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
#[derive(Default)]
pub(super) struct Foreign {
    /// Since the person's last turn ended, oldest first, and how many in this session.
    pub(super) dispatches: Vec<Dispatch>,
    pub(super) serial: u64,
    /// The answers given in the talk that waits for one, and how many of its boxes have been told.
    answers: Vec<bool>,
    told: usize,
}

/// The person's things before a computer civ's order.
struct Watch {
    units: Vec<(usize, u32, u8, (u16, u16))>,
    cities: Vec<(usize, u32, String, (u16, u16))>,
    gold: i32,
    word: u32,
}

impl Watch {
    fn new(world: &crate::WorldState, human: u8, civ: u8) -> Self {
        let own = |u: &&crate::Unit| u.id != 0 && u.owner == human;
        Watch {
            units: (world.units.iter().enumerate())
                .filter(|(_, u)| own(u))
                .map(|(i, u)| (i, u.id, u.type_id, (u.x, u.y)))
                .collect(),
            cities: (world.cities.iter().enumerate())
                .filter(|(_, c)| c.city_id != 0 && c.owner & 15 == u16::from(human))
                .map(|(i, c)| (i, c.city_id, c.name.clone(), (c.x, c.y)))
                .collect(),
            gold: world.treasury[usize::from(human)],
            word: world.diplomacy[usize::from(human)][usize::from(civ & 7)],
        }
    }

    /// What came of the order.
    fn report(self, world: &mut crate::WorldState, human: u8, civ: u8) -> Vec<Dispatch> {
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
        let mut fallen: Vec<(u8, (u16, u16))> = (self.units.iter())
            .filter(|(i, id, ..)| world.units.get(*i).is_none_or(|u| u.id != *id))
            .map(|&(_, _, kind, at)| (kind, at))
            .collect();
        for blow in blows.iter().filter(|b| b.rival == human) {
            let (here, rest) = fallen.into_iter().partition(|(_, at)| *at == blow.at);
            fallen = rest;
            let here: Vec<(u8, (u16, u16))> = here;
            out.push(Dispatch::Attacked {
                civ: blow.civ,
                kind: Some(blow.kind),
                at: blow.at,
                lost: here.into_iter().map(|(kind, _)| kind).collect(),
                won: blow.won,
            });
        }
        for (civ, city, detail) in deeds {
            let name = self.cities.iter().find(|c| c.0 == city);
            if let (Some((_, _, name, _)), Some(deed)) = (name, deed(detail)) {
                out.push(Dispatch::Mission {
                    civ,
                    city: name.clone(),
                    deed,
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
        for (i, id, name, at) in self.cities {
            let still = world.cities.get(i).filter(|c| c.city_id == id);
            let razed = still.is_none();
            if still.is_some_and(|c| c.owner & 15 == u16::from(human)) {
                continue;
            }
            taken.push(at);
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
        }
        // Barbarians keep no list of blows. Units that went with a city are told with it.
        fallen.retain(|(_, at)| !taken.contains(at));
        while let Some(&(_, at)) = fallen.first() {
            let lost = (fallen.iter()).filter(|(_, a)| *a == at);
            let lost = lost.map(|&(kind, _)| kind).collect();
            fallen.retain(|(_, a)| *a != at);
            out.push(Dispatch::Attacked {
                civ,
                kind: None,
                at,
                lost,
                won: true,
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
    Asks(u8, Vec<Said>, Question),
}

impl Game {
    /// Hold the next talk that is due with these answers. Without the last one nothing has changed.
    pub(crate) fn hear(&mut self, answers: &[bool]) -> Heard {
        let next = self.world.native_ai.as_ref();
        let Some(&meeting) = next.and_then(|ai| ai.waiting.first()) else {
            return Heard::Nothing;
        };
        let mut world = self.world.clone();
        let (said, open) = world.open_window(&self.rules, meeting, answers);
        if let Some(question) = open {
            return Heard::Asks(meeting.civ, said, question);
        }
        self.world = world;
        let answers: String = answers.iter().map(|&a| if a { 'y' } else { 'n' }).collect();
        let answers = if answers.is_empty() { "-" } else { &answers };
        // Replayed by the answers alone; the words say what the talk was about.
        let what = match meeting.cause {
            Cause::Meeting => "parley",
            Cause::Demand => "demand",
            Cause::Plea(_) => "plea",
        };
        self.log_line(&format!(
            "Q {} {} {what} {} {answers}",
            self.world.turn, meeting.person, meeting.civ
        ));
        Heard::Done(meeting.civ, said)
    }
}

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
                Heard::Asks(civ, said, question) => (civ, said, Some(question)),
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
            if let Some(Question { key, gold, about }) = open {
                self.foreign.told = said.len();
                let id = self.allocate_decision();
                self.decision = Some(Decision::Emissary {
                    id,
                    civ,
                    key,
                    gold,
                    about,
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
        self.foreign.answers.push(yes);
        self.decision = None;
        Ok(())
    }

    pub(super) fn tell(&mut self, news: Dispatch) {
        self.foreign.dispatches.push(news);
        self.foreign.serial += 1;
    }

    /// Whether this session tells of the computer civs' moves.
    fn reports_moves(&self) -> bool {
        self.policy == crate::campaign::AiPolicy::OriginalUnits1
    }

    /// Run a move of `civ`'s and tell of what came of it to the person.
    fn watched<T>(&mut self, civ: u8, moves: impl FnOnce(&mut Game) -> T) -> T {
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
        let watch = Watch::new(&self.game.world, self.human, civ);
        let result = moves(&mut self.game);
        for news in watch.report(&mut self.game.world, self.human, civ) {
            self.tell(news);
        }
        result
    }

    pub(super) fn watched_submit(&mut self, order: Order) -> OrderResult {
        let civ = self.cursor;
        self.watched(civ, |game| game.submit(civ, order))
    }

    pub(super) fn watched_barbarian_visit(&mut self) -> crate::barbarian_turn::Visit {
        self.watched(0, Game::barbarian_visit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A unit that is suddenly the acting civ's was bribed; one that went over with its city is told with it.
    #[test]
    fn a_bribed_unit_is_told_unless_it_went_with_a_city() {
        let (human, civ) = (1, 2);
        let mut world = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let own =
            |w: &crate::WorldState| w.units.iter().position(|u| u.id != 0 && u.owner == human);
        let unit = own(&world).unwrap();
        let mut city = world.cities[0].clone();
        (city.owner, city.city_id, city.name) = (u16::from(human), 77, "Sparta".into());
        world.cities[0] = city;
        let (kind, at) = (
            world.units[unit].type_id,
            (world.units[unit].x, world.units[unit].y),
        );
        let bribed = Dispatch::Bribed { civ, kind, at };

        let mut bought = world.clone();
        bought.units[unit].owner = civ;
        let watch = Watch::new(&world, human, civ);
        assert_eq!(watch.report(&mut bought, human, civ), [bribed]);
        // Nobody's doing but the acting civ's.
        assert_eq!(
            Watch::new(&world, human, 3).report(&mut bought, human, 3),
            []
        );

        bought.cities[0].owner = u16::from(civ);
        let told = Watch::new(&world, human, civ).report(&mut bought, human, civ);
        assert!(matches!(told[..], [Dispatch::CityLost { .. }]), "{told:?}");
    }
}
