//! Diplomat and Spy missions at a foreign city (#566), first part: the mission
//! menu, the computer's choice, Establish Embassy and Investigate City.
//!
//! Native-verified (`tools/diplomat_check.py`, `docs/evidence/diplomat-vectors.txt`,
//! evidence §Diplomat missions): the move routine `0x54c69b` sends a land unit of
//! role 6 whose step ends on a city of another civ to `0x4a53ab(unit, city)`
//! (call `0x54d0ef`, after the Caravan check), and the move ends there. The
//! routine first marks contact both ways (`0x4545d2(civ, owner, 1)`). The human
//! whose turn is on screen picks from the Spy Options menu (Game.txt
//! `@SPYOPTIONS`); any other civ chooses itself. The menu offers
//!
//! * 0 Establish Embassy, unless the civ has an embassy there (treaty bit `0x80`)
//!   or the United Nations (wonder 24, `0x444a61`);
//! * 1 Investigate City;
//! * 2 Steal Technology, unless the city's flag `0x08` (stolen from) is set, for a
//!   Spy always;
//! * 3 Industrial Sabotage;
//! * 4 Poison Water Supply, a Spy at a city above size 1;
//! * 5 Plant Nuclear Device, a Spy of a civ with Rocketry (`0x49`) and Nuclear
//!   Fission (`0x3a`) once the Manhattan Project (wonder 23) stands anywhere;
//! * 6 Incite a Revolt, greyed at a city with a Palace, and at a barbarian city
//!   in a Sci-fi or Fantasy game (`0x607782`) holding a unit that cannot be
//!   bribed (`@UNITS_ADVANCED` field C, -1).
//!
//! (Item 7 is for network games only.) The computer's choice (`0x4a59d8`) is
//! Steal Technology, Poison Water for a Spy with treaty bit `0x10` on one draw in
//! three (`rand() % 3`), back to stealing under bit `0x04`, Incite a Revolt on
//! the hardest levels (difficulty 4 and up, or 3 against a civ whose word `+0x1c`
//! is above 5) with bits `0x2010` against a civ not in Democracy, back to stealing
//! under bit `0x08`, and, for a Diplomat at a city already stolen from, Industrial
//! Sabotage, or Establish Embassy under any of bits `0x0e`.
//!
//! **Establish Embassy** (`0x4a5bc7`) becomes Investigate City when the embassy
//! exists; otherwise it sets bit `0x80` of the civ's treaty word for the owner (one
//! way). A human's Spy spends one unit of movement (record `+0x0a`), every other
//! unit is used up. **Investigate City** (`0x4a5d7c`): a human's Spy spends one unit
//! of movement unless the city was investigated before (flag `0x400000`), a human's
//! Diplomat spends a move and is used up (`0x4a46c6`), and the city is marked
//! investigated; a computer's unit is used up and marks nothing. A human owner of
//! the city is told (ENEMYEMBASSY, ENEMYINVESTIGATE). The other
//! missions (2 to 6) are in modules of their own, and so is the tile routine
//! `0x4a88c9`, a step onto foreign units outside a city ([`crate::bribe`]).

use tot_kit::Rules;

use crate::WorldState;

pub const ESTABLISH_EMBASSY: u8 = 0;
pub const INVESTIGATE_CITY: u8 = 1;
pub const STEAL_TECHNOLOGY: u8 = 2;
pub const INDUSTRIAL_SABOTAGE: u8 = 3;
pub const POISON_WATER: u8 = 4;
pub const PLANT_NUCLEAR: u8 = 5;
pub const INCITE_REVOLT: u8 = 6;

/// The Diplomat-like role (`@UNITS` role 6).
pub const ROLE_DIPLOMAT: u8 = 6;
/// The unit type the routine treats as a Spy (`== 0x2f`, hard-coded).
pub const SPY_TYPE: u8 = 0x2f;
/// Treaty word bit: an embassy with that civ.
pub const TREATY_EMBASSY: u32 = 0x80;
/// City flag: a technology was stolen from it (byte `+0x06` bit 3).
pub const CITY_STOLEN: u32 = 0x08;
/// City flag: investigated (byte `+0x08` bit 6).
pub const CITY_INVESTIGATED: u32 = 0x40_0000;
const UNITED_NATIONS: usize = 24;
const MANHATTAN_PROJECT: usize = 23;
const ROCKETRY: u8 = 0x49;
const NUCLEAR_FISSION: u8 = 0x3a;
const DEMOCRACY: u8 = 6;

/// What the menu (`0x4a54b2`..`0x4a59a4`) reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MenuInputs {
    pub spy: bool,
    /// Treaty bit `0x80` of the civ's word for the city's owner.
    pub embassy: bool,
    pub united_nations: bool,
    pub stolen: bool,
    pub size: u8,
    /// The civ knows Rocketry and Nuclear Fission.
    pub nuclear_advances: bool,
    pub manhattan: bool,
    pub palace: bool,
    /// A barbarian city in a Sci-fi or Fantasy game holding a unit that cannot be
    /// bribed.
    pub unbribable_barbarians: bool,
}

/// The Spy Options menu: the items offered, in order, and the greyed ones.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Menu {
    pub items: Vec<u8>,
    pub greyed: Vec<u8>,
}

impl Menu {
    pub fn offers(&self, mission: u8) -> bool {
        self.items.contains(&mission) && !self.greyed.contains(&mission)
    }
}

pub fn menu(m: &MenuInputs) -> Menu {
    let mut items = Vec::new();
    if !m.embassy && !m.united_nations {
        items.push(ESTABLISH_EMBASSY);
    }
    items.push(INVESTIGATE_CITY);
    if !m.stolen || m.spy {
        items.push(STEAL_TECHNOLOGY);
    }
    items.push(INDUSTRIAL_SABOTAGE);
    if m.spy && m.size > 1 {
        items.push(POISON_WATER);
    }
    if m.spy && m.nuclear_advances && m.manhattan {
        items.push(PLANT_NUCLEAR);
    }
    items.push(INCITE_REVOLT);
    let greyed = if m.palace || m.unbribable_barbarians {
        vec![INCITE_REVOLT]
    } else {
        Vec::new()
    };
    Menu { items, greyed }
}

/// What the computer's choice (`0x4a59d8`..`0x4a5bab`) reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ChoiceInputs {
    pub spy: bool,
    /// The civ's treaty word for the city's owner (after the contact bit).
    pub treaty: u32,
    pub difficulty: u8,
    /// The owner's civ word `+0x1c` (save `@36`).
    pub owner_word: i16,
    pub owner_government: u8,
    pub stolen: bool,
}

/// The computer's mission; `rand` is the CRT `rand()`, drawn only under treaty
/// bit `0x10`.
pub fn computer_choice(c: &ChoiceInputs, mut rand: impl FnMut() -> u32) -> u8 {
    let mut choice = STEAL_TECHNOLOGY;
    if c.treaty & 0x10 != 0 && rand().is_multiple_of(3) && c.spy {
        choice = POISON_WATER;
    }
    if c.treaty & 0x04 != 0 {
        choice = STEAL_TECHNOLOGY;
    }
    let hard = c.difficulty >= 4 || (c.difficulty == 3 && c.owner_word > 5);
    if hard
        && choice == STEAL_TECHNOLOGY
        && c.treaty & 0x2010 != 0
        && c.owner_government != DEMOCRACY
    {
        choice = INCITE_REVOLT;
    }
    if c.treaty & 0x08 != 0 {
        choice = STEAL_TECHNOLOGY;
    }
    if c.stolen && !c.spy && choice == STEAL_TECHNOLOGY {
        choice = INDUSTRIAL_SABOTAGE;
        if c.treaty & 0x0e != 0 {
            choice = ESTABLISH_EMBASSY;
        }
    }
    choice
}

/// What a finished mission did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outcome {
    /// The mission carried out (an embassy that exists becomes an investigation).
    pub mission: u8,
    /// The unit was used up.
    pub used_up: bool,
    /// The city's owner is a human and is told.
    pub owner_told: bool,
    /// What a mission beyond the first two did (Steal Technology, #566).
    pub detail: Detail,
    /// The loss incident `0x4a411a(civ, victim)` follows ([`crate::incident::Loss`], ported;
    /// `Order::DiplomatMission` applies it): the victim's civ.
    pub incident: Option<u8>,
}

/// What Steal Technology (`0x4a5f29`, [`crate::steal`]) did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Detail {
    /// Embassy and Investigate City have nothing more to say.
    None,
    /// A question was answered with anything but yes: nothing happened.
    Declined,
    /// The victim has no technology to give; the unit stays (a human spent one move).
    NothingToSteal,
    /// A defender of role 6 (its unit type) stopped the attempt; the unit has no move left.
    Foiled { defender: u8 },
    /// The escape pre-check at a city stolen from before failed: the unit is lost.
    Caught,
    /// The theft was made; the Spy `escaped` to its nearest city, else the unit is lost.
    Stolen { advance: u8, escaped: bool },
    /// The Spy's technology list had no row to offer: nothing was stolen, yet the city counts as
    /// robbed and the Spy still runs the escape (`0x4a6385`).
    ListEmpty { escaped: bool },
    /// Industrial Sabotage (`0x4a67b2`, [`crate::sabotage`]): the improvement destroyed, or 0
    /// when the city's production was hit; the Spy `escaped` unless the unit is lost.
    Sabotaged { target: u8, escaped: bool },
    /// Poison Water Supply (`0x4a7053`, [`crate::poison`]): the city shrank by one (or lost its
    /// food box, at size 1); the Spy `escaped` unless the unit is lost.
    Poisoned { escaped: bool },
    /// Incite a Revolt (`0x4a7596`, [`crate::incite`]): the city changed hands for `paid` gold;
    /// the thief `escaped` unless the unit is lost.
    Incited { paid: i32, escaped: bool },
    /// Incite a Revolt went no further than the gates: nothing happened.
    IncitePrevented(crate::incite::Refusal),
    /// Plant Nuclear Device (`0x4a7247`, [`crate::nuclear`]): the blast killed `killed` units and
    /// hit `cities` cities; `war` when the thief's civ made war on everybody.
    Planted { killed: u16, cities: u16, war: bool },
}

/// The answers to the questions a mission asks a human (`0x41b190` INCIDENT, `0x411c20`
/// STEALHARD, `0x41f290` STEALSPECIFIC). A computer civ asks nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Answers {
    /// INCIDENT: continue although the treaty makes it an incident.
    pub incident: bool,
    /// STEALHARD: try again at a city stolen from before.
    pub hard: bool,
    /// STEALSPECIFIC: 0 is a random technology, negative cancels, 1 opens the Spy's technology
    /// list `0x53b26b` ([`crate::steal`]) and takes `pick` from it.
    pub specific: i32,
    /// The technology the human picks from that list (negative: none).
    pub pick: i32,
    /// The human's pick from Incite a Revolt's price menu: 1 pays, 2 pays twice (no
    /// incident), anything else cancels ([`crate::incite`]).
    pub incite: u8,
    /// Plant Nuclear Device's yes/no box (`0x40cf90`): anything but yes ends the mission.
    pub nuke: bool,
    /// Incite a Revolt's plain payment runs the loss incident `0x4a411a` itself, before the
    /// transfer, as the original does at `0x4a7b5e` (the order layer sets it; the native replay,
    /// whose probe records the call, does not).
    pub run_incident: bool,
}

impl Answers {
    /// Yes to every question, a random technology.
    pub const SURE: Answers = Answers {
        incident: true,
        hard: true,
        specific: 0,
        incite: 1,
        nuke: true,
        pick: -1,
        run_incident: false,
    };
}

impl WorldState {
    /// The foreign city the step of `unit` onto `to` takes to the mission
    /// routine (`0x54cf7c`): a land unit of role 6 and a city of another civ.
    pub fn diplomat_target(&self, rules: &Rules, unit: usize, to: (u16, u16)) -> Option<usize> {
        let u = self.units.get(unit).filter(|u| u.id != 0)?;
        let t = usize::from(u.type_id);
        if rules.unit_role(t) != Some(ROLE_DIPLOMAT) || rules.unit_domain(t).unwrap_or(0) != 0 {
            return None;
        }
        let city = self.city_on_tile(to.0, to.1)?;
        ((self.cities[city].owner & 0x0f) as u8 != u.owner).then_some(city)
    }

    pub(crate) fn treaty_word(&self, a: u8, b: u8) -> u32 {
        self.diplomacy[usize::from(a & 7)][usize::from(b & 7)]
    }

    /// The menu inputs for `unit` of `civ` at `city`.
    pub fn diplomat_menu_inputs(
        &self,
        rules: &Rules,
        civ: u8,
        unit: usize,
        city: usize,
    ) -> MenuInputs {
        let u = &self.units[unit];
        let c = &self.cities[city];
        let owner = (c.owner & 0x0f) as u8;
        let unbribable_barbarians = owner == 0
            && self.game_mode != 0
            && self.units.iter().any(|o| {
                o.id != 0
                    && (o.x, o.y) == (c.x, c.y)
                    && rules.unit_min_bribe(usize::from(o.type_id)) == -1
            });
        MenuInputs {
            spy: u.type_id == SPY_TYPE,
            embassy: self.treaty_word(civ, owner) & TREATY_EMBASSY != 0,
            united_nations: self.has_active_wonder(rules, civ, UNITED_NATIONS),
            stolen: c.flags & CITY_STOLEN != 0,
            size: c.size.min(255) as u8,
            nuclear_advances: self.knows_advance(civ, ROCKETRY)
                && self.knows_advance(civ, NUCLEAR_FISSION),
            manhattan: self.active_wonder_city(rules, MANHATTAN_PROJECT).is_some(),
            palace: c.has_building(1),
            unbribable_barbarians,
        }
    }

    /// The Spy Options menu the human `civ`'s `unit` meets at `city`.
    pub fn diplomat_menu(&self, rules: &Rules, civ: u8, unit: usize, city: usize) -> Menu {
        menu(&self.diplomat_menu_inputs(rules, civ, unit, city))
    }

    /// The computer's mission for `unit` at `city` (contact marked first, as
    /// the routine does before choosing).
    pub(crate) fn computer_diplomat_choice(&mut self, unit: usize, city: usize) -> u8 {
        let civ = self.units[unit].owner;
        let owner = (self.cities[city].owner & 0x0f) as u8;
        let inputs = ChoiceInputs {
            spy: self.units[unit].type_id == SPY_TYPE,
            treaty: self.treaty_word(civ, owner) | 1,
            difficulty: self.difficulty,
            owner_word: self.ai_state.civ_word_1c[usize::from(owner & 7)],
            owner_government: self.governments[usize::from(owner & 7)],
            stolen: self.cities[city].flags & CITY_STOLEN != 0,
        };
        let rng = &mut self.combat_rng;
        computer_choice(&inputs, || rng.rand())
    }

    /// The human `civ`'s pick from the Spy Options menu: `unit` stands next to
    /// the foreign `city` with movement left, and the menu offers `mission`.
    pub fn diplomat_mission(
        &mut self,
        rules: &Rules,
        civ: u8,
        unit: usize,
        city: usize,
        mission: u8,
        sure: bool,
    ) -> Result<Outcome, &'static str> {
        self.diplomat_mission_pick(rules, civ, unit, city, mission, sure, None)
    }

    /// The same, a Spy's Steal Technology taking `advance` from the technology list
    /// ([`WorldState::steal_list`]).
    pub fn diplomat_steal_specific(
        &mut self,
        rules: &Rules,
        civ: u8,
        unit: usize,
        city: usize,
        advance: u8,
        sure: bool,
    ) -> Result<Outcome, &'static str> {
        if !self.steal_list_applies(civ, unit, city) {
            return Err("no technology list is offered here");
        }
        self.diplomat_mission_pick(
            rules,
            civ,
            unit,
            city,
            STEAL_TECHNOLOGY,
            sure,
            Some(advance),
        )
    }

    /// The same for a Spy's Industrial Sabotage taking `target` from the improvement list
    /// ([`WorldState::sabotage_list`]); `sure` answers the INCIDENT question and the yes/no box an
    /// improvement 1 or a pick of 8 asks.
    pub fn diplomat_sabotage_specific(
        &mut self,
        rules: &Rules,
        civ: u8,
        unit: usize,
        city: usize,
        target: u8,
        sure: bool,
    ) -> Result<Outcome, &'static str> {
        if !self.sabotage_list_applies(civ, unit, city) {
            return Err("no improvement list is offered here");
        }
        self.diplomat_mission_pick(
            rules,
            civ,
            unit,
            city,
            INDUSTRIAL_SABOTAGE,
            sure,
            Some(target),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn diplomat_mission_pick(
        &mut self,
        rules: &Rules,
        civ: u8,
        unit: usize,
        city: usize,
        mission: u8,
        sure: bool,
        pick: Option<u8>,
    ) -> Result<Outcome, &'static str> {
        let u = self
            .units
            .get(unit)
            .filter(|u| u.id != 0 && u.owner == civ)
            .ok_or("not your unit")?;
        if u.moves_left == 0 {
            return Err("no moves left");
        }
        let c = self
            .cities
            .get(city)
            .filter(|c| c.city_id != 0)
            .ok_or("no such city")?;
        let to = (c.x, c.y);
        if !self.adjacent((u.x, u.y), to) || self.diplomat_target(rules, unit, to) != Some(city) {
            return Err("no diplomat next to that foreign city");
        }
        if !self.diplomat_menu(rules, civ, unit, city).offers(mission) {
            return Err("that mission is not on the menu");
        }
        if mission == INCITE_REVOLT {
            return Err("Incite a Revolt is paid for through its price menu");
        }
        let (incident, hard) = self.steal_questions(civ, city);
        let asks = match mission {
            STEAL_TECHNOLOGY => incident || hard,
            INDUSTRIAL_SABOTAGE => {
                incident || pick.is_some_and(|t| t == 8 || self.cities[city].has_building(1))
            }
            POISON_WATER => incident,
            PLANT_NUCLEAR => true,
            _ => false,
        };
        if asks && !sure {
            return Err("answer the mission's questions first");
        }
        let answers = pick.map_or(Answers::SURE, |chosen| Answers {
            specific: 1,
            pick: i32::from(chosen),
            ..Answers::SURE
        });
        self.apply_diplomat_mission(rules, unit, city, mission, answers)
    }

    /// Carry out `mission` for `unit` at `city` from the routine's start: the
    /// contact mark, then the mission. The missions test the civ's human bit
    /// (`0x60765b`), not whether its turn is on screen. Every mission is
    /// ported; one the Spy Options menu cannot reach is an `Err`.
    pub(crate) fn apply_diplomat_mission(
        &mut self,
        rules: &Rules,
        unit: usize,
        city: usize,
        mission: u8,
        answers: Answers,
    ) -> Result<Outcome, &'static str> {
        let mut rng = std::mem::replace(&mut self.combat_rng, crate::combat::CrtRand::new(0));
        let out = self.mission_with(rules, unit, city, mission, answers, &mut || rng.rand());
        self.combat_rng = rng;
        out
    }

    /// [`WorldState::apply_diplomat_mission`] with the CRT `rand()` supplied (the replay of
    /// the native vectors feeds the recorded draws). The routine does not touch
    /// `combat_rng`.
    pub(crate) fn mission_with(
        &mut self,
        rules: &Rules,
        unit: usize,
        city: usize,
        mission: u8,
        answers: Answers,
        rand: &mut dyn FnMut() -> u32,
    ) -> Result<Outcome, &'static str> {
        let civ = self.units[unit].owner;
        let owner = (self.cities[city].owner & 0x0f) as u8;
        // 0x4a543c: contact both ways before anything else.
        self.treaty_set(civ, owner, 1);
        self.run_mission(rules, unit, city, mission, answers, rand)
    }

    /// The dispatch `0x4a5bab`: also where a computer thief with nothing to steal returns.
    pub(crate) fn run_mission(
        &mut self,
        rules: &Rules,
        unit: usize,
        city: usize,
        mission: u8,
        answers: Answers,
        rand: &mut dyn FnMut() -> u32,
    ) -> Result<Outcome, &'static str> {
        let civ = self.units[unit].owner;
        let owner = (self.cities[city].owner & 0x0f) as u8;
        let spy = self.units[unit].type_id == SPY_TYPE;
        let mut mission = mission;
        if mission == ESTABLISH_EMBASSY && self.treaty_word(civ, owner) & TREATY_EMBASSY != 0 {
            mission = INVESTIGATE_CITY;
        }
        if mission == STEAL_TECHNOLOGY {
            return self.steal_technology(rules, unit, city, answers, rand);
        }
        if mission == INDUSTRIAL_SABOTAGE {
            return self.industrial_sabotage(rules, unit, city, answers, rand);
        }
        if mission == POISON_WATER {
            return self.poison_water(rules, unit, city, answers, rand);
        }
        if mission == INCITE_REVOLT {
            return self.incite_revolt(rules, unit, city, answers, rand);
        }
        if mission == PLANT_NUCLEAR {
            return self.plant_nuclear(rules, unit, city, answers, rand);
        }
        if mission > INVESTIGATE_CITY {
            return Err("that mission is not available yet");
        }
        let human = self.is_human(civ);
        let mut used_up = !human;
        if mission == ESTABLISH_EMBASSY {
            self.diplomacy[usize::from(civ & 7)][usize::from(owner & 7)] |= TREATY_EMBASSY;
            if human {
                if spy {
                    spend(&mut self.units[unit].moves_left, 1);
                } else {
                    used_up = true;
                }
            }
        } else if human {
            if spy {
                if self.cities[city].flags & CITY_INVESTIGATED == 0 {
                    spend(&mut self.units[unit].moves_left, 1);
                }
            } else {
                used_up = true;
            }
            self.cities[city].flags |= CITY_INVESTIGATED;
        }
        if used_up {
            self.remove_land_unit(unit);
        }
        Ok(Outcome {
            mission,
            used_up,
            owner_told: self.is_human(owner),
            detail: Detail::None,
            incident: None,
        })
    }
}

/// One unit of the record's spent-movement byte (`+0x0a`), which the engine
/// keeps as movement left in thirds.
fn spend(moves_left: &mut u32, units: u32) {
    *moves_left = moves_left.saturating_sub(units);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn num(s: &str) -> i64 {
        s.parse().unwrap()
    }

    fn list(s: &str) -> Vec<i64> {
        if s == "-" {
            Vec::new()
        } else {
            s.split('+').map(num).collect()
        }
    }

    /// 48 unit types; 46 Diplomat and 47 Spy have role 6, type 2 cannot be
    /// bribed (`@UNITS_ADVANCED` field C), as in the probe.
    fn rules() -> Rules {
        let mut text = String::from("@COSMIC\n3\n\n@UNITS\n");
        for t in 0..48 {
            let role = if t == 46 || t == 47 { 6 } else { 1 };
            text.push_str(&format!(
                "Unit {t},nil,0,1,0,1,1,1,1,1,0,{role},nil,000000000000000\n"
            ));
        }
        text.push_str("\n@UNITS_ADVANCED\n");
        for t in 0..48 {
            let bribe = if t == 2 { -1 } else { 0 };
            text.push_str(&format!(
                "11111111, 00000000, {bribe}, 0000000000000000,0000000000000000,0000000000000000, 00000000\n"
            ));
        }
        text.push_str("\n@TERRAIN\nGrassland,1,2,2,0,0,yes,1,5,2,For,0,10,0,Hil,no\n");
        tot_kit::parse_rules(&text)
    }

    /// The probe's 1,500 contexts (`tools/diplomat_check.py`): the menu and its
    /// greyed item for the human on screen, the computer's choice with its
    /// draws, and the Establish Embassy / Investigate City effects.
    #[test]
    fn native_diplomat_vectors() {
        let text = include_str!("../../../docs/evidence/diplomat-vectors.txt");
        let (mut menus, mut choices, mut missions) = (0, 0, 0);
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let (input, output) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = input.split(' ').collect();
            let o: Vec<&str> = output.split(' ').collect();
            let (civ, owner, human, active, battle) = (
                num(f[0]) as u8,
                num(f[1]) as u8,
                num(f[2]) as u8,
                num(f[3]),
                num(f[4]),
            );
            let spy = num(f[5]) == i64::from(SPY_TYPE);
            let treaty = u32::from_str_radix(f[6], 16).unwrap();
            let back = u32::from_str_radix(f[7], 16).unwrap();
            let techs: Vec<bool> = f[9].chars().map(|c| c == '1').collect();
            let flags = u32::from_str_radix(f[12], 16).unwrap();
            let units: Vec<(i64, i64)> = if f[15] == "-" {
                Vec::new()
            } else {
                f[15]
                    .split('+')
                    .map(|p| {
                        let (t, m) = p.split_once(':').unwrap();
                        (num(t), num(m))
                    })
                    .collect()
            };
            let draws: Vec<u32> = list(f[20]).into_iter().map(|d| d as u32).collect();
            let pick = num(f[21]);
            let (items, greyed, dispatched) = (list(o[0]), list(o[1]), list(o[2]));
            let at_screen = battle == 0 && human & (1 << civ) != 0 && active == i64::from(civ);
            let line_menu = MenuInputs {
                spy,
                embassy: treaty & TREATY_EMBASSY != 0,
                united_nations: num(f[8]) != 0,
                stolen: flags & CITY_STOLEN != 0,
                size: num(f[11]) as u8,
                nuclear_advances: techs[0] && techs[1],
                manhattan: num(f[10]) >= 0,
                palace: num(f[13]) != 0,
                unbribable_barbarians: owner == 0 && num(f[14]) != 0 && {
                    // The probe's type table: types 1..3 hold 0, -1, 0, and a
                    // case listing a marked unit writes every listed type's mark.
                    let mut bribe = [0, 0, -1, 0];
                    if units.iter().any(|&(_, m)| m != 0) {
                        for &(t, m) in &units {
                            bribe[t as usize] = if m != 0 { -1 } else { 0 };
                        }
                    }
                    units.iter().any(|&(t, _)| bribe[t as usize] == -1)
                },
            };
            if at_screen {
                let m = menu(&line_menu);
                let want: Vec<u8> = items.iter().map(|&i| i as u8).collect();
                let grey: Vec<u8> = greyed.iter().map(|&i| i as u8).collect();
                assert_eq!((m.items, m.greyed), (want, grey), "{line}");
                menus += 1;
                if !items.contains(&pick) {
                    assert!(dispatched.is_empty(), "{line}");
                    continue;
                }
                assert_eq!(dispatched[0], pick, "{line}");
            } else {
                let mut d = draws.iter().copied().cycle();
                let mut used = 0;
                let choice = computer_choice(
                    &ChoiceInputs {
                        spy,
                        treaty: treaty | 1,
                        difficulty: num(f[16]) as u8,
                        owner_word: num(f[17]) as i16,
                        owner_government: num(f[18]) as u8,
                        stolen: flags & CITY_STOLEN != 0,
                    },
                    || {
                        used += 1;
                        d.next().unwrap()
                    },
                );
                assert_eq!(i64::from(choice), dispatched[0], "{line}");
                assert_eq!(used, num(o[3]), "draws {line}");
                choices += 1;
            }
            // The effects of the first two missions.
            let last = *dispatched.last().unwrap();
            if last > 1 {
                continue;
            }
            let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
            for u in &mut w.units {
                u.id = 0;
            }
            for c in &mut w.cities {
                c.city_id = 0;
            }
            w.human_mask = human;
            w.diplomacy = [[0; 8]; 8];
            w.diplomacy[usize::from(civ)][usize::from(owner)] = treaty;
            w.diplomacy[usize::from(owner)][usize::from(civ)] = back;
            let u = &mut w.units[0];
            (u.id, u.owner, u.type_id, u.x, u.y) = (101, civ, num(f[5]) as u8, 10, 10);
            u.moves_left = 9;
            let c = &mut w.cities[0];
            (c.city_id, c.owner, c.x, c.y, c.flags) = (900, u16::from(owner), 12, 10, flags);
            let out = w
                .apply_diplomat_mission(&rules(), 0, 0, dispatched[0] as u8, Answers::SURE)
                .unwrap();
            assert_eq!(i64::from(out.mission), last, "{line}");
            let calls = o[8];
            assert_eq!(out.used_up, calls.contains("delete"), "{line}");
            assert_eq!(w.units[0].id == 0, out.used_up, "{line}");
            let told = calls.contains("box:");
            assert_eq!(out.owner_told && battle == 0, told, "{line}");
            let a = |s: &str| u32::from_str_radix(s, 16).unwrap();
            assert_eq!(
                w.diplomacy[usize::from(civ)][usize::from(owner)],
                a(o[4]),
                "{line}"
            );
            assert_eq!(
                w.diplomacy[usize::from(owner)][usize::from(civ)],
                a(o[5]),
                "{line}"
            );
            assert_eq!(w.cities[0].flags, a(o[7]), "{line}");
            if !out.used_up {
                let spent = num(o[6]) - num(f[19]);
                assert_eq!(9 - i64::from(w.units[0].moves_left), spent, "{line}");
            }
            missions += 1;
        }
        assert!(
            menus > 900 && choices > 300 && missions > 350,
            "{menus} {choices} {missions}"
        );
    }

    /// A world with civ 1's Diplomat (type 46) as unit 0 at (2,2) and civ 2's
    /// city in slot 0 at (4,2) with a Warriors-like defender as unit 1.
    fn world() -> WorldState {
        let rules = rules();
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        for u in &mut w.units {
            u.id = 0;
        }
        for c in &mut w.cities {
            c.city_id = 0;
        }
        w.human_mask = 1 << 1;
        w.diplomacy = [[0; 8]; 8];
        w.wonders = [-1; 28];
        let u = &mut w.units[0];
        (u.id, u.owner, u.type_id, u.x, u.y) = (101, 1, 46, 2, 2);
        let d = &mut w.units[1];
        (d.id, d.owner, d.type_id, d.x, d.y) = (102, 2, 2, 4, 2);
        let c = &mut w.cities[0];
        (c.city_id, c.owner, c.x, c.y, c.size, c.flags) = (900, 2, 4, 2, 3, 0);
        c.buildings = [0; 5];
        let i = w
            .map
            .stored_index(4, 2)
            .expect("the synthetic map holds the city");
        (w.map.improvements[i], w.map.owner[i]) = (0x02, 2);
        w.start_turn(&rules);
        w
    }

    /// Incite a Revolt's plain payment raises the loss incident `0x4a411a(thief, victim)` before
    /// the transfer (`0x4a7b5e`, #663): an alliance reaches the treaty-break consequences
    /// `0x44af04`, which the mission without the incident leaves untouched; the incident then
    /// finds the treaty still in place (the transfer's capture routine declares the war after it).
    #[test]
    fn a_plain_incite_payment_raises_the_loss_incident() {
        use crate::player::{Order, OrderResult};
        let rules = rules();
        let mut base = world();
        base.treasury[1] = 1_000_000;
        base.diplomacy[1][2] = 0x9;
        base.diplomacy[2][1] = 0x9;
        base.cities[0].size = 1;
        // The mission alone, the incident left out (what the order layer used to do).
        let mut without = base.clone();
        let answers = Answers {
            incite: 1,
            nuke: true,
            pick: -1,
            ..Answers::SURE
        };
        let mut draw = || 1u32;
        without
            .incite_revolt(&rules, 0, 0, answers, &mut draw)
            .expect("the mission");
        // The incident first, then the mission: the original's order.
        let mut reference = base.clone();
        reference.apply_loss_incident(&rules, 1, 2, &mut draw);
        reference
            .incite_revolt(&rules, 0, 0, answers, &mut draw)
            .expect("the mission");
        // The mission reports nothing more to the order layer (the incident ran).
        let out = base
            .clone()
            .incite_order(&rules, 1, 0, 0, 1)
            .expect("the mission");
        assert_eq!(out.incident, None);
        // Through the order layer.
        let mut played = base.clone();
        let r = played.apply_order(
            &rules,
            None,
            1,
            Order::InciteRevolt {
                unit: 0,
                city: 0,
                choice: 1,
            },
        );
        assert!(matches!(r, OrderResult::MissionDone { .. }), "{r:?}");
        let state = |w: &WorldState| {
            (
                w.diplomacy,
                w.ai_state.attitudes,
                w.ai_state.reputation,
                w.cities[0].owner,
            )
        };
        assert_ne!(
            state(&without),
            state(&reference),
            "the incident has an effect"
        );
        assert_eq!(state(&played), state(&reference));
        // Paying twice avoids the incident: nothing beyond the mission.
        let mut twice = base.clone();
        let mut twice_mission = base.clone();
        let both = Answers {
            incite: 2,
            ..answers
        };
        twice_mission
            .incite_revolt(&rules, 0, 0, both, &mut draw)
            .unwrap();
        twice.apply_order(
            &rules,
            None,
            1,
            Order::InciteRevolt {
                unit: 0,
                city: 0,
                choice: 2,
            },
        );
        assert_eq!(state(&twice), state(&twice_mission));
    }

    /// The world adapter: the target gate, the menu's inputs, and the move
    /// order's refusal for a human (a computer chooses and acts).
    #[test]
    fn diplomat_step_meets_the_menu_or_the_computer_choice() {
        use crate::player::{Order, OrderResult};
        let rules = rules();
        let mut w = world();
        assert_eq!(w.diplomat_target(&rules, 0, (4, 2)), Some(0));
        assert_eq!(w.diplomat_target(&rules, 1, (4, 2)), None, "not a diplomat");
        assert_eq!(w.step_incident(&rules, 0, (4, 2)), None, "no attack");
        let m = w.diplomat_menu(&rules, 1, 0, 0);
        assert_eq!(m.items, [0, 1, 2, 3, 6]);
        assert!(m.greyed.is_empty());
        // A Palace greys Incite a Revolt; an embassy drops Establish Embassy;
        // a Spy at a city above size 1 may poison its water.
        w.cities[0].buildings[0] |= 1 << 1;
        w.diplomacy[1][2] |= TREATY_EMBASSY;
        w.units[0].type_id = SPY_TYPE;
        let m = w.diplomat_menu(&rules, 1, 0, 0);
        assert_eq!((m.items, m.greyed), (vec![1, 2, 3, 4, 6], vec![6]));
        // A barbarian city in a Fantasy game with an unbribable defender.
        let mut w = world();
        (w.cities[0].owner, w.units[1].owner, w.game_mode) = (0, 0, 2);
        assert_eq!(w.diplomat_menu(&rules, 1, 0, 0).greyed, [INCITE_REVOLT]);
        w.game_mode = 0;
        assert!(w.diplomat_menu(&rules, 1, 0, 0).greyed.is_empty());

        // The human is asked; the order of a mission off the menu is refused.
        let mut w = world();
        let r = w.apply_order(
            &rules,
            None,
            1,
            Order::Move {
                unit: 0,
                to: (4, 2),
            },
        );
        assert_eq!(
            r,
            OrderResult::Rejected("choose a mission for the diplomat")
        );
        let r = w.apply_order(
            &rules,
            None,
            1,
            Order::DiplomatMission {
                unit: 0,
                city: 0,
                mission: POISON_WATER,
                sure: false,
            },
        );
        assert_eq!(r, OrderResult::Rejected("that mission is not on the menu"));
        let r = w.apply_order(
            &rules,
            None,
            1,
            Order::DiplomatMission {
                unit: 0,
                city: 0,
                mission: INVESTIGATE_CITY,
                sure: false,
            },
        );
        assert_eq!(
            r,
            OrderResult::MissionDone {
                mission: INVESTIGATE_CITY,
                used_up: true,
                detail: Detail::None
            }
        );
        assert_eq!(w.cities[0].flags & CITY_INVESTIGATED, CITY_INVESTIGATED);
        assert_eq!((w.diplomacy[1][2] & 1, w.diplomacy[2][1] & 1), (1, 1));

        // A computer Diplomat with an embassy already and treaty bits 0x0e at a
        // city stolen from: the choice is Establish Embassy, which becomes an
        // investigation; the unit is used up and the city is not marked.
        let mut w = world();
        w.human_mask = 0;
        w.diplomacy[1][2] = TREATY_EMBASSY | 0x02;
        w.cities[0].flags = CITY_STOLEN;
        let r = w.apply_order(
            &rules,
            None,
            1,
            Order::Move {
                unit: 0,
                to: (4, 2),
            },
        );
        assert_eq!(
            r,
            OrderResult::MissionDone {
                mission: INVESTIGATE_CITY,
                used_up: true,
                detail: Detail::None
            }
        );
        assert_eq!((w.units[0].id, w.cities[0].flags), (0, CITY_STOLEN));
        // A computer's Steal Technology with nothing to steal (no advances here) goes back to the
        // dispatch: Industrial Sabotage is not ported, refused with the contact marked.
        let mut w = world();
        w.human_mask = 0;
        let r = w.apply_order(
            &rules,
            None,
            1,
            Order::Move {
                unit: 0,
                to: (4, 2),
            },
        );
        // The computer's choice (Steal Technology, nothing to steal) goes on to Industrial
        // Sabotage, which runs; its Diplomat is used up.
        assert!(
            matches!(
                r,
                OrderResult::MissionDone {
                    mission: INDUSTRIAL_SABOTAGE,
                    used_up: true,
                    ..
                }
            ),
            "{r:?}"
        );
        assert_eq!(w.diplomacy[2][1] & 1, 1, "the contact is marked");
    }
}
