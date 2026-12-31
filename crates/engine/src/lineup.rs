//! Who plays whom: one computer player for each seat of a scenario, in a game a person plays
//! ([`crate::human::HumanSession::scenario_begun`]), in one nobody plays
//! ([`crate::human::HumanSession::watch_scenario`]), and in those the arena plays by the dozen.

use crate::campaign::AiPolicy;

/// The policy of each seat, civs 1 to 7.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineUp([AiPolicy; 7]);

impl From<AiPolicy> for LineUp {
    /// The same for all.
    fn from(policy: AiPolicy) -> Self {
        Self([policy; 7])
    }
}

impl LineUp {
    pub fn of(&self, civ: u8) -> AiPolicy {
        self.0[usize::from(civ.clamp(1, 7)) - 1]
    }

    /// The same line-up with another policy in `civ`'s seat.
    pub fn with(mut self, civ: u8, policy: AiPolicy) -> Self {
        if let Some(seat) = usize::from(civ).checked_sub(1) {
            if let Some(seat) = self.0.get_mut(seat) {
                *seat = policy;
            }
        }
        self
    }

    /// The one policy of all seats, if they have one.
    pub fn alike(&self) -> Option<AiPolicy> {
        self.0.iter().all(|p| *p == self.0[0]).then_some(self.0[0])
    }

    /// The policy of most seats; of equals the first seat's.
    fn rule<'a>(seats: impl Iterator<Item = &'a AiPolicy> + Clone) -> AiPolicy {
        let count = |p: &AiPolicy| seats.clone().filter(|q| *q == p).count();
        let most = |a: AiPolicy, b: &AiPolicy| if count(b) > count(&a) { *b } else { a };
        let first = seats.clone().next().copied().unwrap_or(AiPolicy::BuiltIn1);
        seats.clone().fold(first, most)
    }

    /// The same against a person in `human`'s seat. Nobody else plays that one, so it counts as the rule of the others:
    /// what is written of the line-up says nothing of it, and one where only it was different is alike.
    pub fn against(self, human: u8) -> Self {
        let others = (1..8u8).filter(|&c| c != human);
        let others: Vec<AiPolicy> = others.map(|c| self.of(c)).collect();
        self.with(human, Self::rule(others.iter()))
    }

    /// The one policy that stands for all where a game asks for one: the original's AI if it plays any seat, for then its
    /// rules between civs hold ([`crate::native_ai::mixed`]); else that of most.
    pub fn summary(&self) -> AiPolicy {
        match self.has_the_originals() {
            true => AiPolicy::OriginalUnits1,
            false => Self::rule(self.0.iter()),
        }
    }

    /// The seats with a character ([`crate::character`]), a bit each.
    pub fn characters(&self) -> u8 {
        (1..8)
            .filter(|&civ| self.of(civ) == AiPolicy::Character1)
            .fold(0, |bits, civ| bits | 1 << civ)
    }

    /// The seats the original's ported AI does not run, a bit each.
    pub(crate) fn others(&self) -> u8 {
        (1..8)
            .filter(|&civ| !self.of(civ).runs_the_originals())
            .fold(0, |bits, civ| bits | 1 << civ)
    }

    /// Whether the original's ported AI runs any seat.
    pub fn has_the_originals(&self) -> bool {
        self.0.iter().any(|p| p.runs_the_originals())
    }

    /// A policy of a scenario's seat: those of every game, `character-1` and `builtin-2`.
    fn policy(id: &str) -> Result<AiPolicy, String> {
        match id {
            crate::character::POLICY => Ok(AiPolicy::Character1),
            crate::ai::second::POLICY => Ok(AiPolicy::BuiltIn2),
            _ => AiPolicy::parse(id),
        }
    }

    /// Reads what [`LineUp`] prints: a policy for all, then exceptions by civ number, as in
    /// `original-units-1,3=builtin-1`.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut parts = text.split(',');
        let mut all = Self::from(Self::policy(parts.next().unwrap_or_default())?);
        for part in parts {
            let seat = part.split_once('=').and_then(|(civ, id)| {
                let civ = civ.parse().ok().filter(|c| (1..8).contains(c))?;
                Some((civ, id))
            });
            let (civ, id) = seat.ok_or_else(|| format!("{part}: a civ, 1 to 7, = and a policy"))?;
            all = all.with(civ, Self::policy(id)?);
        }
        Ok(all)
    }
}

impl std::fmt::Display for LineUp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let rule = Self::rule(self.0.iter());
        f.write_str(rule.id())?;
        for civ in (1..8).filter(|&civ| self.of(civ) != rule) {
            write!(f, ",{civ}={}", self.of(civ).id())?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use AiPolicy::{BuiltIn1, OriginalUnits1};

    #[test]
    fn a_persons_seat_is_nobodys() {
        let all = LineUp::from(OriginalUnits1);
        // Whatever stood in it, the others are alike, and are written so.
        let same = all.with(3, BuiltIn1).against(3);
        assert_eq!(
            (same.alike(), same.to_string()),
            (Some(OriginalUnits1), "original-units-1".into())
        );
        let odd = all.with(2, BuiltIn1);
        for human in [1, 3, 7] {
            let line = odd.with(human, AiPolicy::BuiltIn2).against(human);
            assert_eq!(line.to_string(), "original-units-1,2=builtin-1");
            assert_eq!(LineUp::parse(&line.to_string()), Ok(line));
            assert_eq!(line.against(human), line);
        }
        // Three against three: the first of the others is the rule, and the person's seat follows it.
        let half = [2, 4, 6]
            .iter()
            .fold(all, |l, &c| l.with(c, BuiltIn1))
            .against(1);
        assert_eq!(half.of(1), BuiltIn1);
        assert_eq!(
            half.to_string(),
            "builtin-1,3=original-units-1,5=original-units-1,7=original-units-1"
        );
        assert_eq!(LineUp::parse(&half.to_string()), Ok(half));
        assert_eq!(half.summary(), OriginalUnits1);
        let ours = LineUp::from(BuiltIn1).with(4, AiPolicy::BuiltIn2);
        assert_eq!(ours.summary(), BuiltIn1);
        let one = LineUp::from(BuiltIn1).with(4, AiPolicy::Character1);
        assert_eq!(one.summary(), OriginalUnits1);
    }

    #[test]
    fn a_line_up_is_written_and_read() {
        let all = LineUp::from(OriginalUnits1);
        assert_eq!(all.alike(), Some(OriginalUnits1));
        assert_eq!((all.others(), all.has_the_originals()), (0, true));
        let odd = all.with(3, BuiltIn1).with(0, BuiltIn1).with(8, BuiltIn1);
        assert_eq!(odd.to_string(), "original-units-1,3=builtin-1");
        assert_eq!((odd.alike(), odd.others()), (None, 1 << 3));
        assert_eq!((odd.of(3), odd.of(4)), (BuiltIn1, OriginalUnits1));
        for line in [all, odd, BuiltIn1.into(), odd.with(7, BuiltIn1)] {
            assert_eq!(LineUp::parse(&line.to_string()), Ok(line));
        }
        assert!(!LineUp::from(BuiltIn1).has_the_originals());
        for bad in [
            "",
            "nobody",
            "builtin-1,8=builtin-1",
            "builtin-1,2",
            "builtin-1,2=x",
        ] {
            assert!(LineUp::parse(bad).is_err(), "{bad}");
        }
    }
}
