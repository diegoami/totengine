//! What a computer civ pays towards a city's production each turn (C06, #792): the block
//! `0x4c821f..0x4c8b58` at the end of the city production routine `0x4c6208`, from the unpatched
//! `civ2.bak` (`tools/ai_purchase_check.py`: 2,000 native contexts, evidence §Computer purchase
//! phase).
//!
//! The civ never buys an item outright as a person does. After the city's own shields went in, it
//! adds up to a budget of shields, a fraction of its gold that depends on the item and the city's
//! trouble, and pays one gold for each, less a refund that shrinks with its wealth.
//!
//! The generated `original-units-1` city pass calls this kernel after ordinary production.
//! Autoplay counts `ALMOSTWONDER` results without showing the notice.

/// Improvement number of the first wonder.
pub(crate) const FIRST_WONDER: i32 = 40;
const PALACE: i32 = 1;
/// The spaceship's three parts and Capitalization.
const SPACE_ITEMS: std::ops::Range<i32> = 36..40;
/// The unit type `0x2d`, the Nuclear Missile.
pub(crate) const NUCLEAR_MISSILE: i8 = 45;
const DISORDER: u32 = 1;
/// City flag: the city lost a defender since its last turn; `0x4c8b65` clears it.
pub(crate) const DEFENDER_LOST: u32 = 0x20;

/// The city's side of the purchase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct City {
    /// Record byte +59: a unit type, or minus an improvement number.
    pub item: i8,
    /// Shields in the box, the turn's included.
    pub stock: i16,
    pub flags: u32,
    /// Somebody's unit stands in the city (`0x57054f`).
    pub defended: bool,
    /// The civ's policy on the landmass (`0x5f7270`); 0 for a city on water.
    pub policy: u8,
    /// Shields that went into the box this turn (`-0x28`): 0 in disorder, never negative.
    pub net: i32,
    /// The city's gross shields and what its units cost (`0x65384c`, `0x6537e8`).
    pub shields: i32,
    pub support: i32,
}

/// The item's side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Item {
    /// Rules cost, in rows of `rows` shields (`0x6537fc`).
    pub cost: u8,
    pub rows: i32,
    /// A unit's role; ignored for an improvement.
    pub role: i8,
    /// Active units of this type (`0x5f6980`); only read for the Nuclear Missile.
    pub active: u8,
    /// Nobody built the wonder yet; only read for a wonder.
    pub unbuilt: bool,
    /// Wonders of this one's group of seven that the civ has (`0x5f68bf`), and the fewest and
    /// the most any human civ has (`0x6287e8`, `0x6287ec`); only read for a wonder.
    pub group: [u8; 3],
}

/// The civ's side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Buyer {
    pub gold: i32,
    /// Gold of the civ in the byte `0x607771`; this civ's own when it is that one.
    pub rival_gold: i32,
    /// Power rank (`0x607772`) of the civ in the byte `0x607770`, 0..=7.
    pub rank: u8,
    pub difficulty: u8,
    /// A human civ has a spaceship (`0x487cfd`), and the space race presses this civ
    /// (`0x5537c9`); only read for spaceship parts and Capitalization.
    pub human_ship: bool,
    pub space_race: bool,
}

/// What the purchase did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Purchase {
    pub stock: i16,
    pub gold: i32,
    /// The city will finish its wonder next turn: the `ALMOSTWONDER` notice, unless the game
    /// plays itself.
    pub almost_wonder: bool,
}

impl City {
    /// The production chooser `0x434d81(city, 99)` is asked for a new item before the purchase:
    /// the city stands empty or lost a defender.
    pub fn asks_for_a_new_item(&self) -> bool {
        !self.defended || self.flags & DEFENDER_LOST != 0
    }

    /// The improvement number, 0 for a unit.
    fn improvement(&self) -> i32 {
        (-i32::from(self.item)).max(0)
    }

    /// The civ's budget in shields before it is cut to what the item still needs. Later rules
    /// replace earlier ones.
    fn budget(&self, item: &Item, buyer: &Buyer) -> i32 {
        let gold = buyer.gold;
        let improvement = self.improvement();
        let started = self.stock != 0;
        let mut budget = 0;
        if matches!(self.policy, 0 | 1 | 4)
            && self.net != 0
            && self.item >= 0
            && i32::from(item.role) == i32::from(self.policy)
        {
            budget = gold >> 6;
        }
        if improvement >= FIRST_WONDER {
            let [own, fewest, most] = item.group.map(i32::from);
            budget = if own == 0 || own < fewest {
                gold >> 6
            } else if own <= most + 1 {
                gold >> 7
            } else {
                gold >> 8
            };
            if gold >= 2500 {
                budget <<= 1;
            }
        }
        if SPACE_ITEMS.contains(&improvement) {
            if buyer.human_ship {
                budget = gold >> 7;
            }
            if buyer.space_race {
                budget <<= 1;
            }
        }
        let unrest = self.flags & DISORDER != 0 && improvement != 0;
        let threatened = self.asks_for_a_new_item() && self.item >= 0;
        if started && (unrest || threatened || improvement == PALACE) {
            budget = gold >> 3;
        }
        if started && self.item == NUCLEAR_MISSILE && item.active == 0 {
            budget = gold >> 4;
        }
        if gold > 2000 {
            budget = budget.wrapping_add(gold >> 9);
        }
        budget
    }

    /// `0x4c82a3..0x4c8b58`, for a computer civ, after [`City::asks_for_a_new_item`] was
    /// answered. An overfull box is cut back to the item's cost and the civ is paid for it.
    pub fn purchase(&self, item: &Item, buyer: &Buyer) -> Purchase {
        let needed = i32::from(item.cost).wrapping_mul(item.rows);
        // The clamp 0x566a30(0, budget, rest): the budget is its lower bound.
        let shields = self
            .budget(item, buyer)
            .max(0)
            .min(needed - i32::from(self.stock));
        let stock = self.stock.wrapping_add(shields as i16);
        // A rank of 8 would divide by zero in the original.
        let mut refund = (i32::from(buyer.difficulty) * shields / 10)
            .checked_div(8 - i32::from(buyer.rank))
            .unwrap_or(0);
        if buyer.rival_gold < buyer.gold {
            if buyer.gold >= 1000 {
                refund /= 2;
            }
            if buyer.gold >= 2000 {
                refund = 0;
            }
        }
        Purchase {
            stock,
            gold: buyer.gold.wrapping_sub(shields - refund),
            almost_wonder: self.improvement() >= FIRST_WONDER
                && i32::from(stock) + self.shields - self.support >= needed
                && item.unbuilt,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn native_ai_purchase_vectors() {
        let (mut seen, mut paid, mut refunded, mut almost) = (0, 0, 0, 0);
        for line in include_str!("../../../docs/evidence/ai-purchase-vectors.txt")
            .lines()
            .filter(|l| l.starts_with("purchase "))
        {
            let f: HashMap<&str, &str> =
                line.split(' ').filter_map(|v| v.split_once('=')).collect();
            // `stock` and `gold` are inputs and outputs: the outputs follow the arrow.
            let (input, output) = line.split_once(" -> ").unwrap();
            let i: HashMap<&str, &str> =
                input.split(' ').filter_map(|v| v.split_once('=')).collect();
            let o: HashMap<&str, &str> = output
                .split(' ')
                .filter_map(|v| v.split_once('='))
                .collect();
            let n = |key: &str| i[key].parse::<i32>().unwrap();
            let per_civ =
                |key: &str| -> Vec<i32> { i[key].split(',').map(|v| v.parse().unwrap()).collect() };
            let owner = n("owner") as usize;
            seen += 1;
            if n("humans") >> owner & 1 != 0 {
                // A human's city never comes here.
                assert_eq!((o["events"], o["stock"]), ("-", i["stock"]), "{line}");
                assert_eq!(f["gold"], per_civ("gold")[owner].to_string(), "{line}");
                continue;
            }
            let city = |item: i32| City {
                item: item as i8,
                stock: n("stock") as i16,
                flags: n("flags") as u32,
                defended: n("unit") == 1 && n("tileowner") != 15,
                policy: if n("sea") == 1 { 0 } else { n("policy") as u8 },
                net: n("net"),
                shields: n("shields"),
                support: n("support"),
            };
            let mut events = Vec::new();
            let mut now = city(n("before"));
            if now.asks_for_a_new_item() {
                events.push("CHOOSE:1:99".to_string());
                now = city(n("item"));
            }
            let wonder = i32::from(now.item) <= -FIRST_WONDER;
            // The context's group and `built` belong to `item`; another wonder is never `before`.
            assert!(!wonder || i32::from(now.item) == n("item"));
            let ships = n("ships") & n("humans") & 0xFE;
            if SPACE_ITEMS.contains(&-i32::from(now.item)) {
                for civ in (1..8).filter(|c| n("humans") >> c & 1 != 0) {
                    events.push(format!("SHIP:{civ}"));
                    if ships >> civ & 1 != 0 {
                        break;
                    }
                }
                events.push(format!("RACE:{owner}"));
            }
            let gold = per_civ("gold");
            let got = now.purchase(
                &Item {
                    cost: n("cost") as u8,
                    rows: n("rows"),
                    role: n("role") as i8,
                    active: n("active") as u8,
                    unbuilt: n("built") == -1,
                    group: ["group", "min", "max"].map(|k| n(k) as u8),
                },
                &Buyer {
                    gold: gold[owner],
                    rival_gold: gold[n("first") as usize],
                    rank: per_civ("ranks")[n("reference") as usize] as u8,
                    difficulty: n("difficulty") as u8,
                    human_ship: ships != 0,
                    space_race: n("race") == 1,
                },
            );
            if got.almost_wonder && n("quiet") == 0 {
                events.push("ALMOSTWONDER".into());
                almost += 1;
            }
            let events = if events.is_empty() {
                "-".into()
            } else {
                events.join(";")
            };
            assert_eq!(events, o["events"], "{line}");
            assert_eq!(got.stock.to_string(), o["stock"], "{line}");
            assert_eq!(got.gold.to_string(), o["gold"], "{line}");
            paid += usize::from(got.gold < gold[owner]);
            refunded += usize::from(got.gold > gold[owner]);
        }
        assert_eq!(seen, 2000);
        assert!(paid > 500 && refunded > 50 && almost > 50);
    }
}
