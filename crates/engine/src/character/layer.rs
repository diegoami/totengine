//! The layer of a plan ([`super::Plan`]): a player that gives the plan's orders at the start of its civ's turn and then
//! hands the turn to the ported AI's.
//!
//! It sees what every player sees and gives orders like any other. What a plan can do is in skills; the numbers
//! they go by stand in the sheet.

use super::Plan;
use crate::ai::second::BuiltIn2;
use crate::player::{Observation, Order, OrderResult, Player};
use crate::skills::envoys::{Envoys, Mission};
use crate::skills::purse::Purse;
use crate::skills::strike::Strike;
use crate::skills::Skill;
use tot_kit::Rules;

/// Orders in one turn, the skills' and the ported AI's together.
const ORDERS: usize = 1000;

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

/// What the plan asks for.
pub(crate) fn skills(plan: &Plan, rules: &Rules, seed: u64, civ: u8) -> Vec<Box<dyn Skill>> {
    let mut skills: Vec<Box<dyn Skill>> = Vec::new();
    if plan.sells != 0 {
        skills.push(Box::new(Purse::new(plan.sells)));
    }
    if plan.envoys > 0 {
        let mission = Mission {
            envoys: plan.envoys.into(),
            pays: plan.pays,
        };
        skills.push(Box::new(Envoys::new(rules, seed, civ, mission)));
    }
    if plan.strikes > 0 {
        skills.push(Box::new(Strike::new(rules, plan.strikes)));
    }
    skills
}

/// Who has the seat after the skills in place of the ported AI, where the plan has a road.
pub(crate) fn army(
    plan: &Plan,
    rules: &Rules,
    seed: u64,
    civ: u8,
) -> Result<Option<Box<dyn Player>>, String> {
    let road = plan.cities();
    if road.is_empty() {
        return Ok(None);
    }
    let army = BuiltIn2::new(rules, seed, civ)?.on_road(road);
    Ok(Some(Box::new(army)))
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

    fn looks_closer(&self) -> bool {
        !self.skills.is_empty()
    }

    fn action_cap(&self) -> usize {
        match self.skills.is_empty() {
            true => self.inner.action_cap(),
            false => ORDERS,
        }
    }

    fn corrected(&mut self, rules: &tot_kit::Rules, corrections: u64) {
        self.inner.corrected(rules, corrections);
    }

    /// A plan is for the civ the scenario begins with: a new tribe in its slot has the ported AI alone.
    fn fresh(&self) -> Box<dyn Player> {
        self.inner.fresh()
    }
}
