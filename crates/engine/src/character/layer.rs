//! The layer of a plan ([`super::Plan`]): a player that gives the plan's orders at the start of its civ's turn and then
//! hands the turn to the ported AI's.
//!
//! It sees what every player sees and gives orders like any other. What a plan can do is in skills; the numbers
//! they go by stand in the sheet.

use crate::player::{Observation, Order, OrderResult, Player};

/// Something a plan can do.
pub(crate) trait Skill {
    /// The next order of this turn, or `None` when nothing is left to do.
    fn order(&mut self, obs: &Observation) -> Option<Order>;
}

pub(crate) struct Layer {
    skills: Vec<Box<dyn Skill>>,
    /// The ported AI's player.
    inner: Box<dyn Player>,
    turn: i16,
    /// How many of the skills are done this turn.
    done: usize,
}

impl Layer {
    pub(crate) fn new(skills: Vec<Box<dyn Skill>>, inner: Box<dyn Player>) -> Self {
        Self {
            skills,
            inner,
            turn: i16::MIN,
            done: 0,
        }
    }

    fn at_work(&self, turn: i16) -> bool {
        !self.skills.is_empty() && (self.turn != turn || self.done < self.skills.len())
    }
}

impl Player for Layer {
    fn learn_rules(&mut self, rules: &tot_kit::Rules) {
        self.inner.learn_rules(rules);
    }

    fn act(&mut self, obs: &Observation) -> Order {
        if self.turn != obs.turn {
            (self.turn, self.done) = (obs.turn, 0);
        }
        while let Some(skill) = self.skills.get_mut(self.done) {
            if let Some(order) = skill.order(obs) {
                return order;
            }
            self.done += 1;
        }
        self.inner.act(obs)
    }

    fn blind(&mut self, last: Option<&OrderResult>) -> Option<Order> {
        // The ported AI's loop has begun only once the skills are done.
        self.inner.blind(last)
    }

    fn reads_economy(&self, turn: i16) -> bool {
        self.at_work(turn) || self.inner.reads_economy(turn)
    }

    fn corrected(&mut self, rules: &tot_kit::Rules, corrections: u32) {
        self.inner.corrected(rules, corrections);
    }

    /// A plan is for the civ the scenario begins with: a new tribe in its slot has the ported AI alone.
    fn fresh(&self) -> Box<dyn Player> {
        self.inner.fresh()
    }
}
