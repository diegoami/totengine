//! The player interface (RG-8, v0.5.0; decision 0003).
//!
//! Every civ is driven by a [`Player`]. The player receives an
//! [`Observation`] (what its civ can see) and returns [`Order`]s. The
//! [`Game`] validates and applies each order and records it, with its
//! result, in an order log; a game replays bit-exact from its save, seed
//! and log ([`Game::replay`]).
//!
//! Fog is the engine's own rule, not decoded from the original. A civ
//! currently sees the tiles within distance 1 of its units and within the
//! 21-tile radius of its cities, and seen tiles stay seen (tile byte +4,
//! bit c).

use std::fmt;

use tot_kit::Rules;

use crate::events::EventEngine;
use crate::go_home::GoHome;
use crate::rng::{GameRng, Lcg64};
use crate::scripts::CITIES_FIRST;
use crate::yields::{CityOutput, RADIUS_DX, RADIUS_DY};
use crate::WorldState;

/// Engine client policy: a trimmed, nonempty UTF-8 name of at most 63 bytes.
/// This is not a claim about the native save's name encoding or capacity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CityName([u8; 64]);

impl CityName {
    /// The most characters a renamed city may have: the original's dialog
    /// takes 15 (`0x4ecf8a`) and its city record holds them NUL-terminated.
    pub const RECORD_CHARS: usize = 15;

    /// Whether the original's city record could hold this name: at most
    /// [`Self::RECORD_CHARS`] printable Latin-1 characters.
    pub fn fits_record(&self) -> bool {
        let name = self.as_str();
        name.chars().count() <= Self::RECORD_CHARS
            && name
                .chars()
                .all(|c| matches!(c, ' '..='~' | '\u{a0}'..='\u{ff}'))
    }

    pub fn new(name: &str) -> Result<Self, &'static str> {
        if name.is_empty()
            || name.len() > 63
            || name.trim() != name
            || name.chars().any(char::is_control)
        {
            return Err("city name must be trimmed, nonempty, at most 63 UTF-8 bytes and contain no controls");
        }
        let mut bytes = [0; 64];
        bytes[..name.len()].copy_from_slice(name.as_bytes());
        Ok(Self(bytes))
    }

    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.0[..self.0.iter().position(|&b| b == 0).unwrap()]).unwrap()
    }

    pub(crate) fn to_hex(self) -> String {
        self.as_str().bytes().map(|b| format!("{b:02x}")).collect()
    }

    pub(crate) fn from_hex(hex: &str) -> Option<Self> {
        if !hex.len().is_multiple_of(2) || hex.len() > 126 || !hex.is_ascii() {
            return None;
        }
        let bytes = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).ok())
            .collect::<Option<Vec<_>>>()?;
        Self::new(std::str::from_utf8(&bytes).ok()?).ok()
    }
}

/// Orders a player may give (decision 0003). `FoundCity` came with AI v0
/// (#75); `SetResearch` uses the per-civ research accounting (#82).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    ToggleWorker {
        city: usize,
        tile: u8,
    },
    CycleSpecialist {
        city: usize,
        slot: u8,
    },
    /// The next visit of the civ's unit loop by the original's unit AI ([`crate::native_ai`]). Only
    /// a computer civ of the policy `original-units-1` gives it.
    UnitAi,
    /// Move unit `unit` (index in [`WorldState::units`]) to a diamond
    /// neighbour; onto foreign units this is an attack.
    Move {
        unit: usize,
        to: (u16, u16),
    },
    /// Enter and capture an adjacent undefended surface city.
    OccupyCity {
        unit: usize,
        city: usize,
    },
    /// [`Order::Move`] with the human's yes to the diplomatic-incident
    /// question a treaty raises ([`crate::treatymove`]).
    MoveSure {
        unit: usize,
        to: (u16, u16),
    },
    /// [`Order::OccupyCity`] with that yes.
    OccupySure {
        unit: usize,
        city: usize,
    },
    /// Set city `city`'s build item: unit type ≥ 0, improvement `-id` < 0.
    SetProduction {
        city: usize,
        item: i8,
    },
    QuotedProduction {
        city: usize,
        quote: crate::city_production::ProductionChangeQuote,
    },
    CloseProduction {
        city: usize,
        city_id: u32,
    },
    BuyProduction {
        city: usize,
        quote: crate::city_production::HurryQuote,
    },
    /// Rename an own city (the city window's Rename, `0x4ecf8a`).
    RenameCity {
        city: usize,
        city_id: u32,
        name: CityName,
    },
    SellImprovement {
        city: usize,
        quote: crate::city_production::SaleQuote,
    },
    SetResearch {
        advance: usize,
    },
    /// Commit new science and tax shares in tenths; luxury is the remainder.
    SetRates {
        science: u8,
        tax: u8,
    },
    /// Voluntary revolution: Anarchy starts at once ([`WorldState::start_revolution`]).
    Revolution,
    /// Choose a government while in Anarchy; must be eligible (`0x525468`).
    SetGovernment {
        government: u8,
    },
    /// Found a city with settler `unit` on its tile
    /// ([`WorldState::found_city`]).
    FoundCity {
        unit: usize,
    },
    /// Human founding, atomically recorded with its explicit name.
    FoundNamedCity {
        unit: usize,
        name: CityName,
    },
    /// End this civ's turn.
    EndTurn,
    /// Spend this own unit's remaining movement for the current turn.
    SkipUnit {
        unit: usize,
    },
    /// Fortify (`F`): Fortifying now, Fortified from the owner's next turn
    /// ([`crate::unit_orders`]).
    Fortify {
        unit: usize,
    },
    /// Sleep (`S`): sentry until woken ([`crate::unit_orders`]).
    Sentry {
        unit: usize,
    },
    /// "Clear orders.": drop the unit's standing order.
    ClearOrders {
        unit: usize,
    },
    /// Disband (`Shift+D`), after the player's confirmation
    /// ([`crate::unit_orders`]).
    Disband {
        unit: usize,
    },
    /// Set Home City (`H`) in the city the unit stands in.
    SetHomeCity {
        unit: usize,
    },
    /// Settlers join the city they stand in ([`crate::join_city`]).
    JoinCity {
        unit: usize,
    },
    /// A Settlers/Engineers terrain job ([`crate::terrain_work`]): 4 fortress,
    /// 5 road/railroad, 6 irrigation, 7 mine, 8 transform, 9 pollution,
    /// 10 airbase.
    TerrainJob {
        unit: usize,
        job: u8,
    },
    /// Automate Settler (`K`): the unit AI works a person's Settlers or Engineers
    /// ([`crate::automate`]).
    Automate {
        unit: usize,
    },
    /// Go To a destination over several turns ([`crate::goto`]).
    GoTo {
        unit: usize,
        to: (u16, u16),
    },
    /// To the same place on another map ([`crate::crossing`]); in games on all maps only.
    Cross {
        unit: usize,
        map: usize,
    },
    /// To a city on another map by the Transporters of both cities ([`crate::city_transporter`]).
    CityTransport {
        unit: usize,
        city: usize,
    },
    /// Build a transporter to another map ([`crate::map_building`]); in games on all maps only.
    BuildTransporter {
        unit: usize,
        map: usize,
        kind: u8,
    },
    /// What the oldest part of the spaceship without a kind becomes ([`crate::spaceship`]).
    ShipPart {
        kind: u8,
    },
    LaunchShip,
    /// Unload (`U`, `0x549b3d`): wake the sentried land units in the stack
    /// ([`crate::transport`]).
    Unload {
        unit: usize,
    },
    /// Send home the lone envoy at `to` ([`crate::expel`]).
    Expel {
        unit: usize,
        to: (u16, u16),
    },
    /// "Make Landfall": the ship's landfall unit steps ashore to `to`
    /// ([`crate::transport`]).
    Landfall {
        unit: usize,
        to: (u16, u16),
    },
    /// Paradrop (`P`, `0x549316` then `0x4a9014`): a paratrooper in a city or
    /// on an airbase lands on `to` ([`crate::airdrop`]). `sure` is the
    /// player's yes to the diplomatic-incident question a city under treaty
    /// raises ([`crate::incident`]).
    Paradrop {
        unit: usize,
        to: (u16, u16),
        sure: bool,
    },
    /// Pillage (`Shift+P`, `0x548c61` then `0x4a35da`): the land unit destroys
    /// an improvement of its tile ([`crate::pillage`]). `choice` is the menu
    /// entry picked when the tile offers two or more (0 lets the worker
    /// choose), `sure` the player's yes to the incident question a city of
    /// another civ under treaty raises ([`crate::incident`]).
    Pillage {
        unit: usize,
        choice: u8,
        sure: bool,
    },
    /// Airlift (`L`, `0x54a474`): a land unit in a city with an Airport goes
    /// to another of the civ's Airport cities. `risk` is the player's yes to
    /// the `ENEMYFIGHTERS` question ([`crate::airdrop`]).
    Airlift {
        unit: usize,
        city: usize,
        risk: bool,
    },
    /// Help build WONDER: the caravan gives its shields to the wonder the
    /// city builds ([`crate::caravan`], `0x54bf25`).
    HelpWonder {
        unit: usize,
        city: usize,
    },
    /// Establish trade route: the caravan delivers to the city
    /// ([`crate::trade_route`], `0x4338a8`).
    EstablishRoute {
        unit: usize,
        city: usize,
    },
    /// A Diplomat or Spy's mission at the foreign city next to it, from the
    /// Spy Options menu ([`crate::diplomat`], `0x4a53ab`).
    DiplomatMission {
        unit: usize,
        city: usize,
        mission: u8,
        /// The human answered yes to the questions Steal Technology asks (an INCIDENT
        /// under a treaty, STEALHARD at a city stolen from before), see
        /// [`crate::WorldState::steal_questions`].
        sure: bool,
    },
    /// A Spy's Steal Technology with the technology picked from the list
    /// ([`crate::steal`], [`crate::WorldState::steal_list`]); `sure` as for `DiplomatMission`.
    StealSpecific {
        unit: usize,
        city: usize,
        advance: u8,
        sure: bool,
    },
    /// A Spy's Industrial Sabotage with the target picked from the improvement list
    /// ([`crate::sabotage`], [`crate::WorldState::sabotage_list`]; 0 is the production);
    /// `sure` answers the INCIDENT question and the box improvement 1 or a pick of 8 asks.
    SabotageSpecific {
        unit: usize,
        city: usize,
        target: u8,
        sure: bool,
    },
    /// Incite a Revolt, paid from its price menu ([`crate::incite`]): `choice` 1 pays the
    /// price, 2 pays twice (offered under a treaty, avoids the incident).
    InciteRevolt {
        unit: usize,
        city: usize,
        choice: u8,
    },
    /// The envoy `unit` bribes the one foreign unit on the tile `to` in the open and steps there, or
    /// a Spy sabotages it ([`crate::bribe`]).
    BribeUnit {
        unit: usize,
        to: (u16, u16),
        sabotage: bool,
    },
}

/// What applying an [`Order`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrderResult {
    CitizensSet,
    Moved,
    /// The unit had less movement left than the step costs and failed the
    /// original's partial-move roll: it stayed and lost the rest of its
    /// movement ([`crate::movement`]).
    MovementExhausted,
    /// The unit ran into a submarine it had not seen, and stopped before it ([`crate::submarines`]).
    SubmarineFound,
    /// Defer a human unit without spending any movement.
    Waited,
    /// The move was an attack; `won` = the attacker won.
    Attacked {
        won: bool,
    },
    /// The move fired a missile. SDI can intercept it without a detonation.
    MissileStrike {
        intercepted: bool,
    },
    Occupied {
        city: usize,
        razed: bool,
    },
    /// A land unit's step onto an ally's city was a rest there: the damage
    /// it healed ([`crate::treatymove`]).
    Rested(u8),
    ShipPartChosen,
    ShipLaunched,
    EnvoySentHome,
    ProductionSet,
    ProductionContextClosed,
    ProductionBought,
    CityRenamed,
    ImprovementSold(u8),
    ResearchSet,
    RatesSet,
    RevolutionStarted,
    GovernmentSet,
    /// A city was founded; its index.
    Founded(usize),
    TurnEnded,
    Skipped,
    Fortified,
    Sentried,
    OrdersCleared,
    /// Settlers have joined this city, which has this size now.
    JoinedCity {
        city: usize,
        size: u16,
    },
    /// The unit was disbanded; shields added to a city on its tile.
    Disbanded(i32),
    /// A caravan helped build a wonder: shields added, shields still needed.
    WonderHelped(i32, i32),
    /// A caravan established a trade route: the delivery bonus paid.
    RouteEstablished(i32),
    /// A Diplomat mission was carried out: the mission ([`crate::diplomat`]) and
    /// whether the unit was used up.
    MissionDone {
        mission: u8,
        used_up: bool,
        detail: crate::diplomat::Detail,
    },
    /// A foreign unit was bribed; whether the envoy then stepped onto its tile.
    Bribed {
        type_id: u8,
        gold: i32,
        moved: bool,
    },
    /// A Spy sabotaged a foreign unit; whether the Spy was lost.
    UnitSabotaged {
        type_id: u8,
        used_up: bool,
    },
    /// The unit's new home city.
    HomeCitySet(usize),
    /// A terrain job was started (and may already be complete).
    JobStarted,
    /// The unit works by itself from now on, and has worked with the movement it had.
    Automated,
    /// A Go To was set (the unit may already have arrived).
    GoToSet,
    /// Go home found no refuge in reach and changed nothing, as the
    /// original, which says nothing either (`0x4a3a6f`).
    NoRefuge,
    /// Unload woke the cargo; the unit to activate, if one can move.
    Unloaded(Option<usize>),
    /// The unit, a Trireme, was lost at sea with its cargo after this move
    /// (or after an attack it won) (#563, [`crate::losses`]).
    LostAtSea {
        after_attack: bool,
    },
    /// The unit, an air unit, ran out of fuel and crashed after this move,
    /// attack or Skip Turn (#564, [`crate::air`]).
    OutOfFuel {
        after_attack: bool,
    },
    /// The paratrooper landed (a captured city is [`OrderResult::Occupied`]).
    Paradropped,
    /// The unit destroyed an improvement of its tile.
    Pillaged,
    /// The unit was airlifted to the chosen city.
    Airlifted,
    /// The unit is on the other map.
    Crossed,
    /// An interceptor shot the airlifted unit down on its arrival.
    ShotDown,
    /// The original's unit AI ran the civ's unit `unit`; `fought` when it attacked another civ. What
    /// it saw or decided is not told.
    UnitAi {
        unit: usize,
        fought: bool,
    },
    /// The unit loop has no unit left to run this turn.
    UnitAiDone,
    /// Nothing changed; the reason says why.
    Rejected(&'static str),
}

impl Order {
    /// The person's own unit that this order takes in hand: it is automated no longer.
    fn wakes(&self) -> Option<usize> {
        match *self {
            Order::ClearOrders { unit }
            | Order::Fortify { unit }
            | Order::Sentry { unit }
            | Order::SetHomeCity { unit }
            | Order::TerrainJob { unit, .. }
            | Order::GoTo { unit, .. }
            | Order::Cross { unit, .. }
            | Order::BuildTransporter { unit, .. }
            | Order::CityTransport { unit, .. }
            | Order::Move { unit, .. }
            | Order::MoveSure { unit, .. } => Some(unit),
            _ => None,
        }
    }
}

impl Order {
    /// The unit the order is for.
    fn unit(&self) -> Option<usize> {
        match *self {
            Self::Move { unit, .. }
            | Self::OccupyCity { unit, .. }
            | Self::MoveSure { unit, .. }
            | Self::OccupySure { unit, .. }
            | Self::FoundCity { unit, .. }
            | Self::FoundNamedCity { unit, .. }
            | Self::SkipUnit { unit, .. }
            | Self::Fortify { unit, .. }
            | Self::Sentry { unit, .. }
            | Self::ClearOrders { unit, .. }
            | Self::Disband { unit, .. }
            | Self::SetHomeCity { unit, .. }
            | Self::JoinCity { unit }
            | Self::TerrainJob { unit, .. }
            | Self::Automate { unit, .. }
            | Self::GoTo { unit, .. }
            | Self::Cross { unit, .. }
            | Self::BuildTransporter { unit, .. }
            | Self::CityTransport { unit, .. }
            | Self::Unload { unit, .. }
            | Self::Landfall { unit, .. }
            | Self::Expel { unit, .. }
            | Self::Paradrop { unit, .. }
            | Self::Pillage { unit, .. }
            | Self::Airlift { unit, .. }
            | Self::HelpWonder { unit, .. }
            | Self::EstablishRoute { unit, .. }
            | Self::DiplomatMission { unit, .. }
            | Self::StealSpecific { unit, .. }
            | Self::SabotageSpecific { unit, .. }
            | Self::InciteRevolt { unit, .. }
            | Self::BribeUnit { unit, .. } => Some(unit),
            _ => None,
        }
    }

    /// The place the order names, if it names one.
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

    /// As the order log has it, with the map of the place in a game on several.
    fn logged(mut self, several: bool) -> String {
        let map = match self.place_mut() {
            Some(to) if several => crate::several_maps::take_map(to),
            _ => 0,
        };
        // The verb, the unit, x and y.
        crate::several_maps::with_map(self.to_string(), 3, map)
    }
}

impl fmt::Display for Order {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Order::Move { unit, to } => write!(f, "move {unit} {} {}", to.0, to.1),
            Order::OccupyCity { unit, city } => write!(f, "occupy {unit} {city}"),
            Order::MoveSure { unit, to } => write!(f, "move-sure {unit} {} {}", to.0, to.1),
            Order::OccupySure { unit, city } => write!(f, "occupy-sure {unit} {city}"),
            Order::SetProduction { city, item } => write!(f, "prod {city} {item}"),
            Order::QuotedProduction { city, quote } => {
                write!(f, "prod-quoted {city} {}", quote.encode())
            }
            Order::CloseProduction { city, city_id } => write!(f, "prod-close {city} {city_id}"),
            Order::BuyProduction { city, quote } => write!(f, "buy {city} {}", quote.encode()),
            Order::RenameCity {
                city,
                city_id,
                name,
            } => write!(f, "rename {city} {city_id} {}", name.to_hex()),
            Order::SellImprovement { city, quote } => write!(f, "sell {city} {}", quote.encode()),
            Order::SetResearch { advance } => write!(f, "research {advance}"),
            Order::SetRates { science, tax } => write!(f, "rates {science} {tax}"),
            Order::Revolution => write!(f, "revolution"),
            Order::SetGovernment { government } => write!(f, "government {government}"),
            Order::FoundCity { unit } => write!(f, "found {unit}"),
            Order::FoundNamedCity { unit, name } => {
                write!(f, "found-named {unit} ")?;
                for b in name.as_str().as_bytes() {
                    write!(f, "{b:02x}")?;
                }
                Ok(())
            }
            Order::ToggleWorker { city, tile } => write!(f, "worker {city} {tile}"),
            Order::CycleSpecialist { city, slot } => write!(f, "specialist {city} {slot}"),
            Order::EndTurn => write!(f, "end"),
            Order::UnitAi => write!(f, "unit-ai"),
            Order::SkipUnit { unit } => write!(f, "skip {unit}"),
            Order::Fortify { unit } => write!(f, "fortify {unit}"),
            Order::Sentry { unit } => write!(f, "sentry {unit}"),
            Order::ClearOrders { unit } => write!(f, "clear-orders {unit}"),
            Order::Disband { unit } => write!(f, "disband {unit}"),
            Order::JoinCity { unit } => write!(f, "join-city {unit}"),
            Order::SetHomeCity { unit } => write!(f, "home-city {unit}"),
            Order::TerrainJob { unit, job } => write!(f, "job {unit} {job}"),
            Order::Automate { unit } => write!(f, "automate {unit}"),
            Order::GoTo { unit, to } => write!(f, "goto {unit} {} {}", to.0, to.1),
            Order::Unload { unit } => write!(f, "unload {unit}"),
            Order::Cross { unit, map } => write!(f, "cross {unit} {map}"),
            Order::CityTransport { unit, city } => write!(f, "transport {unit} {city}"),
            Order::BuildTransporter { unit, map, kind } => {
                write!(f, "transporter {unit} {map} {kind}")
            }
            Order::ShipPart { kind } => write!(f, "ship-part {kind}"),
            Order::LaunchShip => write!(f, "launch-ship"),
            Order::Landfall { unit, to } => write!(f, "landfall {unit} {} {}", to.0, to.1),
            Order::Expel { unit, to } => write!(f, "expel {unit} {} {}", to.0, to.1),
            Order::Paradrop { unit, to, sure } => {
                write!(f, "paradrop {unit} {} {}", to.0, to.1)?;
                if *sure {
                    write!(f, " 1")?;
                }
                Ok(())
            }
            Order::Pillage { unit, choice, sure } => {
                write!(f, "pillage {unit} {choice}")?;
                if *sure {
                    write!(f, " 1")?;
                }
                Ok(())
            }
            Order::Airlift { unit, city, risk } => {
                write!(f, "airlift {unit} {city} {}", u8::from(*risk))
            }
            Order::HelpWonder { unit, city } => write!(f, "help-wonder {unit} {city}"),
            Order::EstablishRoute { unit, city } => write!(f, "establish-route {unit} {city}"),
            Order::DiplomatMission {
                unit,
                city,
                mission,
                sure,
            } => {
                write!(f, "diplomat-mission {unit} {city} {mission}")?;
                if *sure {
                    write!(f, " sure")?;
                }
                Ok(())
            }
            Order::InciteRevolt { unit, city, choice } => {
                write!(f, "incite-revolt {unit} {city} {choice}")
            }
            Order::BribeUnit { unit, to, sabotage } => {
                write!(f, "bribe-unit {unit} {} {}", to.0, to.1)?;
                if *sabotage {
                    write!(f, " sabotage")?;
                }
                Ok(())
            }
            Order::StealSpecific {
                unit,
                city,
                advance,
                sure,
            } => {
                write!(f, "steal-specific {unit} {city} {advance}")?;
                if *sure {
                    write!(f, " sure")?;
                }
                Ok(())
            }
            Order::SabotageSpecific {
                unit,
                city,
                target,
                sure,
            } => {
                write!(f, "sabotage-specific {unit} {city} {target}")?;
                if *sure {
                    write!(f, " sure")?;
                }
                Ok(())
            }
        }
    }
}

impl fmt::Display for OrderResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OrderResult::Moved => write!(f, "moved"),
            OrderResult::MovementExhausted => write!(f, "movement exhausted"),
            OrderResult::SubmarineFound => write!(f, "submarine found"),
            OrderResult::Attacked { won } => {
                write!(f, "attack {}", if *won { "won" } else { "lost" })
            }
            OrderResult::MissileStrike { intercepted } => {
                write!(
                    f,
                    "missile {}",
                    if *intercepted {
                        "intercepted"
                    } else {
                        "detonated"
                    }
                )
            }
            OrderResult::Occupied { city, razed } => {
                write!(f, "occupied {city} {}", u8::from(*razed))
            }
            OrderResult::Rested(healed) => write!(f, "rested {healed}"),
            OrderResult::ProductionSet => write!(f, "prod-set"),
            OrderResult::ProductionContextClosed => write!(f, "production-closed"),
            OrderResult::ProductionBought => write!(f, "production-bought"),
            OrderResult::CityRenamed => write!(f, "city-renamed"),
            OrderResult::ImprovementSold(id) => write!(f, "improvement-sold {id}"),
            OrderResult::ResearchSet => write!(f, "research-set"),
            OrderResult::RatesSet => write!(f, "rates-set"),
            OrderResult::RevolutionStarted => write!(f, "revolution-started"),
            OrderResult::EnvoySentHome => write!(f, "envoy-sent-home"),
            OrderResult::GovernmentSet => write!(f, "government-set"),
            OrderResult::Founded(c) => write!(f, "founded {c}"),
            OrderResult::TurnEnded => write!(f, "ended"),
            OrderResult::Skipped => write!(f, "skipped"),
            OrderResult::Fortified => write!(f, "fortified"),
            OrderResult::Sentried => write!(f, "sentried"),
            OrderResult::OrdersCleared => write!(f, "orders-cleared"),
            OrderResult::Crossed => write!(f, "crossed"),
            OrderResult::ShipPartChosen => write!(f, "ship part chosen"),
            OrderResult::ShipLaunched => write!(f, "ship launched"),
            OrderResult::JoinedCity { city, size } => write!(f, "joined-city {city} {size}"),
            OrderResult::Disbanded(shields) => write!(f, "disbanded {shields}"),
            OrderResult::WonderHelped(added, left) => write!(f, "wonder-helped {added} {left}"),
            OrderResult::RouteEstablished(gold) => write!(f, "route-established {gold}"),
            OrderResult::Bribed {
                type_id,
                gold,
                moved,
            } => write!(f, "bribed {type_id} {gold} {}", u8::from(*moved)),
            OrderResult::UnitSabotaged { type_id, used_up } => {
                write!(f, "unit-sabotaged {type_id} {}", u8::from(*used_up))
            }
            OrderResult::MissionDone {
                mission,
                used_up,
                detail,
            } => {
                use crate::diplomat::Detail;
                write!(f, "mission-done {mission} {}", u8::from(*used_up))?;
                match detail {
                    Detail::None => Ok(()),
                    Detail::Declined => write!(f, " declined"),
                    Detail::NothingToSteal => write!(f, " nothing-to-steal"),
                    Detail::Foiled { defender } => write!(f, " foiled {defender}"),
                    Detail::Caught => write!(f, " caught"),
                    Detail::Stolen { advance, escaped } => {
                        write!(f, " stolen {advance} {}", u8::from(*escaped))
                    }
                    Detail::ListEmpty { escaped } => {
                        write!(f, " list-empty {}", u8::from(*escaped))
                    }
                    Detail::Sabotaged { target, escaped } => {
                        write!(f, " sabotaged {target} {}", u8::from(*escaped))
                    }
                    Detail::Poisoned { escaped } => write!(f, " poisoned {}", u8::from(*escaped)),
                    Detail::Incited { paid, escaped } => {
                        write!(f, " incited {paid} {}", u8::from(*escaped))
                    }
                    Detail::IncitePrevented(why) => write!(f, " incite-prevented {why:?}"),
                    Detail::Planted {
                        killed,
                        cities,
                        war,
                    } => write!(f, " planted {killed} {cities} {}", u8::from(*war)),
                }
            }
            OrderResult::HomeCitySet(city) => write!(f, "home-city-set {city}"),
            OrderResult::JobStarted => write!(f, "job-started"),
            OrderResult::Automated => write!(f, "automated"),
            OrderResult::GoToSet => write!(f, "goto-set"),
            OrderResult::NoRefuge => write!(f, "no-refuge"),
            OrderResult::Unloaded(Some(unit)) => write!(f, "unloaded {unit}"),
            OrderResult::Unloaded(None) => write!(f, "unloaded -"),
            OrderResult::LostAtSea { after_attack } => {
                write!(
                    f,
                    "lost-at-sea{}",
                    if *after_attack { " after-attack" } else { "" }
                )
            }
            OrderResult::OutOfFuel { after_attack } => {
                write!(
                    f,
                    "out-of-fuel{}",
                    if *after_attack { " after-attack" } else { "" }
                )
            }
            OrderResult::Paradropped => write!(f, "paradropped"),
            OrderResult::Pillaged => write!(f, "pillaged"),
            OrderResult::Airlifted => write!(f, "airlifted"),
            OrderResult::ShotDown => write!(f, "shot-down"),
            OrderResult::Waited => write!(f, "waited"),
            OrderResult::UnitAi { unit, fought } => {
                write!(f, "unit-ai {unit}{}", if *fought { " fought" } else { "" })
            }
            OrderResult::UnitAiDone => write!(f, "unit-ai-done"),
            OrderResult::CitizensSet => write!(f, "citizens-set"),
            OrderResult::Rejected(why) => write!(f, "rejected {}", why.replace(' ', "_")),
        }
    }
}

impl Order {
    pub(crate) fn parse(s: &str) -> Option<Order> {
        let f: Vec<&str> = s.split_whitespace().collect();
        match f.as_slice() {
            ["unit-ai"] => Some(Order::UnitAi),
            ["move", u, x, y] => Some(Order::Move {
                unit: u.parse().ok()?,
                to: (x.parse().ok()?, y.parse().ok()?),
            }),
            ["occupy", u, c] => Some(Order::OccupyCity {
                unit: u.parse().ok()?,
                city: c.parse().ok()?,
            }),
            ["move-sure", u, x, y] => Some(Order::MoveSure {
                unit: u.parse().ok()?,
                to: (x.parse().ok()?, y.parse().ok()?),
            }),
            ["occupy-sure", u, c] => Some(Order::OccupySure {
                unit: u.parse().ok()?,
                city: c.parse().ok()?,
            }),
            ["prod", c, i] => Some(Order::SetProduction {
                city: c.parse().ok()?,
                item: i.parse().ok()?,
            }),
            ["prod-quoted", city, terms @ ..] => Some(Order::QuotedProduction {
                city: city.parse().ok()?,
                quote: crate::city_production::ProductionChangeQuote::decode(terms)?,
            }),
            ["prod-close", city, id] => Some(Order::CloseProduction {
                city: city.parse().ok()?,
                city_id: id.parse().ok()?,
            }),
            ["rename", city, id, name] => Some(Order::RenameCity {
                city: city.parse().ok()?,
                city_id: id.parse().ok()?,
                name: CityName::from_hex(name)?,
            }),
            ["buy", city, terms @ ..] => Some(Order::BuyProduction {
                city: city.parse().ok()?,
                quote: crate::city_production::HurryQuote::decode(terms)?,
            }),
            ["sell", city, terms @ ..] => Some(Order::SellImprovement {
                city: city.parse().ok()?,
                quote: crate::city_production::SaleQuote::decode(terms)?,
            }),
            ["research", a] => Some(Order::SetResearch {
                advance: a.parse().ok()?,
            }),
            ["revolution"] => Some(Order::Revolution),
            ["government", g] => Some(Order::SetGovernment {
                government: g.parse().ok()?,
            }),
            ["rates", s, t] => Some(Order::SetRates {
                science: s.parse().ok()?,
                tax: t.parse().ok()?,
            }),
            ["found", u] => Some(Order::FoundCity {
                unit: u.parse().ok()?,
            }),
            ["found-named", u, name] => Some(Order::FoundNamedCity {
                unit: u.parse().ok()?,
                name: CityName::from_hex(name)?,
            }),
            ["worker", city, tile] => Some(Order::ToggleWorker {
                city: city.parse().ok()?,
                tile: tile.parse().ok()?,
            }),
            ["specialist", city, slot] => Some(Order::CycleSpecialist {
                city: city.parse().ok()?,
                slot: slot.parse().ok()?,
            }),
            ["end"] => Some(Order::EndTurn),
            ["skip", u] => Some(Order::SkipUnit {
                unit: u.parse().ok()?,
            }),
            ["fortify", u] => Some(Order::Fortify {
                unit: u.parse().ok()?,
            }),
            ["sentry", u] => Some(Order::Sentry {
                unit: u.parse().ok()?,
            }),
            ["clear-orders", u] => Some(Order::ClearOrders {
                unit: u.parse().ok()?,
            }),
            ["disband", u] => Some(Order::Disband {
                unit: u.parse().ok()?,
            }),
            ["join-city", u] => Some(Order::JoinCity {
                unit: u.parse().ok()?,
            }),
            ["home-city", u] => Some(Order::SetHomeCity {
                unit: u.parse().ok()?,
            }),
            ["job", u, j] => Some(Order::TerrainJob {
                unit: u.parse().ok()?,
                job: j.parse().ok()?,
            }),
            ["automate", u] => Some(Order::Automate {
                unit: u.parse().ok()?,
            }),
            ["cross", u, map] => Some(Order::Cross {
                unit: u.parse().ok()?,
                map: map.parse().ok()?,
            }),
            ["transport", u, city] => Some(Order::CityTransport {
                unit: u.parse().ok()?,
                city: city.parse().ok()?,
            }),
            ["transporter", u, map, kind] => Some(Order::BuildTransporter {
                unit: u.parse().ok()?,
                map: map.parse().ok()?,
                kind: kind.parse().ok()?,
            }),
            ["ship-part", kind] => Some(Order::ShipPart {
                kind: kind.parse().ok()?,
            }),
            ["launch-ship"] => Some(Order::LaunchShip),
            ["unload", u] => Some(Order::Unload {
                unit: u.parse().ok()?,
            }),
            ["expel", u, x, y] => Some(Order::Expel {
                unit: u.parse().ok()?,
                to: (x.parse().ok()?, y.parse().ok()?),
            }),
            ["landfall", u, x, y] => Some(Order::Landfall {
                unit: u.parse().ok()?,
                to: (x.parse().ok()?, y.parse().ok()?),
            }),
            ["goto", u, x, y] => Some(Order::GoTo {
                unit: u.parse().ok()?,
                to: (x.parse().ok()?, y.parse().ok()?),
            }),
            ["paradrop", u, x, y] => Some(Order::Paradrop {
                unit: u.parse().ok()?,
                to: (x.parse().ok()?, y.parse().ok()?),
                sure: false,
            }),
            ["paradrop", u, x, y, "1"] => Some(Order::Paradrop {
                unit: u.parse().ok()?,
                to: (x.parse().ok()?, y.parse().ok()?),
                sure: true,
            }),
            ["pillage", u, c] => Some(Order::Pillage {
                unit: u.parse().ok()?,
                choice: c.parse().ok()?,
                sure: false,
            }),
            ["pillage", u, c, "1"] => Some(Order::Pillage {
                unit: u.parse().ok()?,
                choice: c.parse().ok()?,
                sure: true,
            }),
            ["help-wonder", u, c] => Some(Order::HelpWonder {
                unit: u.parse().ok()?,
                city: c.parse().ok()?,
            }),
            ["establish-route", u, c] => Some(Order::EstablishRoute {
                unit: u.parse().ok()?,
                city: c.parse().ok()?,
            }),
            ["diplomat-mission", u, c, m] => Some(Order::DiplomatMission {
                unit: u.parse().ok()?,
                city: c.parse().ok()?,
                mission: m.parse().ok()?,
                sure: false,
            }),
            ["sabotage-specific", u, c, a] => Some(Order::SabotageSpecific {
                unit: u.parse().ok()?,
                city: c.parse().ok()?,
                target: a.parse().ok()?,
                sure: false,
            }),
            ["sabotage-specific", u, c, a, "sure"] => Some(Order::SabotageSpecific {
                unit: u.parse().ok()?,
                city: c.parse().ok()?,
                target: a.parse().ok()?,
                sure: true,
            }),
            ["steal-specific", u, c, a] => Some(Order::StealSpecific {
                unit: u.parse().ok()?,
                city: c.parse().ok()?,
                advance: a.parse().ok()?,
                sure: false,
            }),
            ["steal-specific", u, c, a, "sure"] => Some(Order::StealSpecific {
                unit: u.parse().ok()?,
                city: c.parse().ok()?,
                advance: a.parse().ok()?,
                sure: true,
            }),
            ["bribe-unit", u, x, y, rest @ ..] => Some(Order::BribeUnit {
                unit: u.parse().ok()?,
                to: (x.parse().ok()?, y.parse().ok()?),
                sabotage: match rest {
                    [] => false,
                    ["sabotage"] => true,
                    _ => return None,
                },
            }),
            ["incite-revolt", u, c, k] => Some(Order::InciteRevolt {
                unit: u.parse().ok()?,
                city: c.parse().ok()?,
                choice: k.parse().ok()?,
            }),
            ["diplomat-mission", u, c, m, "sure"] => Some(Order::DiplomatMission {
                unit: u.parse().ok()?,
                city: c.parse().ok()?,
                mission: m.parse().ok()?,
                sure: true,
            }),
            ["airlift", u, c, r] => Some(Order::Airlift {
                unit: u.parse().ok()?,
                city: c.parse().ok()?,
                risk: match *r {
                    "0" => false,
                    "1" => true,
                    _ => return None,
                },
            }),
            _ => None,
        }
    }
}

/// One unit as an observer sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitView {
    pub index: usize,
    pub type_id: u8,
    pub owner: u8,
    pub x: u16,
    pub y: u16,
    /// Own units only: moves left (thirds); 0 for foreign units.
    pub moves_left: u32,
    pub veteran: bool,
}

/// One city as an observer sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CityView {
    pub index: usize,
    pub name: String,
    pub owner: u8,
    pub x: u16,
    pub y: u16,
    pub size: u16,
    /// Own cities only: build item, shield box and output.
    pub building: Option<i8>,
    pub shield_box: Option<u16>,
    pub output: Option<CityOutput>,
}

/// Current economic inputs available only for this player's own cities.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CityEconomyView {
    pub index: usize,
    pub food_surplus: i32,
    pub net_shields: i32,
    pub finance: crate::finance::CityFinance,
    pub happy: i32,
    pub unhappy: i32,
    pub upkeep: i32,
    pub buildings: [u8; 5],
    pub growth_block: Option<u8>,
    pub available_improvements: Vec<u8>,
    /// The unit types this city may build, where a scenario's scripts decide that; `None` where the rules alone do.
    pub scripted_units: Option<Vec<usize>>,
}

/// One seen tile (decision 0003): terrain and its static features.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TileView {
    pub terrain: u8,
    pub river: bool,
    /// The special-suppression bit (tile byte +0 `0x40`); see
    /// [`crate::yields::special`] for the resource itself.
    pub special: bool,
    pub road: bool,
    pub rail: bool,
}

/// What a person sees at a glance besides, for a player that asks for it ([`Player::looks_closer`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Closer {
    /// The damage of each unit in sight that has any, by slot: the bar on its shield.
    pub damage: Vec<(usize, u8)>,
    /// The known cities that show walls ([`crate::city_look`]), by slot.
    pub walled: Vec<usize>,
    /// The known cities that are objectives, by slot, and what each counts for.
    pub objectives: Vec<(usize, i32)>,
    /// What finishing the item in production would cost in each own city, by slot.
    pub hurry: Vec<(usize, crate::city_production::HurryQuote)>,
    /// In the open only the beaten defender dies ([`crate::totpp`]).
    pub dies_alone: bool,
    /// What each building of each own city that may still sell one this turn would bring.
    pub sales: Vec<(usize, Vec<crate::city_production::SaleQuote>)>,
    /// What a city asks a Diplomat of ours that stands beside it and can still act: unit, city, gold.
    pub asks: Vec<(usize, usize, i32)>,
    /// The civs we have a treaty with that forbids to harm them.
    pub friends: Vec<u8>,
    /// Our unit types whose death ends the game, as the scenario tells the person ([`EventEngine::vital`]).
    pub vital: Vec<u8>,
}

/// What a person can find out of the ways to other maps, for a player that asks ([`Player::looks_across`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Across {
    /// The transporters on known tiles, the place with its map in it, and the map each leads to.
    pub sites: Vec<((u16, u16), usize)>,
    /// The own units asked about that can cross now from where they stand, by slot, and to which maps.
    pub open: Vec<(usize, Vec<usize>)>,
}

impl Observation {
    /// Where [`Observation::seen`] keeps the tile, on whatever map it is; `None` off the board.
    pub fn index(&self, x: i32, y: i32) -> Option<usize> {
        let (w2, h, tiles) = (self.w2.into(), self.h.into(), self.seen.len());
        crate::several_maps::tile_index(w2, h, tiles, x, y).filter(|_| (x ^ y) & 1 == 0)
    }

    /// The tile a step by (dx, dy) leads to, over the seam where the world has none.
    pub fn beside(&self, at: (u16, u16), (dx, dy): (i32, i32)) -> Option<(u16, u16)> {
        let (x, y) = (self.wrap_x(i32::from(at.0) + dx), i32::from(at.1) + dy);
        self.index(x, y).map(|_| (x as u16, y as u16))
    }

    /// The original's x correction `0x566ae2` for this observation's world:
    /// one step past either edge comes back by the width when it wraps.
    pub fn wrap_x(&self, x: i32) -> i32 {
        let w2 = i32::from(self.w2);
        if !self.wraps {
            x
        } else if x < 0 {
            x + w2
        } else if x >= w2 {
            x - w2
        } else {
            x
        }
    }
}

/// What civ `civ` knows at the moment of the call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observation {
    pub civ: u8,
    pub turn: i16,
    /// The public date: the number and how it reads
    /// ([`crate::calendar::date_text`]); `None` for an unlocated scenario
    /// calendar.
    pub date: Option<(i32, crate::calendar::DateStyle)>,
    pub treasury: i32,
    pub government: u8,
    pub techs: tot_kit::KnownAdvances,
    /// Whether a unit can be built that the rules give to an advance nobody has the name of.
    pub units_of_nobodys_advance: bool,
    pub research: crate::research::ResearchView,
    /// Own leader and public setup inputs for research policy. These carry no
    /// foreign knowledge, reputation, treaties or landmass caches.
    pub leader_id: i16,
    pub research_flags: u16,
    pub scenario_flags: Option<u16>,
    /// Own wonder hosts, indexed by wonder ID; foreign hosts are absent.
    pub own_wonders: [Option<usize>; 28],
    /// Logical x range and height of the map.
    pub w2: u16,
    pub h: u16,
    /// Per stored tile (index `y * w2/2 + x/2`): what the civ knows of it,
    /// `None` where it has never seen it.
    pub seen: Vec<Option<TileView>>,
    /// Tile byte +1 (`0x04` irrigation, `0x08` mine, `0x0c` farmland, `0x10`
    /// road, `0x20` rail, `0x40` fortress, `0x42` airbase, `0x80` pollution)
    /// for each tile in `seen`, 0 elsewhere; live, like `seen`'s road/rail.
    /// Kept out of [`TileView`] so checkpoint knowledge fingerprints stay
    /// unchanged (#560).
    pub improvements: Vec<u8>,
    /// Whether the world wraps east-west (game-flags `0x8000` clear; #565).
    pub wraps: bool,
    /// The civs a human plays (`[0x60765b]`, public to every civ and read by
    /// the original AI's pillage block, [`crate::pillage::AiPillage`]).
    pub human_mask: u8,
    pub units: Vec<UnitView>,
    /// The civ's own visible units' order bytes (0xff none, 1 fortifying,
    /// 2 fortified; other values are not decoded), keyed by unit slot.
    /// Foreign orders stay hidden, as before this field existed.
    pub unit_orders: Vec<(usize, u8)>,
    /// The viewer's own civilization name at its owner slot (the plural the
    /// original's unit panel shows, e.g. "Spanish"); foreign slots stay empty,
    /// so seeing a unit does not disclose an opponent's nationality.
    pub civ_names: Vec<String>,
    pub cities: Vec<CityView>,
    pub city_economy: Vec<CityEconomyView>,
    /// Effective maintenance fees for ordinary improvements under this civ's
    /// mechanics mask, government and exemptions; indexed by improvement ID.
    pub improvement_upkeep: [i32; 36],
    /// The result of this player's previous order this turn, if any.
    pub last_result: Option<OrderResult>,
    /// The parts of a move `moves_left` counts ([`WorldState::movement_parts`]).
    pub movement_parts: u32,
    /// Only for a player that asks ([`Player::looks_closer`]).
    pub closer: Option<Closer>,
    /// Only for a player that asks, in a game on several maps ([`Player::looks_across`]).
    pub across: Option<Across>,
    /// What a land unit's step costs along each way ([`WorldState::ways`]).
    pub ways: crate::totpp::ways::Ways,
}

/// A player: given what its civ sees, the next order. The driver calls
/// [`Player::act`] until it returns [`Order::EndTurn`] (or an engine
/// action cap is reached).
pub trait Player {
    fn act(&mut self, obs: &Observation) -> Order;

    /// An order the player gives without looking, after the `last` one's result: the driver then
    /// builds no observation. Such orders do not count towards the action cap, so a player may give
    /// only those that come to an end by themselves ([`Order::UnitAi`]).
    fn blind(&mut self, _last: Option<&OrderResult>) -> Option<Order> {
        None
    }

    /// Whether the next [`Player::act`] of this turn may read what the civ's cities bring in
    /// ([`Observation::city_economy`], [`CityView::output`]). They are most of the work of an observation; for a player
    /// that says no they are left out.
    fn reads_economy(&self, _turn: i16) -> bool {
        true
    }

    /// The game plays by these corrections from now on ([`WorldState::corrections`]).
    fn corrected(&mut self, _rules: &Rules, _corrections: u64) {}

    /// A scenario's scripts have changed the rules: what the player keeps of them is read again.
    fn learn_rules(&mut self, _rules: &Rules) {}

    /// Whether the observation carries [`Closer`].
    fn looks_closer(&self) -> bool {
        false
    }

    /// Whether the observation tells of the ways to other maps ([`Across`]), and whether for this own unit.
    fn looks_across(&self, _turn: i16, _unit: usize) -> bool {
        false
    }

    /// How many orders the player may give a turn.
    fn action_cap(&self) -> usize {
        ACTION_CAP
    }

    /// A player of the same kind as it was built, with none of what it has seen or done since:
    /// the player of a new tribe in the same slot.
    fn fresh(&self) -> Box<dyn Player>;
}

/// Engine guard against a player that never ends its turn.
pub const ACTION_CAP: usize = 200;

#[cfg(test)]
thread_local! {
    /// The slot of a unit that shows its civ nothing (`native_staged_visits`).
    pub(crate) static UNSEEING: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

impl WorldState {
    /// Shared production legality for command validation and human pickers.
    pub fn can_set_production(&self, rules: &Rules, civ: u8, city: usize, item: i8) -> bool {
        let own = |c: &crate::City| c.city_id != 0 && c.owner & 15 == u16::from(civ);
        if !self.cities.get(city).is_some_and(own) {
            return false;
        }
        let by_rules = self.can_build_by_rules(rules, civ, city, item);
        self.scripts_let_build(city, item.into(), by_rules)
    }

    /// [`Self::can_set_production`] for an order: the scenario's scripts are asked anew.
    fn may_set_production(&self, rules: &Rules, civ: u8, city: usize, item: i8) -> bool {
        let own = |c: &crate::City| c.city_id != 0 && c.owner & 15 == u16::from(civ);
        self.cities.get(city).is_some_and(own) && {
            let by_rules = self.can_build_by_rules(rules, civ, city, item);
            self.scripts_let_build_now(city, item.into(), by_rules)
        }
    }

    /// The same by the rules alone, whatever a scenario's scripts say.
    pub fn can_build_by_rules(&self, rules: &Rules, civ: u8, city: usize, item: i8) -> bool {
        let c = &self.cities[city];
        if let Some(unit) = self.unit_item(item) {
            self.can_build_unit_at(rules, civ, c.y, unit) && !self.too_far_inland(rules, city, unit)
        } else {
            let id = -(item as i32) as usize;
            if self.has_ships() && crate::spaceship::ROWS.contains(&id) {
                return (self.is_human(civ) || self.builds_ships(civ))
                    && self.may_build_ship(civ)
                    && rules.improvement_cost(id).is_some()
                    && self.knows(rules, civ, rules.improvement_prereq_raw(id));
            }
            (1..68).contains(&id)
                && rules.improvement_cost(id).is_some()
                && if id < 40 {
                    !c.has_building(id)
                } else {
                    self.wonders[id - 40] == -1
                }
                && self.knows(rules, civ, rules.improvement_prereq_raw(id))
        }
    }

    /// The tiles one unit sees: its own and the eight round it, and with extended sight (type flag 1) the sixteen beyond,
    /// from the air all of them, else those of the unit's own element (`0x41f906..0x41f951`, [`FAR_SIGHT`]).
    fn sight_of<'a>(
        &'a self,
        rules: &Rules,
        sees_far: &impl Fn(u8) -> bool,
        u: &'a crate::Unit,
    ) -> impl Iterator<Item = usize> + 'a {
        let far = self.corrections & FAR_SIGHT != 0 && sees_far(u.type_id);
        let domain = match far {
            true => rules.unit_domain(usize::from(u.type_id)).unwrap_or(0),
            false => 0,
        };
        let place = move |(k, &(dx, dy)): (usize, &(i32, i32))| {
            let near = k < 8 || (dx, dy) == (0, 0);
            if !near && !far {
                return None;
            }
            let y = u16::try_from(i32::from(u.y) + dy).ok()?;
            let i = (self.map).stored_index(self.column(i32::from(u.x) + dx) as u16, y)?;
            let ocean = self.map.terrain[i] & 15 == 10;
            (near || domain == 1 || ocean == (domain == 2)).then_some(i)
        };
        crate::refresh::SIGHT.iter().enumerate().filter_map(place)
    }

    /// The tiles a civ sees now: what its units see ([`Self::sight_of`]) and the city radius of its cities.
    pub(crate) fn visible_indices(&self, rules: &Rules, civ: u8) -> Vec<usize> {
        let mut seen = vec![false; self.map.terrain.len()];
        self.each_visible(rules, civ, |i| seen[i] = true);
        let seen = seen.iter().enumerate();
        seen.filter_map(|(i, &s)| s.then_some(i)).collect()
    }

    /// The same in no order, and some more than once.
    fn each_visible(&self, rules: &Rules, civ: u8, mut see: impl FnMut(usize)) {
        if self.map.stored_w == 0 {
            return;
        }
        let sees_far = rules.types_with_flag(EXTENDED_SIGHT);
        for u in self.units.iter().filter(|u| u.id != 0 && u.owner == civ) {
            self.sight_of(rules, &sees_far, u).for_each(&mut see);
        }
        for c in self
            .cities
            .iter()
            .filter(|c| c.city_id != 0 && (c.owner & 0x0F) as u8 == civ)
        {
            for k in 0..21 {
                let (x, y) = (c.x as i32 + RADIUS_DX[k], c.y as i32 + RADIUS_DY[k]);
                if let Some(i) = u16::try_from(y)
                    .ok()
                    .and_then(|y| self.map.stored_index(self.column(x) as u16, y))
                {
                    see(i);
                }
            }
        }
    }

    pub fn reveal(&mut self, rules: &Rules, civ: u8) {
        let bit = 1u8 << (civ & 7);
        #[cfg(test)]
        let blind = UNSEEING
            .get()
            .map(|k| std::mem::take(&mut self.units[k].id));
        let mut visible = std::mem::take(&mut self.map.visible);
        let mut seen = vec![false; visible.len()];
        self.each_visible(rules, civ, |i| {
            visible[i] |= bit;
            seen[i] = true;
        });
        self.map.visible = visible;
        self.note_submarines(rules, civ, &seen);
        #[cfg(test)]
        if let (Some(k), Some(id)) = (UNSEEING.get(), blind) {
            self.units[k].id = id;
        }
    }

    /// Whether the civ sees this tile now: one of [`Self::visible_indices`].
    pub(crate) fn sees_now(&self, rules: &Rules, civ: u8, x: u16, y: u16) -> bool {
        let Some(tile) = self.map.stored_index(x, y) else {
            // Off the map there is nothing to see but what stands there with one's own.
            let own = |u: &crate::Unit| u.id != 0 && u.owner == civ && (u.x, u.y) == (x, y);
            return self.units.iter().any(own);
        };
        let sees_far = rules.types_with_flag(EXTENDED_SIGHT);
        // No unit sees farther than four columns and rows, round a world that wraps too.
        let round = (2 * self.map.stored_w) as u16;
        let close = |u: &crate::Unit| {
            let across = u.x.abs_diff(x);
            u.y.abs_diff(y) <= 4 && (across <= 4 || across + 4 >= round)
        };
        self.units
            .iter()
            .filter(|u| u.id != 0 && u.owner == civ && close(u))
            .any(|u| self.sight_of(rules, &sees_far, u).any(|i| i == tile))
            || self.cities.iter().any(|c| {
                c.city_id != 0
                    && (c.owner & 0x0F) as u8 == civ
                    && (0..21).any(|k| {
                        self.column(c.x as i32 + RADIUS_DX[k]) == x as i32
                            && c.y as i32 + RADIUS_DY[k] == y as i32
                    })
            })
    }

    /// The observation of `civ` (decision 0003).
    pub fn observe(&self, rules: &Rules, civ: u8, last: Option<OrderResult>) -> Observation {
        self.observe_with(rules, civ, last, true, true)
    }

    /// The same without what the civ's cities make.
    pub(crate) fn observe_places(
        &self,
        rules: &Rules,
        civ: u8,
        last: Option<OrderResult>,
    ) -> Observation {
        self.observe_with(rules, civ, last, false, false)
    }

    /// The same for the one who watches a game: a scenario's scripts are not asked what a city may build, because a script
    /// can take long over it and nobody here orders anything.
    pub(crate) fn observe_watched(
        &self,
        rules: &Rules,
        civ: u8,
        last: Option<OrderResult>,
    ) -> Observation {
        self.observe_with(rules, civ, last, true, false)
    }

    /// The observation `player` is given for its next order.
    pub(crate) fn observe_for(
        &self,
        rules: &Rules,
        civ: u8,
        last: Option<OrderResult>,
        player: &dyn Player,
        events: Option<&EventEngine>,
    ) -> Observation {
        let mut seen = self.observe_with(rules, civ, last, player.reads_economy(self.turn), true);
        if player.looks_closer() {
            let mut closer = self.look_closer(rules, &seen);
            if let Some(events) = events {
                let civ = &self.event_civ_names()[usize::from(civ)];
                closer.vital = events.vital(&rules.unit_names(), civ);
            }
            seen.closer = Some(closer);
        }
        let asks = |u: &&UnitView| u.owner == civ && player.looks_across(self.turn, u.index);
        if self.map.maps() > 1 && seen.units.iter().any(|u| asks(&u)) {
            let units: Vec<usize> = seen.units.iter().filter(asks).map(|u| u.index).collect();
            seen.across = Some(self.look_across(rules, &seen, &units));
        }
        seen
    }

    fn look_closer(&self, rules: &Rules, seen: &Observation) -> Closer {
        let hurt = |u: &UnitView| {
            let damage = self.units[u.index].damage;
            (damage > 0).then_some((u.index, damage))
        };
        let own = seen.cities.iter().filter(|c| c.owner == seen.civ);
        let sales = |c: &CityView| {
            let quotes: Vec<_> = (2..35)
                .filter_map(|id| self.sale_price(rules, seen.civ, c.index, id).ok())
                .collect();
            (!quotes.is_empty()).then_some((c.index, quotes))
        };
        let envoys = (seen.units.iter())
            .filter(|u| u.owner == seen.civ && u.moves_left > 0)
            .filter(|u| rules.unit_role(u.type_id.into()) == Some(crate::character::ENVOY));
        let mut asks = Vec::new();
        for u in envoys {
            for c in seen.cities.iter().filter(|c| c.owner != seen.civ) {
                let beside = self.adjacent((u.x, u.y), (c.x, c.y));
                if beside && self.diplomat_target(rules, u.index, (c.x, c.y)) == Some(c.index) {
                    let price = self.incite_price(u.index, c.index).ok();
                    asks.extend(price.map(|p| (u.index, c.index, p)));
                }
            }
        }
        Closer {
            sales: own.clone().filter_map(sales).collect(),
            asks,
            friends: (1..8)
                .filter(|&civ| civ != seen.civ && self.forbids_harm(seen.civ, civ))
                .collect(),
            damage: seen.units.iter().filter_map(hurt).collect(),
            walled: (seen.cities.iter().map(|c| c.index))
                .filter(|&c| self.cities[c].has_building(8))
                .collect(),
            objectives: (seen.cities.iter())
                .map(|c| (c.index, crate::victory::worth(&self.cities[c.index])))
                .filter(|&(_, worth)| worth > 0)
                .collect(),
            hurry: own
                .filter_map(|c| Some((c.index, self.hurry_price(rules, seen.civ, c.index).ok()?)))
                .collect(),
            dies_alone: self.dies_alone(rules),
            vital: Vec::new(),
        }
    }

    fn observe_with(
        &self,
        rules: &Rules,
        civ: u8,
        last: Option<OrderResult>,
        economy: bool,
        ask_scripts: bool,
    ) -> Observation {
        let bit = 1u8 << (civ & 7);
        let c = civ as usize;
        // The tiles [`WorldState::sees_now`] answers yes for, found once.
        let seen_now = self.visible_indices(rules, civ);
        let sees = |x: u16, y: u16| {
            match self.map.stored_index(x, y).filter(|_| (x ^ y) & 1 == 0) {
                Some(i) => seen_now.binary_search(&i).is_ok(),
                // No tile of the map, as in small test worlds.
                None => self.sees_now(rules, civ, x, y),
            }
        };
        let visible: Vec<(usize, &crate::Unit)> = self
            .units
            .iter()
            .enumerate()
            .filter(|(i, u)| {
                u.id != 0 && (u.owner == civ || sees(u.x, u.y) && !self.hides(rules, civ, *i))
            })
            .collect();
        let units: Vec<UnitView> = visible
            .iter()
            .map(|(i, u)| UnitView {
                index: *i,
                type_id: u.type_id,
                owner: u.owner,
                x: u.x,
                y: u.y,
                moves_left: if u.owner == civ { u.moves_left } else { 0 },
                veteran: u.veteran,
            })
            .collect();
        let unit_orders = visible
            .iter()
            .filter(|(_, u)| u.owner == civ)
            .map(|(i, u)| (*i, u.orders))
            .collect();
        // Whom the economy of the own cities asks about: the civ's units, and whoever stands in one of the cities.
        let mut home = vec![false; self.map.terrain.len()];
        for k in (self.cities.iter()).filter(|k| economy && k.city_id != 0) {
            if let Some(i) = self.map.stored_index(k.x, k.y) {
                home[i] |= (k.owner & 0x0F) as u8 == civ;
            }
        }
        let concerned: Vec<&crate::Unit> = (self.units.iter())
            .filter(|_| economy)
            .filter(|u| {
                let at = self.map.stored_index(u.x, u.y);
                u.id != 0 && (u.owner == civ || at.is_none_or(|i| home[i]))
            })
            .collect();
        let concerned = || concerned.iter().copied();
        let cities: Vec<_> = self
            .cities
            .iter()
            .enumerate()
            .filter(|(_, k)| {
                let own = (k.owner & 0x0F) as u8 == civ;
                k.city_id != 0
                    && (own
                        || self
                            .map
                            .stored_index(k.x, k.y)
                            .is_some_and(|i| self.map.visible[i] & bit != 0))
            })
            .map(|(i, k)| {
                let own = (k.owner & 0x0F) as u8 == civ;
                CityView {
                    index: i,
                    name: k.name.clone(),
                    owner: (k.owner & 0x0F) as u8,
                    x: k.x,
                    y: k.y,
                    size: k.size,
                    building: own.then_some(k.building),
                    shield_box: own.then_some(k.shield_box),
                    output: (own && economy).then(|| {
                        let support = self.unit_support_among(rules, i, concerned());
                        self.city_output_paying(rules, i, support)
                    }),
                }
            })
            .collect();
        let improvement_upkeep = std::array::from_fn(|id| {
            if self.human_mask & bit != 0 && self.governments[c] != 0 {
                self.improvement_upkeep(rules, civ, id)
            } else {
                0
            }
        });
        // Prerequisites are civ-wide. Resolve the tree once per observation,
        // rather than reparsing it for every candidate in every own city.
        let tree = crate::research::TechTree::of(rules);
        let available: [bool; 36] = std::array::from_fn(|id| {
            rules.improvement_cost(id).is_some()
                && match rules.improvement_prereq_raw(id) {
                    None | Some("nil") => true,
                    Some("no") => false,
                    Some(raw) => {
                        self.nobodys_advance(&tree, raw)
                            || tree.by_abbrev(raw).is_some_and(|t| {
                                self.techs[c]
                                    .get(t / 8)
                                    .is_some_and(|b| b & (1 << (t % 8)) != 0)
                            })
                    }
                }
        });
        let city_economy = cities
            .iter()
            .filter(|k| economy && k.owner == civ)
            .map(|k| {
                let city = &self.cities[k.index];
                let output = k.output.unwrap();
                let net_shields =
                    output.shields - self.unit_support_among(rules, k.index, concerned());
                let finance =
                    self.split_city_trade(rules, k.index, output.trade, net_shields.max(0));
                let mood =
                    self.city_happiness_stages_among(rules, k.index, finance.luxuries, concerned())
                        [4];
                let settlers = concerned()
                    .filter(|u| {
                        u.id != 0
                            && u.owner == civ
                            && u.home as usize == k.index
                            && rules.unit_role(u.type_id as usize) == Some(5)
                    })
                    .count() as i32;
                CityEconomyView {
                    index: k.index,
                    food_surplus: output.food
                        - city.size as i32 * rules.cosmic_food_per_citizen() as i32
                        - settlers * rules.cosmic_settler_food(self.governments[c] > 2) as i32,
                    net_shields,
                    finance,
                    happy: mood.happy,
                    unhappy: mood.unhappy,
                    upkeep: (1..36)
                        .filter(|&id| city.has_building(id))
                        .map(|id| improvement_upkeep[id])
                        .sum(),
                    buildings: city.buildings,
                    growth_block: self
                        .city_growth_context(rules, k.index)
                        .and_then(|v| v.blocking_improvement()),
                    available_improvements: (2..36)
                        .filter(|&id| {
                            let own = !city.has_building(id) && available[id];
                            if ask_scripts {
                                self.scripts_let_build(k.index, -(id as i32), own)
                            } else {
                                own
                            }
                        })
                        .map(|id| id as u8)
                        .collect(),
                    scripted_units: (ask_scripts && self.has_scripts()).then(|| {
                        let types = 0..rules.unit_names().len();
                        types
                            .filter(|&t| {
                                let own = self.can_build_unit_at(rules, civ, city.y, t);
                                self.scripts_let_build(k.index, t as i32, own)
                            })
                            .collect()
                    }),
                }
            })
            .collect();
        Observation {
            civ,
            turn: self.turn,
            date: self.date(),
            treasury: self.treasury.get(c).copied().unwrap_or(0),
            government: self.governments.get(c).copied().unwrap_or(0),
            techs: self.techs.get(c).copied().unwrap_or([0; 32]),
            units_of_nobodys_advance: self.units_of_nobodys_advance(rules),
            research: self.observe_research_in(rules, &tree, civ),
            leader_id: self.ai_state.leader_ids.get(c).copied().unwrap_or(-1),
            research_flags: self.research_settings.flags,
            scenario_flags: self.ai_state.scenario_flags,
            own_wonders: self.wonders.map(|host| {
                usize::try_from(host).ok().filter(|&i| {
                    self.cities
                        .get(i)
                        .is_some_and(|city| city.city_id != 0 && city.owner == u16::from(civ))
                })
            }),
            w2: (2 * self.map.stored_w) as u16,
            h: self.map.stored_h as u16,
            seen: (0..self.map.terrain.len())
                .map(|i| {
                    (self.map.visible[i] & bit != 0).then(|| TileView {
                        terrain: self.map.terrain[i],
                        river: self.map.river[i],
                        special: self.map.special[i],
                        road: self.map.road[i],
                        rail: self.map.rail[i],
                    })
                })
                .collect(),
            improvements: (0..self.map.terrain.len())
                .map(|i| {
                    if self.map.visible[i] & bit != 0 {
                        self.map.improvements[i]
                    } else {
                        0
                    }
                })
                .collect(),
            wraps: self.wraps(),
            human_mask: self.human_mask,
            units,
            unit_orders,
            civ_names: {
                let mut names = vec![String::new(); 8];
                names[usize::from(civ).min(7)] = self.civ_name(civ);
                names
            },
            cities,
            city_economy,
            improvement_upkeep,
            last_result: last,
            movement_parts: self.movement_parts(rules),
            closer: None,
            across: None,
            ways: self.ways(rules),
        }
    }

    pub(crate) fn knows(&self, rules: &Rules, civ: u8, raw: Option<&str>) -> bool {
        match raw {
            None | Some("nil") => true,
            Some("no") => false,
            Some(abbrev) => {
                let tree = crate::research::TechTree::of(rules);
                self.nobodys_advance(&tree, abbrev)
                    || tree.by_abbrev(abbrev).is_some_and(|t| {
                        self.techs
                            .get(civ as usize)
                            .and_then(|b| b.get(t >> 3))
                            .is_some_and(|b| b >> (t & 7) & 1 != 0)
                    })
            }
        }
    }

    /// The loss incident `0x4a411a(civ, victim)` with the engine's answers (the boxes are
    /// answered "no" and the unported callees, the senate, are not run: see
    /// [`crate::incident::Loss`]) and the treaty-break consequences `0x44af04` it calls.
    pub(crate) fn apply_loss_incident(
        &mut self,
        rules: &Rules,
        civ: u8,
        victim: u8,
        rand: &mut dyn FnMut() -> u32,
    ) {
        let ctx = crate::incident::LossContext {
            senate_off: self.research_settings.flags & 0x80 != 0
                && self.ai_state.scenario_flags.unwrap_or(0) & 1 != 0,
            ..Default::default()
        };
        let incident = self.loss_incident(civ, victim, &ctx, rand);
        for step in &incident.steps {
            if step.starts_with("44af04:") {
                self.treaty_break_with_cascade(rules, civ, victim, -1);
            }
        }
    }

    /// What follows a Diplomat or Spy mission: the loss incident a lost thief raises, then the
    /// result the order reports.
    fn finish_mission(
        &mut self,
        rules: &Rules,
        civ: u8,
        result: Result<crate::diplomat::Outcome, &'static str>,
    ) -> OrderResult {
        let out = match result {
            Ok(out) => out,
            Err(why) => return OrderResult::Rejected(why),
        };
        if let Some(victim) = out.incident {
            let mut rng = std::mem::replace(&mut self.combat_rng, crate::combat::CrtRand::new(0));
            self.apply_loss_incident(rules, civ, victim, &mut || rng.rand());
            self.combat_rng = rng;
        }
        OrderResult::MissionDone {
            mission: out.mission,
            used_up: out.used_up,
            detail: out.detail,
        }
    }

    /// Validate and apply one order of `civ` (decision 0003).
    /// The tile beside it that an order has `civ`'s unit step onto, whatever comes of the step.
    fn steps_onto(&self, civ: u8, order: Order) -> Option<(usize, (u16, u16))> {
        let place = |city: usize| self.cities.get(city).map(|c| (c.x, c.y));
        let (unit, to) = match order {
            Order::Move { unit, to }
            | Order::MoveSure { unit, to }
            | Order::BribeUnit { unit, to, .. } => (unit, to),
            Order::OccupyCity { unit, city }
            | Order::OccupySure { unit, city }
            | Order::EstablishRoute { unit, city, .. }
            | Order::HelpWonder { unit, city, .. }
            | Order::DiplomatMission { unit, city, .. }
            | Order::StealSpecific { unit, city, .. }
            | Order::SabotageSpecific { unit, city, .. }
            | Order::InciteRevolt { unit, city, .. } => (unit, place(city)?),
            _ => return None,
        };
        let u = self
            .units
            .get(unit)
            .filter(|u| u.id != 0 && u.owner == civ)?;
        (u.moves_left != 0 && self.adjacent((u.x, u.y), to)).then_some((unit, to))
    }

    pub fn apply_order(
        &mut self,
        rules: &Rules,
        mut events: Option<&mut EventEngine>,
        civ: u8,
        order: Order,
    ) -> OrderResult {
        if self.game_over.is_some() {
            return OrderResult::Rejected("game over");
        }
        // The owner's turn-start order pass precedes its first order of the
        // round, so order-log replay repeats it at the same point.
        self.begin_civ_turn(rules, civ);
        self.enter_cities(rules, events.as_deref_mut());
        if self.terrain_closed {
            if let Some((unit, to)) = self.steps_onto(civ, order) {
                if self.refuse_closed(rules, unit, to) {
                    return OrderResult::Rejected(crate::movement::CLOSED_REFUSED);
                }
            }
        }
        if let Some((unit, to)) = self.steps_onto(civ, order) {
            if self.runs_into(rules, unit, to) {
                return OrderResult::SubmarineFound;
            }
        }
        match order {
            Order::UnitAi => self.run_unit_ai(rules, events, civ),
            Order::Fortify { unit } => match self.fortify_unit(rules, civ, unit) {
                Ok(()) => OrderResult::Fortified,
                Err(why) => OrderResult::Rejected(why),
            },
            Order::Sentry { unit } => match self.sentry_unit(rules, civ, unit) {
                Ok(()) => OrderResult::Sentried,
                Err(why) => OrderResult::Rejected(why),
            },
            Order::ClearOrders { unit } => match self.clear_unit_orders(civ, unit) {
                Ok(()) => OrderResult::OrdersCleared,
                Err(why) => OrderResult::Rejected(why),
            },
            Order::Disband { unit } => match self.disband_unit(rules, civ, unit) {
                Ok(shields) => OrderResult::Disbanded(shields),
                Err(why) => OrderResult::Rejected(why),
            },
            Order::JoinCity { unit } => match self.join_city(rules, civ, unit) {
                Ok((city, size)) => OrderResult::JoinedCity { city, size },
                Err(why) => OrderResult::Rejected(why),
            },
            Order::SetHomeCity { unit } => match self.rehome_unit(rules, civ, unit) {
                Ok(city) => OrderResult::HomeCitySet(city),
                // Outside a city the original runs go-home `0x4a3a6f`: the
                // nearest refuge, not the home city ([`crate::go_home`]).
                Err("not in a city") => match self.go_home(rules, unit) {
                    GoHome::Going(_) => OrderResult::GoToSet,
                    GoHome::Skipped => OrderResult::Skipped,
                    GoHome::Nothing => OrderResult::NoRefuge,
                },
                Err(why) => OrderResult::Rejected(why),
            },
            Order::GoTo { unit, to } => match self.start_goto(rules, civ, unit, to) {
                Ok(()) => match self.enter_cities(rules, events) {
                    Some(taken @ OrderResult::Occupied { .. }) => taken,
                    _ => OrderResult::GoToSet,
                },
                Err(why) => OrderResult::Rejected(why),
            },
            Order::Cross { unit, map } => match self.cross_to(rules, civ, unit, map) {
                Ok(()) => OrderResult::Crossed,
                Err(why) => OrderResult::Rejected(why),
            },
            Order::Unload { unit } => match self.units.get(unit) {
                Some(u) if u.id != 0 && u.owner == civ => {
                    OrderResult::Unloaded(self.unload_stack(rules, unit))
                }
                _ => OrderResult::Rejected("not your unit"),
            },
            Order::Expel { unit, to } => match self.units.get(unit) {
                Some(u) if u.id != 0 && u.owner == civ => {
                    if self.expel(rules, unit, to) {
                        OrderResult::EnvoySentHome
                    } else {
                        OrderResult::Rejected("nobody there can be sent home")
                    }
                }
                _ => OrderResult::Rejected("not your unit"),
            },
            Order::Landfall { unit, to } => {
                match self.units.get(unit) {
                    Some(u) if u.id != 0 && u.owner == civ => {}
                    _ => return OrderResult::Rejected("not your unit"),
                }
                match self.make_landfall(rules, unit, to.0, to.1) {
                    Some(out) => {
                        self.reveal(rules, civ);
                        if out.moved {
                            OrderResult::Moved
                        } else if out.exhausted {
                            OrderResult::MovementExhausted
                        } else {
                            OrderResult::Rejected("move refused")
                        }
                    }
                    None => OrderResult::Rejected("no unit can make landfall"),
                }
            }
            Order::Paradrop { unit, to, sure } => {
                match self.units.get(unit) {
                    Some(u) if u.id != 0 && u.owner == civ => {}
                    _ => return OrderResult::Rejected("not your unit"),
                }
                match self.paradrop_ready(rules, unit) {
                    Ok(()) => self.paradrop_called(rules, events, civ, unit, to, sure),
                    Err(why) => OrderResult::Rejected(why),
                }
            }
            Order::Pillage { unit, choice, sure } => {
                match self.units.get(unit) {
                    Some(u) if u.id != 0 && u.owner == civ => {}
                    _ => return OrderResult::Rejected("not your unit"),
                }
                match self.pillage(rules, unit, choice, sure) {
                    Ok(_) => OrderResult::Pillaged,
                    Err(why) => OrderResult::Rejected(why),
                }
            }
            Order::Airlift { unit, city, risk } => {
                match self.units.get(unit) {
                    Some(u) if u.id != 0 && u.owner == civ => {}
                    _ => return OrderResult::Rejected("not your unit"),
                }
                match self.airlift(rules, unit, city, risk) {
                    Ok(crate::airdrop::Airlifted::Arrived) => {
                        self.reveal(rules, civ);
                        OrderResult::Airlifted
                    }
                    Ok(crate::airdrop::Airlifted::ShotDown) => OrderResult::ShotDown,
                    Err(why) => OrderResult::Rejected(why),
                }
            }
            Order::HelpWonder { unit, city } => {
                match self.caravan_help_wonder(rules, civ, unit, city) {
                    Ok(help) => OrderResult::WonderHelped(help.added, help.remaining),
                    Err(why) => OrderResult::Rejected(why),
                }
            }
            Order::DiplomatMission {
                unit,
                city,
                mission,
                sure,
            } => {
                let result = self.diplomat_mission(rules, civ, unit, city, mission, sure);
                self.finish_mission(rules, civ, result)
            }
            Order::StealSpecific {
                unit,
                city,
                advance,
                sure,
            } => {
                let result = self.diplomat_steal_specific(rules, civ, unit, city, advance, sure);
                self.finish_mission(rules, civ, result)
            }
            Order::SabotageSpecific {
                unit,
                city,
                target,
                sure,
            } => {
                let result = self.diplomat_sabotage_specific(rules, civ, unit, city, target, sure);
                self.finish_mission(rules, civ, result)
            }
            Order::InciteRevolt { unit, city, choice } => {
                let result = self.incite_order(rules, civ, unit, city, choice);
                self.finish_mission(rules, civ, result)
            }
            Order::BribeUnit { unit, to, sabotage } => {
                self.bribe_order(rules, events, civ, unit, to, sabotage)
            }
            Order::EstablishRoute { unit, city } => {
                match self.establish_route(rules, civ, unit, city) {
                    Ok(delivery) => OrderResult::RouteEstablished(delivery.revenue),
                    Err(why) => OrderResult::Rejected(why),
                }
            }
            Order::TerrainJob { unit, job } => {
                match self.start_terrain_job(rules, civ, unit, job) {
                    Ok(()) => OrderResult::JobStarted,
                    Err(refusal) => OrderResult::Rejected(refusal.message()),
                }
            }
            Order::CityTransport { unit, city } => match self.go_by_city(rules, civ, unit, city) {
                Ok(()) => OrderResult::Crossed,
                Err(why) => OrderResult::Rejected(why),
            },
            Order::BuildTransporter { unit, map, kind } => {
                match self.start_transporter(rules, civ, unit, (map, kind)) {
                    Ok(()) => OrderResult::JobStarted,
                    Err(refusal) => OrderResult::Rejected(refusal.message()),
                }
            }
            Order::ShipPart { kind } => {
                match self.choose_ship_part(rules, civ, usize::from(kind)) {
                    Ok(()) => OrderResult::ShipPartChosen,
                    Err(why) => OrderResult::Rejected(why),
                }
            }
            Order::LaunchShip => match self.order_launch(rules, civ) {
                Ok(()) => OrderResult::ShipLaunched,
                Err(why) => OrderResult::Rejected(why),
            },
            Order::Automate { unit } => match self.automate_order(rules, civ, unit) {
                Ok(()) => OrderResult::Automated,
                Err(why) => OrderResult::Rejected(why),
            },
            Order::ToggleWorker { city, tile } => {
                match self.edit_citizen(rules, civ, city, tile, false) {
                    Ok(()) => OrderResult::CitizensSet,
                    Err(why) => OrderResult::Rejected(why),
                }
            }
            Order::CycleSpecialist { city, slot } => {
                match self.edit_citizen(rules, civ, city, slot, true) {
                    Ok(()) => OrderResult::CitizensSet,
                    Err(why) => OrderResult::Rejected(why),
                }
            }
            Order::EndTurn => {
                if self.production_context.is_some_and(|c| c.civ == civ) {
                    self.production_context = None;
                }
                OrderResult::TurnEnded
            }
            Order::SkipUnit { unit } => {
                if !self
                    .units
                    .get(unit)
                    .is_some_and(|u| u.id != 0 && u.owner == civ)
                {
                    return OrderResult::Rejected("not your unit");
                }
                // Skip Turn is the move in place: an air unit takes its fuel
                // check (#564).
                if self.skip_turn(rules, unit) == Some(crate::air::Landing::Crashed) {
                    return OrderResult::OutOfFuel {
                        after_attack: false,
                    };
                }
                OrderResult::Skipped
            }
            Order::SetResearch { advance } => {
                let available = if civ < 8 && self.human_mask & (1 << civ) != 0 {
                    self.human_research_candidates(rules, civ)
                } else {
                    self.observe_research(rules, civ).available
                };
                if !available.contains(&advance) {
                    return OrderResult::Rejected("cannot research");
                }
                self.research[civ as usize].target = advance as i16;
                if self.free_research[civ as usize] > 0 {
                    self.free_research[civ as usize] -= 1;
                    self.grant_advance_with_rules(rules, civ, advance);
                }
                OrderResult::ResearchSet
            }
            Order::SetRates { science, tax } => match self.set_rates(rules, civ, science, tax) {
                Ok(()) => OrderResult::RatesSet,
                Err(why) => OrderResult::Rejected(why),
            },
            Order::Revolution => match self.start_revolution(rules, civ) {
                Ok(()) => OrderResult::RevolutionStarted,
                Err(why) => OrderResult::Rejected(why),
            },
            Order::SetGovernment { government } => {
                if self.governments.get(civ as usize) != Some(&0) {
                    return OrderResult::Rejected("not in anarchy");
                }
                if !self.eligible_governments(rules, civ).contains(&government) {
                    return OrderResult::Rejected("government is not available");
                }
                self.set_government(rules, civ, government);
                OrderResult::GovernmentSet
            }
            Order::FoundCity { unit } | Order::FoundNamedCity { unit, .. } => {
                if self
                    .units
                    .get(unit)
                    .is_none_or(|u| u.id == 0 || u.owner != civ)
                {
                    return OrderResult::Rejected("not your unit");
                }
                match self.found_city(rules, unit) {
                    Ok(c) => {
                        if let Order::FoundNamedCity { name, .. } = order {
                            self.cities[c].name = name.as_str().to_owned();
                        }
                        self.reveal(rules, civ);
                        if matches!(order, Order::FoundNamedCity { .. })
                            && self.human_mask & (1 << civ) != 0
                        {
                            // Human founding enters city management with allocated
                            // citizens; inspection itself remains entirely inert.
                            self.refresh_city_totals(rules, c, false);
                        }
                        OrderResult::Founded(c)
                    }
                    Err(why) => OrderResult::Rejected(why),
                }
            }
            Order::OccupyCity { unit, city } | Order::OccupySure { unit, city } => {
                if self
                    .units
                    .get(unit)
                    .is_none_or(|u| u.id == 0 || u.owner != civ)
                {
                    return OrderResult::Rejected("not your unit");
                }
                if let Some(c) = self.cities.get(city) {
                    // A human's capture of a treaty civ's city asks the incident check (#564).
                    let at = (c.x, c.y);
                    let sure = matches!(order, Order::OccupySure { .. });
                    if let Err(why) = self.step_treaty(rules, unit, at, sure) {
                        return OrderResult::Rejected(why);
                    }
                }
                let name = self.cities.get(city).map(|c| c.name.clone());
                match self.occupy_city(rules, events.as_deref_mut(), unit, city) {
                    Ok(out) => {
                        if !out.razed {
                            if let Some(events) = events {
                                let ctx = crate::events::Ctx {
                                    city: name,
                                    attacker: Some(self.civ_name(out.new_owner).to_owned()),
                                    defender: Some(self.civ_name(out.old_owner).to_owned()),
                                    turn: Some(self.turn as i32),
                                    ..Default::default()
                                };
                                self.fire_event(rules, events, "CITYTAKEN", &ctx);
                            }
                        }
                        self.reveal(rules, civ);
                        OrderResult::Occupied {
                            city,
                            razed: out.razed,
                        }
                    }
                    Err(crate::capture::ENTRY_EXHAUSTED) => OrderResult::MovementExhausted,
                    Err(why) => OrderResult::Rejected(why),
                }
            }
            Order::QuotedProduction { city, quote } => {
                match self.change_quoted_production(rules, civ, city, quote) {
                    Ok(()) => OrderResult::ProductionSet,
                    Err(why) => OrderResult::Rejected(why),
                }
            }
            Order::CloseProduction { city, city_id } => {
                match self.close_production_context(civ, city, city_id) {
                    Ok(()) => OrderResult::ProductionContextClosed,
                    Err(why) => OrderResult::Rejected(why),
                }
            }
            Order::RenameCity {
                city,
                city_id,
                name,
            } => match self.rename_city(civ, city, city_id, name) {
                Ok(()) => OrderResult::CityRenamed,
                Err(why) => OrderResult::Rejected(why),
            },
            Order::BuyProduction { city, quote } => {
                match self.buy_production(rules, civ, city, quote) {
                    Ok(()) => OrderResult::ProductionBought,
                    Err(why) => OrderResult::Rejected(why),
                }
            }
            Order::SellImprovement { city, quote } => {
                match self.sell_improvement(rules, civ, city, quote) {
                    Ok(()) => OrderResult::ImprovementSold(quote.improvement),
                    Err(why) => OrderResult::Rejected(why),
                }
            }
            Order::SetProduction { city, item } => {
                let Some(c) = self.cities.get(city) else {
                    return OrderResult::Rejected("no such city");
                };
                if c.city_id == 0 {
                    return OrderResult::Rejected("no such city");
                }
                if (c.owner & 0x0F) as u8 != civ {
                    return OrderResult::Rejected("not your city");
                }
                let ok = self.may_set_production(rules, civ, city, item);
                if !ok {
                    return OrderResult::Rejected("cannot build");
                }
                self.cities[city].building = item;
                OrderResult::ProductionSet
            }
            Order::Move { unit, to } | Order::MoveSure { unit, to } => {
                let sure = matches!(order, Order::MoveSure { .. });
                let Some(u) = self.units.get(unit) else {
                    return OrderResult::Rejected("no such unit");
                };
                if u.id == 0 || u.owner != civ {
                    return OrderResult::Rejected("not your unit");
                }
                if u.moves_left == 0 {
                    return OrderResult::Rejected("no moves left");
                }
                if !self.adjacent((u.x, u.y), to) {
                    return OrderResult::Rejected("not adjacent");
                }
                // A caravan's step onto a city that takes the route at once
                // (`0x54cf62`, before the attack and rest branches, #566).
                if let Some(city) = self.caravan_route_on_step(rules, unit, to) {
                    return match self.establish_route(rules, civ, unit, city) {
                        Ok(delivery) => OrderResult::RouteEstablished(delivery.revenue),
                        Err(why) => OrderResult::Rejected(why),
                    };
                }
                // A Diplomat's step onto a foreign city is a mission
                // (`0x54d0ef`): the human picks it from the menu
                // (`Order::DiplomatMission`), a computer civ chooses.
                if let Some(city) = self.diplomat_target(rules, unit, to) {
                    if self.is_human(civ) {
                        return OrderResult::Rejected("choose a mission for the diplomat");
                    }
                    let mission = self.computer_diplomat_choice(unit, city);
                    let result = self.apply_diplomat_mission(
                        rules,
                        unit,
                        city,
                        mission,
                        crate::diplomat::Answers {
                            run_incident: true,
                            ..crate::diplomat::Answers::SURE
                        },
                    );
                    return self.finish_mission(rules, civ, result);
                }
                // A step onto an ally's city is a rest (`0x54d1ca`, #564).
                if let Some(healed) = self.allied_rest(rules, unit, to) {
                    return OrderResult::Rested(healed);
                }
                // A unit never just walks into an undefended enemy city: the
                // capture is `OccupyCity`, which the clients and MCP `occupy`
                // send (#640). A defended city is an attack, as before.
                let foreign_city = self
                    .city_at(to.0, to.1)
                    .is_some_and(|c| (self.cities[c].owner & 0x0F) as u8 != civ);
                let defended = self
                    .units
                    .iter()
                    .any(|o| o.id != 0 && (o.x, o.y) == to && o.owner != civ);
                if foreign_city && !defended && self.occupy_refused(rules, unit, to.0, to.1) {
                    // The original's OCCUPY (#564).
                    return OrderResult::Rejected("only ground units may occupy an enemy city");
                }
                if foreign_city
                    && !defended
                    && !self.missile_strike_applies(rules, unit, to.0, to.1)
                {
                    return OrderResult::Rejected("undefended enemy city: occupy it instead");
                }
                if defended && self.submarine_refused(rules, unit, to.0, to.1) {
                    // The original's refusal has no words.
                    return OrderResult::Rejected("submarines cannot attack units on land");
                }
                if defended && self.air_attack_refused(rules, unit, to.0, to.1) {
                    // The original's FIGHTER (#564).
                    return OrderResult::Rejected("only Fighters may attack enemy air units");
                }
                if defended && !self.may_attack_again(rules, unit) {
                    return OrderResult::Rejected(
                        "this unit has made all its attacks of this turn",
                    );
                }
                // A human's attack asks the incident check (#564).
                if let Err(why) = self.step_treaty(rules, unit, to, sure) {
                    return OrderResult::Rejected(why);
                }
                self.others_attack(rules, unit, to);

                let out = match events {
                    Some(ev) => self.move_unit_with_events(rules, ev, unit, to.0, to.1).0,
                    None => self.step_unit(rules, unit, to.0, to.1),
                };
                self.reveal(rules, civ);
                if !out.lost_at_sea.is_empty() {
                    return OrderResult::LostAtSea {
                        after_attack: out.battle.is_some(),
                    };
                }
                if out.landing == Some(crate::air::Landing::Crashed) {
                    return OrderResult::OutOfFuel {
                        after_attack: out.battle.is_some(),
                    };
                }
                if out.zone_refused {
                    // The original's ZOC (`0x54cda7`, #803).
                    return OrderResult::Rejected(crate::movement::ZONE_REFUSED);
                }
                if out.exhausted {
                    return OrderResult::MovementExhausted;
                }
                if let Some(strike) = out.strike {
                    return OrderResult::MissileStrike {
                        intercepted: strike.intercepted_by.is_some(),
                    };
                }
                let amphib = !out.moved
                    && out.battle.is_none()
                    && self.attack_from_ship_refused(rules, unit)
                    && self
                        .units
                        .iter()
                        .any(|o| o.id != 0 && (o.x, o.y) == to && o.owner != civ);
                if amphib {
                    return OrderResult::Rejected("ground units must land before attacking");
                }
                match (out.moved, &out.battle) {
                    (_, Some(b)) => OrderResult::Attacked {
                        won: b.outcome.attacker_won,
                    },
                    (true, None) => OrderResult::Moved,
                    (false, None) => OrderResult::Rejected("move refused"),
                }
            }
        }
    }

    /// Civs that still have a unit or a city (barbarians excluded).
    pub fn living_civs(&self) -> Vec<u8> {
        (1..8u8)
            .filter(|&c| {
                self.units.iter().any(|u| u.id != 0 && u.owner == c)
                    || self
                        .cities
                        .iter()
                        .any(|k| k.city_id != 0 && (k.owner & 0x0F) as u8 == c)
            })
            .collect()
    }
}

const NEIGHBOURS: [(i32, i32); 8] = [
    (1, -1),
    (2, 0),
    (1, 1),
    (0, 2),
    (-1, 1),
    (-2, 0),
    (-1, -1),
    (0, -2),
];

/// FNV-1a 64-bit, for the save fingerprint in the log header.
pub(crate) fn fnv64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// A game in progress: the world, its rules and events, a player per civ
/// and the order log (decision 0003).
#[derive(Clone)]
pub struct Game {
    pub world: WorldState,
    pub rules: Rules,
    pub events: Option<EventEngine>,
    /// Those of the Original game, until it asks for them ([`STANDARD_EVENTS`]).
    pub(crate) standard_events: Option<EventEngine>,
    /// Index = civ; `None` = no player (the civ only sits through turns).
    pub players: Vec<Option<Box<dyn Player>>>,
    /// The players of restarted tribes, seated by [`Game::play_turn`] in the next round.
    pub(crate) heirs: Vec<Option<Box<dyn Player>>>,
    pub(crate) log: String,
    /// A scenario file has begun, whose first turn's events nobody has asked for yet
    /// ([`Game::run_opening_events`]).
    pub(crate) opening: bool,
    /// The deadline of a scenario, once it has been reached.
    pub(crate) deadline: Option<crate::deadline::Deadline>,
    /// The leaders' groups of advances as the scenario's file has them.
    pub(crate) filed_groups: Option<tot_kit::LeaderGroups>,
    /// How its unit types go from map to map, as the scenario's file has it ([`crate::filed`]).
    pub(crate) filed_transports: Vec<[u16; 4]>,
    /// The player whom the scenario's file names, and the civ that begins this round where not the first does
    /// ([`crate::first_round`]); 0 for none.
    pub(crate) about: u8,
    pub(crate) begins: u8,
    /// The maps' own resources in a file of ToTPP's, for a game with scripts ([`WorldState::resource_at`]).
    pub(crate) filed_resources: crate::scripts::Resources,
    /// The original's end conditions ([`crate::victory`]).
    pub(crate) end: crate::victory::EndState,
    /// What each civ knew of a flat world over its edge as the game began ([`crate::movement::FLAT_EDGES`]).
    pub(crate) over_the_edge: [Vec<usize>; 8],
    /// Everybody has looked round as the game began, which a saved turn that goes on does without.
    pub(crate) looked_round: bool,
    /// It begins from a save made in the middle of a turn: whoever had that turn has begun it already.
    pub(crate) resumed: bool,
    /// The world was made here, not read from a file.
    pub(crate) generated: bool,
    /// The civs whose players have yet to hear of the rules that scripts have changed (bit n = civ n).
    pub(crate) rules_news: u8,
    /// What each civ last saw of the foreign cities, for the players that look ([`crate::recall`]).
    pub(crate) recall: crate::recall::Recall,
}

/// The correction ([`WorldState::corrections`]) by which units with extended sight see two tiles far. Without it every unit
/// sees its eight neighbours. A game whose Rules have such units asks for it.
pub(crate) const FAR_SIGHT: u64 = 1 << 38;
/// The correction by which the Original game on a generated world runs its `Events.txt`, as the original does: whoever finds the
/// fifth future advance wins by chance. Its games ran none before, so a new one asks for it.
pub(crate) const STANDARD_EVENTS: u64 = 1 << 43;
/// The bit of the type flag "two space visibility".
const EXTENDED_SIGHT: u32 = 0;

impl Game {
    /// Boot an engine-designed fresh world, without any reference save.
    /// The generated log binds setup versions, canonical Rules and initial
    /// state. It is separate from the existing save-backed log format.
    pub fn generated(config: crate::newgame::NewGameConfig, rules: Rules) -> Result<Game, String> {
        Self::generated_with_human(config, rules, None, None)
    }

    /// The same with the `Events.txt` of its kind ([`crate::kinds`]). Those of the Original game wait for
    /// [`STANDARD_EVENTS`]; a modpack's rules have their own, which never played without.
    pub fn generated_with_events(
        config: crate::newgame::NewGameConfig,
        rules: Rules,
        events: Option<EventEngine>,
    ) -> Result<Game, String> {
        Self::generated_with_human(config, rules, events, None)
    }

    #[cfg(test)]
    pub(crate) fn generated_human(
        config: crate::newgame::NewGameConfig,
        rules: Rules,
        human: u8,
    ) -> Result<Game, String> {
        Self::generated_human_with_events(config, rules, None, human)
    }

    pub(crate) fn generated_human_with_events(
        config: crate::newgame::NewGameConfig,
        rules: Rules,
        events: Option<EventEngine>,
        human: u8,
    ) -> Result<Game, String> {
        if !config.slots(&rules)?.contains(&human)
            || config.tribe_slot(&rules).is_some_and(|slot| slot != human)
        {
            return Err("human civilization is outside the generated setup".into());
        }
        Self::generated_with_human(config, rules, events, Some(human))
    }

    fn generated_with_human(
        config: crate::newgame::NewGameConfig,
        mut rules: Rules,
        events: Option<EventEngine>,
        human: Option<u8>,
    ) -> Result<Game, String> {
        let several = config.options.kind != crate::kinds::Kind::Original;
        let own_rules = config.options.pack.is_some_and(|p| p.rules());
        let (events, standard_events) = match several || own_rules {
            true => (events, None),
            false => (None, events),
        };
        if several {
            crate::several_maps::add_ground(&mut rules);
        }
        let mut world = crate::newgame::generate_for(config, &rules, human)?;
        world.start_turn(&rules);
        let over_the_edge = std::array::from_fn(|c| match c {
            0 => Vec::new(),
            _ => world.reveal_first(&rules, c as u8),
        });
        let canonical_rules = tot_kit::emit_rules(&rules);
        let (header, setup) = match human {
            Some(civ) => (
                "totengine-human-orderlog 1",
                format!("{} human {civ}", config.descriptor()),
            ),
            None => ("totengine-generated-orderlog 1", config.descriptor()),
        };
        let log = format!(
            "{header}\nsetup {setup}\nrules {} {:016x} initial {:016x}\n",
            canonical_rules.len(),
            fnv64(canonical_rules.as_bytes()),
            world.checksum()
        );
        Ok(Game {
            end: crate::victory::EndState::generated(&world, &rules),
            rules_news: 0,
            recall: Default::default(),
            world,
            rules,
            opening: events.is_some(),
            events,
            standard_events,
            players: (0..8).map(|_| None).collect(),
            heirs: (0..8).map(|_| None).collect(),
            deadline: None,
            filed_groups: None,
            filed_transports: Vec::new(),
            about: 0,
            begins: 0,
            filed_resources: Vec::new(),
            generated: true,
            looked_round: true,
            resumed: false,
            over_the_edge,
            log,
        })
    }

    pub fn replay_generated(
        config: crate::newgame::NewGameConfig,
        rules: Rules,
        log: &str,
    ) -> Result<Game, String> {
        let g = Self::generated(config, rules)?;
        if !log.starts_with(&g.log) {
            return Err("generated setup, Rules or initial state differ from order log".into());
        }
        Self::replay_records(g, log.lines().enumerate().skip(3), |_| {})
    }

    /// Re-derive a generated human game's canonical orders and round checksums.
    /// This is world replay; HumanSession checkpoints also reconstruct policies
    /// and the suspended scheduler/decision state.
    pub fn replay_human(
        config: crate::newgame::NewGameConfig,
        rules: Rules,
        human: u8,
        log: &str,
    ) -> Result<Game, String> {
        let g = Self::generated_human_with_events(config, rules, None, human)?;
        if !log.starts_with(&g.log) {
            return Err("human setup, Rules or initial state differ from order log".into());
        }
        Self::replay_records(g, log.lines().enumerate().skip(3), |_| {})
    }

    /// Boot a game from save bytes; the log header records the seed and a
    /// fingerprint of the save.
    pub fn new(
        save_name: &str,
        save: &[u8],
        seed: u64,
        rules: Rules,
        events: Option<EventEngine>,
    ) -> Result<Game, String> {
        let sav = tot_kit::parse_sav(save).map_err(|e| e.to_string())?;
        let mut world = crate::boot(&sav, seed);
        world.start_turn(&rules);
        let over_the_edge = std::array::from_fn(|c| match c {
            0 => Vec::new(),
            _ => world.reveal_first(&rules, c as u8),
        });
        let log = format!(
            "totengine-orderlog 1\nseed {seed}\nsave {} {} {:016x}\n",
            save_name.replace(' ', "_"),
            save.len(),
            fnv64(save)
        );
        Ok(Game {
            end: crate::victory::EndState::new(&world, &rules),
            rules_news: 0,
            recall: Default::default(),
            world,
            rules,
            events,
            standard_events: None,
            players: (0..8).map(|_| None).collect(),
            heirs: (0..8).map(|_| None).collect(),
            opening: false,
            deadline: None,
            filed_groups: None,
            filed_transports: Vec::new(),
            about: 0,
            begins: 0,
            filed_resources: Vec::new(),
            generated: false,
            looked_round: true,
            resumed: !crate::scenario::is_scenario_file(&sav),
            over_the_edge,
            log,
        })
    }

    /// Boot a human game from scenario/save bytes for the experimental
    /// scenario entry (decision 0008, 2026-11-18); the human mask names the
    /// player's civilization. The log header binds the install-relative path,
    /// the file identity, the seed, the human, the Rules and the initial state.
    ///
    /// By `mode` ([`crate::scenario::start_mode`]) the game
    /// **resumes the saved round** as the original's loader does (#197): no
    /// fresh turn, each unit keeps its saved spent movement, and the human
    /// moves first (the second value is `true`). Otherwise it starts a fresh
    /// engine turn (movement reset only), as before.
    ///
    /// The saved-view recipe suppresses construction-time sight refresh.
    /// Normal play still uses the explicit engine continuation policy.
    #[cfg(test)]
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn scenario_human(
        path: &str,
        save: &[u8],
        seed: u64,
        rules: Rules,
        events: Option<EventEngine>,
        human: u8,
        refresh_sight: bool,
        mode: crate::human::ScenarioStartMode,
    ) -> Result<(Game, bool), String> {
        Self::scenario_human_on(
            path,
            save,
            seed,
            rules,
            events,
            human,
            refresh_sight,
            mode,
            false,
        )
    }

    /// The same, on all maps of the file from the start with `all_maps` ([`crate::several_maps`]): the person may take
    /// a civ that lives on any of them.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn scenario_human_on(
        path: &str,
        save: &[u8],
        seed: u64,
        mut rules: Rules,
        events: Option<EventEngine>,
        human: u8,
        refresh_sight: bool,
        mode: crate::human::ScenarioStartMode,
        start: impl Into<crate::human::ScenarioStart>,
    ) -> Result<(Game, bool), String> {
        let start = start.into();
        let sav = tot_kit::parse_sav(save).map_err(|e| e.to_string())?;
        let mut world = crate::boot(&sav, seed);
        let start = start.for_file(&sav, human)?;
        start.set_in(&mut world, human);
        let all_maps = start.all_maps;
        if all_maps {
            if !world.lives_elsewhere() {
                return Err("nobody lives on another map of this scenario".into());
            }
            world.join_maps()?;
            world.corrections |= crate::several_maps::ALL_MAPS;
            crate::several_maps::add_ground(&mut rules);
        }
        if !(1..=7).contains(&human) || !world.civ_alive(human) {
            return Err("the chosen civilization has no units or cities in this scenario".into());
        }
        world.human_mask = 1 << human;
        let resumed = mode == crate::human::ScenarioStartMode::SavedRound;
        world.start_turn(&rules);
        if resumed {
            // The loader skips the human's turn-start step (civ2.bak
            // 0x474b62..0x474b78), so the saved spent movement stands. The
            // engine counts thirds; resume_blocker requires a multiplier of 3,
            // where the saved byte is in the same unit. Overdrawn moves clamp.
            let unit = if crate::scenario::is_scenario_save(&sav) {
                crate::scenario::movement_unit(&rules)
            } else {
                3
            };
            for (u, r) in world.units.iter_mut().zip(&sav.units) {
                if u.id != 0 {
                    u.moves_left =
                        crate::scenario::saved_moves_left(u.moves_left, r.moves_spent(), unit);
                }
            }
        }
        let over_the_edge = std::array::from_fn(|c| match c {
            1.. if refresh_sight => world.reveal_first(&rules, c as u8),
            _ => Vec::new(),
        });
        // SCENARIOLOADED (#328): the original evaluates it once in its
        // game-start routine (civ2.bak 0x4639bf → 0x4d3285, no @AND gate).
        // Replay rebuilds the session from here, so it fires once per game.
        let mut events = events;
        if let Some(ev) = events.as_mut() {
            if let Some(records) = sav
                .events
                .as_ref()
                .filter(|_| resumed && crate::scenario::is_scenario_save(&sav))
            {
                ev.take_over(records);
            }
            world.fire_event(&rules, ev, "SCENARIOLOADED", &crate::events::Ctx::default());
        }
        let canonical_rules = tot_kit::emit_rules(&rules);
        let log = format!(
            "totengine-human-scenario-orderlog 1\nscenario {} {} {:016x} seed {seed} human {human}{}\nrules {} {:016x} initial {:016x}\n",
            crate::scenario::hex(path.as_bytes()),
            save.len(),
            fnv64(save),
            start.words(),
            canonical_rules.len(),
            fnv64(canonical_rules.as_bytes()),
            world.checksum()
        );
        Ok((
            Game {
                standard_events: None,
                end: crate::victory::EndState::new(&world, &rules),
                rules_news: 0,
                recall: Default::default(),
                world,
                rules,
                events,
                players: (0..8).map(|_| None).collect(),
                heirs: (0..8).map(|_| None).collect(),
                log,
                deadline: None,
                // Of an older edition's file the conversion made them.
                generated: false,
                looked_round: refresh_sight,
                resumed: resumed || !crate::scenario::is_scenario_file(&sav),
                over_the_edge,
                filed_resources: (sav.maps.iter())
                    .map(|map| map.resources.clone().map(std::sync::Arc::new))
                    .collect(),
                filed_groups: sav
                    .leader_groups
                    .filter(|_| tot_kit::old_save::old_number(save).is_none()),
                opening: !resumed && crate::scenario::is_scenario_file(&sav),
                about: sav.player_civ,
                begins: 0,
                filed_transports: match tot_kit::old_save::old_number(save) {
                    None => sav.unit_transports,
                    Some(_) => Vec::new(),
                },
            },
            resumed,
        ))
    }

    /// Begin `original-units-1` with what the scenario's save holds of the civs' plans
    /// ([`crate::native_ai::scenario_blocker`] names the scenarios it cannot play).
    /// A save of a scenario goes on in the middle of its round (`resumed`), or not at all: with a fresh turn the
    /// civs before the person would play theirs twice.
    pub(crate) fn take_over_plans(&mut self, save: &[u8], resumed: bool) -> Result<(), String> {
        let sav = tot_kit::parse_sav(save).map_err(|e| e.to_string())?;
        let why = crate::native_ai::scenario_blocker(&sav, self.world.map.maps() > 1);
        let restarts = !resumed && crate::scenario::is_scenario_save(&sav);
        let why = why.or(restarts.then(|| crate::native_ai::RESTARTS.into()));
        if let Some(why) = why {
            return Err(format!("original-units-1 cannot play this scenario: {why}"));
        }
        self.world.count_in_road_steps(&self.rules);
        self.rules.end_unit_table();
        self.world.take_over_plans(save, &sav);
        self.look_up_bars();
        Ok(())
    }

    /// Whom the scenario's events forbid to talk, for the civs of `original-units-1`.
    pub(crate) fn look_up_bars(&mut self) {
        if let Some(events) = &self.events {
            self.world.look_up_bars(events);
        }
    }

    /// The order log so far.
    pub fn log(&self) -> &str {
        &self.log
    }

    pub(crate) fn submit(&mut self, civ: u8, order: Order) -> OrderResult {
        let attacked = match order {
            Order::Move { to, .. } | Order::MoveSure { to, .. } => self
                .world
                .units
                .iter()
                .find(|u| u.id != 0 && u.owner != civ && (u.x, u.y) == to)
                .map(|u| u.owner),
            _ => None,
        };
        let fired = |game: &Self| game.events.as_ref().map(EventEngine::fired_count);
        let before = fired(self);
        self.world.scripts.wake();
        if self.world.works_cities_first() && !self.world.turn_has_begun(civ) {
            // A session has begun the turn already; a replayed log only has its orders.
            self.begin_turn(civ);
        }
        if let Some(unit) = order.unit().filter(|_| self.world.has_scripts()) {
            if self.world.units.get(unit).is_some_and(|u| u.owner == civ) {
                self.world.activate_for_scripts(unit);
                self.after_scripts();
            }
        }
        let result = self
            .world
            .apply_order(&self.rules, self.events.as_mut(), civ, order);
        if let (Some(unit), false) = (order.wakes(), matches!(result, OrderResult::Rejected(_))) {
            if self.world.is_human(civ) {
                // `0x5492bb`: a unit the person takes in hand is not automated any more.
                self.world.units[unit].automated = false;
            }
        }
        self.settle_city_news();
        self.after_scripts();
        if before != fired(self) {
            // An event may have changed who may talk to whom.
            self.look_up_bars();
        }
        self.record_order(civ, order, &result);
        let fought = matches!(result, OrderResult::UnitAi { fought: true, .. })
            || matches!(
                result,
                OrderResult::Attacked { .. } | OrderResult::MissileStrike { .. }
            ) && civ != 0
                && attacked.is_some_and(|other| other != 0);
        if fought {
            self.break_peace();
        }
        self.check_endings();
        self.change_files(civ);
        result
    }

    /// Ask the events about the cities lost by what has just happened.
    pub(crate) fn settle_city_news(&mut self) {
        self.world
            .settle_city_news(&self.rules, self.events.as_mut());
    }

    /// A log line that is not an order.
    pub(crate) fn log_line(&mut self, line: &str) {
        self.log.push_str(line);
        self.log.push('\n');
    }

    fn record_order(&mut self, civ: u8, order: Order, result: &OrderResult) {
        let order = order.logged(self.world.map.maps() > 1);
        self.log.push_str(&format!(
            "T {} C {civ} {order} = {result}\n",
            self.world.turn
        ));
    }

    pub(crate) fn commit_saved_view_order(
        &mut self,
        world: WorldState,
        civ: u8,
        order: Order,
        result: OrderResult,
    ) -> OrderResult {
        self.world = world;
        self.record_order(civ, order, &result);
        self.check_endings();
        result
    }

    /// Human commands are transactional, including rejected moves that would
    /// otherwise refresh fog. Legacy autoplay still records its rejected orders.
    pub(crate) fn submit_checked(
        &mut self,
        civ: u8,
        order: Order,
    ) -> Result<OrderResult, &'static str> {
        let world = self.world.clone();
        let events = self.events.clone();
        let len = self.log.len();
        let end = self.end;
        let result = self.submit(civ, order);
        if let OrderResult::Rejected(why) = result {
            self.world = world;
            self.events = events;
            self.log.truncate(len);
            self.end = end;
            Err(why)
        } else {
            Ok(result)
        }
    }

    /// Whether the events of the turn a scenario begins on can still be asked for: before
    /// anything is played.
    pub(crate) fn may_run_opening_events(&self) -> bool {
        self.opening
            && self.events.is_some()
            && self.world.game_over.is_none()
            && self.log.lines().skip(3).all(|line| line.starts_with("Q "))
    }

    /// From here on units keep off terrain the rules close, everybody's. Older games let them on, so a session asks
    /// for it, and the log says so.
    pub(crate) fn close_terrain(&mut self, civ: u8) {
        self.world.terrain_closed = true;
        self.log_line(&format!("Q {} {civ} close-terrain", self.world.turn));
    }

    /// The corrections that make a difference under these rules and with these events.
    pub(crate) fn useful_corrections(&self) -> u64 {
        let events = self.events.as_ref().or(self.standard_events.as_ref());
        let when = |asked: bool, bit: u64| if asked { bit } else { 0 };
        // What a later part of the scenario needs is asked for from the start.
        let mut rules = vec![&self.rules];
        rules.extend(events.iter().flat_map(|e| e.rules_of_parts()).map(|r| &**r));
        let of_rules = rules.into_iter().fold(0, |all, rules| {
            all | crate::air::useful_corrections(rules)
                | when(
                    crate::native_ai::has_land_carriers(rules),
                    crate::native_ai::LAND_CARRIERS,
                )
                | when(
                    crate::native_ai::has_odd_ships(rules),
                    crate::native_ai::SHIPS_AS_ORIGINAL,
                )
                | when(
                    crate::several_maps::any_sixteen(rules, self.world.map.maps()),
                    crate::several_maps::SIXTEEN_GROUNDS | crate::terrain_work::ALL_GROUNDS,
                )
                | crate::totpp::useful_corrections(rules)
                | crate::research::useful_corrections(rules)
                | crate::odd_rules::useful_corrections(rules)
        });
        of_rules
            | when(
                (crate::spaceship::ROWS.iter())
                    .all(|&row| self.rules.improvement_cost(row).is_some()),
                // Without the race too, for the first is what keeps the parts out of the cities.
                match self.world.leaves_the_race_out() {
                    true => crate::spaceship::SPACESHIP,
                    false => crate::spaceship::SPACESHIP | crate::spaceship::COMPUTERS_SHIPS,
                },
            )
            | when(
                events.is_some_and(EventEngine::has_apart),
                crate::events::EVENTS_APART,
            )
            | when(
                events.is_some_and(EventEngine::has_original),
                crate::events::EVENTS_AS_ORIGINAL,
            )
            | when(
                events.is_some_and(EventEngine::sends_units),
                crate::air::SENT_UNITS,
            )
            | when(
                events.is_some_and(EventEngine::destroys_civs),
                crate::air::CIVS_DESTROYED,
            )
            | when(
                events.is_some_and(EventEngine::has_rules_left_out),
                crate::events::EVENT_RULES,
            )
            | when(
                events.is_some_and(|e| e.scripts().is_some()),
                crate::scripts::SCRIPTS,
            )
            | when(
                events.is_some_and(EventEngine::has_parts),
                crate::file_sets::FILES_CHANGE,
            )
            | when(self.generated, crate::newgame::AS_ORIGINAL)
            | when(self.standard_events.is_some(), STANDARD_EVENTS)
            | when(!self.world.wraps(), crate::movement::FLAT_EDGES)
            | when(
                (0..self.rules.unit_types()).any(|t| {
                    let ship = self.rules.unit_domain(t) == Some(2);
                    let holds = self.rules.unit_hold(t).unwrap_or(0) != 0;
                    self.rules.unit_domain(t) == Some(1) || ship && !holds
                }),
                crate::barbarian_unit::PROWLERS,
            )
            | when(
                (0..self.rules.unit_types()).any(|t| {
                    self.rules.unit_flags(t).unwrap_or(0) & (1 << EXTENDED_SIGHT | 8) != 0
                }),
                FAR_SIGHT,
            )
            | CITIES_FIRST
            | crate::goto::TAKES_TOWNS
            | when(
                (0..self.rules.unit_types()).any(|t| self.rules.unit_domain(t) == Some(2)),
                crate::open_water::SHIPS_ON_THE_SHORE,
            )
            | when(self.is_filed_otherwise(), crate::filed::AS_FILED)
            | when(
                self.who_begins().is_some(),
                crate::first_round::PLAYER_BEGINS,
            )
            | when(
                self.filed_groups
                    .is_some_and(|filed| crate::research::groups_differ(&self.rules, &filed)),
                crate::research::FILED_GROUPS,
            )
    }

    /// From here on the game plays by these corrections of the engine. Older games do without, so a session asks for
    /// them, and the log says which.
    pub(crate) fn correct(&mut self, civ: u8, corrections: u64) -> Result<(), &'static str> {
        // Which policies play is the session's to know, so it says whether whole talks matter.
        use crate::native_ai::parley::{troops::TROOPS, whole::TALKS};
        if corrections == 0 || corrections & !(self.useful_corrections() | TALKS | TROOPS) != 0 {
            return Err("these rules have no such correction");
        }
        if corrections & STANDARD_EVENTS != 0 {
            self.events = self.standard_events.take();
        }
        if corrections & crate::odd_rules::ODD_RULES != 0 {
            let before = self.world.movement_parts(&self.rules);
            crate::odd_rules::keep_bounds(&mut self.rules);
            self.world.count_in_other_parts(before, &self.rules);
        }
        if corrections & crate::newgame::AS_ORIGINAL != 0 {
            crate::newgame::begin_as_original(&mut self.world, &mut self.rules);
        }
        if corrections & crate::movement::FLAT_EDGES != 0 {
            for (civ, tiles) in self.over_the_edge.iter().enumerate() {
                for &i in tiles {
                    self.world.map.visible[i] &= !(1 << civ);
                }
            }
        }
        if corrections & crate::movement::ROAD_STEPS != 0 {
            self.world.count_in_road_steps(&self.rules);
        }
        if corrections & crate::research::FILED_GROUPS != 0 {
            let filed = self.filed_groups.ok_or("this file has no such states")?;
            self.rules.set_leader_groups(&filed);
        }
        if corrections & crate::first_round::PLAYER_BEGINS != 0 {
            self.begins = self.who_begins().unwrap_or(0);
        }
        if corrections & crate::filed::AS_FILED != 0 {
            self.begin_as_filed();
        }
        if corrections & crate::totpp::SCENARIO_MOVEMENT != 0 {
            self.world.count_in_ways(&self.rules);
        }
        if corrections & crate::several_maps::SIXTEEN_GROUNDS != 0 && self.world.map.maps() > 1 {
            crate::several_maps::add_sixteen_grounds(&mut self.rules);
        }
        if corrections & crate::terrain_work::ALL_GROUNDS != 0 {
            self.rules.all_grounds = true;
        }
        if corrections & crate::air::UNIT_TABLE != 0 {
            self.rules.end_unit_table();
        }
        if corrections & crate::events::EVENTS_APART != 0 {
            let events = self.events.as_mut();
            events.ok_or("this game has no events")?.read_apart()?;
        }
        if corrections & crate::events::EVENTS_AS_ORIGINAL != 0 {
            let events = self.events.as_mut();
            events
                .ok_or("this game has no events")?
                .read_as_original()?;
        }
        if corrections & crate::events::EVENT_RULES != 0 {
            let events = self.events.as_mut().ok_or("this game has no events")?;
            events.keep_all_rules(self.world.rng_seed as u32);
        }
        if corrections & crate::scripts::SCRIPTS != 0
            && self.rules.unit_types() > crate::scripts::UNIT_TYPES
        {
            return Err(crate::scripts::TOO_MANY_TYPES);
        }
        self.world.corrections |= corrections;
        if corrections & FAR_SIGHT != 0 && self.looked_round {
            for c in 1..8 {
                self.world.reveal(&self.rules, c);
            }
        }
        for player in self.players.iter_mut().flatten() {
            player.corrected(&self.rules, self.world.corrections);
        }
        self.log_line(&format!(
            "Q {} {civ} corrections {corrections}",
            self.world.turn
        ));
        if corrections & crate::scripts::SCRIPTS != 0 {
            self.start_scripts()?;
        }
        if corrections & CITIES_FIRST != 0 {
            self.work_the_first_turn(civ);
        }
        Ok(())
    }

    /// From here on new cities are called after the lists that came with the rules, everybody's. Older games number them,
    /// so a session asks for it. The log keeps the lists' mark, not their text.
    pub(crate) fn name_cities(&mut self, civ: u8, lists: u64) -> Result<(), &'static str> {
        let text = (self.rules.city_lists.as_ref())
            .filter(|_| crate::city_names::mark(&self.rules) == Some(lists))
            .ok_or(crate::city_names::LISTS_CHANGED)?;
        self.world.city_lists = Some(crate::city_names::CityNames::parse(text).into());
        self.log_line(&format!(
            "Q {} {civ} city-names {lists:016x}",
            self.world.turn
        ));
        Ok(())
    }

    /// The original runs a round's events on the turn a scenario begins on too, before the player's
    /// turn (`0x4744ed`, the restart word `0x5d4fa0`); a save that is resumed runs none. Older games
    /// began without them, so a session asks for it, and the log says so.
    pub(crate) fn run_opening_events(&mut self, civ: u8) -> Result<(), &'static str> {
        if !self.may_run_opening_events() {
            return Err("this game has no opening events to run");
        }
        self.opening = false;
        let counted = self.tell_scripts_of_the_turn(&mut Vec::new());
        if let Some(events) = self.events.as_mut() {
            self.world.round_events(&self.rules, events, counted);
        }
        for c in 1..8 {
            self.world.reveal(&self.rules, c);
        }
        if self.world.corrections & CITIES_FIRST != 0 {
            self.work_the_first_turn(civ);
        } else if self.world.has_scripts() && self.world.turn_has_begun(civ) {
            // The person is the first to move: that turn began when the game was opened, before there were scripts.
            self.begin_scripted_turn(civ);
        }
        self.look_up_bars();
        self.log_line(&format!("Q {} {civ} opening-events", self.world.turn));
        self.check_endings();
        Ok(())
    }

    pub(crate) fn close_turn(&mut self) -> crate::turn::TurnSummary {
        self.begins = 0;
        let turn = self.world.turn;
        let summary = if self.world.game_over.is_some() {
            // Nothing runs any more.
            self.world.run_turn(&self.rules, self.events.as_mut())
        } else if self.world.works_cities_first() {
            // Each civ's cities were worked as its turn began.
            self.end_scripted_turn();
            self.world.production_context = None;
            let summary = self.next_round(crate::turn::TurnSummary::default(), true);
            self.begin_scripted_turn(0);
            summary
        } else {
            let sum = self.world.city_passes(&self.rules);
            self.next_round(sum, true)
        };
        self.look_up_bars();
        self.after_round(turn);
        self.record_round_end(None);
        summary
    }

    /// From a round's city passes to the start of the next, with the look at the deadline in
    /// between, where the original has it (`0x4743e0`).
    fn next_round(
        &mut self,
        sum: crate::turn::TurnSummary,
        reset_movement: bool,
    ) -> crate::turn::TurnSummary {
        let sum = self
            .world
            .close_round(&self.rules, self.events.as_mut(), sum);
        self.look_at_deadline();
        let mut sum = sum;
        self.receive_a_ship(&mut sum.events);
        let counted = self.tell_scripts_of_the_turn(&mut sum.events);
        let events = self.events.as_mut();
        self.world
            .open_round(&self.rules, events, sum, reset_movement, counted)
    }

    /// onTurn, between what was put off until this turn and TURN: `TOTPP.dll` 0.18.4 puts its call at `0x47452a` (static).
    /// The answer: the first is done, and the round's events go on from there.
    fn tell_scripts_of_the_turn(
        &mut self,
        done: &mut Vec<(crate::events::Effect, crate::effects::Applied)>,
    ) -> bool {
        if !self.world.has_scripts() || self.world.game_over.is_some() {
            return false;
        }
        if let Some(events) = self.events.as_mut() {
            done.extend(self.world.put_off_events(&self.rules, events));
        }
        self.tell_scripts(crate::scripts::Hook::Turn(i32::from(self.world.turn)));
        true
    }

    pub(crate) fn close_staged_turn(
        &mut self,
        saved_viewer: Option<u8>,
        stage_arrivals: impl FnOnce(&WorldState, &mut WorldState, &[usize]) -> bool,
    ) -> (crate::turn::TurnSummary, bool) {
        let before = saved_viewer.map(|_| self.world.clone());
        let turn = self.world.turn;
        let summary = self.next_round(crate::turn::TurnSummary::default(), false);
        // A created unit gives its tile to its owner (the placement `0x569856`, in
        // `allocate_unit`): a barbarian landing claims its tile for civ 0. The quiet-round test
        // below compares the whole map with the round's start, and the staged arrival applies the
        // recorded claim itself, so the arrival tiles' owner nibbles are set back for the
        // comparison and restored after it.
        let claimed: Vec<(usize, u8)> = match &before {
            Some(before) => summary
                .barbarian_arrivals
                .iter()
                .filter_map(|&slot| self.world.units.get(slot))
                .filter_map(|u| self.world.map.stored_index(u.x, u.y))
                .filter(|&t| t < before.map.owner.len())
                .map(|t| (t, self.world.map.owner[t]))
                .collect(),
            None => Vec::new(),
        };
        if let Some(before) = &before {
            for &(t, _) in &claimed {
                self.world.map.owner[t] = before.map.owner[t];
            }
        }
        // Preserve the projection for a quiet round or a checked hidden arrival.
        let keep_view = before.is_some_and(|before| {
            summary.events.is_empty()
                && self.world.game_over.is_none()
                && self.world.map == before.map
                && self.world.cities == before.cities
                && self.world.wonders == before.wonders
                && self.world.diplomacy == before.diplomacy
                && (if summary.barbarian_arrivals.is_empty() {
                    self.world.units == before.units
                } else {
                    stage_arrivals(&before, &mut self.world, &summary.barbarian_arrivals)
                })
        });
        for &(t, owner) in &claimed {
            self.world.map.owner[t] = owner;
        }
        self.after_round(turn);
        self.record_round_end(saved_viewer.filter(|_| keep_view));
        (summary, keep_view)
    }

    fn record_round_end(&mut self, saved_viewer: Option<u8>) {
        for c in (1..8).filter(|&c| Some(c) != saved_viewer) {
            self.world.reveal(&self.rules, c);
        }
        self.log.push_str(&format!(
            "R {} {:016x}\n",
            self.world.turn,
            self.world.checksum()
        ));
    }

    /// One full turn: every living civ with a player acts until it ends its
    /// turn (or [`ACTION_CAP`]), in civ order; then the world turn runs. A civ destroyed for good
    /// earlier in the round gets no turn, and one that destroys itself ends its own there.
    pub fn play_turn(&mut self) {
        self.world.scripts.asks_for(crate::scripts::Whom::Game);
        self.play_whole_turn();
        self.answer_scripts_for_nobody();
        self.world.scripts.asks_for(crate::scripts::Whom::Looks);
    }

    fn play_whole_turn(&mut self) {
        if self.world.game_over.is_some() {
            return;
        }
        for (slot, heir) in self.players.iter_mut().zip(&mut self.heirs) {
            if let Some(player) = heir.take() {
                slot.get_or_insert(player);
            }
        }
        for civ in self.world.living_civs() {
            if self.world.game_over.is_some() {
                break;
            }
            if self.is_passed_over(civ) {
                continue;
            }
            let tribe = self.restarts(civ);
            let Some(mut player) = self.players.get_mut(civ as usize).and_then(Option::take) else {
                continue;
            };
            let mut last = None;
            let orders = if self.begin_turn(civ) {
                player.action_cap()
            } else {
                0
            };
            let mut given = 0;
            while given < orders {
                self.tell_rules(civ, &mut *player);
                let order = match player.blind(last.as_ref()) {
                    Some(order) => order,
                    None => {
                        let last = last.take();
                        let mut obs = self.world.observe_for(
                            &self.rules,
                            civ,
                            last,
                            &*player,
                            self.events.as_ref(),
                        );
                        self.recall
                            .tell(&self.rules, &self.world, tribe.into(), &mut obs);
                        player.act(&obs)
                    }
                };
                given += usize::from(order != Order::UnitAi);
                let result = self.submit(civ, order);
                if order == Order::EndTurn
                    || self.world.game_over.is_some()
                    || self.restarts(civ) != tribe
                    || !self.world.civ_alive(civ)
                {
                    break;
                }
                last = Some(result);
            }
            if self.restarts(civ) == tribe {
                self.players[civ as usize] = Some(player);
            } else {
                self.heirs[civ as usize] = Some(player.fresh());
            }
        }
        self.close_turn();
    }

    /// Replay a log against a fresh boot of the same save and seed: every
    /// order must give its logged result, and every turn its logged
    /// checksum. The error names the first divergent line.
    pub fn replay(
        save_name: &str,
        save: &[u8],
        rules: Rules,
        events: Option<EventEngine>,
        log: &str,
    ) -> Result<Game, String> {
        Self::replay_observed(save_name, save, rules, events, log, |_| {})
    }

    /// Replay with a read-only callback at boot and after each verified
    /// complete turn. A failed replay may have emitted a valid prefix;
    /// callers must discard it if this method returns an error.
    pub fn replay_observed(
        save_name: &str,
        save: &[u8],
        rules: Rules,
        events: Option<EventEngine>,
        log: &str,
        mut observer: impl FnMut(&Game),
    ) -> Result<Game, String> {
        let mut lines = log.lines().enumerate();
        let hdr: Vec<&str> = (&mut lines).take(3).map(|(_, l)| l).collect();
        if hdr.first() != Some(&"totengine-orderlog 1") {
            return Err("line 1: not an order log".into());
        }
        let seed: u64 = hdr
            .get(1)
            .and_then(|l| l.strip_prefix("seed "))
            .and_then(|v| v.parse().ok())
            .ok_or("line 2: bad seed")?;
        let g = Game::new(save_name, save, seed, rules, events)?;
        if g.log.lines().nth(2) != hdr.get(2).copied() {
            return Err("line 3: the save differs from the logged one".into());
        }
        observer(&g);
        Self::replay_records(g, lines, observer)
    }

    /// An order of the log.
    fn read_order(&self, text: &str) -> Result<Order, &'static str> {
        let (text, map) = crate::several_maps::without_map_word(text);
        let mut order = Order::parse(&text).ok_or("bad order")?;
        crate::several_maps::put_map(order.place_mut(), map, &self.world)?;
        let across = matches!(
            order,
            Order::Cross { .. } | Order::BuildTransporter { .. } | Order::CityTransport { .. }
        );
        if across && self.world.map.maps() < 2 {
            return Err(crate::several_maps::NO_SUCH_MAP);
        }
        Ok(order)
    }

    pub(crate) fn replay_records<'a>(
        mut g: Game,
        lines: impl Iterator<Item = (usize, &'a str)>,
        mut observer: impl FnMut(&Game),
    ) -> Result<Game, String> {
        let mut native = false;
        // Whose turn the session's round had come to.
        let mut next = 1;
        for (n, line) in lines {
            let at = n + 1;
            if !native && line.contains(" unit-ai = ") {
                // `original-units-1` plays with the unit table as the original reads it.
                native = true;
                g.rules.end_unit_table();
            }
            if let Some(rest) = line.strip_prefix("R ") {
                next = 1;
                g.close_turn();
                let want = rest.split_whitespace().nth(1).unwrap_or("");
                let got = format!("{:016x}", g.world.checksum());
                if want != got {
                    return Err(format!("line {at}: checksum {got}, log says {want}"));
                }
                if g.log.lines().next_back() != Some(line) {
                    return Err(format!("line {at}: turn record differs"));
                }
                observer(&g);
                continue;
            }
            if let Some(rest) = line.strip_prefix("Q ") {
                let f: Vec<&str> = rest.split_whitespace().collect();
                let applied = match f.as_slice() {
                    [_, civ, "retire"] => civ.parse().ok().map(|c| g.retire(c)),
                    [_, civ, "lost-at-start"] => civ.parse().ok().map(|c| {
                        if g.begin_turn(c) {
                            Err("the turn goes on")
                        } else {
                            Ok(())
                        }
                    }),
                    [_, civ, "script-answer", option, boxes] => (civ.parse().ok())
                        .zip(option.parse().ok().zip(boxes.parse().ok()))
                        .map(|(c, (option, boxes))| g.answer_script(c, option, boxes)),
                    [_, civ, "key", code, unit] => (civ.parse().ok())
                        .zip(code.parse().ok())
                        .map(|(c, code)| g.press_key(c, code, unit.parse().ok())),
                    [_, civ, "pick", unit, chosen @ ("0" | "1")] => (civ.parse().ok())
                        .zip(unit.parse().ok())
                        .map(|(c, unit)| g.pick_unit(c, unit, *chosen == "1")),
                    [_, civ, "play-on"] => civ.parse().ok().map(|c| g.play_on(c)),
                    [_, civ, "opening-events"] => civ.parse().ok().map(|c| g.run_opening_events(c)),
                    [_, civ, "close-terrain"] => civ.parse().ok().map(|c| {
                        g.close_terrain(c);
                        Ok(())
                    }),
                    [_, civ, "corrections", which] => civ
                        .parse()
                        .ok()
                        .zip(which.parse().ok())
                        .map(|(c, which)| g.correct(c, which)),
                    [_, civ, "city-names", lists] => civ
                        .parse()
                        .ok()
                        .zip(u64::from_str_radix(lists, 16).ok())
                        .map(|(c, lists)| g.name_cities(c, lists)),
                    [_, civ, "wake-barbarians"] => civ.parse().ok().map(|c| g.wake_barbarians(c)),
                    [_, "0", "barbarian-turn"] => {
                        next = 0;
                        g.begin_barbarians();
                        Some(Ok(()))
                    }
                    [_, "0", "barbarian-visit"] => {
                        let over = g.barbarian_visit() == crate::barbarian_turn::Visit::Over;
                        next = u8::from(over);
                        Some(Ok(()))
                    }
                    [_, "0", "ransom", answer @ ("pay" | "refuse")] => {
                        Some(g.answer_ransom(*answer == "pay"))
                    }
                    [_, person, "parley" | "demand" | "plea" | "address", _, answers] => {
                        // A talk that comes up when the round reaches the person is held in its turn, begun before.
                        if person.parse() == Ok(next) {
                            g.begin_turn(next);
                        }
                        let answers: Vec<_> = answers
                            .chars()
                            .filter(|c| *c != '-')
                            .map(|c| crate::native_ai::parley::Answer::Said(c == 'y'))
                            .collect();
                        g.hear(&answers);
                        Some(Ok(()))
                    }
                    [_, person, "audience", civ, answers] => {
                        let read = crate::native_ai::parley::Answer::read(answers);
                        let people = person.parse().ok().zip(civ.parse().ok());
                        read.zip(people).map(|(answers, (person, civ))| {
                            if person == next {
                                g.begin_turn(next);
                            }
                            g.world.await_audience(person, civ);
                            g.hear(&answers);
                            Ok(())
                        })
                    }
                    [_, civ, "ask-long-moves"] => civ.parse().ok().map(|c| g.ask_long_moves(c)),
                    [_, civ, "live-units"] => civ.parse().ok().map(|c| g.ask_live_units(c)),
                    [_, civ, "long-move", answer @ ("yes" | "no")] => civ
                        .parse()
                        .ok()
                        .map(|c| g.answer_long_move(c, *answer == "yes")),
                    _ => None,
                };
                if applied != Some(Ok(())) || g.log.lines().next_back() != Some(line) {
                    return Err(format!("line {at}: end record differs"));
                }
                continue;
            }
            let (head, want) = line
                .split_once(" = ")
                .ok_or_else(|| format!("line {at}: malformed"))?;
            let f: Vec<&str> = head.splitn(5, ' ').collect();
            let (civ, order) = match f.as_slice() {
                ["T", _, "C", c, rest] => (
                    c.parse::<u8>().map_err(|_| format!("line {at}: bad civ"))?,
                    g.read_order(rest)
                        .map_err(|why| format!("line {at}: {why}"))?,
                ),
                _ => return Err(format!("line {at}: malformed")),
            };
            next = civ + u8::from(order == Order::EndTurn);
            let got = g.submit(civ, order).to_string();
            if got != want {
                return Err(format!("line {at}: result {got}, log says {want}"));
            }
            if g.log.lines().next_back() != Some(line) {
                return Err(format!("line {at}: order record differs"));
            }
        }
        Ok(g)
    }
}

/// Test player: random orders, legal and not, to exercise validation,
/// logging and replay (decision 0003). Its randomness is its own: seeded
/// from the game seed and the civ, never the world's generators.
pub struct RandomPlayer {
    rng: Lcg64,
    start: Lcg64,
    actions: u32,
    turn: i16,
}

impl RandomPlayer {
    pub fn new(seed: u64, civ: u8) -> Self {
        let start = Lcg64::new((seed as u32) ^ (0x9e37_79b9u32.wrapping_mul(civ as u32 + 1)));
        RandomPlayer {
            rng: start.clone(),
            start,
            actions: 0,
            turn: i16::MIN,
        }
    }

    fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.rng.next_u32() as usize) % n
        }
    }
}

/// A copy of a game has players of the same kinds who have seen nothing yet. In a draft ([`crate::human::Draft`]), for
/// which games are copied, nobody but the person ever moves.
impl Clone for Box<dyn Player> {
    fn clone(&self) -> Self {
        (**self).fresh()
    }
}

impl Player for RandomPlayer {
    fn fresh(&self) -> Box<dyn Player> {
        Box::new(RandomPlayer {
            rng: self.start.clone(),
            start: self.start.clone(),
            actions: 0,
            turn: i16::MIN,
        })
    }

    fn act(&mut self, obs: &Observation) -> Order {
        if obs.turn != self.turn {
            self.turn = obs.turn;
            self.actions = 0;
        }
        self.actions += 1;
        if self.actions > 12 {
            return Order::EndTurn;
        }
        let own_units: Vec<&UnitView> = obs.units.iter().filter(|u| u.owner == obs.civ).collect();
        let own_cities: Vec<&CityView> = obs.cities.iter().filter(|c| c.owner == obs.civ).collect();
        match self.below(10) {
            0 if !own_cities.is_empty() => {
                let c = own_cities[self.below(own_cities.len())].index;
                let item = if self.below(2) == 0 {
                    self.below(10) as i8
                } else {
                    -(1 + self.below(20) as i8)
                };
                Order::SetProduction { city: c, item }
            }
            _ if !own_units.is_empty() => {
                let u = own_units[self.below(own_units.len())];
                let (dx, dy) = NEIGHBOURS[self.below(8)];
                let x = (u.x as i32 + dx).rem_euclid(obs.w2.max(1) as i32) as u16;
                let y = (u.y as i32 + dy).max(0) as u16;
                Order::Move {
                    unit: u.index,
                    to: (x, y),
                }
            }
            _ => Order::EndTurn,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests_support::synthetic_save_bytes;

    const RULES: &str = "@COSMIC\n3 ; road\n2 ; trireme\n2 ; food\n10 ; food rows\n\
10 ; shield rows\n@UNITS\nSettlers, nil, 0, 1., 0, 0a, 1d, 1h, 1f, 3, 0, 5, nil, 000000000000000\n\
Warriors, nil, 0, 1., 0, 1a, 1d, 1h, 1f, 1, 0, 1, nil, 000000000000000\n\
Knights, nil, 0, 2., 0, 4a, 2d, 1h, 1f, 4, 0, 1, Chv, 000000000000000\n\
@IMPROVE\nNothing, 0, 0, nil\nPalace, 10, 0, nil\nBarracks, 4, 1, nil\n\
@TERRAIN\nDesert, 1, 2, 0, 1, 0\nPlains, 1, 2, 1, 1, 0\nGrassland, 1, 2, 2, 0, 0\n";

    /// Every type has extended sight, and the types 1 and 2 are of the air and the sea.
    fn sighted(rules: &mut Rules) {
        let rows = &mut rules.sections.get_mut("UNITS").unwrap().rows;
        for (t, row) in rows
            .iter_mut()
            .enumerate()
            .filter(|(_, row)| row.len() > 13)
        {
            row[2] = ["0", "1", "2"][t % 3].into();
            row[13] = "000000000000001".into();
        }
    }

    /// What a unit sees is what the original's sweep explores (`tools/sight_check.py`); without the correction at most its
    /// own tile and the eight round it.
    #[test]
    fn native_sight_vectors() {
        let base = game(1);
        let (mut contexts, mut far) = (0, 0);
        for line in include_str!("../../../docs/evidence/sight-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let f: Vec<&str> = line.split(' ').collect();
            let n = |i: usize| f[i].parse::<usize>().unwrap();
            let mut rules = tot_kit::parse_rules(RULES);
            let row = &mut rules.sections.get_mut("UNITS").unwrap().rows[0];
            row[2] = f[3].into();
            row[13] = format!("{:015b}", u32::from_str_radix(f[4], 16).unwrap());
            let mut w = base.world.clone();
            w.cities.clear();
            w.units.truncate(1);
            (w.map.stored_w, w.map.stored_h) = (n(0) / 2, n(1));
            w.map.terrain = f[7]
                .bytes()
                .map(|b| if b == b'1' { 10 } else { 2 })
                .collect();
            w.game_flags = if f[2] == "1" { 0x8000 } else { 0 };
            let u = &mut w.units[0];
            (u.id, u.owner, u.type_id) = (1, 1, 0);
            (u.x, u.y) = (n(5) as u16, n(6) as u16);
            let want: Vec<usize> = f[8].split(',').map(|t| t.parse().unwrap()).collect();
            w.corrections = FAR_SIGHT | crate::movement::FLAT_EDGES;
            assert_eq!(w.visible_indices(&rules, 1), want, "{line}");
            w.corrections = crate::movement::FLAT_EDGES;
            let near = w.visible_indices(&rules, 1);
            assert!(
                near.len() <= 9 && near.iter().all(|i| want.contains(i)),
                "{line}"
            );
            contexts += 1;
            far += usize::from(want.len() > near.len());
        }
        assert_eq!(contexts, 600);
        assert!(far > 300, "{far}");
    }

    /// `observe` asks [`WorldState::visible_indices`] once where it asked
    /// [`WorldState::sees_now`] for each unit (#868): on every tile both say the same.
    #[test]
    fn the_two_sight_rules_agree_on_every_tile() {
        let mut compared = 0;
        for (seed, width, height, flat, apart, far) in [
            (1, 40, 30, false, false, false),
            (2, 50, 80, true, false, true),
            (2, 50, 80, true, true, false),
            (2, 50, 80, true, true, true),
            (3, 32, 24, false, false, true),
        ] {
            let config = crate::newgame::NewGameConfig {
                gameplay_seed: seed,
                civilizations: 5,
                world: crate::worldgen::WorldConfig {
                    seed,
                    width,
                    height,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut rules =
                tot_kit::parse_rules(include_str!("../tests/fixtures/campaign-rules.txt"));
            let mut w = Game::generated(config, rules.clone()).unwrap().world;
            if flat {
                w.game_flags |= 0x8000;
                if apart {
                    w.corrections |= crate::movement::FLAT_EDGES;
                }
            }
            if far {
                w.corrections |= FAR_SIGHT;
                sighted(&mut rules);
            }
            let (w2, h) = (2 * w.map.stored_w as u16, w.map.stored_h as u16);
            // Units of every civ on the edges, in the corners and inside, a dead one, and cities.
            let sample = w.units.iter().find(|u| u.id != 0).unwrap().clone();
            let spots = [
                (0, 0),
                (w2 - 2, 0),
                (1, 1),
                (w2 - 1, h - 1),
                (0, h / 2 * 2 - 2),
            ];
            for (k, &(x, y)) in spots.iter().enumerate() {
                let mut unit = sample.clone();
                (unit.id, unit.owner, unit.type_id) = (9000 + k as u32, k as u8 + 1, k as u8);
                (unit.x, unit.y) = (x, y);
                w.units.push(unit.clone());
                (unit.id, unit.x, unit.y) = (0, w2 / 2, h / 2 * 2);
                w.units.push(unit);
            }
            let mut city =
                crate::boot(&crate::tests_support::synthetic_save(), 0).cities[0].clone();
            for (k, &(x, y)) in spots.iter().enumerate() {
                (city.city_id, city.owner) = (800 + k as u32, (k as u16 + 2) % 7);
                (city.x, city.y) = ((x + 6) % w2, y);
                w.cities.push(city.clone());
            }
            for civ in 0..8 {
                let once = w.visible_indices(&rules, civ);
                for y in 0..h {
                    for x in (y & 1..w2).step_by(2) {
                        let index = w.map.stored_index(x, y).unwrap();
                        assert_eq!(
                            once.binary_search(&index).is_ok(),
                            w.sees_now(&rules, civ, x, y),
                            "civ {civ} at ({x}, {y}) of {width} x {height}"
                        );
                        compared += 1;
                    }
                }
            }
        }
        assert!(compared > 20_000, "{compared} tiles");
    }

    #[test]
    fn pillage_orders_round_trip_through_the_order_log_text() {
        for (choice, sure) in [(0, false), (0x20, false), (0x42, true)] {
            let order = Order::Pillage {
                unit: 3,
                choice,
                sure,
            };
            assert_eq!(Order::parse(&order.to_string()), Some(order));
        }
        assert_eq!(
            Order::Pillage {
                unit: 3,
                choice: 8,
                sure: true
            }
            .to_string(),
            "pillage 3 8 1"
        );
    }

    fn game(seed: u64) -> Game {
        let rules = tot_kit::parse_rules(RULES);
        let mut g = Game::new("synthetic.sav", &synthetic_save_bytes(), seed, rules, None).unwrap();
        for civ in 1..8 {
            g.players[civ] = Some(Box::new(RandomPlayer::new(seed, civ as u8)));
        }
        g
    }

    #[test]
    fn occupation_logs_replay_and_citytaken_effects_apply() {
        let rules = tot_kit::parse_rules(RULES);
        let mut raw = synthetic_save_bytes();
        let parsed = tot_kit::parse_sav(&raw).unwrap();
        let base = parsed.city_offset;
        raw[base..base + 2].copy_from_slice(&4u16.to_le_bytes());
        raw[base + 2..base + 4].copy_from_slice(&0u16.to_le_bytes());
        raw[base + 10] = 2;
        raw[base + 11] = 3;
        raw[base + 12] = 2;
        raw[base + 86..base + 90].copy_from_slice(&1u32.to_le_bytes());
        let mut editor = tot_kit::SavEditor::new(&raw).unwrap();
        editor.set_unit_type(0, 1).unwrap();
        editor.set_unit_pos(0, 2, 0).unwrap();
        editor.set_unit_pos(1, 7, 3).unwrap();
        let raw = editor.into_bytes();
        let events = || {
            crate::events::EventEngine::new(tot_kit::parse_events(
            "@IF\nCITYTAKEN\ncity=City0\nattacker=Testers\ndefender=ANYBODY\n@THEN\nCHANGEMONEY\nreceiver=TriggerAttacker\namount=17\nJUSTONCE\n@ENDIF\n"
        ).unwrap())
        };
        let mut game = Game::new("occupation", &raw, 17, rules.clone(), Some(events())).unwrap();
        // #640: a plain move never enters the undefended enemy city.
        let before = game.world.checksum();
        assert_eq!(
            game.submit(
                1,
                Order::Move {
                    unit: 0,
                    to: (4, 0)
                }
            ),
            OrderResult::Rejected("undefended enemy city: occupy it instead")
        );
        assert_eq!(game.world.checksum(), before);
        assert_eq!(game.world.units[0].x, 2);
        assert_eq!(
            game.submit(1, Order::OccupyCity { unit: 0, city: 0 }),
            OrderResult::Occupied {
                city: 0,
                razed: false
            }
        );
        assert_eq!(game.world.cities[0].owner, 1);
        assert_eq!(game.world.treasury[1], 17);
        assert_eq!(game.events.as_ref().unwrap().fired_count(), 1);
        assert!(game.log().contains("occupy 0 0 = occupied 0 0"));
        let replay = Game::replay("occupation", &raw, rules, Some(events()), game.log()).unwrap();
        assert_eq!(replay.world.checksum(), game.world.checksum());
        assert_eq!(replay.events.as_ref().unwrap().fired_count(), 1);
    }

    /// RG-8 acceptance (CI half): random play logs orders and results,
    /// and the log replays bit-exact on a fresh boot.
    #[test]
    fn random_play_replays_bit_exact() {
        let mut g = game(11);
        for _ in 0..20 {
            g.play_turn();
        }
        let log = g.log().to_string();
        assert!(log.lines().filter(|l| l.starts_with("R ")).count() == 20);
        assert!(log.contains("= moved"), "some moves happen");
        assert!(log.contains("= rejected"), "some orders are rejected");
        let rules = tot_kit::parse_rules(RULES);
        let r = Game::replay("synthetic.sav", &synthetic_save_bytes(), rules, None, &log).unwrap();
        assert_eq!(r.world.checksum(), g.world.checksum());
        assert_eq!(r.log(), log);
    }

    /// A tampered result line is caught at that line; a wrong seed or save
    /// is caught at the header.
    #[test]
    fn tampering_is_detected_at_the_line() {
        let mut g = game(5);
        for _ in 0..3 {
            g.play_turn();
        }
        let log = g.log().to_string();
        let rules = || tot_kit::parse_rules(RULES);
        let (n, line) = log
            .lines()
            .enumerate()
            .find(|(_, l)| l.ends_with("= moved"))
            .expect("a move");
        let bad = log.replacen(line, &line.replace("= moved", "= ended"), 1);
        let err = Game::replay(
            "synthetic.sav",
            &synthetic_save_bytes(),
            rules(),
            None,
            &bad,
        )
        .err()
        .expect("tampering detected");
        assert!(err.starts_with(&format!("line {}:", n + 1)), "{err}");
        let mut other = synthetic_save_bytes();
        *other.last_mut().unwrap() ^= 1;
        assert!(Game::replay("synthetic.sav", &other, rules(), None, &log).is_err());
        // Turn labels are part of the canonical record, even when the
        // order result and checksum happen to be unchanged.
        let bad_turn = log.replacen("T 1 C ", "T 999 C ", 1);
        assert_ne!(bad_turn, log);
        assert!(Game::replay(
            "synthetic.sav",
            &synthetic_save_bytes(),
            rules(),
            None,
            &bad_turn
        )
        .is_err());
        let record = log.lines().find(|l| l.starts_with("R ")).unwrap();
        let checksum = record.split_whitespace().nth(2).unwrap();
        let bad_turn = log.replacen(record, &format!("R 999 {checksum}"), 1);
        assert!(Game::replay(
            "synthetic.sav",
            &synthetic_save_bytes(),
            rules(),
            None,
            &bad_turn
        )
        .is_err());
    }

    /// Orders are validated: foreign units and cities, non-neighbours and
    /// unknown prerequisites are rejected without changing the world.
    #[test]
    fn invalid_orders_change_nothing() {
        let mut g = game(1);
        g.world.cities[0].city_id = 1;
        let before = g.world.checksum();
        let foreign_unit = g
            .world
            .units
            .iter()
            .position(|u| u.owner != 1 && u.id != 0)
            .unwrap();
        let r = g.world.apply_order(
            &g.rules,
            None,
            1,
            Order::Move {
                unit: foreign_unit,
                to: (0, 0),
            },
        );
        assert_eq!(r, OrderResult::Rejected("not your unit"));
        let own = g.world.units.iter().position(|u| u.owner == 1).unwrap();
        let (x, y) = (g.world.units[own].x, g.world.units[own].y);
        let r = g.world.apply_order(
            &g.rules,
            None,
            1,
            Order::Move {
                unit: own,
                to: (x + 4, y),
            },
        );
        assert_eq!(r, OrderResult::Rejected("not adjacent"));
        let city = g.world.cities.iter().position(|c| c.owner == 1).unwrap();
        // Knights need Chivalry, which civ 1 lacks
        let r = g
            .world
            .apply_order(&g.rules, None, 1, Order::SetProduction { city, item: 2 });
        assert_eq!(r, OrderResult::Rejected("cannot build"));
        assert_eq!(g.world.checksum(), before);
        let r = g
            .world
            .apply_order(&g.rules, None, 1, Order::SetProduction { city, item: -2 });
        assert_eq!(r, OrderResult::ProductionSet);
        assert_eq!(g.world.cities[city].building, -2);
    }

    /// Unit order bytes are reported for the observer's own units only: a
    /// foreign unit in plain sight has no entry (#462).
    #[test]
    fn observation_reports_orders_of_own_units_only() {
        let mut g = game(1);
        let own = g.world.units.iter().position(|u| u.owner == 1).unwrap();
        let foreign = g
            .world
            .units
            .iter()
            .position(|u| u.id != 0 && u.owner != 1)
            .unwrap();
        let at = (g.world.units[own].x, g.world.units[own].y);
        (g.world.units[foreign].x, g.world.units[foreign].y) = at;
        g.world.units[own].orders = 1;
        g.world.units[foreign].orders = 2;
        let obs = g.world.observe(&g.rules, 1, None);
        assert!(obs.units.iter().any(|u| u.index == foreign), "visible");
        assert!(obs.unit_orders.contains(&(own, 1)));
        assert!(obs
            .unit_orders
            .iter()
            .all(|(i, _)| g.world.units[*i].owner == 1));
    }

    /// The observation hides foreign units out of sight and shows only seen
    /// terrain.
    #[test]
    fn observation_respects_fog() {
        let mut g = game(1);
        for (i, c) in g.world.cities.iter_mut().enumerate() {
            c.city_id = i as u32 + 1;
        }
        let before = g.world.checksum();
        let obs = g.world.observe(&g.rules, 1, None);
        assert_eq!(
            before,
            g.world.checksum(),
            "observation must not refresh mutable caches"
        );
        assert_eq!(
            obs.city_economy.len(),
            g.world.cities.iter().filter(|c| c.owner & 15 == 1).count()
        );
        assert!(!obs.city_economy.is_empty());
        assert!(obs
            .city_economy
            .iter()
            .all(|e| g.world.cities[e.index].owner & 15 == 1));
        for c in g.world.cities.iter_mut().filter(|c| c.owner & 15 != 1) {
            c.buildings = [255; 5];
            c.net_taxes = 999;
            c.net_science = 888;
        }
        assert_eq!(
            obs.city_economy,
            g.world.observe(&g.rules, 1, None).city_economy,
            "foreign private building/cache fields must not leak into own economy"
        );
        assert!(obs
            .units
            .iter()
            .all(|u| u.owner == 1 || g.world.sees_now(&g.rules, 1, u.x, u.y)));
        assert!(obs
            .units
            .iter()
            .filter(|u| u.owner != 1)
            .all(|u| u.moves_left == 0));
        let i = obs
            .seen
            .iter()
            .position(Option::is_some)
            .expect("some seen tile");
        let t = obs.seen[i].unwrap();
        assert_eq!(
            (t.terrain, t.river, t.road),
            (
                g.world.map.terrain[i],
                g.world.map.river[i],
                g.world.map.road[i]
            )
        );
        assert_eq!(
            obs.seen.iter().filter(|v| v.is_some()).count(),
            g.world.map.visible.iter().filter(|&&v| v & 2 != 0).count(),
            "exactly the tiles with civ 1's visibility bit"
        );
        assert!(obs
            .cities
            .iter()
            .filter(|c| c.owner != 1)
            .all(|c| c.output.is_none()));
    }
}
