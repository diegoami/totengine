//! What the engine and the client answer in short words ("move refused", "goto-set"), as sentences that a player reads. The
//! short words stay what they are for logs, journals and tests; only the line at the bottom, the boxes and the menus say it
//! so.

/// The short word and its sentence.
const SENTENCES: &[(&str, &str)] = &[
    // What an order did.
    ("goto-set", "The unit is on its way and goes on by itself each turn."),
    ("no-refuge", "There is no city or carrier that the unit could reach."),
    ("fortified", "The unit digs in where it stands."),
    ("sentried", "The unit sleeps until something wakes it."),
    ("orders-cleared", "The unit waits for new orders."),
    ("waited", "The unit waits; the next one is asked first."),
    ("automated", "The unit works by itself from now on. Its key K or an order ends that."),
    ("job-started", "The work has begun."),
    ("pillaged", "It is destroyed."),
    ("airlifted", "The unit has been flown to the other city."),
    ("shot-down", "Enemy fighters have shot down the airlift; the unit is lost."),
    ("paradropped", "The paratroopers have landed."),
    ("unloaded -", "Nobody sleeps aboard here, so nobody was woken."),
    ("missile detonated", "The missile has hit its target and is gone."),
    ("missile intercepted", "SDI Defense shot the missile down."),
    ("lost-at-sea", "The ship was lost at sea with all aboard."),
    ("lost-at-sea after-attack", "The ship was lost at sea after its attack, with all aboard."),
    ("out-of-fuel", "The aircraft ran out of fuel and crashed."),
    ("out-of-fuel after-attack", "The aircraft had no fuel left after its attack and crashed."),
    ("city-renamed", "The city has its new name."),
    ("ship part chosen", "That part of the spaceship is being added."),
    ("ship launched", "The spaceship is on its way."),
    ("Decision ready", "Something waits for your answer."),
    // Why a step was refused.
    ("move refused", "The unit cannot go there: the ground, the coast or another people's units bar the way."),
    ("not adjacent", "That square is not beside the unit. Use Go To (G), or drag the pointer there."),
    ("no moves left", "The unit has no moves left this turn."),
    ("no known route", "The unit knows no way there."),
    ("already there", "The unit is there already."),
    ("not on the map", "That place is not on the map."),
    ("a zone of control bars that step", "An enemy beside the unit bars that step: from one square beside an enemy it cannot go straight to another."),
    ("zone of control", "An enemy beside the unit bars that step."),
    ("this scenario closes that terrain to the unit", "In this scenario that ground is closed to the unit."),
    ("an ally cannot be attacked or taken", "They are our allies: we do not attack them."),
    ("a treaty forbids it: confirm first", "A treaty forbids that. It would have to be broken first."),
    ("ground units must land before attacking", "Units aboard a ship must land before they attack; only marines need not."),
    ("submarines cannot attack units on land", "A submarine cannot attack units on land."),
    ("only Fighters may attack enemy air units", "Only fighters can attack aircraft in the air."),
    ("undefended enemy city: occupy it instead", "Nobody defends that city: walk in to take it."),
    ("only ground units may occupy an enemy city", "Only land units can take a city."),
    ("not an occupation unit", "This unit cannot take a city."),
    ("city defended", "The city is still defended."),
    ("city not reachable", "The unit cannot reach that city from here."),
    ("city terrain refused", "The unit cannot enter that city's square."),
    ("occupation step refused", "The unit cannot step into that city."),
    ("occupation move refused", "The unit cannot step into that city."),
    ("no unit can make landfall", "Nobody aboard can go ashore here."),
    (
        "nobody there can be sent home",
        "There is no envoy there that you can send home.",
    ),
    ("choose a mission for the diplomat", "Choose what the envoy is to do there."),
    // Why an order was refused.
    ("not your unit", "That is not one of your units."),
    ("no such unit", "That unit is not there any more."),
    ("unit is off the map", "The unit is not on this map."),
    ("the unit is off the map", "The unit is not on this map."),
    ("cannot fortify here", "This unit cannot fortify here: ships and aircraft never do, and no unit at sea."),
    ("cannot sleep here", "The unit cannot sleep here: there is no room or no ship for it."),
    ("not a settler", "Only settlers can found a city."),
    ("not on land", "A city can be founded on land only."),
    ("too close to a city", "Another city is too near: there must be a square between them."),
    ("city already here", "There is a city here already."),
    ("city capacity reached", "The game has no room for more cities."),
    ("this scenario allows no city here", "This scenario allows no city here."),
    ("only Settlers and Engineers do terrain work", "Only settlers and engineers work on the ground."),
    ("only Settlers and Engineers can be automated", "Only settlers and engineers can work by themselves."),
    ("only a person automates units", "Units cannot be automated in this game."),
    ("automation needs Rules with a road multiplier of 3", "The rules of this game count moves another way, so settlers cannot work by themselves."),
    ("an airbase needs Radio", "We cannot build an airbase before we know Radio."),
    ("a fortress needs Construction", "We cannot build a fortress before we know Construction."),
    ("a road across a river needs Bridge Building", "We cannot build a road across a river before we know Bridge Building."),
    ("a railroad needs Railroad", "There is a road already; a railroad needs the advance Railroad."),
    ("farmland needs Refrigeration", "It is irrigated already; farmland needs Refrigeration."),
    ("there is already an airbase here", "There is an airbase here already."),
    ("there is already a transporter here", "There is a transporter here already."),
    ("from this map the unit can build no transporter", "From this map the unit can build no transporter."),
    ("at this place on the other map no transporter can stand", "At this place on the other map no transporter can stand."),
    ("there is already a railroad here", "There is a railroad here already."),
    ("there is already a mine here", "There is a mine here already."),
    ("there is already farmland here", "There is farmland here already."),
    ("clean up the pollution first", "The pollution must be cleaned up first."),
    ("irrigation needs water nearby", "Irrigation needs water on one of the squares beside this one."),
    ("only Engineers can transform terrain", "Only engineers can turn one kind of ground into another."),
    ("there is no pollution here", "There is no pollution here."),
    ("that terrain cannot be improved this way", "This ground cannot be improved in that way."),
    ("this unit cannot pillage", "This unit cannot pillage."),
    ("only land units can pillage", "Only land units can pillage."),
    ("a city cannot be pillaged", "A city cannot be pillaged."),
    ("nothing here can be pillaged", "There is nothing here to destroy."),
    ("a treaty forbids pillaging there", "A treaty forbids us to pillage there."),
    ("nobody sleeps aboard here", "Nobody sleeps aboard here."),
    ("not a paratrooper", "Only paratroopers can be dropped."),
    ("a paratrooper must be unmoved to drop", "Paratroopers can be dropped only before they have moved."),
    ("paratroopers drop from a city or airbase", "Paratroopers start from a city or an airbase."),
    ("paratroopers cannot land on the ocean", "Paratroopers cannot land on the sea."),
    ("beyond the paradrop range", "That is too far for a paradrop."),
    ("another civ's units hold the target", "Others hold that square."),
    ("a treaty forbids dropping on that city", "A treaty forbids us to land on that city."),
    ("an ally's city cannot be dropped on", "That city is our ally's."),
    ("the senate overrules the drop", "The Senate forbids the drop."),
    ("aircraft cannot be airlifted", "Aircraft fly by themselves; they are not airlifted."),
    ("ships cannot be airlifted", "Ships cannot be airlifted."),
    ("not in a city", "The unit is not in a city."),
    ("the city has no airport", "This city has no airport."),
    ("no other city has an airport", "No other city has an airport."),
    ("the city has already airlifted this turn", "This city has sent or received an airlift this turn already."),
    ("the destination has already airlifted this turn", "That city has sent or received an airlift this turn already."),
    ("not a city the unit can be airlifted to", "The unit cannot be flown to that city."),
    ("enemy fighters may intercept the airlift", "Enemy fighters may shoot the airlift down."),
    ("a caravan keeps its home city", "A caravan keeps its home city."),
    ("this unit cannot be disbanded", "This unit cannot be disbanded."),
    ("this caravan cannot help build a wonder there", "The caravan cannot help build a wonder there."),
    ("not a foreign city", "That is not a city of another people."),
    ("no diplomat next to that foreign city", "The envoy must stand beside that city."),
    ("that mission is not on the menu", "That cannot be done there."),
    ("that mission is not available yet", "That cannot be done there."),
    ("that technology is not offered", "That advance cannot be had there."),
    ("that improvement is not offered", "That building is not there."),
    ("no foreign unit there to bribe", "There is no foreign unit there."),
    ("not beside that unit", "The envoy must stand beside that unit."),
    ("not enough gold for the bribe", "We have not enough gold for the bribe."),
    ("only a unit alone on its square can be bribed", "Only a unit that stands alone can be bribed."),
    ("that unit cannot be bribed", "That unit cannot be bribed."),
    ("the units of a Democracy cannot be bribed", "The units of a democracy cannot be bribed."),
    ("this unit cannot sabotage units", "This unit cannot sabotage others."),
    // Cities, research, government.
    ("no such city", "That city is not there any more."),
    ("not your city", "That is not one of your cities."),
    ("cannot build", "This city cannot build that."),
    ("city tile is unavailable", "Nobody can work on that square: it is taken, unknown or held by an enemy."),
    ("specialist slot is unused", "There is no specialist there."),
    ("specialist count capacity reached", "The city cannot have more specialists."),
    ("only the first 16 specialist roles are editable", "Only the first 16 specialists can change their work."),
    ("tax collectors and scientists require population five", "Tax collectors and scientists need a city of at least five."),
    ("citizen editing requires a supported human surface city", "The citizens of this city cannot be moved here."),
    ("not enough treasury", "We have not enough gold."),
    ("production is already funded", "It is paid for already and will be done next turn."),
    ("capitalization cannot be bought", "This goes on without an end, so there is nothing to buy."),
    ("units cannot be bought during disorder", "In a city in disorder no units can be bought."),
    ("unsupported production cost", "This cannot be bought."),
    ("this is not a saleable improvement", "This cannot be sold."),
    ("an improvement was already sold this turn", "This city has sold a building this turn already."),
    ("city does not have that improvement", "The city has no such building any more."),
    ("cannot research", "That cannot be researched now."),
    ("not a valid research goal", "That cannot be a goal of research."),
    ("rate exceeds the government limit", "Our government does not allow so high a rate."),
    ("science and tax exceed 100%", "Together the rates are more than all of the trade."),
    ("revolution is not available", "There can be no revolution now."),
    ("not in anarchy", "There is no anarchy: the government stays."),
    ("government is not available", "We do not know that form of government."),
    ("game over", "The game is over."),
    ("the game is over", "The game is over."),
    ("a unit's long move waits for an answer", "A unit on a Go To waits for your answer first."),
    ("another matter waits first", "Something else waits for your answer first."),
    ("not awaiting human input", "It is not your turn."),
    ("cancelled", "Cancelled."),
    ("no turn to play", "It is not your turn."),
    ("only a computer civilization's units run by themselves", "Only the units of the others move by themselves."),
    ("pick one of the listed improvements", "Choose a row of the list first."),
    ("this unit has made all its attacks of this turn", "The unit has made all its attacks of this turn."),
    ("invalid city radius tile", "That square is outside the city's reach."),
    ("already asked", "That has been asked already."),
    // The client's own.
    ("Unit disappeared", "That unit is not there any more."),
    ("Selected unit disappeared", "That unit is not there any more."),
    ("Select an own unit", "Choose one of your units first."),
    ("Select an own unit first", "Choose one of your units first."),
    ("Select an own unit first.", "Choose one of your units first."),
    ("Select an own settler first", "Choose settlers first: only they found cities."),
    ("Select an own city first", "Choose one of your cities first."),
    ("No own city to manage", "There is no city of yours to look at."),
    ("No own unit at the inspection cursor", "None of your units is on that square."),
    ("Inspect an own unit first", "Point at a square with one of your units first."),
    ("Inspect a tile first", "Point at a square first."),
    ("Inspection cursor reached the map edge", "That is the edge of the map."),
    ("Unsupported city", "Nothing is known of what this city builds."),
    ("Opponents are not waiting", "The others are not waiting."),
    ("The game is not waiting for human orders", "It is not your turn."),
    ("Paradrop needs a tile on the map", "Choose a square of the map to land on."),
    ("Go To needs a tile on the map", "Choose a square of the map to go to."),
    ("Resolve the required choice first", "Something waits for your answer first."),
    ("Resolve the required choice first; Esc returns to inspection, Advisors > Research reopens it.", "Something waits for your answer first. Esc puts it aside so that you can look around; Advisors > Research brings it back."),
    ("Your turn. Choose actions or resolve the required choice.", "It is your turn."),
    ("City inspection. Citizen edits commit immediately.", "Rest the pointer on a figure to see where it comes from. Esc leads back."),
    ("Returned to map; accepted city edits remain committed.", "Back on the map. What you changed in the city stays."),
    ("Production selection cancelled; existing item unchanged.", "The city goes on building what it built."),
    ("Moving: keypad, cursor arrows or adjacent empty terrain. Click an own unit to select it.", "Move with the number keys, the arrows or a click on a square beside the unit."),
    ("Unit activated. Moving: keypad, cursor arrows or adjacent terrain click.", "Move with the number keys, the arrows or a click on a square beside the unit."),
    ("Unit selected; no moves remaining this turn. Viewing only.", "The unit has no moves left this turn."),
    ("Unit selected for inspection; orders are currently unavailable.", "The unit can be looked at; it takes no orders now."),
    ("Own city selected; double-click to manage.", "A double click opens the city."),
    ("City naming remains pending.", "The new city still waits for its name."),
    ("A government choice remains pending.", "You still have to choose a government."),
    ("A rate review remains pending.", "You still have to set the rates."),
    ("A conversation remains pending.", "The conversation still waits for you."),
    ("Research is still required; reopen with Research.", "You still have to choose what to research: Advisors > Research."),
];

/// Answers that come only when something has changed under the player's hand.
const CHANGED: &[&str] = &[
    "stale session revision",
    "stale city identity",
    "stale production quote",
    "stale purchase quote",
    "stale sale quote",
    "production context belongs to another city",
    "no matching decision",
    "no such ransom",
    "no such question",
    "no such choice",
    "no unit waits for that answer",
    "request ID already used",
    "Request ID already used",
    "Stale input: inspect the refreshed selection before acting",
    "Unit selection changed",
    "City selection changed",
    "Founding decision changed",
    "Research decision changed",
    "Government decision changed",
    "Rate review changed",
    "Airlift destination changed",
    "Go To destination changed",
    "Pillage choice changed",
    "Caravan option changed",
    "Mission changed",
    "The conversation changed",
    "The game changed; request a new quote",
    "The game changed; inspect the action again",
];

/// The sentence for a short answer; `None` for what is a sentence already.
pub(super) fn sentence(said: &str) -> Option<&'static str> {
    let bare = said.strip_prefix("rejected ").map(|s| s.replace('_', " "));
    let said = bare.as_deref().unwrap_or(said);
    if let Some(found) = SENTENCES.iter().find(|s| s.0 == said) {
        return Some(found.1);
    }
    if CHANGED.contains(&said) {
        return Some(
            "Something has changed in the meantime. Please look again and choose once more.",
        );
    }
    // "Choose a unit explicitly".
    let chooses = ["Choose ", "Select "].iter().any(|s| said.starts_with(s));
    (chooses && said.ends_with(" explicitly")).then_some("Choose a row of the list first.")
}

impl super::Client {
    /// Whether the open list is one of cities, where letters lead to a name.
    pub(super) fn is_list_of_cities(&self) -> bool {
        use super::Modal;
        matches!(
            self.modal,
            Some(
                Modal::FindCity
                    | Modal::GoTo { .. }
                    | Modal::Airlift { .. }
                    | Modal::CityTransport { .. }
            )
        )
    }

    /// Letters typed in a list of cities go to the first city whose name begins so, or else has a word that does, or else has
    /// them in it. A letter that leads nowhere is not taken; whether the key was meant for this at all.
    pub(super) fn type_in_list(&mut self, key: &str) -> bool {
        if !self.is_list_of_cities() {
            return false;
        }
        let mut typed = self.typed.clone();
        let mut letters = key.strip_prefix("Shift+").unwrap_or(key).chars();
        match (key, letters.next(), letters.next()) {
            ("Backspace", ..) => {
                typed.pop();
            }
            (" ", ..) if !typed.is_empty() => typed.push(' '),
            (_, Some(c), None) if c.is_alphabetic() || matches!(c, '.' | '\'' | '-') => {
                typed.extend(c.to_lowercase());
            }
            _ => return false,
        }
        let choices = self.current_choices();
        let names: Vec<String> = choices.iter().map(|c| c.1.to_lowercase()).collect();
        let begins = |n: &String| n.starts_with(&typed);
        let word = |n: &String| n.contains(&format!(" {typed}"));
        let found = names.iter().position(begins);
        let found = found.or_else(|| names.iter().position(word));
        let found = found.or_else(|| names.iter().position(|n| n.contains(&typed)));
        if let (Some(at), false) = (found, typed.is_empty()) {
            let rows = self.rows_to_a_page();
            self.choice = Some(choices[at].0);
            (self.page, self.focus_button) = (at / rows, at % rows);
        }
        if found.is_some() || typed.is_empty() {
            self.typed = typed;
        }
        true
    }
}

/// The same for the menus, which keep what they get.
pub(super) fn why(said: &'static str) -> &'static str {
    sentence(said).unwrap_or(said)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every refusal of an order that the engine words has a sentence, whatever file it stands in.
    #[test]
    fn every_refusal_of_the_engine_is_a_sentence() {
        let engine = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine/src");
        let mut words = std::collections::BTreeSet::new();
        for entry in std::fs::read_dir(engine).unwrap().flatten() {
            let path = entry.path();
            let Ok(code) = std::fs::read_to_string(&path) else {
                continue;
            };
            let name = path.file_name().unwrap().to_string_lossy().to_string();
            let orders = [
                "unit_orders.rs",
                "pillage.rs",
                "airdrop.rs",
                "automate.rs",
                "goto.rs",
                "bribe.rs",
                "order_help.rs",
                "citizens.rs",
            ];
            let begins: &[&str] = match orders.contains(&name.as_str()) {
                true => &["Rejected(\"", "Err(\""],
                false => &["Rejected(\""],
            };
            // Not what tests say.
            let code = code.split("#[cfg(test)]\nmod ").next().unwrap();
            let code = code.split("#[cfg(test)]\npub(crate) mod ").next().unwrap();
            // A long one stands on a line of its own.
            let parts: Vec<&str> = code.split('(').map(str::trim_start).collect();
            let code = parts.join("(");
            for begin in begins {
                for rest in code.split(begin).skip(1) {
                    words.insert(rest.split('"').next().unwrap().to_string());
                }
            }
        }
        assert!(words.len() > 50, "{words:?}");
        let bare: Vec<_> = words.iter().filter(|w| sentence(w).is_none()).collect();
        assert!(bare.is_empty(), "{bare:#?}");
    }

    #[test]
    fn sentences_are_sentences() {
        for (word, said) in SENTENCES.iter() {
            assert!(said.ends_with('.'), "{word}: {said}");
            assert!(said.starts_with(char::is_uppercase), "{word}: {said}");
            assert!(!said.contains('_') && !said.contains("explicit"), "{said}");
        }
        assert_eq!(sentence("rejected not_adjacent"), sentence("not adjacent"));
        assert!(sentence("Choose a unit explicitly").is_some());
        assert_eq!(sentence("The unit is gone."), None);
    }
}
