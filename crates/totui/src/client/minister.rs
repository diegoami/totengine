//! The Foreign Minister (F3, `Game.txt` `@REPORTFOREIGN`): the person's own standing, every civ in contact with its mood and
//! treaty, and what an embassy tells of it. Whom one is at war with, one may ask for peace here.

use super::reading::Reading;
use super::*;
use engine::human::{ContactRelationship, ForeignCiv, Intelligence, KnownContact};

const TOP: f64 = 228.;
const ROW: f64 = 56.;
/// `Labels.txt`: what the reputation and the power are called (`0x4272b2`, `0x427274`), and that there is no embassy
/// (`0x427699`).
const REPUTATION: usize = 220;
const POWER: usize = 228;
const NO_EMBASSY: usize = 0x91;
const REPUTATIONS: [&str; 8] = [
    "Spotless",
    "Excellent",
    "Honorable",
    "Questionable",
    "Dishonorable",
    "Poor",
    "Despicable",
    "Atrocious",
];
const POWERS: [&str; 7] = [
    "Pathetic",
    "Weak",
    "Inadequate",
    "Moderate",
    "Strong",
    "Mighty",
    "Supreme",
];

pub(super) fn treaty(contact: &KnownContact) -> &'static str {
    match contact.relationship {
        ContactRelationship::Unspecified => "Unspecified",
        ContactRelationship::CeaseFire => "Cease-fire",
        ContactRelationship::Peace => "Peace",
        ContactRelationship::Alliance => "Alliance",
        ContactRelationship::War => "War",
    }
}

fn count(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

impl Client {
    pub(super) fn open_minister(&mut self) {
        let session = self.loaded.as_ref().map(|l| &l.session);
        // Once for as long as the box is open: the moods are weighed on a copy of the world.
        self.foreign = session.map(|s| s.foreign_report());
        self.open(Modal::Contacts);
    }

    fn foreign_civ(&self, civ: u8) -> Option<&ForeignCiv> {
        self.foreign.as_ref()?.civs.iter().find(|c| c.civ == civ)
    }

    fn mood_word(&self, civ: &ForeignCiv) -> Option<String> {
        let rules = self.loaded.as_ref()?.session.rules_in_force();
        let row = rules
            .section("ATTITUDES")?
            .rows
            .get(usize::from(civ.mood?))?;
        let word = row.first()?.trim();
        (!word.is_empty()).then(|| word.to_string())
    }

    /// As the Rules in force call it.
    pub(super) fn government_word(&self, id: u8) -> String {
        let l = self.loaded.as_ref();
        let names = l.map(|l| l.session.rules_in_force().government_names());
        let name = names.and_then(|n| n.get(usize::from(id)).map(|n| n.trim().to_string()));
        name.filter(|n| !n.is_empty())
            .unwrap_or_else(|| routes::government_name(id))
    }

    fn standing(&self) -> Option<String> {
        let report = self.foreign.as_ref()?;
        let (power, fame) = (usize::from(report.power), usize::from(report.reputation));
        let power = self.label(POWER + power, POWERS[power.min(6)]);
        let fame = self.label(REPUTATION + fame, REPUTATIONS[fame.min(7)]);
        let words = self
            .game_box("REPORTFOREIGN")
            .map(|b| b.text.join(" "))
            .filter(|t| t.contains("%STRING1"))
            .unwrap_or_else(|| "Our power is %STRING0 and our reputation is %STRING1.".into());
        Some(words.replace("%STRING0", &power).replace("%STRING1", &fame))
    }

    pub(super) fn minister_buttons(&self) -> Vec<(f64, f64, String, Action)> {
        let ready = |v: &HumanView| v.phase == Phase::Human && v.decision.is_none();
        let Some(v) = self.view() else {
            return Vec::new();
        };
        let mut buttons = Vec::new();
        for (i, contact) in v.contacts.iter().enumerate() {
            let (civ, y) = (contact.civilization, TOP + 4. + i as f64 * ROW);
            if self.foreign_civ(civ).is_some_and(|c| c.known.is_some()) {
                let look = Action::Intelligence(civ);
                buttons.push((708., y, "Intelligence".into(), look));
            }
            let received = self.loaded.as_ref().map(|l| l.session.audience(civ));
            if ready(&v) && received == Some(Ok(())) {
                let send = Action::SendEmissary(civ);
                buttons.push((823., y, "Send Emissary".into(), send));
            } else if ready(&v) && contact.peace_talks_available {
                buttons.push((823., y, "Offer Peace".into(), Action::BeginTalks(civ)));
            }
        }
        buttons
    }

    pub(super) fn minister_draws(&self, v: &HumanView, draws: &mut Vec<Draw>) {
        let (x, room) = (ledger::LEFT + 10., ledger::WIDE - 20.);
        let (body, small) = (style::TYPE_BODY, style::TYPE_SMALL);
        if let Some(words) = self.standing() {
            ledger::say_centred(draws, 194., &words, body, style::text_bright());
        }
        if let Some(who) = self.who_plays_them() {
            ledger::say(draws, (x, 624.), &who, small, style::text_dim(), room);
        }
        if let Some(why) = self.no_emissary(v) {
            ledger::say(draws, (x, 644.), why, small, style::text_dim(), room);
        }
        if v.contacts.is_empty() {
            let none = self.game_box("NOFOREIGN").map(|b| b.text.join(" "));
            let none = none.unwrap_or_else(|| "No known contacts.".into());
            ledger::say_centred(draws, TOP + 8., &none, body, style::text());
        }
        for (row, contact) in v.contacts.iter().enumerate() {
            let y = TOP + row as f64 * ROW;
            let id = contact.civilization;
            let place = (ledger::LEFT + 2., y - 6., ledger::WIDE - 4., ROW - 4.);
            ledger::outline(draws, place, watch::color(id));
            let civ = self.foreign_civ(id);
            // Up to the first of the buttons.
            let room = 600.;
            let who = self.whole_leader(contact, civ);
            ledger::say(draws, (x, y), &who, body, watch::letters(id), room);
            let mut words: Vec<String> = Vec::new();
            words.extend(civ.and_then(|c| self.mood_word(c)));
            words.extend(self.treaty_word(contact));
            words.extend(self.own_bot(id));
            match civ.map(|c| &c.known) {
                Some(Some(k)) => words.extend([
                    self.government_word(k.government),
                    format!("{} gold", k.treasury),
                    count(k.theirs.len(), "advance we lack", "advances we lack"),
                    count(k.cities.len(), "city", "cities"),
                ]),
                Some(None) => words.push(self.label(NO_EMBASSY, "No Embassy")),
                None => (),
            }
            let words = words.join(" · ");
            ledger::say(draws, (x, y + 22.), &words, small, style::text(), room);
        }
    }

    /// Who plays all the others, where it is one computer player.
    fn who_plays_them(&self) -> Option<String> {
        let seats = self.loaded.as_ref()?.session.seats();
        let bot = seats.alike()?;
        Some(format!("Against you: {}.", watch::bot_name(bot)))
    }

    /// Who plays this civ, where each has a computer player of its own.
    fn own_bot(&self, civ: u8) -> Option<String> {
        let session = &self.loaded.as_ref()?.session;
        if session.seats().alike().is_some() {
            return None;
        }
        let bot = session.player_of(civ)?;
        Some(format!("{} {}", seats::sign(bot), watch::bot_name(bot)))
    }

    /// "Emperor Theodosius of the East Romans", as the original has every civ in contact (`0x4274e1..0x427530`).
    fn whole_leader(&self, contact: &KnownContact, civ: Option<&ForeignCiv>) -> String {
        let id = contact.civilization;
        let Some((l, civ)) = self.loaded.as_ref().zip(civ) else {
            return contact.name.clone();
        };
        let names = l.session.names_of(id);
        let leader = names.leader.trim();
        // In a game without tribes nobody has a name.
        if leader.is_empty() || leader == names.plural {
            return contact.name.clone();
        }
        let title = self.title_of(id, civ.ruled, |l| l.session.names_of(id).female);
        let title = title.map_or(String::new(), |t| t + " ");
        format!(
            "{title}{leader} {} {}",
            self.label(0x8c, "of the").trim(),
            names.plural
        )
    }

    fn treaty_word(&self, contact: &KnownContact) -> Option<String> {
        let label = match contact.relationship {
            ContactRelationship::War => 0x90,
            ContactRelationship::Alliance => 0x8d,
            ContactRelationship::Peace => 0x8e,
            ContactRelationship::CeaseFire => 0x8f,
            // The original says nothing then.
            ContactRelationship::Unspecified => return None,
        };
        Some(self.label(label, treaty(contact)).trim().to_string())
    }

    /// Why no emissary can be sent, in words, where the person would look for the button.
    fn no_emissary(&self, v: &HumanView) -> Option<&'static str> {
        let session = &self.loaded.as_ref()?.session;
        let answers = v.contacts.iter().map(|c| session.audience(c.civilization));
        let talk = session.policy() == engine::campaign::AiPolicy::OriginalUnits1;
        let mixed = session.seats().alike().is_none();
        no_emissary(&answers.collect::<Vec<_>>(), talk, mixed)
    }

    /// All that the embassy tells, page by page; then the minister is there again.
    pub(super) fn read_intelligence(&mut self, civ: u8) -> Result<(), String> {
        let v = self.view().ok_or("Start a game first")?;
        let contact = v.contacts.iter().find(|c| c.civilization == civ);
        let contact = contact.ok_or("There is no contact with them")?;
        let foreign = self
            .foreign_civ(civ)
            .ok_or("There is no contact with them")?;
        let known = foreign.known.as_ref().ok_or("We have no embassy there")?;
        let people = self.civ_words(civ).0;
        let mut lines = Vec::new();
        // With its leader, where the game knows one.
        if contact.name != people {
            lines.push(format!("{}.", contact.name));
        }
        let mood = self
            .mood_word(foreign)
            .map(|m| format!("{m}. "))
            .unwrap_or_default();
        lines.push(format!("{mood}{}.", treaty(contact)));
        lines.extend(self.intelligence_lines(known));
        let wrapped: Vec<String> = lines.iter().flat_map(|l| event_lines(l)).collect();
        let title = format!("Intelligence: {people}");
        let mut reading = Reading::of_lines(&title, &wrapped);
        reading.from_minister = true;
        self.open(Modal::Reading(reading));
        Ok(())
    }

    fn intelligence_lines(&self, known: &Intelligence) -> Vec<String> {
        let government = self.government_word(known.government);
        let mut lines = vec![format!("{government}, {} gold.", known.treasury)];
        for (what, techs) in [
            ("They know and we do not", &known.theirs),
            ("We know and they do not", &known.ours),
        ] {
            let mut names: Vec<String> = techs.iter().map(|&t| self.tech_name(t)).collect();
            names.sort();
            let names = match names.is_empty() {
                true => "nothing".into(),
                false => names.join(", "),
            };
            lines.push(format!("{what}: {names}."));
        }
        let cities = known.cities.iter().map(|city| {
            let mut words = format!("{} {}", city.name, city.size);
            if city.capital {
                words += " (capital)";
            }
            if let Some(wonder) = city.wonder {
                words += &format!(" (building {})", self.item_name(-40 - wonder as i8));
            }
            words
        });
        let cities = cities.collect::<Vec<_>>().join(", ");
        let count = count(known.cities.len(), "city", "cities");
        lines.push(match cities.is_empty() {
            true => format!("{count}."),
            false => format!("{count}: {cities}."),
        });
        lines
    }
}

/// What to say of the answers for all civs in contact. `talk`: the original's players, who come to talk by themselves in
/// older games too, where nobody can be sent to them. `mixed`: each civ has a computer player of its own, and only the
/// original's receive anybody.
fn no_emissary(
    answers: &[Result<(), &'static str>],
    talk: bool,
    mixed: bool,
) -> Option<&'static str> {
    use engine::human::{A_QUESTION_IS_OPEN, NOBODY_HAS_MOVED, NO_SUCH_TALKS, TALKS_FORBIDDEN};
    let some = |why| answers.contains(&Err(why));
    let all = |why| !answers.is_empty() && answers.iter().all(|a| *a == Err(why));
    if some(A_QUESTION_IS_OPEN) {
        Some("A question is open. Answer it before you send an emissary.")
    } else if some(NOBODY_HAS_MOVED) {
        Some("You can send an emissary when the others have moved for the first time.")
    } else if mixed && all(NO_SUCH_TALKS) {
        Some("Nobody you have met receives emissaries. In a war you can offer peace.")
    } else if mixed && some(NO_SUCH_TALKS) && some(TALKS_FORBIDDEN) {
        Some("ToTEngine's own players receive no emissaries, and this scenario does not let you talk to others.")
    } else if mixed && some(NO_SUCH_TALKS) {
        Some("ToTEngine's own players receive no emissaries. In a war you can offer them peace.")
    } else if all(TALKS_FORBIDDEN) {
        Some("This scenario does not let you talk to anybody.")
    } else if some(TALKS_FORBIDDEN) {
        Some("Where the button is missing, this scenario does not let you talk to them.")
    } else if !all(NO_SUCH_TALKS) {
        None
    } else if talk {
        Some("You cannot send emissaries in this game, but theirs may come to you. In a war you can offer peace.")
    } else {
        Some("The opponents of this game neither send nor receive emissaries. In a war you can offer peace.")
    }
}

#[test]
fn a_scenario_that_forbids_talks_is_named_as_the_reason() {
    use engine::human::{A_QUESTION_IS_OPEN, NO_SUCH_TALKS, TALKS_FORBIDDEN};
    let (no, gone) = (
        Err(TALKS_FORBIDDEN),
        Err("no contact with this civilization"),
    );
    let said = |answers: &[_]| no_emissary(answers, true, false).unwrap_or_default();
    assert!(said(&[no, no]).ends_with("talk to anybody."));
    assert!(said(&[no, Ok(())]).starts_with("Where the button is missing"));
    assert!(said(&[no, Err(A_QUESTION_IS_OPEN)]).starts_with("A question is open"));
    assert_eq!(said(&[Ok(()), gone]), "");
    assert_eq!(said(&[]), "");
    let none = [Err(NO_SUCH_TALKS)];
    assert!(said(&none).contains("theirs may come to you"));
    assert!(no_emissary(&none, false, false)
        .unwrap()
        .contains("neither send nor receive"));
    let mixed = |answers: &[_]| no_emissary(answers, true, true).unwrap_or_default();
    let ours = Err(NO_SUCH_TALKS);
    assert!(mixed(&none).starts_with("Nobody you have met"));
    assert!(mixed(&[ours, Ok(())]).ends_with("offer them peace."));
    assert!(mixed(&[ours, no]).ends_with("talk to others."));
    assert_eq!(mixed(&[Ok(())]), "");
}
