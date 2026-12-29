//! What a civ's city pass `0x4709d1` does besides running its cities: how the civ likes each government
//! (`0x5f7372`, which the strategy pass chooses by) and a computer civ's rates. Then what the turn makes of
//! the choice: a computer civ's change of government `0x52588e` and its step of `0x5292d6`.
//!
//! Native by the replays below (`tools/civ_pass_check.py`):
//!
//! * a city's part, during and after its second totals pass (`0x4cb01d` from `0x4cb2df`): every look of the
//!   worker allocation at a tile that despotism costs something or that has trade, what corruption and waste
//!   would be under the other governments, taxes and tithes under Fundamentalism, unit support under each,
//!   and the units that would make its people unhappy in a Republic or Democracy;
//! * the end of the pass, `0x470c9f..0x471900`: the rates, then the leader's and the rivals' weight on the
//!   Republic and the Democracy;
//! * **a computer civ knows no Anarchy.** The government it chose is its government at once; no turn is lost, and
//!   the Statue of Liberty only widens the choice. The two steps a person's civ takes to it are here two
//!   *messages* to a viewer who hears of the civ, and the second one also sets its tax rate.
//!
//! **Engine policy:** the round's city passes run at its close ([`WorldState::run_turn`]), so the choice falls
//! in the civ's next turn.

use super::NativeAi;
use crate::city_phase::CityTotals;
use crate::original_production::situation::Scope;
use crate::WorldState;
use tot_kit::Rules;

/// Bits of the pass's own word `[ebp-0x18]`: a city above size 5 with as many happy as unhappy people, and
/// a city in disorder.
const BALANCED: u8 = 1;
const DISORDER: u8 = 2;

/// Civ word `+0`: the change of government was announced, the new one not yet.
const CHANGE_ANNOUNCED: u16 = 1;
/// Civ word `+0`: the civ chose a government this turn.
const CHOSE: u16 = 8;
/// Treaty bit: an embassy.
const EMBASSY: u32 = 0x80;

const MARCO_POLO: usize = 9;
const SHAKESPEARE: usize = 13;
const STATUE_OF_LIBERTY: usize = 19;
const WOMENS_SUFFRAGE: usize = 21;
const UNITED_NATIONS: usize = 24;

const TEMPLE: usize = 4;
const MARKETPLACE: usize = 5;
const MICHELANGELO: usize = 10;
const BANK: usize = 10;
const CATHEDRAL: usize = 11;
const STOCK_EXCHANGE: usize = 22;
const POLICE_STATION: usize = 33;

/// The spaceship parts' rows of `@IMPROVE`, and the two advances `0x4710a1` asks for besides theirs.
const PARTS: std::ops::RangeInclusive<usize> = 36..=38;
const FUSION_POWER: usize = 32;
const LASER: usize = 41;

/// Diplomat and Spy, by type.
const ENVOYS: [usize; 2] = [46, 47];

const FUNDAMENTALISM: usize = 4;
const REPUBLIC: usize = 5;
const DEMOCRACY: usize = 6;

/// What the civ's pass has gathered so far.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct CivPass {
    /// `0x5f7372`: how the civ likes each government.
    pub liked: [i16; 7],
    /// [`BALANCED`] and [`DISORDER`].
    pub moods: u8,
}

impl CivPass {
    fn like(&mut self, government: usize, by: i32) {
        let word = &mut self.liked[government];
        *word = word.wrapping_add(by as i16);
    }

    /// Both words of the free governments, each through `f`.
    fn free(&mut self, f: impl Fn(i32) -> i32) {
        for government in [REPUBLIC, DEMOCRACY] {
            self.liked[government] = f(i32::from(self.liked[government])) as i16;
        }
    }

    pub(super) fn append_digest(&self, out: &mut Vec<u8>) {
        for word in self.liked {
            out.extend(word.to_le_bytes());
        }
        out.push(self.moods);
    }
}

impl NativeAi {
    /// `0x4709da..0x470a38`: the words start again with each pass.
    pub(super) fn begin_civ_pass(&mut self, civ: u8) {
        self.passes[usize::from(civ)] = CivPass::default();
    }
}

impl WorldState {
    /// The leader's bent for expansion (`0x606f49`).
    pub(crate) fn leader_expansion(&self, rules: &Rules, civ: usize) -> i32 {
        self.temper(civ).map_or_else(
            || crate::restart::expansion(rules, self.ai_state.leader_ids[civ]),
            |t| i32::from(t.expand),
        )
    }

    /// The leader's aggression and civilization (`0x606f48`, `0x606f4a`).
    pub(crate) fn leader_temper(&self, rules: &Rules, civ: usize) -> (i32, i32) {
        if let Some(t) = self.temper(civ) {
            return (i32::from(t.attack), i32::from(t.civilize));
        }
        let row = usize::try_from(self.ai_state.leader_ids[civ])
            .ok()
            .and_then(|leader| rules.section("LEADERS")?.rows.get(leader));
        let field = |at: usize| {
            row.and_then(|row| row.get(at)?.trim().parse::<i32>().ok())
                .unwrap_or_default()
        };
        (field(7), field(9))
    }

    /// The city's part of its civ's words, with the totals of the phase's second pass.
    pub(crate) fn like_governments(&mut self, rules: &Rules, index: usize, totals: &CityTotals) {
        let civ = usize::from(self.cities[index].owner & 15);
        let Some(mut ai) = self.native_ai.take() else {
            return;
        };
        if let Some(pass) = ai.passes.get_mut(civ) {
            self.city_likes(rules, index, totals, pass);
        }
        self.native_ai = Some(ai);
    }

    fn city_likes(&self, rules: &Rules, index: usize, totals: &CityTotals, pass: &mut CivPass) {
        let city = &self.cities[index];
        let civ = city.owner as u8 & 15;
        let c = usize::from(civ);
        let celebrating = city.flags & 2 != 0;
        let (aggression, civilization) = self.leader_temper(rules, c);
        let cosmic = |row: usize| rules.cosmic_row(row).unwrap_or(0) as i32;

        // `0x4c22a7`, each time the allocation asks for a tile's yield.
        for (k, looks) in totals.looks.iter().enumerate() {
            if *looks == [0; 3] {
                continue;
            }
            let look = self.tile_look(rules, index, k);
            for (kind, &times) in looks.iter().enumerate() {
                if look.rich[kind] && !celebrating {
                    pass.like(1, -i32::from(times));
                }
            }
            if look.trades {
                pass.like(REPUBLIC, i32::from(looks[2]));
                pass.like(DEMOCRACY, i32::from(looks[2]));
            }
        }

        // `0x4c35a2` for the waste and for the corruption after the trade routes.
        let out = &totals.output;
        let shields = out.shields + out.waste - totals.support;
        self.like_by_loss(rules, index, shields, true, pass);
        self.like_by_loss(rules, index, out.trade + out.corruption, false, pass);

        // `0x4c3f0c`: Fundamentalism turns luxuries into science, halves it and collects tithes.
        let trade = out.trade.max(0);
        let (science, tax) = (
            i32::from(self.science_rates[c]),
            i32::from(self.tax_rates[c]),
        );
        let luxuries = ((trade * (10 - science - tax) + 4) / 10).clamp(0, trade);
        let science = if usize::from(self.governments[c]) == FUNDAMENTALISM {
            science.min(cosmic(21))
        } else {
            science
        };
        let science = ((trade * science + 4) / 10).clamp(0, trade - luxuries);
        pass.like(FUNDAMENTALISM, luxuries / 2);
        pass.like(FUNDAMENTALISM, -((civilization + 3) * science / 4));
        let has = |id: usize| i32::from(city.has_building(id));
        let markets = has(MARKETPLACE) + has(BANK) + has(STOCK_EXCHANGE);
        pass.like(
            FUNDAMENTALISM,
            ((markets + 2) * self.tithes(rules, index)) >> 1,
        );

        // `0x4cb31f..0x4cb4c7`: unit support.
        let Ok(units) = self.production_totals_snapshot(Scope::default(), rules, index, totals)
        else {
            return;
        };
        let size = i32::from(city.size as u8 as i8);
        let short = totals.support - out.shields;
        if short > 0 {
            pass.like(0, 5 * short);
        }
        let supported = units.supported_units;
        let free = [size, cosmic(13), cosmic(14), cosmic(15), 0, 0];
        pass.like(0, (supported - free[1]).max(0).min(size));
        for (k, free) in free.into_iter().enumerate() {
            pass.like(k + 1, -(supported - free).max(0));
        }

        // `0x4cb4cc..0x4cb69f`: the people's patience with units abroad.
        if self.active_wonder_city(rules, SHAKESPEARE) == Some(index) {
            return;
        }
        let police = i32::from(
            self.has_active_wonder(rules, civ, WOMENS_SUFFRAGE)
                || city.has_building(POLICE_STATION),
        );
        let calmed = city.has_building(TEMPLE)
            && (city.has_building(CATHEDRAL) || self.has_active_wonder(rules, civ, MICHELANGELO));
        let weight = 7 - civilization - 2 * has(MARKETPLACE) - has(BANK) - i32::from(calmed);
        let trouble = aggression + units.aggressive_units + 1;
        let anger = |by: i32| -by.clamp(0, 99) * weight;
        pass.like(DEMOCRACY, anger((2 - police) * trouble));
        pass.like(REPUBLIC, anger((1 - police) * (trouble - 1)));
    }

    /// The tail of `0x4c35a2` (`0x4c36ec..0x4c3907`): what of `amount` would be lost under each government,
    /// neither clamped nor halved by a Courthouse.
    fn like_by_loss(
        &self,
        rules: &Rules,
        index: usize,
        amount: i32,
        waste: bool,
        pass: &mut CivPass,
    ) {
        if amount <= 0 {
            return;
        }
        let city = &self.cities[index];
        let civ = city.owner as u8 & 15;
        let celebrating = i32::from(city.flags & 2 != 0);
        let divisor = |g: i32| {
            20 * (4 + i32::from(g >= 1) + i32::from(g >= 2) + i32::from(g >= 3) + i32::from(g >= 5))
        };
        let mut distance = self.capital_distance(index);
        if waste {
            distance = distance.min(16);
        }
        for government in [1, 2, 5] {
            let g = government + celebrating;
            let mut far = distance;
            if g <= 1 && far != 0 && self.is_human(civ) {
                far = (far + i32::from(self.difficulty)).clamp(0, 32);
            }
            pass.like(government as usize, -(amount * far * 3 / divisor(g)));
        }
        // Communism's word is charged with its distance, but the divisor of the government the civ has.
        let g = i32::from(self.governments[usize::from(civ)]) + celebrating;
        let far = rules.cosmic_row(16).unwrap_or(0) as i32;
        pass.like(3, -(amount * far * 3 / divisor(g)));
    }

    /// `0x470b74..0x470bd1`, after a city's phase: `balance` is what the phase returned, its happy people
    /// less its unhappy ones.
    pub(crate) fn note_city_mood(&mut self, index: usize, balance: i32) {
        let city = &self.cities[index];
        let mut marks = 0;
        if balance == 0 && city.size as u8 as i8 > 5 {
            marks |= BALANCED;
        }
        if city.flags & 1 != 0 {
            marks |= DISORDER;
        }
        let civ = usize::from(city.owner & 15);
        if let Some(pass) = self
            .native_ai
            .as_mut()
            .and_then(|ai| ai.passes.get_mut(civ))
        {
            pass.moods |= marks;
        }
    }

    /// `0x470c9f..0x471900`, after the civ's last city.
    pub(crate) fn finish_civ_pass(&mut self, rules: &Rules, civ: u8) {
        let c = usize::from(civ);
        let Some(mut ai) = self.native_ai.take() else {
            return;
        };
        let pass = &mut ai.passes[c];
        pass.like(0, 2 * i32::from(pass.liked[1]));
        if (1..8).contains(&civ) && !self.is_human(civ) && ai.civs & (1 << civ) != 0 {
            let rates = self.computer_rates(rules, civ, &ai.tables[c].policy, ai.passes[c].moods);
            (self.science_rates[c], self.tax_rates[c]) = rates;
            ai.tally.rates += 1;
        }
        let leading = usize::from(self.research_settings.reference_civ);
        let envoys = ENVOYS
            .iter()
            .map(|&kind| i32::from(ai.tables[leading].types[kind]))
            .sum();
        self.weigh_freedom(rules, civ, envoys, &mut ai.passes[c]);
        self.native_ai = Some(ai);
    }

    /// `0x470d03..0x471173`: science and tax of a computer civ, in tenths.
    fn computer_rates(&self, rules: &Rules, civ: u8, policy: &[u8; 256], moods: u8) -> (u8, u8) {
        let c = usize::from(civ);
        let mut luxuries = 10 - i32::from(self.science_rates[c]) - i32::from(self.tax_rates[c]);
        if moods & DISORDER != 0 && luxuries < 4 {
            luxuries += 1;
        }
        if self.turn & 3 == 0 && moods == 0 && luxuries > 2 {
            luxuries -= 1;
        }
        let luxuries = luxuries.clamp(0, 4);
        let rest = 10 - luxuries;
        let mut science = self.leader_temper(rules, c).1 + (rest >> 1);
        let gold = self.treasury[c];
        science += i32::from(gold > i32::from(self.turn) + 100) + i32::from(gold > 2000);
        if gold > 8000 {
            science = rest;
        }
        // A land the civ attacks or defends, or grows on with company.
        let busy = (1..256).any(|land| {
            self.ai_state.city_landmasses[c][land] != 0
                && match policy[land] {
                    0 | 1 => true,
                    5 => self.ai_state.landmass_flags[c][land] != 0,
                    _ => false,
                }
        });
        if !busy && science < 7 {
            science += 1;
        }
        let cap = match self.governments[c] {
            0 | 1 => 6,
            2..=4 => 7,
            5 => 8,
            _ => 10,
        };
        let science = science.max(0).min(rest.min(cap));
        // Nothing is left to learn for the spaceship.
        let part = |id: usize| match rules.improvement_prereq_raw(id).map(str::trim) {
            Some(raw) if raw.eq_ignore_ascii_case("nil") => true,
            Some(raw) => rules
                .advance_slot(raw)
                .is_some_and(|a| self.knows_advance_native(civ, a)),
            None => false,
        };
        let learnt = [FUSION_POWER, LASER]
            .iter()
            .all(|&a| self.knows_advance_native(civ, a))
            && PARTS.clone().all(part);
        let science = if learnt { 0 } else { science };
        (science as u8, (rest - science) as u8)
    }

    /// `0x471173..0x4718c8`: Republic and Democracy against the leading person's civ, the leader's temper and
    /// how far behind the civ is. `envoys` are the leading civ's Diplomats and Spies.
    ///
    /// The byte `0x607770` holds a rank and is read as a civ, as elsewhere ([`WorldState::refresh_power`]).
    pub(super) fn weigh_freedom(&self, rules: &Rules, civ: u8, envoys: i32, pass: &mut CivPass) {
        let c = usize::from(civ);
        let leading = usize::from(self.research_settings.reference_civ);
        let (aggression, civilization) = self.leader_temper(rules, c);
        let knows = |advance| self.knows_advance_native(civ, advance);
        let statue = self.has_active_wonder(rules, civ, STATUE_OF_LIBERTY);
        let rank = |civ: usize| i32::from(self.ai_state.power_ranks[civ]);
        let acquired = |civ: usize| i32::from(self.research[civ].acquired);

        let incited = i32::from(self.ai_state.civ_word_1c[leading]);
        let threat = if (knows(21) || statue) && self.governments[leading] == FUNDAMENTALISM as u8 {
            incited + 1
        } else {
            0
        };
        pass.like(DEMOCRACY, (envoys + incited) * (incited + threat));
        if self.treasury[leading] > self.treasury[c] {
            pass.like(DEMOCRACY, 10);
        }
        let behind = acquired(leading) - acquired(c);
        if threat == 0 && (knows(15) || knows(31) || statue) {
            let low = aggression + 3 + i32::from(self.space_race());
            if rank(c) <= low && behind > 0 {
                pass.free(|_| 0);
            }
        }
        if aggression >= 0 {
            let person_on_top = self.human_mask >> self.power_order[7] & 1 != 0;
            if !person_on_top && (aggression == 1 || (aggression == 0 && civilization < 0)) {
                pass.free(|liked| 3 * liked / 4);
            }
            let harsh = aggression != 0 || (civilization < 0 && threat == 0);
            if harsh && !(rank(leading) - 1 > rank(c) && behind > 0) {
                let gap = 4 * (2 * aggression - civilization);
                if behind <= gap {
                    pass.free(|_| 0);
                } else if behind <= 2 * gap {
                    pass.free(|liked| liked / 2);
                }
            }
        }
        // `0x4717a9`: with a ship under way it wants to be free to fight.
        if self.computers_have_ships() && self.ship_launched(civ) && self.difficulty >= 4 {
            pass.free(|liked| liked / 2);
        }
        if self.game_flags & 0x80 != 0 && self.science_rates[c] == 0 {
            pass.liked[DEMOCRACY] = 0;
            if aggression >= 0 {
                pass.liked[REPUBLIC] = 0;
            }
        }
    }

    /// `0x5292d6` as far as a computer civ's government goes (up to `0x5294bb`). `viewer` is the person's
    /// civ, 0 without a person.
    pub(super) fn computer_government_step(&mut self, rules: &Rules, civ: u8, viewer: u8) {
        if self.resolve_anarchy(rules, civ) {
            self.change_computer_government(rules, civ, 1, viewer);
        }
        let c = usize::from(civ);
        if self.ai_state.civ_flags[c] & CHANGE_ANNOUNCED != 0 {
            let now = self.governments[c];
            self.change_computer_government(rules, civ, now, viewer);
        }
    }

    /// `0x52588e(civ, government)` with the setter `0x52522f`, for a computer civ. Whether the government changed.
    pub(super) fn change_computer_government(
        &mut self,
        rules: &Rules,
        civ: u8,
        government: u8,
        viewer: u8,
    ) -> bool {
        let c = usize::from(civ);
        if government != 0 {
            self.ai_state.civ_flags[c] |= CHOSE;
        }
        let same = self.governments[c] == government;
        if same && self.ai_state.civ_flags[c] & CHANGE_ANNOUNCED == 0 {
            return false;
        }
        let heard = self.diplomacy[usize::from(viewer)][c] & EMBASSY != 0
            || self.has_active_wonder(rules, viewer, UNITED_NATIONS)
            || self.has_active_wonder(rules, viewer, MARCO_POLO);
        if heard {
            self.ai_state.civ_flags[c] ^= CHANGE_ANNOUNCED;
            let step = if government > 3 {
                government - 1
            } else {
                government
            };
            self.tax_rates[c] = 4 - (step >> 1);
        }
        if !same {
            self.governments[c] = government;
            for row in &mut self.diplomacy {
                row[c] &= !0x10;
            }
        }
        !same
    }
}

#[cfg(test)]
mod tests;
