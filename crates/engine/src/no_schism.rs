//! NOSCHISM: the civil war's gate `0x4d38ef(victim)` (#799, #16), from the unpatched `civ2.bak`
//! (`tools/no_schism_check.py`: event texts read by the original's own parser, evidence §NOSCHISM).
//!
//! NOSCHISM is a **trigger**, as `Macro.txt` lists it (`@IF NOSCHISM defender=...`), not an action.
//! The civil war `0x53b99f` asks the gate before anything else, and an answer of 0 ends it there:
//!
//! 1. every NOSCHISM record whose `defender` is the victim or `ANYBODY` prevents the war, whether
//!    or not its JUSTONCE is spent, and is then handed to the action dispatcher `0x4d3ae8`;
//! 2. all of them run, in file order; the dispatcher refuses the spent ones and queues a DELAY;
//! 3. `@AND` is not asked: a NOSCHISM half acts alone and does not activate its event. An event
//!    with NOSCHISM in both halves runs its actions twice, or once with JUSTONCE;
//! 4. the trigger's parties are what the file says: with `defender=ANYBODY`, `TriggerDefender`
//!    names nobody, and `TriggerAttacker` never names a playing civ.
//!
//! The capture dispatcher asks it ([`crate::capital`], through
//! [`crate::events::EventEngine::no_schism`]) when a computer civ loses its Palace city and would
//! split.

use std::collections::HashSet;

use tot_kit::{Command, EventFile};

/// One dispatch of an event's actions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Firing {
    /// Index into [`EventFile::events`].
    pub event: usize,
    /// 1 when the trigger stands after `@AND`.
    pub half: usize,
    /// The civ `TriggerDefender` names; `None` for `defender=ANYBODY`.
    pub defender: Option<u8>,
}

/// The gate's answer.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Schism {
    /// The civil war does not happen (the original's answer 0).
    pub prevented: bool,
    /// The actions to run, in order. A one-shot event is listed once and never when spent.
    pub firings: Vec<Firing>,
}

/// Whose schism a trigger prevents. The original knows no other wildcard here: `SOMEBODY`,
/// `EVERYBODY`, `ANYONE` and names no civ bears are accepted and match nobody.
enum Defender {
    Anybody,
    Civ(u8),
}

fn defender(trigger: &Command, civ_names: &[String; 8]) -> Option<Defender> {
    if !trigger.keyword.eq_ignore_ascii_case("NOSCHISM") {
        return None;
    }
    let name = trigger.param("defender")?.word()?.trim();
    if name.eq_ignore_ascii_case("ANYBODY") {
        return Some(Defender::Anybody);
    }
    (0..8u8)
        .find(|&c| {
            let own = civ_names[usize::from(c)].trim();
            !own.is_empty() && own.eq_ignore_ascii_case(name)
        })
        .map(Defender::Civ)
}

/// `0x4d38ef(victim)`: may `victim` split, and which events run. `spent` holds the one-shot events
/// already fired; `civ_names` are the plural names, the barbarians' first.
pub fn schism_gate(
    file: &EventFile,
    spent: &HashSet<usize>,
    civ_names: &[String; 8],
    victim: u8,
) -> Schism {
    let mut out = Schism::default();
    for (event, e) in file.events.iter().enumerate() {
        let once = e
            .actions
            .iter()
            .any(|a| a.keyword.eq_ignore_ascii_case("JUSTONCE"));
        let mut done = once && spent.contains(&event);
        for (half, trigger) in std::iter::once(&e.trigger).chain(&e.and).enumerate() {
            let named = match defender(trigger, civ_names) {
                Some(Defender::Anybody) => None,
                Some(Defender::Civ(c)) if c == victim => Some(c),
                _ => continue,
            };
            out.prevented = true;
            if !done {
                out.firings.push(Firing {
                    event,
                    half,
                    defender: named,
                });
                done = once;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names() -> [String; 8] {
        [
            "Raiders",
            "Reds",
            "Blues",
            "Greens",
            "Old Golds",
            "Whites",
            "Blacks",
            "Greys",
        ]
        .map(String::from)
    }

    /// ChangeMoney as the original runs it: a playing civ, clamped to 0..=30000.
    fn pay(gold: &mut [i32; 8], names: &[String; 8], e: &tot_kit::Event, f: &Firing) {
        let Some(a) = e.actions.iter().find(|a| a.keyword == "CHANGEMONEY") else {
            return;
        };
        let amount = a.param("amount").unwrap().number().unwrap();
        let receiver = a.param("receiver").unwrap().word().unwrap();
        let civ = match receiver {
            "TriggerDefender" | "TriggerReceiver" => f.defender.map(usize::from),
            "TriggerAttacker" => None,
            _ => names.iter().position(|n| n.eq_ignore_ascii_case(receiver)),
        };
        if let Some(c) = civ.filter(|&c| c > 0) {
            gold[c] = (gold[c] + amount).clamp(0, 30000);
        }
    }

    #[test]
    fn native_no_schism_vectors() {
        let text = include_str!("../../../docs/evidence/no-schism-vectors.txt");
        let names = names();
        let (mut contexts, mut prevented, mut allowed) = (0, 0, 0);
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let (body, calls) = line.split_once('\t').unwrap();
            let file = tot_kit::parse_events(&body.replace('|', "\n")).unwrap();
            // The original keeps one record per half: its number, and back.
            let records: Vec<(usize, usize)> = file
                .events
                .iter()
                .enumerate()
                .flat_map(|(i, e)| (0..1 + usize::from(e.and.is_some())).map(move |h| (i, h)))
                .collect();
            let (mut spent, mut gold) = (HashSet::new(), [1000; 8]);
            contexts += 1;
            for call in calls.split(' ') {
                let (victim, rest) = call.split_once('>').unwrap();
                let f: Vec<&str> = rest.split(':').collect();
                let out = schism_gate(&file, &spent, &names, victim.parse().unwrap());
                assert_eq!(out.prevented, f[0] == "0", "{line}");
                if out.prevented {
                    prevented += 1;
                } else {
                    allowed += 1;
                }
                let ran: Vec<&str> = f[1]
                    .split(',')
                    .filter(|c| *c != "-" && !c.ends_with('x'))
                    .collect();
                assert_eq!(ran.len(), out.firings.len(), "{line}");
                for (native, ours) in ran.iter().zip(&out.firings) {
                    let e = &file.events[ours.event];
                    let has = |k: &str| e.actions.iter().any(|a| a.keyword == k);
                    let record: usize = native[..native.len() - 1].parse().unwrap();
                    assert_eq!(records[record], (ours.event, ours.half), "{line}");
                    assert_eq!(native.ends_with('q'), has("DELAY"), "{line}");
                    if has("JUSTONCE") {
                        spent.insert(ours.event);
                    }
                    if !has("DELAY") {
                        pay(&mut gold, &names, e, ours);
                    }
                }
                let native_gold: Vec<i32> = f[2].split(',').map(|v| v.parse().unwrap()).collect();
                assert_eq!(gold[1..], native_gold[..], "{line}");
                let marks: String = records
                    .iter()
                    .map(|(i, _)| if spent.contains(i) { '1' } else { '0' })
                    .collect();
                assert_eq!(marks, f[3].trim_matches('-'), "{line}");
            }
        }
        assert_eq!((contexts, prevented, allowed), (1535, 3259, 1263));
    }

    /// The form every shipped scenario uses: no civ ever splits, nothing else happens.
    #[test]
    fn the_shipped_form_prevents_every_schism() {
        let file =
            tot_kit::parse_events("@IF\nNOSCHISM\nDEFENDER=anybody \n@THEN\n@ENDIF\n").unwrap();
        for victim in 1..8 {
            let out = schism_gate(&file, &HashSet::new(), &names(), victim);
            assert!(out.prevented);
            assert_eq!(out.firings.len(), 1);
        }
        let none = schism_gate(&EventFile::default(), &HashSet::new(), &names(), 1);
        assert_eq!(none, Schism::default());
        // A civ without a name matches no empty defender.
        let blank = tot_kit::parse_events("@IF\nNOSCHISM\ndefender=\n@THEN\n@ENDIF\n").unwrap();
        let mut unnamed = names();
        unnamed[1].clear();
        assert!(!schism_gate(&blank, &HashSet::new(), &unnamed, 1).prevented);
    }
}
