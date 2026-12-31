//! Which orders a unit can be given as it stands, for the menu that greys the others. Nothing is ordered and nothing is asked
//! of a scenario's scripts anew: each check is the one the order itself makes.
use crate::WorldState;
use tot_kit::Rules;

/// The orders of the menu whose use hangs on the unit and its square.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnitOrder {
    Found,
    /// Settlers become citizens of the city they stand in.
    Join,
    /// A job on the ground, by its number ([`crate::terrain_work`]).
    Job(u8),
    Automate,
    Pillage,
    Unload,
    Paradrop,
    Airlift,
    /// The home city in a city; the way to the nearest one elsewhere.
    Home,
    Fortify,
    Sleep,
    Disband,
}

impl WorldState {
    /// Why the own unit in slot `unit` would be refused the order.
    pub(crate) fn order_problem(
        &self,
        rules: &Rules,
        civ: u8,
        unit: usize,
        order: UnitOrder,
    ) -> Result<(), &'static str> {
        let u = self.live_unit(civ, unit)?;
        let kind = usize::from(u.type_id);
        match order {
            UnitOrder::Found => self.found_city_problem(rules, unit).map_or(Ok(()), Err),
            UnitOrder::Join => self.join_city_problem(rules, civ, unit).map(|_| ()),
            UnitOrder::Job(job) => {
                (self.job_problem(rules, civ, unit, job)).map_err(|refusal| refusal.message())
            }
            UnitOrder::Automate => self.automate_problem(rules, civ, unit),
            UnitOrder::Pillage => self.pillage_menu(rules, unit).map(|_| ()),
            UnitOrder::Unload => {
                let sleeps = |&i: &usize| {
                    let o = &self.units[i];
                    let land = rules.unit_domain(usize::from(o.type_id)) == Some(0);
                    land && o.orders == crate::unit_orders::SENTRY
                };
                match self.tile_stack(u.x, u.y).iter().any(sleeps) {
                    true => Ok(()),
                    false => Err("nobody sleeps aboard here"),
                }
            }
            UnitOrder::Paradrop => self.paradrop_ready(rules, unit),
            UnitOrder::Airlift => self.airlift_destinations(rules, unit).map(|_| ()),
            UnitOrder::Home => {
                let role = rules.unit_role(kind).unwrap_or(0);
                let here = self.city_on_tile(u.x, u.y).is_some();
                match here && !crate::unit_orders::rehome_allowed(role, u.home) {
                    true => Err("a caravan keeps its home city"),
                    false => Ok(()),
                }
            }
            UnitOrder::Fortify => self.fortify_problem(rules, civ, unit),
            UnitOrder::Sleep => self.sentry_problem(rules, civ, unit),
            UnitOrder::Disband => {
                let flags = rules.unit_advanced_flags(kind);
                match crate::unit_orders::disband_allowed(self.is_human(civ), flags) {
                    true => Ok(()),
                    false => Err("this unit cannot be disbanded"),
                }
            }
        }
    }
}
