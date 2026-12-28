//! Scenario macro-events (T1-7): parser for the `Events.txt` format.
//!
//! Grammar (as used by real scenarios — FallRome's file is the corpus):
//! the file is `@BEGINEVENTS … @ENDEVENTS`; inside, events are
//! `@IF <trigger> [params] @THEN <actions…> @ENDIF`. Lines are keywords
//! (UPPERCASE), `key=value` parameters, positional values (numbers,
//! `locations`/`endlocations` blocks) or `;comments`. `TEXT … ENDTEXT`
//! wraps free text. Unknown keywords are preserved verbatim — the parser
//! must never drop scenario content it does not act on.

use std::collections::BTreeMap;

/// The parameter of a CREATEUNIT that holds the maps of its `locations`.
pub const LOCATION_MAPS: &str = "location maps";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Word(String),
    Number(i32),
    Points(Vec<(i32, i32)>),
    Text(String),
}

impl Value {
    pub fn word(&self) -> Option<&str> {
        match self {
            Value::Word(w) => Some(w),
            _ => None,
        }
    }
    pub fn number(&self) -> Option<i32> {
        match self {
            Value::Number(n) => Some(*n),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    pub keyword: String,
    /// Positional arguments in source order.
    pub args: Vec<Value>,
    /// `key=value` parameters (value split at the first `=`).
    pub params: BTreeMap<String, Value>,
}

impl Command {
    /// Parameter by key, case-insensitively (Roman Civil Wars writes
    /// `Who=`/`Defender=`; Macro.txt keywords are not case-sensitive).
    pub fn param(&self, key: &str) -> Option<&Value> {
        self.params.get(key).or_else(|| {
            self.params
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(key))
                .map(|(_, v)| v)
        })
    }

    /// A bare word line (modifier such as `Continuous`) is present.
    pub fn has_word(&self, word: &str) -> bool {
        self.args
            .iter()
            .any(|a| a.word().is_some_and(|w| w.eq_ignore_ascii_case(word)))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// The `@IF` trigger keyword (e.g. `UNITKILLED`).
    pub trigger: Command,
    /// The second trigger after `@AND` (Macro.txt: "one and only one @AND
    /// in any single @IF statement"); both must activate.
    pub and: Option<Command>,
    /// The `@THEN` actions.
    pub actions: Vec<Command>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EventFile {
    pub events: Vec<Event>,
    /// `@INITFLAG` is present: without it the original ignores FLAG and
    /// CHECKFLAG (Macro.txt "You cannot use flags unless they have been
    /// initialized"; civ2.bak 0x5759af / 0x574cd7).
    pub init_flags: bool,
    /// Keywords seen outside our action coverage (kept for honesty).
    pub unknown_keywords: Vec<String>,
}

#[derive(Debug)]
pub enum EventError {
    NotEventFile,
    UnclosedBlock { line: usize, what: &'static str },
}

fn split_kv(line: &str) -> Option<(String, String)> {
    let (k, v) = line.split_once('=')?;
    Some((k.trim().to_string(), v.trim().to_string()))
}

/// Bare modifier lines inside `@THEN` (Macro.txt "Modifiers": Continuous,
/// Randomize; CREATEUNIT's InCapital; JUSTONCE). They stay in the action
/// list, but `key=value` lines after them still belong to the action they
/// modify (Roman Civil Wars writes `FLAG / continuous / flag=1 / Who=…`).
pub const MODIFIERS: [&str; 6] = [
    "JUSTONCE",
    "CONTINUOUS",
    "RANDOMIZE",
    "INCAPITAL",
    "COLLAPSE",
    "NOCOLLAPSE",
];

fn parse_value(s: &str) -> Value {
    let t = s.trim();
    if let Ok(n) = t.parse::<i32>() {
        Value::Number(n)
    } else {
        Value::Word(t.to_string())
    }
}

/// Parse an Events.txt body. `data` may start anywhere (the
/// `@BEGINEVENTS` line itself is optional).
pub fn parse_events(data: &str) -> Result<EventFile, EventError> {
    parse(data, Reading::First)
}

/// [`parse_events`], and a block without its `@ENDIF` ends at the next `@IF`, as in the original (static, `0x4d3e44`: an
/// event is there from its `@IF` on, and that word is taken wherever it stands). [`parse_events`] runs the two together,
/// which games of today's scenarios are saved with (Constantine has an `@ENDI`), so only the older editions' files are read so.
pub fn parse_events_apart(data: &str) -> Result<EventFile, EventError> {
    parse(data, Reading::Apart)
}

/// The file as the original reads it, with the slips of its author (`tools/event_slips_check.py`, native). It goes line by
/// line and knows only whether it stands behind `@IF`, `@THEN` or `@ENDIF`. So `@IF` begins an event wherever it stands; an
/// event without its `@THEN` does nothing; a list of places takes ten lines at most, whatever they hold; and of two actions
/// of a kind in one event the last holds. The other readings let such an event swallow those behind it.
///
/// *Not done:* an `@THEN` behind the `@ENDIF` of an `@AND`, whose halves then differ; and some slips make the original refuse the whole file, such as an `@`-word among an action's parameters.
pub fn parse_events_as_original(data: &str) -> Result<EventFile, EventError> {
    parse(data, Reading::Original)
}

/// How a file is read: [`parse_events`], [`parse_events_apart`], [`parse_events_as_original`].
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reading {
    First,
    Apart,
    Original,
}

/// Of these an event of the original holds one each.
const ONE_OF_EACH: [&str; 6] = [
    "CREATEUNIT",
    "CHANGEMONEY",
    "CHANGETERRAIN",
    "GIVETECHNOLOGY",
    "TAKETECHNOLOGY",
    "MAKEAGGRESSION",
];

/// The triggers the original knows (`0x4d443e..0x4d7360`).
const TRIGGERS: [&str; 14] = [
    "UNITKILLED",
    "NEGOTIATION",
    "NOSCHISM",
    "RECEIVEDTECHNOLOGY",
    "CITYPRODUCTION",
    "ALPHACENTAURIARRIVAL",
    "CITYDESTROYED",
    "BRIBEUNIT",
    "CHECKFLAG",
    "CITYTAKEN",
    "TURN",
    "TURNINTERVAL",
    "RANDOMTURN",
    "SCENARIOLOADED",
];

/// An event that goes on though it seemed to be read.
enum Held {
    /// `@AND` among or behind its actions: it is the first half of what follows, and does this alone.
    Half(Command, Vec<Command>),
    /// `@THEN` behind its `@ENDIF`: what follows is still written into it.
    Again(Event),
}

/// The lines of a list of places, and the most of them (`0x4d7fd3`).
const PLACE_LINES: usize = 10;

/// `x,y` or `x,y,map` at the start of a line, as the original takes them: a line that begins with a digit or a sign is a
/// place, and what is no number in it is 0.
fn place(line: &str) -> Option<(i32, i32, i32)> {
    let line = line.split(';').next().unwrap_or("").trim();
    if !line.starts_with(|c: char| c.is_ascii_digit() || c == '-' || c == '+') {
        return None;
    }
    // `33.123` is 33.
    let number = |text: &str| {
        let text = text.trim();
        let end = text.char_indices().find(|&(k, c)| {
            let sign = k == 0 && (c == '-' || c == '+');
            !c.is_ascii_digit() && !sign
        });
        let digits = &text[..end.map_or(text.len(), |(k, _)| k)];
        digits.parse().unwrap_or(0)
    };
    let mut numbers = line.split(',').map(number);
    let mut next = || numbers.next().unwrap_or(0);
    Some((next(), next(), next()))
}

/// The places an event's record has room for. They are kept by the number of their line, and a second list writes over
/// the first.
type PlaceSlots = [(i32, i32, i32); PLACE_LINES];

/// Reads a list of places from the next lines into `slots`; how many there were.
fn read_places<'a>(lines: &mut impl Iterator<Item = &'a str>, slots: &mut PlaceSlots) -> usize {
    let mut count = 0;
    for slot in slots.iter_mut() {
        let Some(line) = lines.next() else {
            break;
        };
        if let Some(place) = place(line.trim()) {
            *slot = place;
            count += 1;
        } else if (line.split(';').next().unwrap_or("").trim()).eq_ignore_ascii_case("ENDLOCATIONS")
        {
            break;
        }
    }
    count
}

fn parse(data: &str, reading: Reading) -> Result<EventFile, EventError> {
    let as_original = reading == Reading::Original;
    let apart = reading != Reading::First;
    let mut out = EventFile::default();
    let mut events = Vec::new();
    let mut lines = data.lines().enumerate().peekable();
    // skip to @BEGINEVENTS if present
    while let Some((_, l)) = lines.peek() {
        let t = l.trim();
        if t.is_empty() || t.starts_with(';') {
            lines.next();
            continue;
        }
        if t.eq_ignore_ascii_case("@BEGINEVENTS") {
            lines.next();
        }
        break;
    }
    let mut held: Option<Held> = None;
    let mut slots = PlaceSlots::default();
    'events: loop {
        let held_now = held.take();
        let (lineno, line) = match (&held_now, lines.next_if(|_| held_now.is_none())) {
            (Some(_), _) => (0, "@IF"),
            (None, Some(next)) => next,
            (None, None) => break,
        };
        let t = line.trim();
        if t.is_empty() || t.starts_with(';') || t.eq_ignore_ascii_case("@DEBUG") {
            continue;
        }
        if t.eq_ignore_ascii_case("@ENDEVENTS") {
            break;
        }
        if t.eq_ignore_ascii_case("@INITFLAG") {
            out.init_flags = true;
            continue;
        }
        if as_original && t.eq_ignore_ascii_case("@THEN") {
            held = events.pop().map(Held::Again);
            continue;
        }
        if as_original && t.eq_ignore_ascii_case("@AND") {
            held = events.pop().map(|e: Event| match e.and {
                Some(second) => Held::Half(second, Vec::new()),
                None => Held::Half(e.trigger, e.actions),
            });
            continue;
        }
        if !t.eq_ignore_ascii_case("@IF") {
            continue; // stray line between events
        }
        // trigger line: next non-comment line
        let trigger_kw = loop {
            if held_now.is_some() {
                break String::new();
            }
            match lines.next() {
                Some((_, l)) => {
                    let lt = l.trim();
                    if lt.is_empty() || lt.starts_with(';') {
                        continue;
                    }
                    break lt.to_uppercase();
                }
                None if as_original => break 'events,
                None => {
                    return Err(EventError::UnclosedBlock {
                        line: lineno,
                        what: "trigger",
                    })
                }
            }
        };
        let mut trigger = Command {
            keyword: trigger_kw,
            args: Vec::new(),
            params: BTreeMap::new(),
        };
        let mut and: Option<Command> = None;
        let mut alone = Vec::new();
        let mut actions: Vec<Command> = Vec::new();
        let again = matches!(held_now, Some(Held::Again(_)));
        match held_now {
            Some(Held::Half(first, does)) => {
                (trigger, alone) = (first, does);
                and = Some(Command {
                    keyword: String::new(),
                    args: Vec::new(),
                    params: BTreeMap::new(),
                });
            }
            Some(Held::Again(event)) => {
                (trigger, and, actions) = (event.trigger, event.and, event.actions)
            }
            None => {}
        }
        // consume trigger params until @THEN
        loop {
            if again {
                break;
            }
            match lines.peek() {
                Some((_, l)) => {
                    let lt = l.trim();
                    let begins = ["@IF", "@ENDEVENTS"]
                        .iter()
                        .any(|w| lt.eq_ignore_ascii_case(w));
                    if as_original && (begins || lt.eq_ignore_ascii_case("@ENDIF")) {
                        // Without its @THEN an event does nothing.
                        if !begins {
                            lines.next();
                        }
                        let joined = !begins && joins(lines.peek().map(|(_, l)| *l));
                        events.extend(finished(trigger, and, Vec::new(), joined, alone));
                        continue 'events;
                    }
                    if lt.eq_ignore_ascii_case("@THEN") {
                        lines.next();
                        break;
                    }
                    if lt.is_empty() || lt.starts_with(';') {
                        lines.next();
                        continue;
                    }
                    lines.next();
                    if as_original && lt.eq_ignore_ascii_case("@AND") {
                        if let Some(second) = and {
                            // A third half has the second for its first.
                            events.extend(finished(trigger, None, alone, true, Vec::new()));
                            held = Some(Held::Half(second, Vec::new()));
                            continue 'events;
                        }
                    }
                    if lt.eq_ignore_ascii_case("@AND") && and.is_none() {
                        and = Some(Command {
                            keyword: String::new(),
                            args: Vec::new(),
                            params: BTreeMap::new(),
                        });
                        continue;
                    }
                    let cur = match and.as_mut() {
                        Some(c) => c,
                        None => &mut trigger,
                    };
                    if as_original && TRIGGERS.iter().any(|t| lt.eq_ignore_ascii_case(t)) {
                        // Before @THEN a further trigger takes the place of the first, and of a second @IF.
                        cur.keyword.clear();
                        cur.params.clear();
                        cur.args.clear();
                    }
                    if cur.keyword.is_empty() {
                        cur.keyword = lt.to_uppercase();
                    } else if let Some((k, v)) = split_kv(lt) {
                        cur.params.insert(k, parse_value(&v));
                    } else {
                        cur.args.push(parse_value(lt));
                    }
                }
                None if as_original => {
                    events.extend(finished(trigger, and, Vec::new(), false, alone));
                    break 'events;
                }
                None => {
                    return Err(EventError::UnclosedBlock {
                        line: lineno,
                        what: "@THEN",
                    });
                }
            }
        }
        // consume actions until @ENDIF
        if !again {
            slots = PlaceSlots::default();
        }
        let mut joined = again;
        loop {
            // The original stops reading at this word in whatever block it stands, and at the end of the file.
            if lines.peek().is_none_or(|(_, l)| {
                let l = l.trim();
                l.eq_ignore_ascii_case("@ENDEVENTS") || apart && l.eq_ignore_ascii_case("@IF")
            }) {
                break;
            }
            match lines.next() {
                Some((lno, l)) => {
                    let lt = l.trim();
                    if as_original && lt.eq_ignore_ascii_case("@AND") {
                        // This event becomes the first half of what follows.
                        held = Some(match and.take() {
                            Some(second) => {
                                events.extend(finished(trigger, None, alone, true, Vec::new()));
                                Held::Half(second, Vec::new())
                            }
                            None => Held::Half(trigger, actions),
                        });
                        continue 'events;
                    }
                    if lt.eq_ignore_ascii_case("@ENDIF") {
                        joined |= joins(lines.peek().map(|(_, l)| *l));
                        break;
                    }
                    if lt.is_empty() || lt.starts_with(';') {
                        continue;
                    }
                    if as_original {
                        let of_unit = ["LOCATIONS", "RANDOMIZE", "INCAPITAL"];
                        let of_unit = split_kv(lt).is_some()
                            || of_unit.iter().any(|w| lt.eq_ignore_ascii_case(w));
                        match unit_at_hand(&actions) {
                            Some(false) if !of_unit => continue,
                            Some(true) if of_unit => continue,
                            _ => {}
                        }
                    }
                    if let Some((k, v)) = split_kv(lt) {
                        let owner = actions
                            .iter_mut()
                            .rev()
                            .find(|c| !MODIFIERS.contains(&c.keyword.as_str()));
                        if let Some(cmd) = owner {
                            cmd.params.insert(k, parse_value(&v));
                            continue;
                        }
                        if let Some(cmd) = actions.last_mut() {
                            cmd.params.insert(k, parse_value(&v));
                            continue;
                        }
                    }
                    let kw = lt.to_uppercase();
                    // PLAYAVIFILE consumes the next content line as a
                    // filename (native parser 0x5684a4). Preserve its case
                    // and spaces instead of treating it as another action.
                    if actions
                        .last()
                        .is_some_and(|c| c.keyword == "PLAYAVIFILE" && c.args.is_empty())
                    {
                        actions
                            .last_mut()
                            .unwrap()
                            .args
                            .push(Value::Word(lt.into()));
                        continue;
                    }
                    let mut cmd = Command {
                        keyword: kw.clone(),
                        args: Vec::new(),
                        params: BTreeMap::new(),
                    };
                    if as_original && kw == "ENDLOCATIONS"
                        || as_original && place(lt).is_some_and(|_| lt.contains(','))
                    {
                        // The rest of a list after its tenth line.
                        continue;
                    }
                    if kw == "LOCATIONS" {
                        if as_original {
                            // Without a CREATEUNIT the word means nothing.
                            if unit_at_hand(&actions).is_some() {
                                let lines = &mut lines.by_ref().map(|(_, l)| l);
                                let more = read_places(lines, &mut slots);
                                add_places(&mut actions, more, &slots);
                            }
                            continue;
                        }
                        let mut pts = Vec::new();
                        let mut maps = Vec::new();
                        for (_, l2) in lines.by_ref() {
                            let t2 = l2.trim();
                            if t2.eq_ignore_ascii_case("ENDLOCATIONS") {
                                break;
                            }
                            if t2.is_empty() || t2.starts_with(';') {
                                continue;
                            }
                            // `x,y` or `x,y,z` (z = map, Macro.txt)
                            let mut it = t2.split(',').map(|v| v.trim().parse::<i32>());
                            if let (Some(Ok(x)), Some(Ok(y))) = (it.next(), it.next()) {
                                pts.push((x, y));
                                let map = it.next().and_then(Result::ok).unwrap_or(0);
                                maps.push((map, 0));
                            }
                        }
                        // `locations … endlocations` is a parameter of the
                        // preceding CREATEUNIT (Macro.txt), not an action.
                        match actions
                            .iter_mut()
                            .rev()
                            .find(|c| !MODIFIERS.contains(&c.keyword.as_str()))
                        {
                            Some(prev) if prev.keyword == "CREATEUNIT" => {
                                // Only where a place names another map than the first: (map, 0) for each.
                                if maps.iter().any(|&(map, _)| map != 0) {
                                    prev.params
                                        .insert(LOCATION_MAPS.into(), Value::Points(maps));
                                }
                                prev.args.push(Value::Points(pts));
                            }
                            _ => {
                                cmd.args.push(Value::Points(pts));
                                actions.push(cmd);
                            }
                        }
                        continue;
                    }
                    if kw == "MAPRECT" || kw == "MOVETO" {
                        // The rectangle of CHANGETERRAIN and MOVEUNIT: one line of four
                        // `x,y` corners (Macro.txt "maprect"); and where MOVEUNIT's units go.
                        let mut pts = Vec::new();
                        for (_, l2) in lines.by_ref() {
                            let t2 = l2.trim();
                            if t2.is_empty() || t2.starts_with(';') {
                                continue;
                            }
                            let nums: Vec<i32> = t2
                                .split(',')
                                .filter_map(|v| v.trim().parse().ok())
                                .collect();
                            pts.extend(nums.as_chunks::<2>().0.iter().map(|&[x, y]| (x, y)));
                            break;
                        }
                        match actions
                            .iter_mut()
                            .rev()
                            .find(|c| !MODIFIERS.contains(&c.keyword.as_str()))
                        {
                            Some(prev) if prev.keyword == "CHANGETERRAIN" && kw == "MAPRECT" => {
                                prev.args.push(Value::Points(pts));
                            }
                            // Either may come first, so each has its name.
                            Some(prev) if prev.keyword == "MOVEUNIT" => {
                                prev.params.insert(kw.to_lowercase(), Value::Points(pts));
                            }
                            _ => {
                                cmd.args.push(Value::Points(pts));
                                actions.push(cmd);
                            }
                        }
                        continue;
                    }
                    if kw == "TEXT" {
                        let mut buf = Vec::new();
                        for (_, l2) in lines.by_ref() {
                            let t2 = l2.trim_end();
                            if t2.trim().eq_ignore_ascii_case("ENDTEXT") {
                                break;
                            }
                            buf.push(t2.to_string());
                        }
                        cmd.args.push(Value::Text(buf.join("\n")));
                        actions.push(cmd);
                        continue;
                    }
                    // positional line: a bare number belongs to the
                    // previous keyword (e.g. PLAYCDTRACK\n11), not to a
                    // new command
                    if !actions.is_empty()
                        && !lt.contains('=')
                        && !lt.starts_with('@')
                        && lt.trim().parse::<i32>().is_ok()
                        && actions.last().map(|c| c.params.is_empty()).unwrap_or(false)
                    {
                        actions.last_mut().unwrap().args.push(parse_value(lt));
                        continue;
                    }
                    if as_original && ONE_OF_EACH.contains(&kw.as_str()) {
                        // The later one is written over it: what it does not name stays as it was.
                        if let Some(k) = actions.iter().position(|a| a.keyword == kw) {
                            cmd.params = actions.remove(k).params;
                            cmd.params.remove("count");
                            cmd.params.remove(LOCATION_MAPS);
                        }
                    }
                    actions.push(cmd);
                    let _ = lno;
                }
                None => break,
            }
        }
        if as_original {
            events.extend(finished(trigger, and, actions, joined, alone));
            continue;
        }
        events.push(Event {
            trigger,
            and: and.filter(|c| !c.keyword.is_empty()),
            actions,
        });
    }
    out.events = events;
    Ok(out)
}

/// If the last action is a CREATEUNIT, whether it has all it needs (`0x4d7ab9`). Until then every line is taken for one of
/// its parameters, and no other action begins; afterwards none is, and what comes before the next action is passed over.
fn unit_at_hand(actions: &[Command]) -> Option<bool> {
    let last = actions.iter().rev().find(|c| {
        let word = c.keyword.as_str();
        !["JUSTONCE", "RANDOMIZE", "INCAPITAL"].contains(&word)
    });
    let needs = ["unit", "owner", "veteran", "homecity"];
    last.filter(|c| c.keyword == "CREATEUNIT").map(|c| {
        // In the capital it needs no list.
        let at_home = actions
            .iter()
            .rev()
            .take_while(|a| a.keyword != "CREATEUNIT");
        let placed = at_home.into_iter().any(|a| a.keyword == "INCAPITAL")
            || (c.args.iter()).any(|a| matches!(a, Value::Points(at) if !at.is_empty()));
        placed && needs.iter().all(|n| c.param(n).is_some())
    })
}

/// `more` places for the CREATEUNIT at hand, which has as many as were counted, from the first slot on.
fn add_places(actions: &mut [Command], more: usize, slots: &PlaceSlots) {
    let unit = actions.iter_mut().rev().find(|c| c.keyword == "CREATEUNIT");
    let Some(unit) = unit else {
        return;
    };
    let had = unit.args.iter().find_map(|a| match a {
        Value::Points(at) => Some(at.len()),
        _ => None,
    });
    let slots = &slots[..(had.unwrap_or(0) + more).min(PLACE_LINES)];
    unit.args.retain(|a| !matches!(a, Value::Points(_)));
    unit.params.remove(LOCATION_MAPS);
    let maps: Vec<_> = slots.iter().map(|&(_, _, map)| (map, 0)).collect();
    if maps.iter().any(|&(map, _)| map != 0) {
        unit.params
            .insert(LOCATION_MAPS.into(), Value::Points(maps));
    }
    let places = slots.iter().map(|&(x, y, _)| (x, y)).collect();
    unit.args.push(Value::Points(places));
}

/// Whether the halves of an `@AND` are joined by the line behind `@ENDIF`: by any that is no `@`-word.
fn joins(next: Option<&str>) -> bool {
    next.is_some_and(|l| !l.trim().starts_with('@'))
}

/// The events of a block as the original has them. Halves of an `@AND` that are not joined wait for each other in vain, so
/// both do nothing. A word that is no trigger is none.
fn finished(
    trigger: Command,
    and: Option<Command>,
    actions: Vec<Command>,
    joined: bool,
    alone: Vec<Command>,
) -> Vec<Event> {
    let known = |c: &Command| !c.keyword.is_empty() && !c.keyword.starts_with('@');
    let event = |trigger, and, actions| Event {
        trigger,
        and,
        actions,
    };
    let nothing = Vec::new;
    let mut events = match and {
        None => vec![event(trigger, None, actions)],
        Some(second) if joined && known(&trigger) && known(&second) => {
            vec![event(trigger, Some(second), actions)]
        }
        // A half waits for one that has no trigger.
        Some(second) if joined => {
            vec![
                event(trigger, None, nothing()),
                event(second, None, nothing()),
            ]
        }
        // The first has at most what it did before it became a half.
        Some(second) => {
            vec![event(trigger, None, alone), event(second, None, nothing())]
        }
    };
    events.retain(|e| known(&e.trigger));
    events
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The original's own reading of files with slips: the triggers in their order, what each event does, its places.
    #[test]
    fn native_slips_of_event_files() {
        let vectors = include_str!("../../../docs/evidence/event-slips-vectors.txt");
        let (mut files, mut refused) = (0, 0);
        for line in vectors.lines().filter(|l| !l.starts_with('#')) {
            let (text, want) = line.split_once('\t').unwrap();
            if want == "refused" {
                refused += 1;
                continue;
            }
            let mut got = Vec::new();
            // The probe hands over what stands behind the last mark as a line of its own.
            let file = text.replace('|', "\n") + "\n";
            for e in parse_events_as_original(&file).unwrap().events {
                let does = |k: &str| e.actions.iter().any(|a| a.keyword == k);
                let actions = ["TEXT", "CREATEUNIT", "CHANGEMONEY", "JUSTONCE"];
                let actions: Vec<_> = actions.into_iter().filter(|k| does(k)).collect();
                let made = e.actions.iter().find(|a| a.keyword == "CREATEUNIT");
                let places = made.and_then(|a| {
                    a.args.iter().find_map(|v| match v {
                        Value::Points(at) => Some(
                            at.iter()
                                .map(|(x, y)| format!("{x},{y}"))
                                .collect::<Vec<_>>(),
                        ),
                        _ => None,
                    })
                });
                let count = made.and_then(|a| a.param("count")).and_then(|v| v.number());
                let count = count.unwrap_or(i32::from(made.is_some()));
                let or = |t: String| if t.is_empty() { "-".into() } else { t };
                let (actions, places) = (
                    or(actions.join("+")),
                    or(places.unwrap_or_default().join(";")),
                );
                let halves = [Some(&e.trigger), e.and.as_ref()].into_iter().flatten();
                for (k, half) in halves.enumerate() {
                    let half_of = if e.and.is_some() {
                        (k + 1).to_string()
                    } else {
                        "-".into()
                    };
                    got.push(format!(
                        "{}/{half_of}/{actions}/{places}/{count}",
                        half.keyword
                    ));
                }
            }
            // A second half that was never joined to its first does nothing, whatever its record holds.
            let mut before = "";
            // The middle one of three waits in vain for the first, and is the first half of the third.
            let want = want.replace("/12/", "/1/");
            let want = want.split(' ').filter(|w| *w != "-").map(|w| {
                let dead = w.contains("/2/") && !before.contains("/1/");
                before = w;
                // Behind its ten places a record holds other things; a list in two pieces counts on into them.
                let field: Vec<&str> = w.split('/').collect();
                let places: Vec<&str> = field[3].split(';').take(10).collect();
                let places = places.join(";");
                match dead {
                    true => format!("{}/-/-/-/0", field[0]),
                    false => [field[0], field[1], field[2], &places, field[4]].join("/"),
                }
            });
            let want: Vec<String> = want.collect();
            assert_eq!(got, want, "{text}");
            files += 1;
        }
        assert_eq!((files, refused), (1339, 161));
    }

    fn fallrome() -> Option<String> {
        let p = std::env::var_os("CIVTOT_HOME")?;
        let p = std::path::Path::new(&p).join("Scenario/FallRome/Events.txt");
        std::fs::read_to_string(p).ok()
    }

    #[test]
    fn video_filename_is_one_argument_with_its_original_case() {
        let file = parse_events("@IF\nTURN\nturn=1\n@THEN\nPLAYAVIFILE\n; comment\n\nTest victory.avi\nENDGAME\nendscreens=yes\n@ENDIF\n").unwrap();
        assert_eq!(file.events[0].actions.len(), 2);
        assert_eq!(
            file.events[0].actions[0].args,
            [Value::Word("Test victory.avi".into())]
        );
        assert_eq!(file.events[0].actions[1].keyword, "ENDGAME");
    }

    #[test]
    fn a_block_without_its_end_is_closed_as_in_the_original() {
        let event = |turn: u32| format!("@IF\nTURN\nturn={turn}\n@THEN\nPLAYCDTRACK\n{turn}\n");
        let whole = |turn: u32| event(turn) + "@ENDIF\n";
        let want = parse_events(&(whole(5) + &whole(6))).unwrap();
        for end in ["", "@endevents\nstray\n", "\n @ENDEVENTS"] {
            let open = whole(5) + &event(6) + end;
            assert_eq!(parse_events(&open).unwrap().events, want.events);
            assert_eq!(parse_events_apart(&open).unwrap().events, want.events);
        }
        let open = event(5) + "@ENDI\n\n" + &whole(6);
        let apart = parse_events_apart(&open).unwrap().events;
        assert_eq!((apart.len(), &apart[1]), (2, &want.events[1]));
        assert_eq!(parse_events(&open).unwrap().events.len(), 1);
        assert!(parse_events("@IF\nTURN\nturn=5\n").is_err());
    }

    #[test]
    fn parses_minimal_event() {
        let src =
            "@BEGINEVENTS\n@IF\nTURN\nturn=5\n@THEN\nTEXT\nhello\nENDTEXT\n@ENDIF\n@ENDEVENTS\n";
        let f = parse_events(src).unwrap();
        assert_eq!(f.events.len(), 1);
        assert_eq!(f.events[0].trigger.keyword, "TURN");
        assert_eq!(f.events[0].trigger.param("turn").unwrap().number(), Some(5));
        assert_eq!(f.events[0].actions.len(), 1);
        match &f.events[0].actions[0].args[0] {
            Value::Text(t) => assert_eq!(t, "hello"),
            _ => panic!("expected text"),
        }
    }

    #[test]
    fn and_triggers_and_modifier_lines_keep_their_parameters() {
        // Shapes from Roman Civil Wars' Events.txt.
        let src = "@IF\nCityTaken\ncity=AnyCity\nDefender=Gauls\n@AND\nReceivedTechnology\n\
                   receiver=Gauls\ntechnology=33\n@THEN\nFLAG\ncontinuous\nflag=1\nWho=Gauls\n\
                   state=on\nCreateUnit\nowner=Gauls\nunit=Octavian\nInCapital\nlocations\n\
                   44,68\nendlocations\n@ENDIF\n";
        let f = parse_events(src).unwrap();
        assert!(!f.init_flags);
        assert!(
            parse_events("@BEGINEVENTS\n@INITFLAG\n@DEBUG\n@ENDEVENTS\n")
                .unwrap()
                .init_flags
        );
        let e = &f.events[0];
        assert_eq!(e.trigger.keyword, "CITYTAKEN");
        assert_eq!(
            e.trigger.param("defender").and_then(|v| v.word()),
            Some("Gauls")
        );
        assert!(
            e.trigger.param("receiver").is_none(),
            "@AND half stays apart"
        );
        let and = e.and.as_ref().expect("@AND trigger");
        assert_eq!(and.keyword, "RECEIVEDTECHNOLOGY");
        assert_eq!(and.param("technology").and_then(|v| v.number()), Some(33));
        let kws: Vec<&str> = e.actions.iter().map(|a| a.keyword.as_str()).collect();
        assert_eq!(kws, ["FLAG", "CONTINUOUS", "CREATEUNIT", "INCAPITAL"]);
        assert_eq!(e.actions[0].param("flag").and_then(|v| v.number()), Some(1));
        assert_eq!(
            e.actions[0].param("Who").and_then(|v| v.word()),
            Some("Gauls")
        );
        assert!(e.actions[1].params.is_empty());
        assert!(
            matches!(e.actions[2].args.first(), Some(Value::Points(p)) if p == &[(44, 68)]),
            "locations after InCapital stay on CREATEUNIT"
        );
    }

    #[test]
    fn maprect_belongs_to_changeterrain() {
        let f = parse_events(
            "@IF\nTURN\nturn=3\n@THEN\nCHANGETERRAIN\nterraintype=2\nmaprect\n\
             128,60,129,60,128,61,128,62\nPLAYWAVEFILE\nflood.wav\n@ENDIF\n",
        )
        .unwrap();
        let a = &f.events[0].actions;
        assert_eq!(a[0].keyword, "CHANGETERRAIN");
        assert_eq!(
            a[0].args,
            [Value::Points(vec![
                (128, 60),
                (129, 60),
                (128, 61),
                (128, 62)
            ])]
        );
        assert_eq!(a[1].keyword, "PLAYWAVEFILE");
    }

    #[test]
    fn parses_fallrome_corpus() {
        let Some(src) = fallrome() else {
            eprintln!("skipping: CIVTOT_HOME/FallRome Events.txt not present");
            return;
        };
        let f = parse_events(&src).unwrap();
        assert_eq!(f.events.len(), 64, "FallRome has 64 @IF blocks");
        // a UNITKILLED event with CREATEUNIT + locations
        let e = f
            .events
            .iter()
            .find(|e| {
                e.trigger.keyword == "UNITKILLED"
                    && e.trigger.param("unit").and_then(|v| v.word()) == Some("Theodoric I")
            })
            .expect("Theodoric I event");
        let create = e
            .actions
            .iter()
            .find(|c| c.keyword == "CREATEUNIT")
            .unwrap();
        // The install's file (FallRome/ and Scenario/FallRome/ identical):
        // owner=Visigoths and six locations, 24,60 first.
        assert_eq!(
            create.param("owner").and_then(|v| v.word()),
            Some("Visigoths")
        );
        assert_eq!(
            create.param("unit").and_then(|v| v.word()),
            Some("Theodoric II")
        );
        match create.args.iter().find(|v| matches!(v, Value::Points(_))) {
            Some(Value::Points(pts)) => {
                assert_eq!(pts.len(), 6);
                assert_eq!(pts[0], (24, 60));
            }
            _ => panic!("expected the locations list on CREATEUNIT"),
        }
        assert!(!e.actions.iter().any(|c| c.keyword == "LOCATIONS"));
        assert!(e.actions.iter().any(|c| c.keyword == "JUSTONCE"));
    }
}
