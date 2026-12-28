//! Deterministic generated-world campaigns and replay checkpoints (#91).
//!
//! A checkpoint is a versioned setup plus the complete order transcript,
//! Rules identity and final fingerprint. Restore rebuilds the world and AI
//! players, autoplays the recorded prefix, and requires byte-identical logs.
//! This restores private AI RNG/state as well as world RNG/state, at O(turns)
//! cost. It is not a native `.SAV` or an instant state snapshot.
use crate::ai::second::BuiltIn2;
use crate::ai::worlds::Worlds;
use crate::ai::{AiV1, BuiltInAi};
use crate::character::layer::{army, skills, Layer};
use crate::native_ai::OriginalUnits;
use crate::newgame::NewGameConfig;
use crate::player::{Game, Player};
use tot_kit::Rules;

/// Upper bound on rounds a campaign may run in total.
pub const MAX_ROUNDS: u32 = 30_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The requested rounds were played.
    TurnLimit,
    /// The original's date limit ended the game ([`crate::victory`]).
    DateLimit,
    OneCivilizationRemaining(u8),
    NoCivilizationsRemaining,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AiPolicy {
    AiV1,
    BuiltIn1,
    /// `builtin-1` with the original's unit AI for its land units ([`crate::native_ai`]).
    /// Experimental; never a default.
    OriginalUnits1,
    /// The same AI with settings of ours for a civ ([`crate::character`]), for watched scenarios only: no
    /// other game takes it, and [`AiPolicy::parse`], which reads saves, does not know it.
    Character1,
    /// Our own AI as it is being bettered ([`crate::ai::second`]). Experimental, for watched scenarios only, as
    /// `character-1` is: no save names it.
    BuiltIn2,
}

impl AiPolicy {
    pub fn id(self) -> &'static str {
        match self {
            Self::AiV1 => "ai-v1",
            Self::BuiltIn1 => BuiltInAi::POLICY,
            Self::OriginalUnits1 => OriginalUnits::POLICY,
            Self::Character1 => crate::character::POLICY,
            Self::BuiltIn2 => crate::ai::second::POLICY,
        }
    }
    pub fn parse(id: &str) -> Result<Self, String> {
        match id {
            "ai-v1" => Ok(Self::AiV1),
            "builtin-1" => Ok(Self::BuiltIn1),
            "original-units-1" => Ok(Self::OriginalUnits1),
            _ => Err(format!("unsupported campaign AI policy {id}")),
        }
    }

    /// Whether the original's ported AI runs the civ, with settings of ours or without.
    pub fn runs_the_originals(self) -> bool {
        matches!(self, Self::OriginalUnits1 | Self::Character1)
    }

    /// The policy's player for `civ`, as built at a game's start.
    pub(crate) fn player(
        self,
        rules: &Rules,
        seed: u64,
        civ: u8,
    ) -> Result<Box<dyn Player>, String> {
        Ok(match self {
            Self::AiV1 => Box::new(AiV1::new(rules, seed, civ)),
            Self::BuiltIn1 => Box::new(BuiltInAi::new(rules, seed, civ)?),
            Self::OriginalUnits1 => Box::new(OriginalUnits::new(rules, seed, civ)?),
            Self::Character1 | Self::BuiltIn2 => return Err(WATCHED_ONLY.into()),
        })
    }

    /// The player for a seat of a session's game, a scenario's too: that may count movement in its own road steps
    /// ([`crate::WorldState::counts_as_original`]), where a generated game under such Rules is refused.
    pub(crate) fn player_in(
        self,
        game: &Game,
        seed: u64,
        civ: u8,
    ) -> Result<Box<dyn Player>, String> {
        if matches!(self, Self::Character1 | Self::BuiltIn2) && game.world.human_mask != 0 {
            return Err(WATCHED_ONLY.into());
        }
        let maps = game.world.map.maps();
        if maps > 1
            && crate::ai::worlds::joined(&game.rules, maps)
            && matches!(self, Self::BuiltIn1 | Self::BuiltIn2)
        {
            let player = |rules: &Rules| -> Result<Box<dyn Player>, String> {
                Ok(match self {
                    Self::BuiltIn2 => Box::new(BuiltIn2::new(rules, seed, civ)?),
                    _ => Box::new(BuiltInAi::new(rules, seed, civ)?),
                })
            };
            return Ok(Box::new(Worlds::new(&game.rules, civ, maps, player)?));
        }
        if self == Self::BuiltIn2 {
            return Ok(Box::new(BuiltIn2::new(&game.rules, seed, civ)?));
        }
        if self.runs_the_originals() && game.world.counts_as_original(&game.rules) {
            let mut ported = Box::new(OriginalUnits::counting(&game.rules, seed, civ)?);
            ported.corrected(&game.rules, game.world.corrections);
            let plan = game.world.cast.of(civ.into()).plan;
            return Ok(match plan.filter(|_| self == Self::Character1) {
                Some(plan) => {
                    let skills = skills(&plan, &game.rules, seed, civ);
                    let army = army(&plan, &game.rules, seed, civ)?;
                    Box::new(Layer::new(skills, army.unwrap_or(ported)))
                }
                None => ported,
            });
        }
        self.player(&game.rules, seed, civ)
    }
}

const WATCHED_ONLY: &str = "this policy plays only where a scenario is watched";

pub struct Campaign {
    pub game: Game,
    config: NewGameConfig,
    rounds: u32,
    policy: AiPolicy,
}

fn fingerprint(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
    })
}

impl Campaign {
    pub fn new(config: NewGameConfig, rules: Rules) -> Result<Self, String> {
        Self::with_policy(config, rules, AiPolicy::AiV1)
    }

    pub fn with_policy(
        config: NewGameConfig,
        rules: Rules,
        policy: AiPolicy,
    ) -> Result<Self, String> {
        let mut game = Game::generated(config, rules)?;
        if policy == AiPolicy::OriginalUnits1 {
            // As the original reads it ([`crate::air::UNIT_TABLE`]).
            game.rules.end_unit_table();
        }
        for civ in config.slots(&game.rules)? {
            let seed = u64::from(config.gameplay_seed);
            game.players[civ as usize] = Some(policy.player(&game.rules, seed, civ)?);
        }
        Ok(Self {
            game,
            config,
            rounds: 0,
            policy,
        })
    }

    pub fn policy(&self) -> AiPolicy {
        self.policy
    }

    pub fn rounds(&self) -> u32 {
        self.rounds
    }
    pub fn config(&self) -> NewGameConfig {
        self.config
    }

    /// The civilization counts describe observed state, not the original victory rules.
    pub fn outcome(&self) -> Outcome {
        match self.game.world.living_civs().as_slice() {
            [] => Outcome::NoCivilizationsRemaining,
            [civ] => Outcome::OneCivilizationRemaining(*civ),
            _ if self.game.world.game_over.is_some() => Outcome::DateLimit,
            _ => Outcome::TurnLimit,
        }
    }

    pub fn advance(&mut self, additional_rounds: u32) -> Result<Outcome, String> {
        if additional_rounds > MAX_ROUNDS - self.rounds {
            return Err(format!("campaign supports at most {MAX_ROUNDS} rounds"));
        }
        for _ in 0..additional_rounds {
            // A finished game plays no more rounds: do not count them.
            if self.game.world.game_over.is_some() || self.game.world.living_civs().len() < 2 {
                break;
            }
            self.game.play_turn();
            self.adopt_new_civs()?;
            self.rounds += 1;
        }
        Ok(self.outcome())
    }

    /// A civil war (`WorldState::run_civil_war`) makes a civ that has no player: it takes the
    /// campaign's policy, seeded as the others are.
    fn adopt_new_civs(&mut self) -> Result<(), String> {
        for civ in self.game.world.living_civs() {
            if self.game.players[usize::from(civ)].is_some() {
                continue;
            }
            let seed = u64::from(self.config.gameplay_seed);
            let player = self.policy.player(&self.game.rules, seed, civ)?;
            self.game.players[usize::from(civ)] = Some(player);
        }
        Ok(())
    }

    pub fn checkpoint(&self) -> String {
        let log = self.game.log();
        let (version, policy_line) = match self.policy {
            AiPolicy::AiV1 => (1, String::new()),
            _ => (2, format!("policy {}\n", self.policy.id())),
        };
        format!(
            "totengine-campaign {version}\nengine {}\n{policy_line}setup {}\nrounds {}\nfingerprint {:016x}\nlog {} {:016x}\n{}",
            env!("CARGO_PKG_VERSION"),
            self.config.descriptor(),
            self.rounds,
            self.game.world.checksum(),
            log.len(),
            fingerprint(log.as_bytes()),
            log
        )
    }

    pub fn restore(rules: Rules, checkpoint: &str) -> Result<Self, String> {
        let extra = usize::from(checkpoint.starts_with("totengine-campaign 2\n"));
        let fields: Vec<_> = checkpoint.splitn(7 + extra, '\n').collect();
        if fields.len() != 7 + extra
            || fields[0] != format!("totengine-campaign {}", 1 + extra)
            || fields[1] != format!("engine {}", env!("CARGO_PKG_VERSION"))
        {
            return Err("unsupported or truncated campaign checkpoint".into());
        }
        let policy = if extra == 0 {
            AiPolicy::AiV1
        } else {
            AiPolicy::parse(
                fields[2]
                    .strip_prefix("policy ")
                    .ok_or("missing AI policy")?,
            )?
        };
        if extra != usize::from(policy != AiPolicy::AiV1) {
            return Err("campaign policy and format version differ".into());
        }
        let config = NewGameConfig::from_descriptor(
            fields[2 + extra]
                .strip_prefix("setup ")
                .ok_or("missing setup")?,
        )?;
        let rounds: u32 = fields[3 + extra]
            .strip_prefix("rounds ")
            .and_then(|s| s.parse().ok())
            .ok_or("bad round count")?;
        if rounds > MAX_ROUNDS {
            return Err("checkpoint round limit exceeded".into());
        }
        let want = fields[4 + extra]
            .strip_prefix("fingerprint ")
            .ok_or("missing fingerprint")?;
        let (length, checksum) = fields[5 + extra]
            .strip_prefix("log ")
            .and_then(|s| s.split_once(' '))
            .ok_or("bad log identity")?;
        if length.parse::<usize>().ok() != Some(fields[6 + extra].len())
            || checksum != format!("{:016x}", fingerprint(fields[6 + extra].as_bytes()))
        {
            return Err("checkpoint transcript length or fingerprint differs".into());
        }
        let mut campaign = Self::with_policy(config, rules, policy)?;
        // Verify Rules/setup before potentially expensive prefix playback.
        if !fields[6 + extra].starts_with(campaign.game.log()) {
            return Err("checkpoint Rules, setup or initial state differ".into());
        }
        campaign.advance(rounds)?;
        if campaign.rounds != rounds
            || campaign.game.log() != fields[6 + extra]
            || want != format!("{:016x}", campaign.game.world.checksum())
        {
            return Err("checkpoint differs from deterministic campaign playback".into());
        }
        if campaign.checkpoint() != checkpoint {
            return Err("noncanonical campaign checkpoint".into());
        }
        Ok(campaign)
    }
}
