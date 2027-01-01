//! Replay-based engine checkpoints. Original resource bytes stay local.
use super::*;
use crate::rng::GameRng;

fn fingerprint(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
    })
}

/// Why a game against `original-units-1` that another build saved is refused: a checkpoint holds the
/// person's inputs, and the opponent now answers them differently.
pub const EXPERIMENTAL_CHANGED: &str =
    "This game was saved by a build of ToTEngine in which the original's AI played \
     differently, or the file was changed since. It cannot be continued.";

/// Why a game does not go on or is not shown: a character plays by other settings than it did.
pub const OTHER_SHEET: &str = "This game was played against a character of ToTEngine whose settings are others now, so it cannot go on in this version.";
const NO_SUCH_OPPONENTS: &str =
    "The saved game names computer players that this version does not know.";

/// A line-up and the mark of its characters, as [`HumanSession::opponents_word`] writes them.
fn read_opponents(word: &str) -> Result<(crate::lineup::LineUp, Option<u64>), String> {
    let (seats, sheet) = match word.split_once(" sheet ") {
        Some((seats, mark)) => {
            let mark = Some(mark).filter(|m| m.len() == 16);
            let mark = mark.and_then(|m| u64::from_str_radix(m, 16).ok());
            (seats, Some(mark.ok_or(NO_SUCH_OPPONENTS)?))
        }
        None => (word, None),
    };
    let seats = crate::lineup::LineUp::parse(seats).map_err(|_| NO_SUCH_OPPONENTS)?;
    Ok((seats, sheet))
}

impl HumanSession {
    /// Reconstructs private opponent state, receipts, decisions and partial AI
    /// turns at O(recorded work) cost. `resources` is the adapter's canonical
    /// manifest identity for legacy format 2; format 3 uses the dependencies
    /// captured at construction. This is not a native SAV or browser payload.
    pub fn checkpoint(&self, resources: &str) -> String {
        // Format 3 is sealed to the manifest captured at construction. A
        // caller cannot relabel a running scenario by passing new resources.
        let resources = self
            .initializer
            .as_ref()
            .map_or(resources, |i| i.dependencies.as_str());
        let version = if self.initializer.is_some() { 3 } else { 2 };
        let rules = tot_kit::emit_rules(&self.game.rules);
        let mut text = format!(
            "totengine-human {version}\nengine {}\nsetup {}\nhuman {}\npolicy {}\n",
            env!("CARGO_PKG_VERSION"),
            self.origin.descriptor(),
            self.human,
            self.opponents_word(),
        );
        if let Some(i) = &self.initializer {
            text.push_str(&i.descriptor());
            text.push('\n');
        }
        text.push_str(&format!(
            "rules {} {:016x}\nresources {} {:016x}\nworld {:016x}\nknowledge {:016x}\nlog {} {:016x}\n",
            rules.len(), fingerprint(rules.as_bytes()), resources.len(), fingerprint(resources.as_bytes()),
            self.game.world.checksum(), self.knowledge_fingerprint(), self.game.log().len(), fingerprint(self.game.log().as_bytes()),
        ));
        if self.initializer.is_some() {
            text.push_str(&format!(
                "rng {:08x} {} {:08x} {}\n",
                self.game.world.rng.state(),
                self.game.world.rng.draws(),
                self.game.world.combat_rng.state(),
                self.game.world.combat_rng.draws()
            ));
        }
        for op in &self.journal {
            match op {
                Operation::Advance(n) => text.push_str(&format!("advance {n}\n")),
                Operation::Input(r) => {
                    text.push_str(&format!(
                        "input {} {} {} {}\n",
                        r.civ,
                        r.revision,
                        r.id,
                        r.command.saved(self.game.world.map.maps() > 1)
                    ));
                }
            }
        }
        if let Some(marks) = self.game.script_marks() {
            text.push_str(&format!("scripts {marks}\n"));
        }
        text.push_str("end\n");
        text
    }

    /// The scenario a checkpoint was made from, read from its `setup` line
    /// without replaying anything, so an adapter can locate the file first.
    pub fn checkpoint_scenario(text: &str) -> Option<ScenarioOrigin> {
        let mut lines = text.lines();
        lines
            .next()
            .filter(|l| matches!(*l, "totengine-human 2" | "totengine-human 3"))?;
        lines.next()?;
        ScenarioOrigin::parse(lines.next()?.strip_prefix("setup ")?)
    }

    /// The kind of new game a checkpoint was made from, so that an adapter can load its files; the Original game for a
    /// scenario, whose files are found by [`Self::checkpoint_scenario`].
    pub fn checkpoint_kind(text: &str) -> crate::kinds::Kind {
        let setup = text.lines().nth(2).and_then(|l| l.strip_prefix("setup "));
        let config = setup.and_then(|s| NewGameConfig::from_descriptor(s).ok());
        config.map_or_else(Default::default, |c| c.options.kind)
    }

    /// The kind of new game that this one is; the Original game for a scenario.
    pub fn kind(&self) -> crate::kinds::Kind {
        match &self.origin {
            Origin::Generated(config) => config.options.kind,
            Origin::Scenario(_) => Default::default(),
        }
    }

    /// The modpack that a checkpoint was played with, if there was one.
    pub fn checkpoint_pack(text: &str) -> Option<crate::tribes::Pack> {
        let setup = text.lines().nth(2)?.strip_prefix("setup ")?;
        let config = NewGameConfig::from_descriptor(setup).ok()?;
        config.options.pack
    }

    /// The modpack of this game.
    pub fn pack(&self) -> Option<crate::tribes::Pack> {
        match &self.origin {
            Origin::Generated(config) => config.options.pack,
            Origin::Scenario(_) => None,
        }
    }

    /// The opponents as a checkpoint names them.
    fn opponents_word(&self) -> String {
        let sheet = self.sheet.map(|mark| format!(" sheet {mark:016x}"));
        format!("{}{}", self.seats, sheet.unwrap_or_default())
    }

    /// Builds a temporary replacement. Failure cannot mutate the active session.
    /// Whether the saved game `text` was begun with these resources, by its own word.
    pub fn checkpoint_is_bound_to(text: &str, resources: &str) -> bool {
        let mark = fingerprint(resources.as_bytes());
        let line = format!("resources {} {mark:016x}", resources.len());
        text.lines().take(16).any(|l| l == line)
    }

    pub fn restore(rules: Rules, resources: &str, text: &str) -> Result<Self, String> {
        Self::restore_with(rules, resources, text, None)
    }

    /// [`HumanSession::restore`] for any origin: a scenario checkpoint needs
    /// the scenario's bytes and events (`scenario`), checked against the
    /// recorded size and fingerprint before replay.
    pub fn restore_with(
        rules: Rules,
        resources: &str,
        text: &str,
        scenario: Option<(&[u8], Option<crate::events::EventEngine>)>,
    ) -> Result<Self, String> {
        if text.len() > 16 * 1024 * 1024 {
            return Err("human checkpoint exceeds 16 MiB".into());
        }
        let mut lines = text.lines();
        let version = match lines.next() {
            Some("totengine-human 2") => 2,
            Some("totengine-human 3") => 3,
            _ => return Err("unsupported human checkpoint version".into()),
        };
        if lines.next() != Some(&format!("engine {}", env!("CARGO_PKG_VERSION"))) {
            let experimental = text.lines().take(6).any(|l| {
                l.strip_prefix("policy ")
                    .is_some_and(|w| read_opponents(w).is_ok_and(|o| o.0.has_the_originals()))
            });
            return Err(match experimental {
                true => EXPERIMENTAL_CHANGED.into(),
                false => "unsupported human checkpoint or engine version".into(),
            });
        }
        let setup = lines
            .next()
            .and_then(|l| l.strip_prefix("setup "))
            .ok_or("missing setup")?;
        let origin = if setup.starts_with("scenario ") {
            Origin::Scenario(ScenarioOrigin::parse(setup).ok_or("invalid scenario setup")?)
        } else {
            Origin::Generated(Box::new(NewGameConfig::from_descriptor(setup)?))
        };
        let human = lines
            .next()
            .and_then(|l| l.strip_prefix("human "))
            .and_then(|n| n.parse().ok())
            .ok_or("invalid human owner")?;
        // Who plays the others (#261); "builtin-1" is what every pre-#261
        // checkpoint recorded.
        let word = lines.next().and_then(|l| l.strip_prefix("policy "));
        let (seats, sheet) = read_opponents(word.ok_or(NO_SUCH_OPPONENTS)?)?;
        let initializer = if version == 3 {
            let line = lines.next().ok_or("missing scenario initializer")?;
            ScenarioInitializer::recipe_from_descriptor(line)?;
            Some(line)
        } else {
            None
        };
        let canonical_rules = tot_kit::emit_rules(&rules);
        if lines.next()
            != Some(&format!(
                "rules {} {:016x}",
                canonical_rules.len(),
                fingerprint(canonical_rules.as_bytes())
            ))
        {
            return Err("checkpoint Rules identity differs".into());
        }
        if lines.next()
            != Some(&format!(
                "resources {} {:016x}",
                resources.len(),
                fingerprint(resources.as_bytes())
            ))
        {
            return Err("checkpoint resource identity differs".into());
        }
        // Final world/log assertions are checked by canonical re-emission below.
        lines.next().ok_or("missing world fingerprint")?;
        lines.next().ok_or("missing knowledge fingerprint")?;
        lines.next().ok_or("missing order-log identity")?;
        if version == 3 {
            lines
                .next()
                .filter(|line| line.starts_with("rng "))
                .ok_or("missing checkpoint RNG assertion")?;
        }
        let mut session = match origin {
            Origin::Generated(config) => {
                if initializer.is_some() {
                    return Err("format 3 requires a scenario initializer".into());
                }
                {
                    let policy = seats.alike().filter(|_| sheet.is_none());
                    let policy = policy.ok_or(NO_SUCH_OPPONENTS)?;
                    let events = scenario.and_then(|(_, events)| events);
                    Self::generated_with_events(*config, rules, events, human, policy)?
                }
            }
            Origin::Scenario(o) => {
                let (save, events) = scenario.ok_or("this checkpoint needs its scenario file")?;
                if save.len() != o.len || crate::player::fnv64(save) != o.fingerprint {
                    return Err(
                        "the scenario file differs from the one this checkpoint started from"
                            .into(),
                    );
                }
                if let Some(initializer) = initializer {
                    Self::scenario_initialized_as(
                        ScenarioInput {
                            path: &o.path,
                            snapshot: save,
                            rules,
                            events,
                        },
                        human,
                        seats,
                        o.seed,
                        resources,
                        ScenarioInitializer::recipe_from_descriptor(initializer)?,
                        initializer.contains(" mode fresh-turn "),
                        o.start(),
                    )?
                } else {
                    Self::scenario_with_knowledge(
                        ScenarioInput {
                            path: &o.path,
                            snapshot: save,
                            rules,
                            events,
                        },
                        human,
                        seats,
                        o.seed,
                        None,
                        crate::human::ScenarioKnowledgeRecipe::EngineSightV1,
                        None,
                        o.start(),
                    )?
                }
            }
        };
        if session.sheet != sheet {
            return Err(OTHER_SHEET.into());
        }
        if let Some(expected) = initializer {
            if session
                .initializer
                .as_ref()
                .map(ScenarioInitializer::descriptor)
                .as_deref()
                != Some(expected)
            {
                return Err(
                    "scenario initializer differs from the captured inputs or normalization".into(),
                );
            }
        }
        // The same inputs, another game: with the experimental opponent that is what an update of it
        // looks like, and a person has to be told so.
        let differs = |why: &str| -> String {
            match seats.summary() {
                crate::campaign::AiPolicy::OriginalUnits1 => EXPERIMENTAL_CHANGED.into(),
                _ => why.into(),
            }
        };
        let mut ended = false;
        for (count, line) in lines.by_ref().enumerate() {
            if count > 200_000 {
                return Err("too many checkpoint operations".into());
            }
            if line == "end" {
                ended = true;
                break;
            }
            if let Some(n) = line.strip_prefix("advance ") {
                let n: usize = n.parse().map_err(|_| "invalid advance budget")?;
                if !(1..=256).contains(&n) || session.advance(n) != n {
                    return Err(differs("checkpoint opponent progression differs"));
                }
            } else if let Some(rest) = line.strip_prefix("input ") {
                let mut fields = rest.splitn(4, ' ');
                let map;
                let mut request = Request {
                    civ: fields
                        .next()
                        .and_then(|v| v.parse().ok())
                        .ok_or("invalid request owner")?,
                    revision: fields
                        .next()
                        .and_then(|v| v.parse().ok())
                        .ok_or("invalid request revision")?,
                    id: fields
                        .next()
                        .and_then(|v| v.parse().ok())
                        .ok_or("invalid request ID")?,
                    command: {
                        let text = fields.next().ok_or("missing command")?;
                        let (text, on) = crate::several_maps::without_map_word(text);
                        map = on;
                        Command::decode(&text).ok_or("invalid command")?
                    },
                };
                let place = request.command.place_mut();
                crate::several_maps::put_map(place, map, &session.game.world)?;
                let cross = matches!(
                    request.command,
                    Command::Cross { .. }
                        | Command::BuildTransporter { .. }
                        | Command::CityTransport { .. }
                );
                if cross && session.game.world.map.maps() < 2 {
                    return Err(crate::several_maps::NO_SUCH_MAP.into());
                }
                session.replaying = true;
                let replayed = session.submit(request);
                session.replaying = false;
                replayed.map_err(|why| match why {
                    crate::city_names::LISTS_CHANGED => why.into(),
                    _ => differs(why),
                })?;
            } else if line.starts_with("scripts ") {
                // What the replayed scripts have come to is compared with it when all is written again below.
            } else {
                return Err("invalid human checkpoint operation".into());
            }
        }
        if let Some(why) = session.gave_up() {
            return Err(why.into());
        }
        let again = session.checkpoint(resources);
        if !ended || lines.next().is_some() || but_for_scripts(&again) != but_for_scripts(text) {
            return Err(differs(
                "human checkpoint state/transcript differs from reconstruction",
            ));
        }
        if again != text {
            session.event_texts.push(OTHER_MEMORY.into());
            session.event_serial += 1;
        }
        Ok(session)
    }
}

/// What a person is told where only the scripts' own state is another than at the save.
const OTHER_MEMORY: &str =
    "The scripts of this scenario remember something else than when the game was saved. The game itself is the same.";

/// A checkpoint without the mark of what its scripts keep for themselves. They are asked for a person's eyes too, what a
/// city may build for one, and one that counts how often comes to another number when the game is played again without the
/// looks. All that is the game's own has to be the same.
fn but_for_scripts(text: &str) -> String {
    let lines = text
        .lines()
        .map(|line| match line.strip_prefix("scripts ") {
            Some(marks) => marks.split_once(" rules ").map_or(line, |(_, rules)| rules),
            None => line,
        });
    lines.collect::<Vec<_>>().join("\n")
}

impl Command {
    /// The place the command names, if it names one.
    pub(crate) fn place_mut(&mut self) -> Option<&mut (u16, u16)> {
        match self {
            Self::Move { to, .. }
            | Self::MoveSure { to, .. }
            | Self::GoTo { to, .. }
            | Self::Landfall { to, .. }
            | Self::Expel { to, .. }
            | Self::Paradrop { to, .. }
            | Self::BribeUnit { to, .. } => Some(to),
            _ => None,
        }
    }

    /// The command of a client that shows one map, with its place on that map ([`crate::several_maps::place_on`]).
    pub fn on_map(mut self, map: usize) -> Self {
        if let Some(to) = self.place_mut() {
            *to = crate::several_maps::place_on(map, *to);
        }
        self
    }

    /// As a checkpoint has it, with the map of the place in a game on several.
    fn saved(mut self, several: bool) -> String {
        let map = match self.place_mut() {
            Some(to) if several => crate::several_maps::take_map(to),
            _ => 0,
        };
        // The verb, the unit's slot and number, x and y.
        crate::several_maps::with_map(self.encode(), 4, map)
    }

    pub(super) fn encode(self) -> String {
        match self {
            Self::BeginTalks { other } => format!("talk-v1 {other}"),
            Self::ReplyToTalks { decision, reply } => {
                format!("talk-reply-v1 {decision} {}", reply.token())
            }
            Self::Worker { city, tile } => format!("worker {} {} {}", city.slot, city.id, tile),
            Self::Specialist { city, slot } => {
                format!("specialist {} {} {}", city.slot, city.id, slot)
            }
            Self::Skip { unit } => format!("skip {} {}", unit.slot, unit.id),
            Self::Fortify { unit } => format!("fortify {} {}", unit.slot, unit.id),
            Self::Sentry { unit } => format!("sentry {} {}", unit.slot, unit.id),
            Self::ClearOrders { unit } => format!("clear-orders {} {}", unit.slot, unit.id),
            Self::Disband { unit } => format!("disband {} {}", unit.slot, unit.id),
            Self::JoinCity { unit } => format!("join-city {} {}", unit.slot, unit.id),
            Self::SetHomeCity { unit } => format!("home-city {} {}", unit.slot, unit.id),
            Self::TerrainJob { unit, job } => format!("job {} {} {job}", unit.slot, unit.id),
            Self::Automate { unit } => format!("automate {} {}", unit.slot, unit.id),
            Self::GoTo { unit, to } => format!("goto {} {} {} {}", unit.slot, unit.id, to.0, to.1),
            Self::AskLongMoves => "ask-long-moves".into(),
            Self::OpeningEvents => "opening-events".into(),
            Self::CloseTerrain => "close-terrain".into(),
            Self::Corrections { which } => format!("corrections {which}"),
            Self::CityNames { lists } => format!("city-names {lists:016x}"),
            Self::LiveUnits => "live-units".into(),
            Self::WakeBarbarians => "wake-barbarians".into(),
            Self::AnswerRansom { decision, pay } => {
                format!("ransom {decision} {}", if pay { "pay" } else { "refuse" })
            }
            Self::AnswerScript {
                decision,
                option,
                boxes,
            } => format!("script-answer {decision} {option} {boxes}"),
            Self::PickUnit { unit, chosen } => {
                format!("pick {} {} {}", unit.slot, unit.id, u8::from(chosen))
            }
            Self::PressKey { code, unit } => match unit {
                Some(unit) => format!("key {code} {} {}", unit.slot, unit.id),
                None => format!("key {code}"),
            },
            Self::AnswerEmissary { decision, yes } => {
                format!("emissary {decision} {}", if yes { "yes" } else { "no" })
            }
            Self::Audience { civ } => format!("audience {civ}"),
            Self::AnswerAudience { decision, choice } => {
                format!("audience-choice {decision} {choice}")
            }
            Self::LongMove { unit, go_on } => format!(
                "long-move {} {} {}",
                unit.slot,
                unit.id,
                if go_on { "yes" } else { "no" }
            ),
            Self::Cross { unit, map } => format!("cross {} {} {map}", unit.slot, unit.id),
            Self::CityTransport { unit, city } => {
                format!(
                    "transport {} {} {} {}",
                    unit.slot, unit.id, city.slot, city.id
                )
            }
            Self::ShipPart { decision, kind } => format!("ship-part {decision} {kind}"),
            Self::LaunchShip => "launch-ship".into(),
            Self::BuildTransporter { unit, map, kind } => {
                format!("transporter {} {} {map} {kind}", unit.slot, unit.id)
            }
            Self::Unload { unit } => format!("unload {} {}", unit.slot, unit.id),
            Self::Expel { unit, to } => {
                format!("expel {} {} {} {}", unit.slot, unit.id, to.0, to.1)
            }
            Self::Landfall { unit, to } => {
                format!("landfall {} {} {} {}", unit.slot, unit.id, to.0, to.1)
            }
            Self::Paradrop { unit, to, sure } => {
                let mut text = format!("paradrop {} {} {} {}", unit.slot, unit.id, to.0, to.1);
                if sure {
                    text.push_str(" 1");
                }
                text
            }
            Self::Pillage { unit, choice, sure } => {
                let mut text = format!("pillage {} {} {choice}", unit.slot, unit.id);
                if sure {
                    text.push_str(" 1");
                }
                text
            }
            Self::EstablishRoute { unit, city } => format!(
                "establish-route {} {} {} {}",
                unit.slot, unit.id, city.slot, city.id
            ),
            Self::DiplomatMission {
                unit,
                city,
                mission,
                sure,
            } => format!(
                "diplomat-mission {} {} {} {} {mission}{}",
                unit.slot,
                unit.id,
                city.slot,
                city.id,
                if sure { " sure" } else { "" }
            ),
            Self::InciteRevolt { unit, city, choice } => format!(
                "incite-revolt {} {} {} {} {choice}",
                unit.slot, unit.id, city.slot, city.id
            ),
            Self::BribeUnit { unit, to, sabotage } => format!(
                "bribe-unit {} {} {} {}{}",
                unit.slot,
                unit.id,
                to.0,
                to.1,
                if sabotage { " sabotage" } else { "" }
            ),
            Self::SabotageSpecific {
                unit,
                city,
                target,
                sure,
            } => format!(
                "sabotage-specific {} {} {} {} {target}{}",
                unit.slot,
                unit.id,
                city.slot,
                city.id,
                if sure { " sure" } else { "" }
            ),
            Self::StealSpecific {
                unit,
                city,
                advance,
                sure,
            } => format!(
                "steal-specific {} {} {} {} {advance}{}",
                unit.slot,
                unit.id,
                city.slot,
                city.id,
                if sure { " sure" } else { "" }
            ),
            Self::HelpWonder { unit, city } => format!(
                "help-wonder {} {} {} {}",
                unit.slot, unit.id, city.slot, city.id
            ),
            Self::Airlift { unit, city, risk } => format!(
                "airlift {} {} {} {} {}",
                unit.slot,
                unit.id,
                city.slot,
                city.id,
                u8::from(risk)
            ),
            Self::Wait { unit } => format!("wait {} {}", unit.slot, unit.id),
            Self::Move { unit, to } => format!("move {} {} {} {}", unit.slot, unit.id, to.0, to.1),
            Self::Occupy { unit, city } => {
                format!("occupy {} {} {} {}", unit.slot, unit.id, city.slot, city.id)
            }
            Self::MoveSure { unit, to } => {
                format!("move-sure {} {} {} {}", unit.slot, unit.id, to.0, to.1)
            }
            Self::OccupySure { unit, city } => {
                format!(
                    "occupy-sure {} {} {} {}",
                    unit.slot, unit.id, city.slot, city.id
                )
            }
            Self::Production { city, item } => {
                format!("production {} {} {item}", city.slot, city.id)
            }
            Self::QuotedProduction { city, quote } => format!(
                "production-quoted {} {} {}",
                city.slot,
                city.id,
                quote.encode()
            ),
            Self::CloseProduction { city } => format!("production-close {} {}", city.slot, city.id),
            Self::Buy { city, quote } => {
                format!("buy {} {} {}", city.slot, city.id, quote.encode())
            }
            Self::Sell { city, quote } => {
                format!("sell {} {} {}", city.slot, city.id, quote.encode())
            }
            Self::BeginFound { unit } => format!("found {} {}", unit.slot, unit.id),
            Self::RenameCity { city, name } => {
                format!("rename {} {} {}", city.slot, city.id, name.to_hex())
            }
            Self::NameCity { decision, name } => {
                let hex = name
                    .as_str()
                    .as_bytes()
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>();
                format!("name {decision} {hex}")
            }
            Self::CancelFound { decision } => format!("cancel {decision}"),
            Self::Research { decision, advance } => format!("research {decision} {advance}"),
            Self::Rates { science, tax } => format!("rates {science} {tax}"),
            Self::Goal { advance } => match advance {
                Some(a) => format!("goal {a}"),
                None => "goal none".into(),
            },
            Self::Revolution => "revolution".into(),
            Self::Government {
                decision,
                government,
            } => format!("government {decision} {government}"),
            Self::ReviewRates {
                decision,
                science,
                tax,
            } => format!("rate-review {decision} {science} {tax}"),
            Self::EndTurn => "end".into(),
            Self::Retire => "retire".into(),
            Self::KeepPlaying => "keep-playing".into(),
        }
    }

    pub(super) fn decode(text: &str) -> Option<Self> {
        let fields: Vec<_> = text.split_whitespace().collect();
        match fields.as_slice() {
            ["talk-v1", other] => Some(Self::BeginTalks {
                other: other.parse().ok()?,
            }),
            ["talk-reply-v1", id, reply] => Some(Self::ReplyToTalks {
                decision: id.parse().ok()?,
                reply: TalksReply::from_token(reply)?,
            }),
            ["skip", slot, id] => Some(Self::Skip {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
            }),
            ["fortify", slot, id] => Some(Self::Fortify {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
            }),
            ["sentry", slot, id] => Some(Self::Sentry {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
            }),
            ["clear-orders", slot, id] => Some(Self::ClearOrders {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
            }),
            ["disband", slot, id] => Some(Self::Disband {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
            }),
            ["join-city", slot, id] => Some(Self::JoinCity {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
            }),
            ["home-city", slot, id] => Some(Self::SetHomeCity {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
            }),
            ["automate", slot, id] => Some(Self::Automate {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
            }),
            ["goto", slot, id, x, y] => Some(Self::GoTo {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
                to: (x.parse().ok()?, y.parse().ok()?),
            }),
            ["ask-long-moves"] => Some(Self::AskLongMoves),
            ["opening-events"] => Some(Self::OpeningEvents),
            ["close-terrain"] => Some(Self::CloseTerrain),
            ["corrections", which] => Some(Self::Corrections {
                which: which.parse().ok()?,
            }),
            ["city-names", lists] => Some(Self::CityNames {
                lists: u64::from_str_radix(lists, 16).ok()?,
            }),
            ["live-units"] => Some(Self::LiveUnits),
            ["wake-barbarians"] => Some(Self::WakeBarbarians),
            ["ransom", id, answer @ ("pay" | "refuse")] => Some(Self::AnswerRansom {
                decision: id.parse().ok()?,
                pay: *answer == "pay",
            }),
            ["script-answer", id, option, boxes] => Some(Self::AnswerScript {
                decision: id.parse().ok()?,
                option: option.parse().ok()?,
                boxes: boxes.parse().ok()?,
            }),
            ["pick", slot, id, chosen @ ("0" | "1")] => Some(Self::PickUnit {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
                chosen: *chosen == "1",
            }),
            ["key", code] => Some(Self::PressKey {
                code: code.parse().ok()?,
                unit: None,
            }),
            ["key", code, slot, id] => Some(Self::PressKey {
                code: code.parse().ok()?,
                unit: Some(Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                }),
            }),
            ["emissary", id, answer @ ("yes" | "no")] => Some(Self::AnswerEmissary {
                decision: id.parse().ok()?,
                yes: *answer == "yes",
            }),
            ["audience", civ] => Some(Self::Audience {
                civ: civ.parse().ok()?,
            }),
            ["audience-choice", id, choice] => Some(Self::AnswerAudience {
                decision: id.parse().ok()?,
                choice: choice.parse().ok()?,
            }),
            ["long-move", slot, id, answer @ ("yes" | "no")] => Some(Self::LongMove {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
                go_on: *answer == "yes",
            }),
            ["cross", slot, id, map] => Some(Self::Cross {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
                map: map.parse().ok()?,
            }),
            ["transport", slot, id, city, city_id] => Some(Self::CityTransport {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
                city: Entity {
                    slot: city.parse().ok()?,
                    id: city_id.parse().ok()?,
                },
            }),
            ["ship-part", decision, kind] => Some(Self::ShipPart {
                decision: decision.parse().ok()?,
                kind: kind.parse().ok()?,
            }),
            ["launch-ship"] => Some(Self::LaunchShip),
            ["transporter", slot, id, map, kind] => Some(Self::BuildTransporter {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
                map: map.parse().ok()?,
                kind: kind.parse().ok()?,
            }),
            ["unload", slot, id] => Some(Self::Unload {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
            }),
            ["expel", slot, id, x, y] => Some(Self::Expel {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
                to: (x.parse().ok()?, y.parse().ok()?),
            }),
            ["landfall", slot, id, x, y] => Some(Self::Landfall {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
                to: (x.parse().ok()?, y.parse().ok()?),
            }),
            ["paradrop", slot, id, x, y] => Some(Self::Paradrop {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
                to: (x.parse().ok()?, y.parse().ok()?),
                sure: false,
            }),
            ["paradrop", slot, id, x, y, "1"] => Some(Self::Paradrop {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
                to: (x.parse().ok()?, y.parse().ok()?),
                sure: true,
            }),
            ["pillage", slot, id, choice] => Some(Self::Pillage {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
                choice: choice.parse().ok()?,
                sure: false,
            }),
            ["pillage", slot, id, choice, "1"] => Some(Self::Pillage {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
                choice: choice.parse().ok()?,
                sure: true,
            }),
            ["diplomat-mission", slot, id, city_slot, city_id, mission, rest @ ..] => {
                let sure = match rest {
                    [] => false,
                    ["sure"] => true,
                    _ => return None,
                };
                Some(Self::DiplomatMission {
                    unit: Entity {
                        slot: slot.parse().ok()?,
                        id: id.parse().ok()?,
                    },
                    city: Entity {
                        slot: city_slot.parse().ok()?,
                        id: city_id.parse().ok()?,
                    },
                    mission: mission.parse().ok()?,
                    sure,
                })
            }
            ["sabotage-specific", slot, id, city_slot, city_id, target, rest @ ..] => {
                let sure = match rest {
                    [] => false,
                    ["sure"] => true,
                    _ => return None,
                };
                Some(Self::SabotageSpecific {
                    unit: Entity {
                        slot: slot.parse().ok()?,
                        id: id.parse().ok()?,
                    },
                    city: Entity {
                        slot: city_slot.parse().ok()?,
                        id: city_id.parse().ok()?,
                    },
                    target: target.parse().ok()?,
                    sure,
                })
            }
            ["steal-specific", slot, id, city_slot, city_id, advance, rest @ ..] => {
                let sure = match rest {
                    [] => false,
                    ["sure"] => true,
                    _ => return None,
                };
                Some(Self::StealSpecific {
                    unit: Entity {
                        slot: slot.parse().ok()?,
                        id: id.parse().ok()?,
                    },
                    city: Entity {
                        slot: city_slot.parse().ok()?,
                        id: city_id.parse().ok()?,
                    },
                    advance: advance.parse().ok()?,
                    sure,
                })
            }
            ["bribe-unit", slot, id, x, y, rest @ ..] => Some(Self::BribeUnit {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
                to: (x.parse().ok()?, y.parse().ok()?),
                sabotage: match rest {
                    [] => false,
                    ["sabotage"] => true,
                    _ => return None,
                },
            }),
            ["incite-revolt", slot, id, city_slot, city_id, choice] => Some(Self::InciteRevolt {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
                city: Entity {
                    slot: city_slot.parse().ok()?,
                    id: city_id.parse().ok()?,
                },
                choice: choice.parse().ok()?,
            }),
            ["establish-route", slot, id, city_slot, city_id] => Some(Self::EstablishRoute {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
                city: Entity {
                    slot: city_slot.parse().ok()?,
                    id: city_id.parse().ok()?,
                },
            }),
            ["help-wonder", slot, id, city_slot, city_id] => Some(Self::HelpWonder {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
                city: Entity {
                    slot: city_slot.parse().ok()?,
                    id: city_id.parse().ok()?,
                },
            }),
            ["airlift", slot, id, city_slot, city_id, risk] => Some(Self::Airlift {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
                city: Entity {
                    slot: city_slot.parse().ok()?,
                    id: city_id.parse().ok()?,
                },
                risk: match *risk {
                    "0" => false,
                    "1" => true,
                    _ => return None,
                },
            }),
            ["job", slot, id, job] => Some(Self::TerrainJob {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
                job: job.parse().ok()?,
            }),
            ["wait", slot, id] => Some(Self::Wait {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
            }),
            ["move", slot, id, x, y] => Some(Self::Move {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
                to: (x.parse().ok()?, y.parse().ok()?),
            }),
            ["move-sure", slot, id, x, y] => Some(Self::MoveSure {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
                to: (x.parse().ok()?, y.parse().ok()?),
            }),
            ["occupy-sure", slot, id, city, city_id] => Some(Self::OccupySure {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
                city: Entity {
                    slot: city.parse().ok()?,
                    id: city_id.parse().ok()?,
                },
            }),
            ["occupy", slot, id, city, city_id] => Some(Self::Occupy {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
                city: Entity {
                    slot: city.parse().ok()?,
                    id: city_id.parse().ok()?,
                },
            }),
            ["worker", city, id, tile] => Some(Self::Worker {
                city: Entity {
                    slot: city.parse().ok()?,
                    id: id.parse().ok()?,
                },
                tile: tile.parse().ok()?,
            }),
            ["specialist", city, id, slot] => Some(Self::Specialist {
                city: Entity {
                    slot: city.parse().ok()?,
                    id: id.parse().ok()?,
                },
                slot: slot.parse().ok()?,
            }),
            ["production", slot, id, item] => Some(Self::Production {
                city: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
                item: item.parse().ok()?,
            }),
            ["production-quoted", slot, id, terms @ ..] => Some(Self::QuotedProduction {
                city: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
                quote: crate::city_production::ProductionChangeQuote::decode(terms)?,
            }),
            ["production-close", slot, id] => Some(Self::CloseProduction {
                city: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
            }),
            ["buy", slot, id, terms @ ..] => Some(Self::Buy {
                city: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
                quote: crate::city_production::HurryQuote::decode(terms)?,
            }),
            ["sell", slot, id, terms @ ..] => Some(Self::Sell {
                city: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
                quote: crate::city_production::SaleQuote::decode(terms)?,
            }),
            ["found", slot, id] => Some(Self::BeginFound {
                unit: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
            }),
            ["rename", slot, id, name] => Some(Self::RenameCity {
                city: Entity {
                    slot: slot.parse().ok()?,
                    id: id.parse().ok()?,
                },
                name: CityName::from_hex(name)?,
            }),
            ["name", decision, name] => Some(Self::NameCity {
                decision: decision.parse().ok()?,
                name: CityName::from_hex(name)?,
            }),
            ["cancel", decision] => Some(Self::CancelFound {
                decision: decision.parse().ok()?,
            }),
            ["research", decision, advance] => Some(Self::Research {
                decision: decision.parse().ok()?,
                advance: advance.parse().ok()?,
            }),
            ["rates", science, tax] => Some(Self::Rates {
                science: science.parse().ok()?,
                tax: tax.parse().ok()?,
            }),
            ["goal", "none"] => Some(Self::Goal { advance: None }),
            ["goal", a] => Some(Self::Goal {
                advance: Some(a.parse().ok()?),
            }),
            ["revolution"] => Some(Self::Revolution),
            ["government", decision, government] => Some(Self::Government {
                decision: decision.parse().ok()?,
                government: government.parse().ok()?,
            }),
            ["rate-review", decision, science, tax] => Some(Self::ReviewRates {
                decision: decision.parse().ok()?,
                science: science.parse().ok()?,
                tax: tax.parse().ok()?,
            }),
            ["end"] => Some(Self::EndTurn),
            ["retire"] => Some(Self::Retire),
            ["keep-playing"] => Some(Self::KeepPlaying),
            _ => None,
        }
    }
}

#[cfg(test)]
mod pillage_text_tests {
    use super::*;

    #[test]
    fn pillage_commands_round_trip_through_the_checkpoint_text() {
        let unit = Entity { slot: 7, id: 42 };
        for (choice, sure) in [(0, false), (0x10, false), (0x0C, true), (0x82, true)] {
            let command = Command::Pillage { unit, choice, sure };
            let text = command.encode();
            assert_eq!(Command::decode(&text), Some(command), "{text}");
        }
        assert_eq!(
            Command::Pillage {
                unit,
                choice: 0x42,
                sure: true
            }
            .encode(),
            "pillage 7 42 66 1"
        );
    }

    /// Midgard, on the first map or on all.
    fn begin(
        save: &[u8],
        rules: tot_kit::Rules,
        human: u8,
        all_maps: bool,
    ) -> Result<crate::human::HumanSession, String> {
        let input = crate::human::ScenarioInput {
            path: "Midgard",
            snapshot: save,
            rules,
            events: None,
        };
        let policy = crate::campaign::AiPolicy::BuiltIn1;
        let recipe = crate::human::ScenarioKnowledgeRecipe::EngineSightV1;
        crate::human::HumanSession::scenario_with_knowledge(
            input, human, policy, 3, None, recipe, None, all_maps,
        )
    }

    /// The setup line says that a game is on all maps; then each of the seven civs can be taken, and either format of
    /// a checkpoint is loaded again. On the first map there are three.
    #[test]
    fn several_maps_seat_every_civ() {
        use crate::human::{HumanSession, ScenarioInput, ScenarioOrigin};
        let Some(home) = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from) else {
            eprintln!("skipping: no installation");
            return;
        };
        let read = |rel: &str| std::fs::read(home.join(rel)).ok();
        let load = |path: &str| {
            Some((
                read(path)?,
                read(&format!("{}/Rules.txt", path.rsplit_once('/')?.0))?,
            ))
        };
        let Some((save, rules)) = load("Midgard/Midgard.SCN") else {
            eprintln!("skipping: Midgard not installed");
            return;
        };
        let rules = || tot_kit::parse_rules(&String::from_utf8_lossy(&rules));
        let seats = |maps: bool| {
            (1..8)
                .filter(|&c| begin(&save, rules(), c, maps).is_ok())
                .collect::<Vec<u8>>()
        };
        assert_eq!(
            (seats(false), seats(true)),
            (vec![1, 2, 6], (1..8).collect())
        );
        let resources = "totengine-scenario-dependencies 1\n";
        for human in 1..8 {
            let input = ScenarioInput {
                path: "Midgard",
                snapshot: &save,
                rules: rules(),
                events: None,
            };
            let policy = crate::campaign::AiPolicy::BuiltIn1;
            let three =
                HumanSession::scenario_on_all_maps(input, human, policy, 3, resources).unwrap();
            for s in [three, begin(&save, rules(), human, true).unwrap()] {
                // The person sees where the civ lives.
                let seen = s.view().observation;
                let own = seen.units.iter().find(|u| u.owner == human).unwrap();
                let map = crate::several_maps::map_of(own.y);
                assert_eq!(map, [0, 0, 0, 2, 2, 1, 0, 3][usize::from(human)]);
                assert!(seen.on_map(map).seen.iter().any(Option::is_some));
                let text = s.checkpoint(resources);
                let setup = text.lines().find(|l| l.starts_with("setup ")).unwrap();
                assert!(setup.ends_with(" 3 all-maps"), "{setup}");
                assert!(s.game.log().lines().nth(1).unwrap().ends_with(" all-maps"));
                let back =
                    HumanSession::restore_with(rules(), resources, &text, Some((&save, None)));
                assert_eq!(back.unwrap().checkpoint(resources), text);
                // Without the word it is another game, or none.
                let other = text.replace(" all-maps", "");
                assert!(HumanSession::restore_with(
                    rules(),
                    resources,
                    &other,
                    Some((&save, None))
                )
                .is_err());
            }
        }
        let plain = begin(&save, rules(), 1, false).unwrap().checkpoint("x");
        assert!(!plain.contains("all-maps"));
        assert_eq!(ScenarioOrigin::parse("scenario 61 1 2 3 all-map"), None);
        assert_eq!(ScenarioOrigin::parse("scenario 61 1 2 3 all-maps 4"), None);
        // Where nobody lives elsewhere there is nothing to ask for.
        if let Some((save, rules)) = load("Scenario/FallRome/ROMFALL.scn") {
            let rules = tot_kit::parse_rules(&String::from_utf8_lossy(&rules));
            assert!(begin(&save, rules, 1, true).is_err_and(|why| why.contains("another map")));
        }
    }

    /// Midgard with its people, played by one of them on all maps: the log and the checkpoint name the map of a place by
    /// a word of its own, and read it again; a game on the first map alone has no such word and refuses it.
    #[test]
    fn several_maps_have_a_word_in_log_and_checkpoint() {
        use crate::human::{Command, Entity, HumanSession};
        use crate::several_maps::{row_on, NO_SUCH_MAP};
        let Some(home) = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from) else {
            eprintln!("skipping: no installation");
            return;
        };
        let read = |rel: &str| std::fs::read(home.join(rel)).ok();
        let (Some(save), Some(rules)) = (read("Midgard/Midgard.SCN"), read("Midgard/Rules.txt"))
        else {
            eprintln!("skipping: Midgard not installed");
            return;
        };
        let rules = || tot_kit::parse_rules(&String::from_utf8_lossy(&rules));
        let start = |maps: bool| begin(&save, rules(), 1, maps).unwrap();
        let mut all = start(true);
        // One of the person's units stands on another map (put there: nobody can cross yet).
        let slot = all
            .game
            .world
            .units
            .iter()
            .position(|u| u.id != 0 && u.owner == 1)
            .unwrap();
        let order = crate::player::Order::Move {
            unit: slot,
            to: (12, row_on(2, 30)),
        };
        let line = |game: &crate::player::Game| game.log().lines().last().unwrap().to_string();
        all.game.submit(1, order);
        assert!(
            line(&all.game).contains(&format!("move {slot} 12 30 @2 = ")),
            "{}",
            line(&all.game)
        );
        let log = all.game.log().to_string();
        let again = |log: &str, maps: bool| {
            let game = start(maps).game;
            let skip = game.log().lines().count();
            crate::player::Game::replay_records(*game, log.lines().enumerate().skip(skip), |_| {})
        };
        assert_eq!(again(&log, true).unwrap().log(), log);
        // The same without the bit: refused with a sentence.
        assert!(again(&log, false).err().unwrap().contains(NO_SUCH_MAP));

        let all = start(true);
        let unit = Entity {
            slot,
            id: all.game.world.units[slot].id,
        };
        let far = Command::GoTo {
            unit,
            to: (12, row_on(2, 30)),
        };
        let text = all.checkpoint("x");
        let read = |text: &str| HumanSession::restore_with(rules(), "x", text, Some((&save, None)));
        assert_eq!(read(&text).unwrap().checkpoint("x"), text);
        // A Go To to another map: whatever the game says to it, the saved command says the map.
        let saved = far.saved(true);
        assert_eq!(saved, format!("goto {slot} {} 12 30 @2", unit.id));
        assert_eq!(
            far.saved(false),
            format!("goto {slot} {} 12 {}", unit.id, row_on(2, 30))
        );
        let revision = start(false).view().revision;
        let with =
            |text: &str| text.replace("\nend\n", &format!("\ninput 1 {revision} 9 {saved}\nend\n"));
        let plain = start(false).checkpoint("x");
        assert!(read(&with(&plain)).err().unwrap().contains(NO_SUCH_MAP));
        assert!(!read(&with(&text))
            .err()
            .is_some_and(|why| why.contains(NO_SUCH_MAP)));
    }

    /// A person's unit goes to another map and back by command: it costs nothing, the log and the checkpoint have it,
    /// both are read again, and a game on the first map alone refuses them.
    #[test]
    fn several_maps_are_crossed_by_a_person() {
        use crate::human::{Command, Entity, HumanSession, Request};
        use crate::several_maps::{map_of, NO_SUCH_MAP};
        let Some(home) = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from) else {
            eprintln!("skipping: no installation");
            return;
        };
        let read = |rel: &str| std::fs::read(home.join(rel)).ok();
        let (Some(save), Some(rules)) = (read("Midgard/Midgard.SCN"), read("Midgard/Rules.txt"))
        else {
            eprintln!("skipping: Midgard not installed");
            return;
        };
        // The settlers of the first map's civs begin on three of the file's own transporters: at the scenario's start
        // nobody stands near one.
        let save = {
            let (sav, mut save) = (tot_kit::parse_sav(&save).unwrap(), save);
            let row = sav.map_header.stored_w();
            let tiles =
                tot_kit::OFF_TRANSPORTERS + 172 + 14 * 12 + 16 + 7 * sav.map_header.surface();
            for (civ, (x, y)) in [(1, (73u16, 25u16)), (2, (107, 19)), (6, (45, 15))] {
                let settler = |u: &tot_kit::sav::UnitRecord| {
                    u.id() != 0 && u.owner() & 15 == civ && u.map_id() == 0
                };
                let slot = sav.units.iter().position(settler).unwrap();
                let at = sav.unit_region.0 + 40 * slot;
                save[at..at + 2].copy_from_slice(&x.to_le_bytes());
                save[at + 2..at + 4].copy_from_slice(&y.to_le_bytes());
                let tile = tiles + 6 * (usize::from(y) * row + usize::from(x) / 2);
                assert_eq!(save[tile + 1] & 0x82, 0x82);
                save[tile + 1] |= 1;
                save[tile + 5] = save[tile + 5] & 0x0F | civ << 4;
            }
            save
        };
        let rules = || tot_kit::parse_rules(&String::from_utf8_lossy(&rules));
        let start = |human: u8, maps: bool| begin(&save, rules(), human, maps).unwrap();
        fn send(s: &mut HumanSession, command: Command) -> Result<(), &'static str> {
            let (view, id) = (s.view(), s.next_request_id().unwrap());
            let (civ, revision) = (view.observation.civ, view.revision);
            let request = Request {
                civ,
                revision,
                id,
                command,
            };
            s.submit(request).map(|_| ())
        }
        let restored =
            |text: &str| HumanSession::restore_with(rules(), "x", text, Some((&save, None)));
        let (mut crossed, mut building) = (0, 0);
        for human in [1, 2, 6, 3, 5] {
            let mut s = start(human, true);
            while s.phase() == crate::human::Phase::Opponents && s.advance(16) > 0 {}
            // The session takes nothing before the first question is answered.
            if let Some(crate::human::Decision::Research { id, available, .. }) = s.view().decision
            {
                let advance = available[0];
                send(
                    &mut s,
                    Command::Research {
                        decision: id,
                        advance,
                    },
                )
                .unwrap();
            }
            for unit in s.view().units {
                let Ok(ways) = s.ways_across(unit) else {
                    continue;
                };
                let Some(&(map, _)) = ways.iter().find(|w| w.1) else {
                    continue;
                };
                let u = |s: &HumanSession| {
                    let u = &s.game.world.units[unit.slot];
                    (u.x, u.y, u.moves_left)
                };
                let before = u(&s);
                if send(&mut s, Command::Cross { unit, map }).is_err() {
                    assert_eq!(u(&s), before);
                    continue;
                }
                let after = u(&s);
                assert_eq!(
                    (after.0, map_of(after.1), after.2),
                    (before.0, map, before.2)
                );
                assert!(s
                    .game
                    .log()
                    .ends_with(&format!("cross {} {map} = crossed\n", unit.slot)));
                // What stands around it there is seen.
                let i = s.game.world.map.stored_index(after.0, after.1).unwrap();
                assert!(s.view().observation.seen[i].is_some());
                crossed += 1;
                let back = map_of(before.1);
                if s.ways_across(unit).is_ok_and(|w| w.contains(&(back, true)))
                    && send(&mut s, Command::Cross { unit, map: back }).is_ok()
                {
                    assert_eq!(u(&s), before);
                }
            }
            // Whoever may builds a transporter; the log and the checkpoint have that too.
            for unit in s.view().units {
                let maps = s.transporters_to_build(unit).unwrap_or_default();
                let Some(to) = maps.iter().find(|to| to.open) else {
                    continue;
                };
                let (map, kind) = (to.map, to.kinds[0]);
                send(&mut s, Command::BuildTransporter { unit, map, kind }).unwrap();
                let order = format!("transporter {} {map} {kind} = job-started\n", unit.slot);
                assert!(s.game.log().ends_with(&order), "{order}");
                building += 1;
            }
            let nobody = Entity { slot: 0, id: 1 };
            assert!(s.ways_across(nobody).is_err());
            let text = s.checkpoint("x");
            assert_eq!(restored(&text).unwrap().checkpoint("x"), text);
            let log = s.game.log().to_string();
            // (Of the others the log differs before, by what civs of other maps do.)
            if human != 1 {
                continue;
            }
            let old = start(human, false).game;
            let skip = old.log().lines().count();
            let why = crate::player::Game::replay_records(
                *old,
                log.lines().enumerate().skip(skip),
                |_| {},
            );
            assert!(why.err().unwrap().contains(NO_SUCH_MAP));
            let words = text.lines().find(|l| l.contains(" cross ")).unwrap();
            let revision = start(human, false).view().revision;
            let words = words.splitn(5, ' ').last().unwrap();
            let plain = start(human, false).checkpoint("x");
            let line = format!("\ninput {human} {revision} 9 {words}\nend\n");
            let why = restored(&plain.replace("\nend\n", &line));
            assert_eq!(why.err().unwrap(), NO_SUCH_MAP);
        }
        assert!(building > 0);
        assert!(crossed > 2, "{crossed}");
        eprintln!("{crossed} crossed");
    }

    /// A person's unit goes by the Transporters of two cities; the log and the checkpoint have it.
    #[test]
    fn a_unit_goes_by_the_transporter_of_its_city() {
        use crate::city_transporter::TRANSPORTER;
        use crate::human::{Command, Decision, Entity, Phase, Request};
        use crate::several_maps::map_of;
        let Some(home) = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from) else {
            eprintln!("skipping: no installation");
            return;
        };
        let read = |rel: &str| std::fs::read(home.join(rel)).ok();
        let (Some(save), Some(rules)) = (read("Midgard/Midgard.SCN"), read("Midgard/Rules.txt"))
        else {
            eprintln!("skipping: Midgard not installed");
            return;
        };
        let rules = || tot_kit::parse_rules(&String::from_utf8_lossy(&rules));
        // The person's city on the first map and one below have the building, and the lower one is the person's.
        let save = {
            let (sav, mut save) = (tot_kit::parse_sav(&save).unwrap(), save);
            let find = |map: u16, owner: Option<u8>| {
                (sav.cities.iter()).position(|c| {
                    c.map_id() == map && owner.is_none_or(|o| (c.owner() & 15) as u8 == o)
                })
            };
            let (a, b) = (find(0, Some(1)).unwrap(), find(2, None).unwrap());
            for city in [a, b] {
                let at = sav.unit_region.1 + sav.cities[city].raw.len() * city;
                save[at + 0x36 + TRANSPORTER / 8] |= 1 << (TRANSPORTER % 8);
                save[at + 0x0A] = 1;
            }
            save
        };
        let mut s = begin(&save, rules(), 1, true).unwrap();
        while s.phase() == Phase::Opponents && s.advance(16) > 0 {}
        let mut send = |command: Command| {
            let (view, id) = (s.view(), s.next_request_id().unwrap());
            let request = Request {
                civ: view.observation.civ,
                revision: view.revision,
                id,
                command,
            };
            let done = s.submit(request).map(|_| ());
            (done, s.view())
        };
        let mut view = send(Command::AskLongMoves).1;
        if let Some(Decision::Research { id, available, .. }) = view.decision {
            let advance = available[0];
            let (done, now) = send(Command::Research {
                decision: id,
                advance,
            });
            done.unwrap();
            view = now;
        }
        let mut gone: Vec<(Entity, Entity)> = Vec::new();
        for unit in view.units {
            let Ok(cities) = s.transporter_cities(unit) else {
                continue;
            };
            let command = Command::CityTransport {
                unit,
                city: cities[0],
            };
            let request = Request {
                civ: 1,
                revision: s.view().revision,
                id: s.next_request_id().unwrap(),
                command,
            };
            s.submit(request).unwrap();
            gone.push((unit, cities[0]));
        }
        assert_eq!(gone.len(), 1, "one a turn");
        let (unit, city) = gone[0];
        assert_eq!(map_of(s.game.world.units[unit.slot].y), 2);
        let order = format!("transport {} {} = crossed\n", unit.slot, city.slot);
        assert!(s.game.log().ends_with(&order));
        let text = s.checkpoint("x");
        let again = HumanSession::restore_with(rules(), "x", &text, Some((&save, None)));
        assert_eq!(again.unwrap().checkpoint("x"), text);
    }
}
