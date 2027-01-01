//! What a computer civ of `original-units-1` says and does to the person (row 9): the emissary's questions,
//! one box each, and the news of the other civs' moves.
//!
//! The words are those of the player's `Game.txt`, by the key the engine names; without it, as with the
//! open demo, they are ours. The original's boxes also name the ruler's title and the emissary's mood, and
//! the attacks are animated there; here they are left out, and an attack is a line of text.

use engine::human::{About, Dispatch};

use super::ending::Question;
use super::*;

pub(super) const DISPATCH_TITLE: &str = "News of the other civilizations";

/// Our words for a box, its question's no and yes.
fn ours(key: &str) -> (&'static str, &'static str, &'static str) {
    match key {
        "EMISSARY" => (
            "An emissary of the %STRING3 wishes to speak with you. Will you receive the emissary?",
            "No, send the emissary away.",
            "Yes, I will grant an audience.",
        ),
        "TRIBUTE0" | "TRIBUTE1" | "TRIBUTE3" | "TRIBUTE8" => (
            "We will leave you alone for %NUMBER0 gold.",
            "Not one coin.",
            "Pay %NUMBER0 gold.",
        ),
        "GRANTCEASE" => (
            "Since you have paid, we may grant you a cease-fire.",
            "Never. The war goes on.",
            "We accept.",
        ),
        "WALLCEASE" | "PROPOSECEASE" => (
            "We offer you a cease-fire.",
            "Never. The war goes on.",
            "We accept.",
        ),
        "PROPOSEPEACE" => (
            "We offer you a lasting peace. Will you sign the treaty?",
            "No, not on these terms.",
            "Yes, we welcome peace.",
        ),
        "GIVECASH" => (
            "We will add %NUMBER0 gold for a cease-fire.",
            "Reject the offer",
            "Sign the cease-fire",
        ),
        "CASHFORPEACE" => (
            "We will add %NUMBER0 gold for peace.",
            "Reject the offer",
            "Sign the peace treaty",
        ),
        "PROVOKE0" | "PROVOKE1" | "PROVOKE2" => ("We have had enough of you. This is war!", "", ""),
        "REJECT0" => ("You refuse us? This is war!", "", ""),
        "RID0" => ("We shall rid the world of you. This is war!", "", ""),
        "ACCURSEDWALL" => ("Only your Great Wall keeps us from war.", "", ""),
        "ACCURSEDUN" => ("Only your United Nations keep us from war.", "", ""),
        "CONTINUEWAR" => ("Then the war goes on.", "", ""),
        "NOPEACE" => ("So be it. Our armies stay on their guard.", "", ""),
        "TREATY" => ("The peace treaty is signed.", "", ""),
        "CEASEFIRE" => ("The cease-fire is signed.", "", ""),
        "WORTHLESS" => ("We sign, though we know what your word is worth.", "", ""),
        "WALLOVERPEACE" => ("Their Great Wall wears us down: peace is signed.", "", ""),
        "WALLOVERCEASE" => (
            "Their Great Wall wears us down: a cease-fire is signed.",
            "",
            "",
        ),
        "UNOVERPEACE" => (
            "The world stands behind their United Nations: peace is signed.",
            "",
            "",
        ),
        "UNOVERCEASE" => (
            "The world stands behind their United Nations: a cease-fire is signed.",
            "",
            "",
        ),
        "OVERRULEPEACE" | "SENATEPEACE" => {
            ("The Senate signs a peace treaty over your head.", "", "")
        }
        "OVERRULECEASE" | "SENATECEASE" => {
            ("The Senate signs a cease-fire over your head.", "", "")
        }
        "CONTINUEHAWKS" | "CONTINUEUN" => ("The Senate supports the war.", "", ""),
        "CEASEEXPIRE" => ("Our cease-fire with the %STRING1 has expired.", "", ""),
        "AMBASSADORS" => ("%STRING1 agree to an exchange of ambassadors.", "", ""),
        "WELCOME" | "WELCOMEPEACE" => ("We greet you and your people.", "", ""),
        "ATTITUDE" | "ATTITUDEPEACE" => ("We grow tired of you. Be warned.", "", ""),
        "NOTORIOUSBIG" | "NOTORIOUSSMALL" => (
            "We know how you keep your treaties, and shall remember it.",
            "",
            "",
        ),
        "YOURNUKES1" | "YOURNUKES2" => ("Your nuclear weapons alarm us.", "", ""),
        "EMISSARYFORCE" => ("The %STRING1 emissary demands to be heard.", "", ""),
        "TRIBUTE9" => (
            "Our ruler grows tired of this alliance. %NUMBER0 gold may change that.",
            "Not one coin.",
            "Pay %NUMBER0 gold.",
        ),
        "TAKECIV0" | "TAKECIV1" | "TAKECIV2" | "TAKECIV8" => (
            "Teach us %STRING1, or bear the consequences.",
            "We keep our knowledge.",
            "Teach them %STRING1.",
        ),
        "TAKECIV9" => (
            "Our ruler grows tired of this alliance. %STRING1 may change that.",
            "We keep our knowledge.",
            "Teach them %STRING1.",
        ),
        "OVERABARREL" => (
            "That is not enough. We want %STRING1 as well.",
            "We had an agreement!",
            "Teach them %STRING1.",
        ),
        "EXCHANGE0" => (
            "You do not know %STRING1, and we should like to know %STRING3. Shall we exchange them?",
            "No exchange.",
            "Agreed, let us exchange.",
        ),
        "EXCHANGEOTHER" => (
            "They want to give %STRING1. You could offer them %STRING3 instead.",
            "No exchange.",
            "Offer them %STRING3.",
        ),
        "EXCHANGEPETTY" => ("That is not worth our while.", "", ""),
        "LEARN" => ("Which knowledge do we take?", "Another", "%STRING1"),
        "LEARNED" => ("We have learned %STRING1 from the %STRING2.", "", ""),
        "CANCELTREATY0" => (
            "You are allied with our enemies, the %STRING1. End that alliance!",
            "No, the %STRING1 are our friends.",
            "Yes, we break with the %STRING1.",
        ),
        "CANCELTREATY1" => (
            "You are at peace with our enemies, the %STRING1. End that treaty!",
            "No, the %STRING1 are our friends.",
            "Yes, we declare war on the %STRING1.",
        ),
        "CANCELTREATY2" => (
            "We are at war with the %STRING1. Join us!",
            "No, the %STRING1 have done us no wrong.",
            "Yes, we declare war on the %STRING1.",
        ),
        "BEGONE0" | "BEGONE1" => ("Then this alliance is over. Leave our land!", "", ""),
        "CANCELALLIANCE0" => (
            "Our alliance with the %STRING1 has ended. The units of both have gone home.",
            "",
            "",
        ),
        "ACTIVATEALLY" => (
            "The %STRING1 stand by their ally and declare war on us!",
            "",
            "",
        ),
        "PROPOSEALLIANCE" => (
            "Our peoples have much to gain together. Will you join us in an alliance?",
            "No, not now.",
            "Yes, we join the alliance.",
        ),
        "PERHAPSSOLIDARITY" => (
            "Then prove it: declare war on our enemies, the %STRING4.",
            "No, that is too much.",
            "Yes, we declare war on the %STRING4.",
        ),
        "PERHAPSDIDNTPROVE" => ("Then there is no more to say.", "", ""),
        "ALLIANCE" => (
            "The %STRING1 and %STRING2 peoples are allies from this day on.",
            "",
            "",
        ),
        "GIVECIV" => (
            "End this war, and we teach you %STRING1.",
            "We do not need it.",
            "Sign the cease-fire",
        ),
        "GROVEL" => (
            "Have mercy! All our gold (%NUMBER0) and knowledge for a cease-fire.",
            "Reject the offer",
            "Sign the cease-fire",
        ),
        "WELCOMEALLY" => ("We greet you, our allies.", "", ""),
        "ATTITUDEALLY" => ("You try our patience. The alliance stands, for now.", "", ""),
        "ALLYPLEA" => (
            "Our war against the %STRING1 goes badly. Send us help!",
            "",
            "",
        ),
        "ALLYBRAG" => ("Our war against the %STRING1 goes well.", "", ""),
        "DEMANDHELP" => (
            "The %STRING1 are at war with us. You are our ally: come to our aid!",
            "No, we have no time.",
            "Yes, we declare war on the %STRING1.",
        ),
        "HELPBONUS" => (
            "Perhaps %NUMBER0 gold would change your mind?",
            "No, not interested.",
            "Declare war on the %STRING1.",
        ),
        "INTRUDER" | "INTRUDERS" => (
            "Your troops stand near %STRING1. By our treaty they have no business there.",
            "",
            "",
        ),
        "VIOLATOR" | "VIOLATORS" => (
            "Your troops near %STRING1 violate our treaty. Withdraw them, or it is war!",
            "They stay. (War)",
            "Withdraw them.",
        ),
        "WITHDRAWN" => ("%NUMBER0 units have been withdrawn.", "", ""),
        "WITHDRAWN1" => ("One unit has been withdrawn.", "", ""),
        "SENATESCANDAL" => ("The Senate will not bear the broken treaty: our government has fallen.", "", ""),
        "VIOLATE" => ("You have broken our treaty. Prepare for war!", "", ""),
        "ADMIRECITY" => ("You have come to admire %STRING1? Look, but do not touch.", "", ""),
        "NEARCITY" => ("We see your troops near %STRING1, and we do not like it.", "", ""),
        "PLEASECITY" => ("As a sign of good will, take your troops away from %STRING1.", "", ""),
        "PLEASECITIES" => (
            "As a sign of good will, take your troops away from %STRING1 and our other cities.",
            "",
            "",
        ),
        "TERMS" => (
            "By the treaty just signed our troops must leave the land about the cities of the %STRING2.",
            "",
            "",
        ),
        "DIDNTHELP" => ("We shall remember this when you need help.", "", ""),
        "HELPME" | "HELPMEINSTEAD" => (
            "The %STRING1 threaten us. Ally with us against them, for %NUMBER0 gold!",
            "No, sorry.",
            "Yes, declare war on the %STRING1.",
        ),
        "HELPME2" | "HELPMEINSTEAD2" => (
            "The %STRING1 threaten us. Ally with us against them, for %NUMBER0 gold and %STRING2!",
            "No, sorry.",
            "Yes, declare war on the %STRING1.",
        ),
        "CRUSADE" | "JIHAD" => (
            "Ally with us, and let us rid the world of the %STRING1!",
            "No, not interested.",
            "Yes, declare war on the %STRING1.",
        ),
        "HOWDY" => ("We shall gladly speak with you.", "", ""),
        "HOWDYPEACE" => ("It is always a pleasure to speak with friends.", "", ""),
        "HOWDYALLY" => ("We are always glad to serve our allies.", "", ""),
        "DOODY" => ("We hear you, but do not waste our time.", "", ""),
        "DOODYALLY" => ("We hear you, our allies, but be brief.", "", ""),
        "OUTAHERE" => ("You have wasted enough of our time. Be gone!", "", ""),
        "OUTAHEREALLY" => ("We are sorry, but we cannot receive you at this time.", "", ""),
        "PATIENCE" => ("We have no more time for you at present.", "", ""),
        "PATIENCEALLY" => ("Forgive us, but other matters of state call us.", "", ""),
        "PEACENOBETRAY" | "ALLIANCENOBETRAY" => {
            ("We know what becomes of those who trust you.", "", "")
        }
        "PEACENODISLIKE" => ("No. We do not make peace with the likes of you.", "", ""),
        "PEACENOPATIENCE" => ("We cannot bind ourselves for now.", "", ""),
        "PEACENOWINNING" | "ALLIANCENOWINNING" => ("No. We will not serve your plans.", "", ""),
        "ALLIANCENODISLIKE" => ("No. We do not wish to be seen with you.", "", ""),
        "ALLIANCENOPATIENCE" => ("We have no time to discuss that now.", "", ""),
        "ALLIANCENOSMALL" => ("No. You have nothing to offer us.", "", ""),
        "ALLIANCENOTHANKS" => ("We can guard our borders ourselves.", "", ""),
        "NOBETRAYWEAK" => (
            "Those who sign treaties with you often meet with accidents. We decline.",
            "",
            "",
        ),
        "PERHAPSBYE" => ("Then your friendship is not worth much. Goodbye!", "", ""),
        "PERHAPSTHANKSANYWAY" => ("We thank you for the present, but we shall not sign.", "", ""),
        "PERHAPSSECRET0" | "PERHAPSSECRET1" => (
            "Teach us %STRING3, and we agree.",
            "We keep our knowledge.",
            "Teach them %STRING3.",
        ),
        "PERHAPSTHROWIN0" | "PERHAPSTHROWIN1" => (
            "Add %NUMBER0 gold, and we agree.",
            "Not one coin.",
            "Add %NUMBER0 gold.",
        ),
        "SELLTECH2" => (
            "We have nothing to give away, but we could sell you %STRING1 for %NUMBER0 gold.",
            "Never mind.",
            "Pay %NUMBER0 gold.",
        ),
        "EXCHANGE1" => (
            "Will you teach us %STRING3? We give you %STRING1 for it.",
            "We do not need %STRING1.",
            "Exchange %STRING3 for %STRING1.",
        ),
        "SELLTECH" => (
            "You know nothing that we want, but we sell you %STRING1 for %NUMBER0 gold.",
            "Never mind.",
            "Pay %NUMBER0 gold.",
        ),
        "MERCENARY" => (
            "We attack the %STRING1 if you pay us %NUMBER0 gold.",
            "Never mind.",
            "Pay %NUMBER0 gold.",
        ),
        "ETERNALALLIES" => (
            "The %STRING1 are our allies! But for %NUMBER0 gold we might forget it.",
            "Never mind.",
            "Pay %NUMBER0 gold.",
        ),
        "CYBERCOP" => (
            "We attack the %STRING1 if you teach us %STRING2 and %STRING3.",
            "Never mind.",
            "Teach them %STRING2 and %STRING3.",
        ),
        "NOCONTACT" => ("We have never met the %STRING1.", "", ""),
        "ATWAR" => ("We fight the %STRING1 already.", "", ""),
        "HELLNOWEWONTGO" => (
            "We cannot spare the troops. We need them at home, as long as you are near.",
            "",
            "",
        ),
        "UNFORTUNATE" => ("You do not have as much gold as you promise.", "", ""),
        "MERCDECLARE" => ("%STRING1 declare war on the %STRING2.", "", ""),
        "MERCBETRAY" => ("The %STRING2 know who paid for it, and declare war on us!", "", ""),
        "MERCBETRAYALLY" => ("The %STRING2 know who paid for it, and end our alliance.", "", ""),
        "NOEXCHANGEMAD" => ("Your science does not interest us.", "", ""),
        "NOEXCHANGEMEDIUM" => ("We know far more than you. It is not worth our time.", "", ""),
        "NOEXCHANGENOW" => ("We do not wish to exchange knowledge now.", "", ""),
        "NOEXCHANGEWONDER" => (
            "Our great minds are busy with a work of their own. Ask us again later.",
            "",
            "",
        ),
        "EXCHANGEGIFT" => (
            "You have nothing that we need, but we make you a present of %STRING1.",
            "",
            "",
        ),
        "APOLOGIZE" => ("We are sorry. Our troops have left your land.", "", ""),
        "NOVIOLATORS" => ("We have no troops in your land.", "", ""),
        "GIVEMORE" | "GIVEMOREALLY" => ("Take %NUMBER0 gold as our present.", "", ""),
        "GIVEMORECIV" | "EXCHANGEGIFT2" => ("As a sign of friendship we teach you %STRING1.", "", ""),
        "SYMPATHY" => ("We feel for you, but there is nothing we can do.", "", ""),
        "FEEBLE" => ("Your threats do not move us.", "", ""),
        "FEEBLEALLY" => ("Do not press your luck, friend.", "", ""),
        "TAUNTALLY" => ("Your greed disgusts us. This alliance is over!", "", ""),
        "CANCELALLY" => ("Then our alliance is over. We shall remember this day.", "", ""),
        "KNOWNO" => ("Hah! You know nothing that we want.", "", ""),
        "WASTING" => ("Then do not waste our time!", "", ""),
        "ACCEPT" => ("We accept your present with thanks.", "", ""),
        "MILITARYNONE" => ("No unit that could be given stands in this city.", "", ""),
        "MILITARYNO" => ("Our armies have no need of your old equipment.", "", ""),
        "BREAKTHROUGH" => ("The present has led to a breakthrough in %STRING1 science!", "", ""),
        _ => ("", "", ""),
    }
}

/// Boxes whose text in `Game.txt` names something the engine does not report: ours are shown.
/// The last four are not the original's.
pub(super) const OUR_WORDS: [&str; 11] = [
    // It names a title that is not told here.
    "SENATESCANDAL",
    // It names a wonder that is not told here.
    "NOEXCHANGEWONDER",
    "WELCOME",
    "WELCOMEPEACE",
    "WELCOMEALLY",
    "NOTORIOUSBIG",
    "NOTORIOUSSMALL",
    "ACTIVATEALLY",
    "EXCHANGEOTHER",
    "LEARN",
    "LEARNED",
];

/// The demand that the person's troops leave; a no is a war.
const TROOPS_OUT: [&str; 2] = ["VIOLATOR", "VIOLATORS"];

/// The boxes whose first row says yes.
const YES_FIRST: [&str; 8] = [
    "VIOLATOR",
    "VIOLATORS",
    "EMISSARY",
    "GRANTCEASE",
    "WALLCEASE",
    "PROPOSECEASE",
    "PROPOSEPEACE",
    "PROPOSEALLIANCE",
];

/// Boxes in which one of the person's own ministers speaks.
const MINISTERS: [&str; 24] = [
    "TERMS",
    "WITHDRAWN",
    "WITHDRAWN1",
    "SENATESCANDAL",
    "MERCDECLARE",
    "MERCBETRAY",
    "MERCBETRAYALLY",
    "BREAKTHROUGH",
    "MILITARYNONE",
    "ACTIVATEALLY",
    "CANCELALLIANCE0",
    "LEARNED",
    "WALLOVERPEACE",
    "WALLOVERCEASE",
    "UNOVERPEACE",
    "UNOVERCEASE",
    "OVERRULEPEACE",
    "OVERRULECEASE",
    "SENATEPEACE",
    "SENATECEASE",
    "CONTINUEHAWKS",
    "CONTINUEUN",
    "CEASEEXPIRE",
    "AMBASSADORS",
];

pub(super) struct Words {
    pub(super) title: String,
    /// The emissary's own words, not a minister's.
    spoken: bool,
    pub(super) text: Vec<String>,
    pub(super) no: String,
    pub(super) yes: String,
    yes_first: bool,
}

/// The lines of a box as running text.
fn one_line(lines: &[String]) -> String {
    let words = lines.iter().flat_map(|l| l.split_whitespace());
    words.collect::<Vec<_>>().join(" ")
}

impl Client {
    pub(super) fn words(&self, civ: u8, key: &'static str, gold: i32, about: About) -> Words {
        let session = self.loaded.as_ref().map(|l| &l.session);
        let names = session.map(|s| s.names_of(civ)).unwrap_or_default();
        let third = (about.civ).and_then(|k| session.map(|s| s.names_of(k)));
        let third = third.unwrap_or_else(|| names.clone());
        let taught = |row: Option<u8>| row.map_or_else(String::new, |t| self.tech_name(t.into()));
        let (advance, offered) = (taught(about.advance), taught(about.offered));
        let allied = self.allied_with(civ);
        let own = session.map(|s| s.adjective()).unwrap_or_default();
        let ours_all = self.view().map(|v| v.observation.civ);
        let ours_all = ours_all.and_then(|me| session.map(|s| s.names_of(me).plural));
        let ours_all = ours_all.unwrap_or_default();
        let gold = if about.city.is_some() {
            about.units.to_string()
        } else {
            gold.to_string()
        };
        let city = about.city.and_then(|c| session?.city_named(c.into()));
        let city = city.unwrap_or_else(|| "our city".into());
        let (him, he) = if names.female {
            ("her", "she")
        } else {
            ("him", "he")
        };
        // What the original hands to each box (read in its code).
        let strings: [&str; 5] = match key {
            "INTRUDER" | "INTRUDERS" | "VIOLATOR" | "VIOLATORS" | "ADMIRECITY" | "NEARCITY" => {
                ["", &city, "", "", ""]
            }
            "PLEASECITY" | "PLEASECITIES" => ["", &city, &names.adjective, "", ""],
            "TERMS" => ["", "", &names.plural, &names.plural, ""],
            "VIOLATE" => ["", &names.plural, "", "", ""],
            "EMISSARY" => ["", "", &names.leader, &names.plural, him],
            "TRIBUTE3" | "TRIBUTE9" => ["", &names.leader, "ruler", &names.adjective, he],
            "TAKECIV9" => ["", &advance, "ruler", &names.leader, he],
            "TAKECIV0" | "TAKECIV1" | "TAKECIV2" | "TAKECIV8" | "OVERABARREL" | "GIVECIV"
            | "LEARN" => ["", &advance, "", "", ""],
            "LEARNED" => ["", &advance, &names.plural, "", ""],
            "EXCHANGE0" | "EXCHANGEOTHER" => ["", &offered, "", &advance, ""],
            "CANCELTREATY0" | "CANCELTREATY1" | "CANCELTREATY2" => [
                "",
                &third.plural,
                if allied {
                    "insist, under the terms of our alliance,"
                } else {
                    "request"
                },
                "",
                "",
            ],
            "PERHAPSSOLIDARITY" => ["", "", "", "", &third.plural],
            "ALLIANCE" => ["", &names.adjective, &own, "", ""],
            "HOWDY" | "HOWDYPEACE" | "HOWDYALLY" | "DOODYALLY" => ["", "", &ours_all, "", ""],
            "ALLIANCENODISLIKE" | "ALLIANCENOWINNING" | "KNOWNO" => ["", &own, "", "", ""],
            "ALLIANCENOTHANKS" => ["", "", &names.adjective, "", ""],
            "ACCEPT" | "MILITARYNO" | "BREAKTHROUGH" => ["", &names.adjective, "", "", ""],
            "EXCHANGE1" => ["", &offered, &own, &advance, ""],
            // Both advances are wanted from the person.
            "CYBERCOP" => ["", &third.plural, &advance, &offered, ""],
            "MERCDECLARE" => ["", &names.plural, &third.plural, "", ""],
            "MERCBETRAY" | "MERCBETRAYALLY" => ["", &third.adjective, &third.plural, "", ""],
            "SELLTECH" | "EXCHANGEGIFT" => ["", &advance, "", "", ""],
            "GIVEMORECIV" | "EXCHANGEGIFT2" | "SELLTECH2" => ["", &advance, "", "", ""],
            "PERHAPSSECRET0" | "PERHAPSSECRET1" => ["", &own, "", &advance, ""],
            "CANCELALLIANCE0" => ["", &third.plural, &third.adjective, "", ""],
            "EMISSARYFORCE" => ["", &names.adjective, "", "", ""],
            "HELPME" | "HELPME2" | "HELPMEINSTEAD" | "HELPMEINSTEAD2" => {
                ["", &third.plural, &advance, "", ""]
            }
            "CRUSADE" | "JIHAD" => ["", &third.plural, "sign an", "", ""],
            "PROPOSECEASE" | "CEASEFIRE" | "TREATY" | "SENATEPEACE" | "SENATECEASE" => {
                ["", &names.adjective, &own, "", ""]
            }
            // The third civ, where one is named.
            _ => ["", &third.plural, "", "", ""],
        };
        let unnamed = names.leader == names.plural;
        let fill = |text: &str| {
            let mut text = text.to_string();
            for (i, s) in strings.iter().enumerate().skip(1) {
                // A ruler's title is not known here; its place closes up.
                let mark = format!("%STRING{i}");
                if s.is_empty() {
                    text = text.replace(&format!("{mark} "), "");
                }
                text = text.replace(&mark, s);
            }
            // A game without tribes has "Civilization 2", not "the Civilization 2".
            for who in [&names, &third] {
                if who.leader == who.plural {
                    text = text.replace(&format!("the {}", who.plural), &who.plural);
                    text = text.replace(&format!("The {}", who.plural), &who.plural);
                }
            }
            text.replace("%NUMBER0", &gold)
        };
        let spoken = !MINISTERS.contains(&key);
        let title = if spoken {
            format!("{} Emissary", names.adjective)
        } else {
            "Foreign Minister".into()
        };
        let native = self
            .game_box(key)
            .filter(|b| !b.text.is_empty() && !OUR_WORDS.contains(&key))
            .filter(|_| !unnamed || key != "EMISSARY");
        let (text, no, yes) = ours(key);
        let yes_first = YES_FIRST.contains(&key);
        match native {
            Some(b) => {
                let answers = (b.options.len() == 2).then(|| {
                    let (first, second) = (fill(&b.options[0]), fill(&b.options[1]));
                    if yes_first {
                        (second, first)
                    } else {
                        (first, second)
                    }
                });
                let (no, yes) = answers.unwrap_or_else(|| (fill(no), fill(yes)));
                Words {
                    title: if spoken {
                        title
                    } else {
                        b.title.unwrap_or_default()
                    },
                    spoken,
                    text: b.text.iter().map(|l| fill(l)).collect(),
                    no,
                    yes,
                    yes_first,
                }
            }
            None => Words {
                title,
                spoken,
                text: vec![fill(text)],
                no: fill(no),
                yes: fill(yes),
                yes_first,
            },
        }
    }

    fn allied_with(&self, civ: u8) -> bool {
        let allied = engine::human::ContactRelationship::Alliance;
        self.view().is_some_and(|v| {
            (v.contacts.iter()).any(|k| k.civilization == civ && k.relationship == allied)
        })
    }

    /// What the civ or a minister of the person's said since the last look. The other news waits.
    pub(super) fn said_by(&mut self, civ: u8) -> Vec<String> {
        let said = self.words_of(civ).into_iter();
        said.flat_map(|line| event_box_lines(&line)).collect()
    }

    /// The same, each piece as a whole.
    pub(super) fn words_of(&mut self, civ: u8) -> Vec<String> {
        if let Some(v) = self.view() {
            self.hear_dispatches(&v);
        }
        let mut text: Vec<String> = Vec::new();
        let mut rest = Vec::new();
        for (who, lines) in std::mem::take(&mut self.dispatches) {
            if who == Some(civ) {
                text.push(lines);
            } else {
                rest.push((who, lines));
            }
        }
        self.dispatches = rest;
        text
    }

    /// The emissary's question. What he or a minister said just before stands above it.
    pub(super) fn open_emissary(
        &mut self,
        decision: u64,
        civ: u8,
        key: &'static str,
        gold: i32,
        about: About,
    ) {
        if key == "LEARN" {
            // A question for each advance to the engine, a list to the person.
            let items = (0..tot_kit::MOST_ADVANCES).filter(|&t| about.offers(t));
            let items: Vec<u8> = items.map(|t| t as u8).collect();
            (self.city_open, self.moving, self.menu) = (false, false, None);
            let first = items.first().map(|&t| i32::from(t));
            self.open(Modal::Learn { items });
            self.choice = first;
            self.status = "Choose the advance to learn.".into();
            return;
        }
        let words = self.words(civ, key, gold, about);
        let mut text = self.said_by(civ);
        text.extend(event_box_lines(&one_line(&words.text)));
        if TROOPS_OUT.contains(&key) {
            text.extend(event_box_lines(&self.where_the_troops_go(civ)));
        }
        self.city_open = false;
        self.moving = false;
        self.menu = None;
        if TROOPS_OUT.contains(&key) {
            if let Some(at) = self.city_in_question(&about) {
                let (x, y) = self.show_map_of(at);
                self.inspect = Some((x, y));
                self.center_on(x, y);
            }
        }
        self.open(Modal::Emissary {
            decision,
            question: Question {
                title: words.title,
                text,
                no: words.no,
                yes: words.yes,
            },
            yes_first: words.yes_first,
            war: TROOPS_OUT.contains(&key),
        });
        self.status = "An emissary waits for your answer.".into();
    }

    /// The question when `unit` steps at a lone envoy of a civ with a treaty (`EXPEL`).
    pub(super) fn envoy_question(&self, unit: Entity, to: (u16, u16)) -> Option<Modal> {
        let session = &self.loaded.as_ref()?.session;
        let (civ, kind) = session.preview_expel(unit, self.there(to)).ok()??;
        let (names, kind) = (session.names_of(civ), self.unit_name(kind));
        let fill = |text: &str| {
            text.replace("%STRING0", &names.adjective)
                .replace("%STRING1", &kind)
        };
        let native = self.game_box("EXPEL").filter(|b| b.options.len() == 3);
        let ours = ["Send it home.", "Attack it. (Incident)", "Leave it."].map(String::from);
        let title = native.as_ref().and_then(|b| b.title.as_deref().map(fill));
        let rows = native.map(|b| std::array::from_fn(|i| fill(&b.options[i])));
        let [home, attack, leave] = rows.unwrap_or(ours);
        Some(Modal::Envoy {
            unit,
            to,
            question: Question {
                title: title.unwrap_or_else(|| fill("%STRING0 %STRING1")),
                text: Vec::new(),
                no: leave,
                yes: home,
            },
            attack,
        })
    }

    /// The city near which our troops stand: the map shows it, and the box leaves it free.
    pub(super) fn city_in_question(&self, about: &About) -> Option<(u16, u16)> {
        let session = &self.loaded.as_ref()?.session;
        session.city_place(about.city?.into())
    }

    /// Which units would go to which city, before the person answers.
    pub(super) fn where_the_troops_go(&self, civ: u8) -> String {
        let session = self.loaded.as_ref().map(|l| &l.session);
        let mut lines: Vec<(String, usize)> = Vec::new();
        for unit in session.map_or(Vec::new(), |s| s.troops_in_question(civ)) {
            let kind = self.unit_name(unit.kind);
            let line = match unit.home {
                Some(home) => format!("{kind} to {home}"),
                None => format!("{kind}: no city to go to, it stays"),
            };
            match lines.iter_mut().find(|l| l.0 == line) {
                Some(same) => same.1 += 1,
                None => lines.push((line, 1)),
            }
        }
        let lines = lines.into_iter().map(|(line, n)| match n {
            1 => line,
            n => format!("{n} x {line}"),
        });
        let lines: Vec<String> = lines.collect();
        format!("If you withdraw them: {}.", lines.join("; "))
    }

    /// The advance chosen from [`Modal::Learn`]: no to those before it, yes to it. The last one left is not asked for.
    pub(super) fn learn(&mut self, row: u8) -> Result<(), String> {
        loop {
            let asked = self.view().and_then(|v| v.decision);
            let Some(Decision::Emissary {
                id,
                key: "LEARN",
                about,
                ..
            }) = asked
            else {
                return Ok(());
            };
            if !about.offers(usize::from(row)) {
                return Err("Choose one of the advances listed".into());
            }
            let this = about.advance == Some(row);
            let left = (0..tot_kit::MOST_ADVANCES)
                .filter(|&t| about.offers(t) && Some(t as u8) != about.advance);
            let last = left.eq([usize::from(row)]);
            self.answer_emissary(id, this)?;
            if this || last {
                return Ok(());
            }
        }
    }

    /// The answer; the round or the person's turn goes on.
    pub(super) fn answer_emissary(&mut self, decision: u64, yes: bool) -> Result<(), String> {
        self.modal = None;
        let answered = self.order(Command::AnswerEmissary { decision, yes });
        if answered.is_err() || self.modal.is_some() {
            if self.modal.is_none() {
                self.required();
            }
            return answered;
        }
        match self.view() {
            Some(v) if v.phase == Phase::Opponents => {
                self.advancing = true;
                self.status = "Opponents playing".into();
            }
            _ => self.go_on_with_the_talk(),
        }
        answered
    }

    /// Takes up what the engine has told since the last look: a line in the log each, and the news waits for
    /// its box.
    pub(super) fn hear_dispatches(&mut self, v: &HumanView) {
        if v.dispatch_serial <= self.dispatch_seen {
            return;
        }
        let new = (v.dispatch_serial - self.dispatch_seen) as usize;
        self.dispatch_seen = v.dispatch_serial;
        let news = &v.dispatches[v.dispatches.len().saturating_sub(new)..];
        for n in news {
            let (who, text) = self.dispatch_text(v, n);
            self.notice_log
                .push((v.observation.turn, text.replace('\n', " ")));
            self.dispatches.push((who, text));
        }
        let excess = self.notice_log.len().saturating_sub(MESSAGE_LOG_CAP);
        self.notice_log.drain(..excess);
    }

    /// Opens the news that waits, a box at a time, when nothing else is open and it is the person's turn.
    pub(super) fn open_dispatches(&mut self, v: &HumanView) {
        if self.dispatches.is_empty()
            || self.modal.is_some()
            || self.city_open
            || !matches!(v.phase, Phase::Human | Phase::GameOver)
        {
            return;
        }
        let mut lines: Vec<String> = Vec::new();
        while let Some((_, text)) = self.dispatches.first() {
            let more = event_box_lines(text);
            if !lines.is_empty() && lines.len() + more.len() > EVENT_BOX_LINES {
                break;
            }
            lines.extend(more);
            self.dispatches.remove(0);
        }
        self.open(Modal::Notice {
            title: DISPATCH_TITLE,
            lines,
        });
    }

    /// The place, by the person's nearest city within three squares, else by its numbers.
    fn place(&self, v: &HumanView, at: (u16, u16)) -> String {
        let far = |x: u16, y: u16| (x.abs_diff(at.0) + y.abs_diff(at.1)) / 2;
        let own = v.observation.cities.iter();
        own.filter(|c| c.owner == v.observation.civ)
            .map(|c| (far(c.x, c.y), c))
            .filter(|(d, _)| *d <= 3)
            .min_by_key(|(d, c)| (*d, c.index))
            .map_or_else(
                || format!("at ({}, {})", at.0, at.1),
                |(d, c)| format!("{} {}", if d == 0 { "in" } else { "near" }, c.name),
            )
    }

    /// Who said it, for an emissary's own words, and the text.
    pub(super) fn dispatch_text(&self, v: &HumanView, n: &Dispatch) -> (Option<u8>, String) {
        match n {
            Dispatch::Spoke {
                civ,
                key,
                gold,
                about,
            } => {
                let words = self.words(*civ, key, *gold, *about);
                let text = one_line(&words.text);
                let text = if words.spoken {
                    format!("{}: {text}", words.title)
                } else {
                    text
                };
                (Some(*civ), text)
            }
            other => {
                let names = Told { client: self, v };
                (None, crate::tidings::text(other, &names))
            }
        }
    }
}

/// The names and boxes [`crate::tidings`] words the news with.
struct Told<'a> {
    client: &'a Client,
    v: &'a HumanView,
}

impl crate::tidings::Names for Told<'_> {
    fn civ(&self, civ: u8) -> engine::human::CivNames {
        let session = self.client.loaded.as_ref().map(|l| &l.session);
        session.map(|s| s.names_of(civ)).unwrap_or_default()
    }

    fn own(&self) -> u8 {
        self.v.observation.civ
    }

    fn item(&self, item: i8) -> String {
        self.client.item_name(item)
    }

    fn advance(&self, id: usize) -> String {
        self.client.tech_name(id)
    }

    fn place(&self, at: (u16, u16)) -> String {
        self.client.place(self.v, at)
    }

    fn game_text(&self, key: &str) -> Option<String> {
        self.client.game_box(key).map(|b| b.text.join(" "))
    }
}
