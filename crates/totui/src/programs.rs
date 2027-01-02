//! The table of the programs that know a scenario (`docs/play/players.json`) and the programs' own text, which is a part of
//! ToTEngine: nothing that a scenario or an installation brings is ever run.

use engine::newgame::NewGameConfig;
use serde::Deserialize;
use std::sync::OnceLock;

const TABLE: &str = include_str!("../../../docs/play/players.json");

/// The Python files of the programs that a client can run beside itself.
pub(crate) const SOURCES: [(&str, &str); 49] = [
    ("seat", include_str!("../../../tools/player/seat.py")),
    ("skills", include_str!("../../../tools/player/skills.py")),
    (
        "settling",
        include_str!("../../../tools/player/settling.py"),
    ),
    ("landwar", include_str!("../../../tools/player/landwar.py")),
    ("purse", include_str!("../../../tools/player/purse.py")),
    (
        "falklands",
        include_str!("../../../tools/player/falklands.py"),
    ),
    (
        "hannibal",
        include_str!("../../../tools/player/hannibal.py"),
    ),
    (
        "hannibal_road",
        include_str!("../../../tools/player/hannibal_road.py"),
    ),
    ("rome", include_str!("../../../tools/player/rome.py")),
    ("beside", include_str!("../../../tools/player/beside.py")),
    ("fleet", include_str!("../../../tools/player/fleet.py")),
    ("tactics", include_str!("../../../tools/player/tactics.py")),
    (
        "city_care",
        include_str!("../../../tools/player/city_care.py"),
    ),
    (
        "standard",
        include_str!("../../../tools/player/standard.py"),
    ),
    (
        "tweaks.civil_war_south",
        include_str!("../../../tools/player/tweaks/civil_war_south.py"),
    ),
    (
        "fixes",
        include_str!("../../../tools/player/fixes/__init__.py"),
    ),
    (
        "fixes.common",
        include_str!("../../../tools/player/fixes/common.py"),
    ),
    (
        "fixes.guard_objectives",
        include_str!("../../../tools/player/fixes/guard_objectives.py"),
    ),
    (
        "fixes.spend_gold",
        include_str!("../../../tools/player/fixes/spend_gold.py"),
    ),
    (
        "fixes.calm_cities",
        include_str!("../../../tools/player/fixes/calm_cities.py"),
    ),
    (
        "fixes.rehome",
        include_str!("../../../tools/player/fixes/rehome.py"),
    ),
    (
        "wonder_points",
        include_str!("../../../tools/player/wonder_points.py"),
    ),
    (
        "tweaks.rise_of_rome",
        include_str!("../../../tools/player/tweaks/rise_of_rome.py"),
    ),
    (
        "fixes.finish_wonders",
        include_str!("../../../tools/player/fixes/finish_wonders.py"),
    ),
    (
        "fixes.take_objectives",
        include_str!("../../../tools/player/fixes/take_objectives.py"),
    ),
    (
        "fixes.muster",
        include_str!("../../../tools/player/fixes/muster.py"),
    ),
    (
        "fixes.sortie",
        include_str!("../../../tools/player/fixes/sortie.py"),
    ),
    (
        "fixes.keep_peace",
        include_str!("../../../tools/player/fixes/keep_peace.py"),
    ),
    (
        "fixes.press_on",
        include_str!("../../../tools/player/fixes/press_on.py"),
    ),
    (
        "tweaks.ae1200",
        include_str!("../../../tools/player/tweaks/ae1200.py"),
    ),
    (
        "tweaks.rise_of_rome_peace",
        include_str!("../../../tools/player/tweaks/rise_of_rome_peace.py"),
    ),
    (
        "tweaks.rise_of_rome_wonders",
        include_str!("../../../tools/player/tweaks/rise_of_rome_wonders.py"),
    ),
    (
        "tweaks.fall_rome_vandals",
        include_str!("../../../tools/player/tweaks/fall_rome_vandals.py"),
    ),
    (
        "tweaks.american_revolution",
        include_str!("../../../tools/player/tweaks/american_revolution.py"),
    ),
    (
        "fixes.land",
        include_str!("../../../tools/player/fixes/land.py"),
    ),
    (
        "fixes.grow_cities",
        include_str!("../../../tools/player/fixes/grow_cities.py"),
    ),
    (
        "fixes.work_land",
        include_str!("../../../tools/player/fixes/work_land.py"),
    ),
    (
        "fixes.build_up",
        include_str!("../../../tools/player/fixes/build_up.py"),
    ),
    (
        "fixes.learn_govern",
        include_str!("../../../tools/player/fixes/learn_govern.py"),
    ),
    (
        "fixes.fly_home",
        include_str!("../../../tools/player/fixes/fly_home.py"),
    ),
    (
        "tweaks.standard_games",
        include_str!("../../../tools/player/tweaks/standard_games.py"),
    ),
    (
        "fixes.buy_towns",
        include_str!("../../../tools/player/fixes/buy_towns.py"),
    ),
    (
        "fixes.good_odds",
        include_str!("../../../tools/player/fixes/good_odds.py"),
    ),
    (
        "fixes.hold_conquered",
        include_str!("../../../tools/player/fixes/hold_conquered.py"),
    ),
    (
        "fixes.sell_buildings",
        include_str!("../../../tools/player/fixes/sell_buildings.py"),
    ),
    (
        "tweaks.jihad_byzantines",
        include_str!("../../../tools/player/tweaks/jihad_byzantines.py"),
    ),
    (
        "tweaks.fall_rome_west_romans",
        include_str!("../../../tools/player/tweaks/fall_rome_west_romans.py"),
    ),
    (
        "tweaks.east_wind_prince",
        include_str!("../../../tools/player/tweaks/east_wind_prince.py"),
    ),
    // A folder of tweaks, without a text of its own.
    ("tweaks", ""),
];

/// The plans, to be read before a game.
const PLANS: [(&str, &str); 20] = [
    (
        "docs/play/nearest-sides-2/byzantines.md",
        include_str!("../../../docs/play/nearest-sides-2/byzantines.md"),
    ),
    (
        "docs/play/nearest-sides-2/west-romans.md",
        include_str!("../../../docs/play/nearest-sides-2/west-romans.md"),
    ),
    (
        "docs/play/nearest-sides-2/japanese.md",
        include_str!("../../../docs/play/nearest-sides-2/japanese.md"),
    ),
    (
        "docs/play/standard-games-partner.md",
        include_str!("../../../docs/play/standard-games-partner.md"),
    ),
    (
        "docs/play/ae1200/strategy.md",
        include_str!("../../../docs/play/ae1200/strategy.md"),
    ),
    (
        "docs/play/standard-beside.md",
        include_str!("../../../docs/play/standard-beside.md"),
    ),
    (
        "docs/play/rise-of-rome/strategy.md",
        include_str!("../../../docs/play/rise-of-rome/strategy.md"),
    ),
    (
        "docs/play/rise-of-rome/peace-and-wonders.md",
        include_str!("../../../docs/play/rise-of-rome/peace-and-wonders.md"),
    ),
    (
        "docs/play/rise-of-rome/carthage-seleucids.md",
        include_str!("../../../docs/play/rise-of-rome/carthage-seleucids.md"),
    ),
    (
        "docs/play/nearest-sides/vandals.md",
        include_str!("../../../docs/play/nearest-sides/vandals.md"),
    ),
    (
        "docs/play/american-revolution/americans.md",
        include_str!("../../../docs/play/american-revolution/americans.md"),
    ),
    (
        "docs/play/civil-war-south/strategy.md",
        include_str!("../../../docs/play/civil-war-south/strategy.md"),
    ),
    (
        "docs/play/rome/strategy.md",
        include_str!("../../../docs/play/rome/strategy.md"),
    ),
    (
        "docs/play/falklands/strategy.md",
        include_str!("../../../docs/play/falklands/strategy.md"),
    ),
    (
        "docs/play/hannibal/road-diary.md",
        include_str!("../../../docs/play/hannibal/road-diary.md"),
    ),
    (
        "docs/play/hannibal/strategy.md",
        include_str!("../../../docs/play/hannibal/strategy.md"),
    ),
    (
        "docs/play/ae3500/strategy.md",
        include_str!("../../../docs/play/ae3500/strategy.md"),
    ),
    (
        "docs/play/ae3500-hand/strategy.md",
        include_str!("../../../docs/play/ae3500-hand/strategy.md"),
    ),
    (
        "docs/play/independence/strategy.md",
        include_str!("../../../docs/play/independence/strategy.md"),
    ),
    (
        "docs/play/alexander/strategy.md",
        include_str!("../../../docs/play/alexander/strategy.md"),
    ),
];

/// What a row can be used for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Use {
    /// To see it play.
    Watch,
    /// It holds the seat alone, from the command line.
    PlaysForMe,
    /// It proposes its orders to a person in the clients.
    PlaysWithMe,
    /// There is a plan or a diary to read.
    Read,
}

/// The points at the end, in the mean of the games of a measurement: its own, and the standard AI's in the same seat on the same
/// seeds.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Points {
    pub mean: f64,
    pub standard: f64,
    /// For a marginal victory.
    pub needed: u32,
}

/// Games that were played to measure it. Never shown without its conditions.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Measured {
    pub won: u32,
    pub of: u32,
    /// Which seeds, as one says it.
    pub seeds: String,
    /// The commit of the build, and the day.
    pub build: String,
    pub day: String,
    /// Who played all others.
    pub against: String,
    pub difficulty: u8,
    pub barbarians: u8,
    #[serde(default)]
    pub points: Option<Points>,
    /// What the standard AI won in the same seat on the same seeds.
    #[serde(default)]
    pub standard_won: Option<u32>,
    /// What the side won, and of how many games, where its seat only ended its turns.
    #[serde(default)]
    pub idle: Option<[u32; 2]>,
    /// Practice and no judgement: for a version to be looked at, never in a release.
    #[serde(default)]
    pub practice: bool,
    /// The program or the game's rules were others then: not to be added to the newer ones.
    #[serde(default)]
    pub apart: bool,
    /// What must be known besides to read the figure rightly.
    #[serde(default)]
    pub note: String,
    /// The page with all of it.
    pub page: String,
}

/// A side wins about as often when nobody gives an order: at least three quarters of the share. Then the victory is the other
/// side's failure.
pub(crate) fn as_often_idle(won: u32, of: u32, idle: Option<[u32; 2]>) -> bool {
    idle.is_some_and(|[w, n]| won > 0 && n > 0 && w * of * 4 >= won * n * 3)
}

impl Measured {
    /// "18 of 24", or "6 of 8 in practice".
    pub fn figure(&self) -> String {
        let practice = if self.practice { " in practice" } else { "" };
        format!("{} of {}{practice}", self.won, self.of)
    }

    pub fn as_often_idle(&self) -> bool {
        as_often_idle(self.won, self.of, self.idle)
    }
}

/// What a program has reached that is no partner: all its tests under the conditions of the newest.
#[derive(Debug, Clone, PartialEq)]
pub struct Better {
    pub all: Measured,
    points: Option<Points>,
}

fn round(n: f64) -> String {
    match (n * 10.).round() / 10. {
        n if n.fract() == 0. => format!("{n:.0}"),
        n => format!("{n:.1}"),
    }
}

impl Better {
    /// Both figures, each beside the standard AI's where that is known.
    pub fn said(&self) -> String {
        let (m, level) = (&self.all, level(self.all.difficulty));
        let mut out = match m.won {
            0 => format!("It has not won in {} test games on {level}", m.of),
            won => format!("It won {won} of {} test games on {level}", m.of),
        };
        if let Some(won) = m.standard_won {
            out += &format!(", the standard AI {won}");
        }
        if let Some(p) = self.points {
            let other = match m.won {
                0 => format!(", the standard AI {}", round(p.standard)),
                _ => String::new(),
            };
            out += &format!(
                "; {} points on average{other}, {} are needed",
                round(p.mean),
                p.needed
            );
        }
        out.push('.');
        if m.as_often_idle() {
            out += " It wins as often without an order.";
        }
        out
    }

    /// The line of a card, the longest first.
    pub fn card(&self) -> Vec<String> {
        let m = &self.all;
        match (m.won, self.points) {
            (0, Some(p)) => {
                let points = format!("Partner: {} of {} points", p.mean.round(), p.needed);
                vec![
                    format!("{points} · standard AI {}", p.standard.round()),
                    points,
                ]
            }
            _ => vec![
                format!(
                    "Partner won {} of {} on {}",
                    m.won,
                    m.of,
                    level(m.difficulty)
                ),
                format!("Won {} of {}", m.won, m.of),
            ],
        }
    }

    /// The share of games won, and of the points needed, in thousandths.
    pub fn share(&self) -> (u32, u32) {
        let points = self
            .points
            .map_or(0., |p| p.mean * 1000. / f64::from(p.needed.max(1)));
        (self.all.won * 1000 / self.all.of.max(1), points as u32)
    }
}

/// The same program with its attacks that are almost sure to fail, and without them, on the same fresh seeds.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sacrifices {
    pub won_with: u32,
    pub won_without: u32,
    pub of: u32,
    /// The page with all of it.
    pub page: String,
}

/// The standard game that a program was tested in. Level, barbarians and opponents stand with each measurement; all that is not
/// named here was as the page of a new game has it first.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct World {
    /// In the word of [`engine::kinds::Kind`].
    pub kind: String,
    /// Columns and rows, as the page says them: 50 and 80.
    pub size: [u16; 2],
    /// Civilizations, the person's among them.
    pub sides: u8,
}

impl World {
    /// What of a new game is otherwise than in the tests, in the words of the page.
    pub fn other(&self, m: &Measured, c: &NewGameConfig, against: &str) -> Vec<&'static str> {
        let (o, usual) = (&c.options, NewGameConfig::default());
        let shape = &o.shape;
        let rules = o.bloodlust || o.simple_combat || o.no_restart || shape.flat;
        let all = [
            (
                "kind of game",
                o.kind.word() != self.kind || o.pack.is_some(),
            ),
            (
                "world size",
                [c.world.width / 2, c.world.height] != self.size,
            ),
            (
                "land",
                c.world.land_percent != usual.world.land_percent
                    || (shape.form, shape.age) != (0, 0),
            ),
            ("climate", (shape.climate, shape.temperature) != (0, 0)),
            ("difficulty", c.difficulty != m.difficulty),
            ("number of sides", c.civilizations != self.sides),
            ("opponents", against != m.against),
            ("barbarians", o.barbarians != m.barbarians),
            ("rules", rules),
            ("start", o.start != 0),
        ];
        all.into_iter().filter(|a| a.1).map(|a| a.0).collect()
    }

    /// "a map of 50 x 80 with 5 civilizations on Prince".
    pub fn said(&self, m: &Measured) -> String {
        let [x, y] = self.size;
        let map = match self.size {
            [40, 50] => "a small map".into(),
            [50, 80] => "a normal map".into(),
            [75, 120] => "a large map".into(),
            _ => format!("a map of {x}x{y}"),
        };
        format!(
            "{map} with {} civilizations, on {}",
            self.sides,
            levels(m.difficulty, m.barbarians)
        )
    }
}

/// The program for a standard game with these settings and the person in the place `civ` that is a partner, and what of them is otherwise than in its tests. The
/// one with the fewest differences.
pub fn for_a_new_game(
    c: &NewGameConfig,
    against: &str,
    civ: u8,
) -> Option<(&'static Program, Vec<&'static str>)> {
    let all = all().iter().filter(|p| p.is_partner());
    let fits = all.filter_map(|p| {
        let mut other = p.world.as_ref()?.other(p.measured.first()?, c, against);
        // How well it plays another place nobody has tested.
        if p.civ != 0 && p.civ != civ {
            other.push("your people");
        }
        Some((p, other))
    });
    fits.min_by_key(|f| f.1.len())
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Program {
    pub id: String,
    /// "the West Roman program".
    pub name: String,
    /// As the installation has it: `FallRome/ROMFALL.scn`. Nothing for a program of standard games.
    #[serde(default)]
    pub scenario: String,
    #[serde(default)]
    pub world: Option<World>,
    /// What that is in any other folder ([`Which`]).
    #[serde(default, deserialize_with = "hex")]
    pub mark: Option<u64>,
    /// None where it plays any.
    #[serde(default)]
    pub civ: u8,
    #[serde(default)]
    pub side: String,
    /// The file of `tools/player` without its ending; a point stands for a folder.
    pub module: String,
    pub uses: Vec<Use>,
    /// The newest first.
    pub measured: Vec<Measured>,
    /// What its hopeless attacks are worth, where that was measured.
    #[serde(default)]
    pub sacrifices: Option<Sacrifices>,
    /// What it cannot do, in a sentence, if there is such.
    #[serde(default)]
    pub note: String,
    /// Its plan, or the diary of the games.
    pub plan: String,
}

impl Program {
    /// It can sit beside a person here.
    pub fn plays_with_me(&self) -> bool {
        self.uses.contains(&Use::PlaysWithMe)
    }

    /// The game's own AI as it is, which can sit in any seat.
    pub fn is_standard(&self) -> bool {
        self.module == "standard"
    }

    /// It can, and it has won at least half of its tests under these conditions, as every judgement demands, and more than who
    /// only ends the turns: only such a one is offered first.
    pub fn is_partner(&self) -> bool {
        let good = |m: &Measured| m.won > 0 && m.won * 2 >= m.of && !m.as_often_idle();
        self.plays_with_me() && self.won().is_some_and(|m| good(&m))
    }

    /// It can sit beside a person and is no partner, but has won at least once or reached more points than the standard AI.
    pub fn better(&self) -> Option<Better> {
        let all = self
            .won()
            .filter(|_| self.plays_with_me() && !self.is_partner())?;
        let points = all.points;
        let more = points.is_some_and(|p| p.mean > p.standard);
        (all.won > 0 || more).then_some(Better { all, points })
    }

    /// It has won more games with its hopeless attacks than without them.
    pub fn sacrifices_help(&self) -> bool {
        (self.sacrifices.as_ref()).is_some_and(|s| s.won_with > s.won_without)
    }

    /// Both figures, and no word about the reason, which nobody has measured.
    pub fn sacrifices_said(&self) -> Option<String> {
        let s = self.sacrifices.as_ref()?;
        Some(format!(
            "It also attacks where defeat is almost certain. With such attacks it won {} of {} test games, without them {} of the same {}. Why has not been measured.",
            s.won_with, s.of, s.won_without, s.of
        ))
    }

    /// Its plan as it stands in the documents, without the signs of the page.
    pub fn plan_text(&self) -> String {
        let text = PLANS.iter().find(|p| p.0 == self.plan).map_or("", |p| p.1);
        let mut rest = text.replace("**", "").replace('`', "");
        // "[the words](where they lead)": the words.
        let mut out = String::new();
        while let Some((before, link)) = rest.split_once('[') {
            out.push_str(before);
            let whole = link
                .split_once("](")
                .filter(|(words, _)| !words.contains(['[', '\n']))
                .and_then(|(words, after)| Some((words, after.split_once(')')?.1)));
            match whole {
                Some((words, after)) => {
                    out.push_str(words);
                    rest = after.to_string();
                }
                None => {
                    out.push('[');
                    rest = link.to_string();
                }
            }
        }
        out + &rest
    }

    /// What it has won in all tests under the conditions of the newest: the newest alone would flatter one program and be bad
    /// luck for another.
    pub fn won(&self) -> Option<Measured> {
        let newest = self.measured.first()?;
        let same = |m: &&Measured| {
            let conditions = |m: &Measured| (m.difficulty, m.barbarians, m.against.clone());
            !m.apart && conditions(m) == conditions(newest)
        };
        let mut all = newest.clone();
        for m in self.measured.iter().skip(1).filter(same) {
            all.won += m.won;
            all.of += m.of;
            all.standard_won = all.standard_won.zip(m.standard_won).map(|(a, b)| a + b);
            all.idle = match (all.idle, m.idle) {
                (Some([a, b]), Some([c, d])) => Some([a + c, b + d]),
                (one, other) => one.or(other),
            };
        }
        Some(all)
    }

    /// The measurements before the newest, each with its conditions.
    pub fn older_records(&self) -> Vec<String> {
        let older = self.measured.iter().skip(1);
        older
            .map(|m| {
                let note = match m.note.is_empty() {
                    true => String::new(),
                    false => format!("; {}", m.note),
                };
                format!(
                    "Before that: {} of {} (seeds {}), on {}, against {}, {}, build {}{note}.",
                    m.won,
                    m.of,
                    m.seeds,
                    levels(m.difficulty, m.barbarians),
                    opponents(&m.against),
                    m.day,
                    m.build,
                )
            })
            .collect()
    }

    /// Its record in two lines, with its conditions. `own` is the commit of this build.
    pub fn record(&self, own: Option<&str>) -> Vec<String> {
        let Some(m) = self.measured.first() else {
            return vec!["Nobody has measured how often it wins.".into()];
        };
        let older = match own {
            Some(own) if own.starts_with(&m.build) || m.build.starts_with(own) => "this build",
            _ => "an older build",
        };
        let mut letters = self.name.chars();
        let first: String = letters
            .next()
            .into_iter()
            .flat_map(char::to_uppercase)
            .collect();
        let capital = first + letters.as_str();
        let mut lines = vec![format!(
            "{} won {} of {} games of its own (seeds {}), on {}, against {}, {}.",
            capital,
            m.won,
            m.of,
            m.seeds,
            levels(m.difficulty, m.barbarians),
            opponents(&m.against),
            m.day
        )];
        if let Some([won, of]) = self.won().and_then(|all| all.idle) {
            lines.push(format!(
                "Without an order, only ending its turns, the side won {won} of {of}."
            ));
        }
        if let Some(all) = self.won().filter(|all| all.of > m.of) {
            lines.push(format!(
                "In all tests under these conditions it won {} of {}.",
                all.won, all.of
            ));
        }
        lines.push(format!(
            "Measured on {older} of ToTEngine ({}){}. With you beside it nobody has measured it.",
            m.build,
            match m.note.is_empty() {
                true => String::new(),
                false => format!("; {}", m.note),
            }
        ));
        lines
    }
}

pub(crate) fn level(difficulty: u8) -> &'static str {
    let names = ["Chieftain", "Warlord", "Prince", "King", "Emperor", "Deity"];
    names.get(usize::from(difficulty)).copied().unwrap_or("?")
}

pub(crate) fn levels(difficulty: u8, barbarians: u8) -> String {
    let wild = [
        "Villages Only",
        "Roving Bands",
        "Restless Tribes",
        "Raging Hordes",
    ];
    let at = |names: &[&'static str], n: u8| names.get(usize::from(n)).copied().unwrap_or("?");
    format!("{} with {}", level(difficulty), at(&wild, barbarians))
}

pub(crate) fn opponents(policy: &str) -> &'static str {
    match policy {
        "original-units-1" => "the original's AI",
        "builtin-1" => "ToTEngine's own AI",
        _ => "other computer players",
    }
}

#[derive(Deserialize)]
struct Table {
    #[serde(rename = "about")]
    _about: String,
    programs: Vec<Program>,
}

#[cfg(test)]
thread_local! {
    /// A test brings its own programs, for kinds of which none is there yet.
    static MADE_UP: std::cell::Cell<Option<&'static [Program]>> = const { std::cell::Cell::new(None) };
}

#[cfg(test)]
pub(crate) fn made_up(rows: Vec<Program>) {
    MADE_UP.set(Some(rows.leak()));
}

/// All rows. A table that cannot be read has none; a test keeps it readable.
pub fn all() -> &'static [Program] {
    #[cfg(test)]
    if let Some(rows) = MADE_UP.get() {
        return rows;
    }
    static ROWS: OnceLock<Vec<Program>> = OnceLock::new();
    ROWS.get_or_init(|| {
        let table = serde_json::from_str::<Table>(TABLE);
        table.map_or_else(|_| Vec::new(), |t| t.programs)
    })
}

/// A scenario as the tables are asked for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Which<'a> {
    path: &'a str,
    /// By its content ([`crate::resources::edition::known_by`]), where its file has been read.
    mark: Option<u64>,
}

impl<'a> Which<'a> {
    pub fn of(path: &'a str, mark: Option<u64>) -> Self {
        Self { path, mark }
    }

    /// Its rows of a table, by what each says of its scenario: path and mark. They are found by the mark, in whatever folder
    /// the file lies; where no row has that one, by folder and file, for a file that somebody has changed. A row without a
    /// mark is known by its path alone.
    pub(crate) fn rows<T>(self, table: &[T], said: impl Fn(&T) -> (&str, Option<u64>)) -> Vec<&T> {
        let here = tail(self.path);
        let same = |row: &&T| match said(row) {
            (_, Some(mark)) => self.mark == Some(mark),
            (path, None) => tail(path) == here,
        };
        let mut found: Vec<&T> = table.iter().filter(same).collect();
        // One file may lie in two places, and each have its row.
        found.sort_by_key(|r| tail(said(r).0) != here);
        match found.is_empty() {
            true => table.iter().filter(|r| tail(said(r).0) == here).collect(),
            false => found,
        }
    }
}

impl<'a> From<&'a str> for Which<'a> {
    fn from(path: &'a str) -> Self {
        Self::of(path, None)
    }
}

/// A mark as the tables have it: 16 hex digits.
pub(crate) fn hex<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Option<u64>, D::Error> {
    let text = String::deserialize(from)?;
    let mark = (text.len() == 16).then(|| u64::from_str_radix(&text, 16).ok());
    let wrong = || serde::de::Error::custom("a mark is 16 hex digits");
    mark.flatten().map(Some).ok_or_else(wrong)
}

fn rows(which: Which) -> Vec<&'static Program> {
    which.rows(all(), |p| (&p.scenario, p.mark))
}

/// All rows of a scenario, whatever they can be used for, the best first: who plays with a person, then who wins most.
pub fn about<'a>(which: impl Into<Which<'a>>) -> Vec<&'static Program> {
    let mut out = rows(which.into());
    let part = |p: &Program| {
        let m = p.measured.first();
        m.map_or(0, |m| m.won * 1000 / m.of.max(1))
    };
    out.sort_by_key(|p| std::cmp::Reverse((p.plays_with_me(), part(p))));
    out
}

/// Folder and file.
fn tail(path: &str) -> Vec<String> {
    let parts: Vec<String> = path.split('/').map(str::to_ascii_lowercase).collect();
    parts[parts.len().saturating_sub(2)..].to_vec()
}

/// The program that can sit beside a person in this seat.
pub fn beside<'a>(which: impl Into<Which<'a>>, civ: u8) -> Option<&'static Program> {
    knows(which).find(|p| p.civ == civ)
}

const STANDARD: &str = "standard-ai";

/// The game's own AI without a correction, for every seat that no program of the table knows. It stands in no row: nothing is
/// claimed for it.
pub fn standard() -> &'static Program {
    static IT: OnceLock<Program> = OnceLock::new();
    IT.get_or_init(|| Program {
        id: STANDARD.into(),
        name: "the standard AI".into(),
        scenario: String::new(),
        world: None,
        mark: None,
        civ: 0,
        side: "your side".into(),
        module: "standard".into(),
        uses: vec![Use::PlaysWithMe],
        measured: Vec::new(),
        sacrifices: None,
        note: String::new(),
        plan: String::new(),
    })
}

/// The program that is offered first in this scenario: the partner that won the largest share of its games.
pub fn partner<'a>(which: impl Into<Which<'a>>) -> Option<&'static Program> {
    best_first(knows(which).filter(|p| p.is_partner()).collect(), |p| p)
        .into_iter()
        .next()
}

/// Partners by their level, then by the share of games won: who wins on Prince or above goes before one that was judged on an
/// easier level, whatever it won there. Of two alike the one that stands first in the table stays first.
pub fn best_first<T>(mut partners: Vec<T>, of: impl Fn(&T) -> &Program) -> Vec<T> {
    const PRINCE: u8 = 2;
    let worth = |p: &Program| {
        p.won().map_or((0, 0.), |m| {
            let share = f64::from(m.won) / f64::from(m.of.max(1));
            (m.difficulty.min(PRINCE), share)
        })
    };
    partners.sort_by(|a, b| {
        let (a, b) = (worth(of(a)), worth(of(b)));
        b.0.cmp(&a.0).then(b.1.total_cmp(&a.1))
    });
    partners
}

/// All programs that can sit beside a person in this scenario, each in its own seat.
pub fn knows<'a>(which: impl Into<Which<'a>>) -> impl Iterator<Item = &'static Program> {
    let rows = rows(which.into()).into_iter();
    rows.filter(|p| p.plays_with_me())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_partner_on_prince_goes_before_a_better_one_on_an_easier_level() {
        let table: Table = serde_json::from_str(TABLE).expect("players.json");
        let of = |id: &str| table.programs.iter().find(|p| p.id == id).expect("a row");
        let british = of("standard-american-revolution-british");
        let americans = of("american-revolution-americans");
        let french = of("american-revolution-french");
        let share = |p: &Program| p.won().map(|m| (m.difficulty, m.won, m.of));
        assert_eq!(share(british), Some((0, 24, 24)));
        assert_eq!(share(americans), Some((2, 23, 24)));
        let sorted = best_first(vec![british, french, americans], |p| p);
        let ids = sorted.iter().map(|p| p.id.as_str()).collect::<Vec<_>>();
        assert_eq!(
            ids,
            [
                "american-revolution-americans",
                "american-revolution-french",
                "standard-american-revolution-british"
            ]
        );
    }

    #[test]
    fn the_table_can_be_read_and_says_nothing_it_cannot_show() {
        let table: Table = serde_json::from_str(TABLE).expect("players.json");
        assert!(!table.programs.is_empty());
        let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
        for p in &table.programs {
            let there = |file: &str| root.join(file).is_file();
            assert!(
                there(&format!("tools/player/{}.py", p.module.replace('.', "/"))),
                "{}",
                p.id
            );
            assert!(there(&p.plan), "{}: {}", p.id, p.plan);
            let plan = p.plan_text();
            assert!(plan.len() > 500, "{}: its plan can be read", p.id);
            assert!(!plan.contains("]("), "{}: links are words", p.id);
            for (older, m) in p.older_records().iter().zip(p.measured.iter().skip(1)) {
                assert!(
                    older.contains(&m.build) && older.contains(&m.seeds),
                    "{older}"
                );
            }
            if let Some(s) = &p.sacrifices {
                assert!(there(&s.page) && s.won_with.max(s.won_without) <= s.of);
                let said = p.sacrifices_said().unwrap();
                assert!(said.contains(&format!("{} of {}", s.won_with, s.of)));
                assert!(said.contains(&format!("without them {} of", s.won_without)));
            }
            for m in &p.measured {
                assert!(there(&m.page), "{}: {}", p.id, m.page);
                assert!(m.won <= m.of && m.of > 0, "{}", p.id);
                assert!(m.points.is_none_or(|p| p.needed > 0 && p.mean >= 0.));
                assert!(m.standard_won.is_none_or(|n| n <= m.of));
                assert!(!m.practice, "{}: practice is no judgement", p.id);
                assert!(m.idle.is_none_or(|[won, of]| of > 0 && won <= of));
            }
            if p.plays_with_me() {
                assert!(SOURCES.iter().any(|s| s.0 == p.module), "{}", p.id);
            }
        }
    }

    #[test]
    fn a_record_is_never_without_its_conditions() {
        let rome = beside("FallRome/ROMFALL.scn", 1).expect("Rome's program");
        let said = rome.record(Some("0000000")).join(" ");
        let m = &rome.measured[0];
        for part in [
            &format!("{} of {}", m.won, m.of),
            &m.seeds,
            &m.build,
            &m.day,
            "the original's AI",
            "Deity with Raging Hordes",
            "an older build",
        ] {
            assert!(said.contains(part), "{part}: {said}");
        }
        let now = rome.record(Some(&m.build)).join(" ");
        assert!(now.contains("this build") && !now.contains("older"));
        assert!(rome.record(None).join(" ").contains("an older build"));
    }

    /// Whatever the folder and the file are called, and where somebody has written other levels into it.
    #[test]
    fn a_scenario_is_known_by_what_it_is() {
        let rome = all().iter().find(|p| p.id == "rome").unwrap();
        let (path, mark) = (rome.scenario.as_str(), rome.mark);
        assert!(mark.is_some());
        let elsewhere = Which::of("Scenario/Mine/other.scn", mark);
        assert_eq!(beside(elsewhere, 1), Some(rome));
        assert_eq!(partner(elsewhere), Some(rome));
        assert_eq!(about(elsewhere), [rome]);
        assert_eq!(beside(elsewhere, 2), None);
        // Another content in that folder: by its path all the same; and in another folder not at all.
        assert_eq!(partner(Which::of(path, Some(1))), Some(rome));
        assert_eq!(partner(Which::of("Scenario/Mine/other.scn", Some(1))), None);
        // What it is comes before what it is called: Hannibal's file under Rome's name.
        let hannibal = all().iter().find(|p| p.id == "hannibal-road").unwrap();
        assert_eq!(partner(Which::of(path, hannibal.mark)), Some(hannibal));

        // A row without a mark is known by its path, beside one that has it; of two rows for one file it is that of the path.
        let table = [
            ("A/x.scn", Some(7)),
            ("B/x.scn", None),
            ("C/x.scn", Some(7)),
        ];
        let said = |r: &(&'static str, Option<u64>)| (r.0, r.1);
        let found = |path, mark| -> Vec<&str> {
            let rows = Which::of(path, mark).rows(&table, |r| said(r));
            rows.iter().map(|r| r.0).collect()
        };
        assert_eq!(found("D/y.scn", Some(7)), ["A/x.scn", "C/x.scn"]);
        assert_eq!(found("c/X.SCN", Some(7)), ["C/x.scn", "A/x.scn"]);
        assert_eq!(found("B/x.scn", Some(8)), ["B/x.scn"]);
        assert_eq!(found("B/x.scn", None), ["B/x.scn"]);
        assert_eq!(found("A/x.scn", None), ["A/x.scn"]);
        assert!(found("D/y.scn", Some(8)).is_empty() && found("D/y.scn", None).is_empty());
    }

    /// A row without a mark is not found in a folder of another name: here is the mark to write, for who has the file.
    #[test]
    fn every_row_whose_scenario_is_here_has_its_mark() {
        let counted = include_str!("../../../docs/play/standard.json");
        let counted: crate::standard::Table = serde_json::from_str(counted).unwrap();
        let counted = counted.scenarios.iter().map(|c| (&c.scenario, c.mark));
        let rows: Vec<_> = (all().iter().map(|p| (&p.scenario, p.mark)))
            .chain(counted)
            .collect();
        let mut without = std::collections::BTreeSet::new();
        let (mut others, mut right) = (without.clone(), without.clone());
        for home in ["CIVTOT_HOME", "CIVMGE_HOME"] {
            let Some(home) = std::env::var_os(home) else {
                continue;
            };
            let home = std::path::Path::new(&home);
            for file in crate::resources::list_scenarios(home) {
                let here = |r: &&(&String, _)| tail(r.0) == tail(&file);
                let Some(row) = rows.iter().find(here) else {
                    continue;
                };
                let bytes = std::fs::read(home.join(&file)).unwrap();
                let mark = crate::resources::edition::known_by(&bytes).unwrap();
                // A saved game keeps the converted file of an older edition.
                let saved = tot_kit::old_save::modern_save(&bytes).unwrap();
                assert_eq!(crate::resources::edition::known_by(&saved), Some(mark));
                match row.1 {
                    None => drop(without.insert(format!("{}: \"{mark:016x}\"", row.0))),
                    // Somebody has changed it, or has another edition of it: its path is enough.
                    Some(known) if known != mark => {
                        eprintln!("{file} is {mark:016x} here");
                        others.insert(row.0.clone());
                    }
                    Some(_) => drop(right.insert(row.0.clone())),
                }
            }
        }
        // One that fits none of the files here is most likely a slip of the pen.
        let wrong: Vec<_> = others.difference(&right).collect();
        assert!(
            wrong.is_empty(),
            "no file here has the \"mark\" of {wrong:?}"
        );
        let without: Vec<_> = without.into_iter().collect();
        assert!(without.is_empty(), "no \"mark\":\n{}", without.join("\n"));
    }

    /// Only tests of the same program under the same conditions are added.
    #[test]
    fn what_was_measured_twice_is_added() {
        let mut p = beside("FallRome/ROMFALL.scn", 1)
            .expect("Rome's program")
            .clone();
        let m = |won, of, difficulty, apart| Measured {
            won,
            of,
            difficulty,
            apart,
            ..p.measured[0].clone()
        };
        let tests = vec![
            m(20, 24, 2, false),
            m(14, 24, 2, false),
            m(9, 24, 2, true),
            m(1, 24, 5, false),
        ];
        p.measured = tests;
        let won = |p: &Program| p.won().map(|m| (m.won, m.of));
        assert_eq!(won(&p), Some((34, 48)));
        let said = p.record(None).join(" ");
        assert!(
            said.contains("won 20 of 24 games") && said.contains("it won 34 of 48."),
            "{said}"
        );
        p.measured.truncate(1);
        assert!(!p.record(None).join(" ").contains("In all tests"));
        p.measured.clear();
        assert_eq!(won(&p), None);
        let of = |id: &str| won(all().iter().find(|p| p.id == id).unwrap()).unwrap();
        assert_eq!(
            (of("rome").1, of("hannibal-road").1),
            (24, 12),
            "the older ones were other programs or rules"
        );
        assert_eq!(
            (of("civil-war-south").1, of("rise-of-rome-ptolemies").1),
            (48, 48)
        );
    }

    #[test]
    fn a_program_sits_only_in_its_own_seat() {
        assert!(beside("fallrome/romfall.SCN", 1).is_some());
        assert!(beside("Scenario/FallRome/ROMFALL.scn", 1).is_some());
        assert!(beside("FallRome/ROMFALL.scn", 2).is_none());
        assert!(beside("Other/ROMFALL.scn", 1).is_none());
        assert!(beside("ROMFALL.scn", 1).is_none());
        let sides: Vec<_> = knows("Scenario/Falklands/falkland.scn")
            .map(|p| p.civ)
            .collect();
        assert_eq!(sides, [6]);
        assert_eq!(knows("Other/ROMFALL.scn").count(), 0);
        let road: Vec<_> = about("Scenario/Hannibal/Hannibal.scn")
            .iter()
            .map(|p| &p.id)
            .collect();
        assert_eq!(road, ["hannibal-road", "hannibal"]);
        assert!(about("Other/ROMFALL.scn").is_empty());
        // Of two programs for one seat it is the one that says it can.
        let road = beside("Scenario/Hannibal/Hannibal.scn", 6).unwrap();
        assert_eq!(road.id, "hannibal-road");
    }

    /// What the files import is among them or in the standard library.
    #[test]
    fn the_programs_need_nothing_else() {
        let standard = [
            "contextlib",
            "copy",
            "json",
            "sys",
            "os",
            "subprocess",
            "heapq",
            "math",
            "random",
            "functools",
            "collections",
            "re",
            "time",
            "importlib",
        ];
        for (name, text) in SOURCES {
            for line in text.lines() {
                let mut words = line.split_whitespace();
                if !matches!(words.next(), Some("import" | "from")) || line.starts_with(' ') {
                    continue;
                }
                let from = words.next().unwrap_or_default();
                let known = standard.contains(&from) || SOURCES.iter().any(|s| s.0 == from);
                assert!(known, "{name}: {line}");
            }
        }
    }
}
