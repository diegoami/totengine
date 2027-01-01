//! The plan of the day: the program plays its day on a copy ([`crate::seat::draft`]), and the person looks through a list
//! of what it would do before any of it is done. What is ticked is then given to the real game as the program orders it
//! once more; what is not is refused for the day. Whatever comes otherwise than in the plan is asked, as ever.
use super::*;
use crate::seat::draft::{Answer, Day, Drafted};
use engine::forecast::Forecast;
use engine::human::Unknown;

/// A unit and a place, as a remark has them.
pub(in crate::client) type About = (Option<usize>, Option<(u16, u16)>);

/// How the rows stand together, in the order of the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::client) enum Group {
    Attacks,
    Moves,
    Cities,
    Realm,
    /// They could move, and the program has them rest.
    Rests,
    /// They could move, and the program has no word about them.
    Idle,
    Stays,
}

/// A line of the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Line {
    Head(Group),
    Row(usize),
    /// All that stay on one square, by the first of them.
    Place(usize),
    /// The reason that this row and those below it have in common.
    Why(usize),
}

impl Group {
    pub(super) const ALL: [Self; 7] = [
        Self::Attacks,
        Self::Moves,
        Self::Cities,
        Self::Realm,
        Self::Rests,
        Self::Idle,
        Self::Stays,
    ];

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Attacks => "Attacks",
            Self::Moves => "Moves",
            Self::Cities => "Cities",
            Self::Realm => "Research, rates, talks",
            Self::Rests => "Could move, but stay",
            Self::Idle => "No use for them today",
            Self::Stays => "At their posts",
        }
    }

    /// Nothing is done with them: there is nothing to tick.
    pub(super) fn rests(self) -> bool {
        matches!(self, Self::Rests | Self::Idle | Self::Stays)
    }
}

/// How much of a list that waits is on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum View {
    Full,
    /// A narrow strip at the map's edge.
    Strip,
    /// The person looks at the map first; a button brings it back.
    Away,
}

/// Whom a row is about: one thing is in the plan once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Whom {
    Unit(Entity),
    City(Entity),
    Realm(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mark {
    Yes,
    No,
    /// The person has given it an order of their own since.
    You,
}

#[derive(Debug, Clone)]
pub(in crate::client) struct Row {
    pub(super) group: Group,
    pub(super) whom: Whom,
    pub(super) title: String,
    pub(super) detail: String,
    pub(super) why: String,
    pub(super) chance: Option<Forecast>,
    pub(super) from: Option<(u16, u16)>,
    pub(super) to: Option<(u16, u16)>,
    pub(super) mark: Mark,
    /// What the program would order, and how much of that it has ordered by now.
    pub(super) orders: Vec<Value>,
    pub(super) given: usize,
    /// Nobody can say how it goes on after that.
    pub(super) open: bool,
    /// What kind of unit it is, for a heading: one, and several.
    pub(super) arm: Option<(&'static str, &'static str)>,
}

/// What the plan says to an order of the real day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Verdict {
    Take,
    Refuse,
    Ask,
}

pub(in crate::client) struct Plan {
    pub(super) rows: Vec<Row>,
    /// Gold now, and after all of it.
    pub(super) gold: (i32, i32),
    pub(super) turn: i16,
    /// It is being carried out; until then the list stands open.
    pub(super) doing: bool,
    /// The program was stopped while it played: what is left of the plan is asked, but what was refused stays refused.
    pub(super) halted: bool,
    pub(super) view: View,
    /// Something has come that nobody expected: the next order is asked, and says so.
    pub(super) surprise: Option<String>,
    pub(super) first: usize,
    pub(super) chosen: Option<usize>,
    pub(super) folded: BTreeSet<Group>,
    /// The squares whose units are listed one by one.
    pub(super) opened: BTreeSet<(u16, u16)>,
    /// What is ticked is done without showing each step.
    pub(super) quick: bool,
    /// Only rows with these letters are shown; and whether the keys are letters of it now.
    pub(super) search: String,
    pub(super) typing: bool,
    /// Some of it is the standard AI's alone and has no reason.
    pub(super) standard: bool,
    /// The first attack that is almost sure to fail, where the program has won more games with such attacks: it says so.
    pub(super) sacrifice: Option<usize>,
}

/// The day on the copy as it goes on.
pub(super) struct Drafting {
    day: Day,
    /// The game's own AI on the copy, as it was this morning.
    adviser: Adviser,
    /// Of each order: how it reads where it is given, and the gold after it.
    seen: Vec<(Words, i32)>,
}

impl Drafting {
    /// How many orders it has come to by now.
    pub(super) fn so_far(&self) -> usize {
        self.seen.len()
    }
}

fn entity(order: &Value, key: &str) -> Option<usize> {
    order[key].as_u64().and_then(|n| usize::try_from(n).ok())
}

impl Plan {
    fn row_of(&mut self, order: &Value) -> Option<&mut Row> {
        let (unit, city) = (entity(order, "unit"), entity(order, "city"));
        let action = order["action"].as_str().unwrap_or("");
        self.rows.iter_mut().find(|r| match &r.whom {
            Whom::Unit(e) => unit == Some(e.slot),
            Whom::City(e) => unit.is_none() && city == Some(e.slot),
            Whom::Realm(what) => unit.is_none() && city.is_none() && what == action,
        })
    }

    /// What becomes of an order as the program gives it. `plain`: nothing about it matters more than the order itself.
    pub(super) fn verdict(&mut self, order: &Value, plain: bool) -> Verdict {
        let surprised = self.surprise.is_some();
        let Some(row) = self.row_of(order) else {
            return Verdict::Ask;
        };
        match row.mark {
            Mark::No | Mark::You => return Verdict::Refuse,
            Mark::Yes if surprised => return Verdict::Ask,
            Mark::Yes => {}
        }
        if row.orders.get(row.given) == Some(order) {
            row.given += 1;
            return Verdict::Take;
        }
        match plain {
            true => Verdict::Take,
            false => Verdict::Ask,
        }
    }

    /// For the record, by numbers.
    fn told(&self) -> Value {
        let of = |mark: Mark| -> Vec<Value> {
            let rows = self.rows.iter().filter(|r| r.mark == mark);
            rows.map(|r| {
                let mut out = json!({"group": format!("{:?}", r.group).to_lowercase()});
                match &r.whom {
                    Whom::Unit(e) => out["unit"] = json!(e.slot),
                    Whom::City(e) => out["city"] = json!(e.slot),
                    Whom::Realm(what) => out["what"] = json!(what),
                }
                out["place"] = json!(r.from);
                out["orders"] = json!(r.orders);
                out
            })
            .collect()
        };
        json!({
            "rows": self.rows.len() - self.stay(), "stay": self.stay(),
            "not_ticked": of(Mark::No), "taken_over": of(Mark::You),
        })
    }

    pub(super) fn stay(&self) -> usize {
        self.rows.iter().filter(|r| r.group.rests()).count()
    }

    /// Of the rows that are to be done, those that have begun, and all.
    pub(super) fn done(&self) -> (usize, usize) {
        let to_do = |r: &&Row| r.mark == Mark::Yes && !r.orders.is_empty();
        let rows = || self.rows.iter().filter(to_do);
        (rows().filter(|r| r.given > 0).count(), rows().count())
    }

    pub(super) fn ticked(&self) -> usize {
        self.rows.iter().filter(|r| r.mark == Mark::Yes).count()
    }

    pub(super) fn of(&self, group: Group) -> impl Iterator<Item = (usize, &Row)> {
        let rows = self.rows.iter().enumerate();
        rows.filter(move |(_, r)| r.group == group)
    }

    /// "11 warships, 3 land units", and how many kinds that are.
    pub(super) fn arms(&self, group: Group) -> (String, usize) {
        let mut kinds: Vec<((&str, &str), usize)> = Vec::new();
        for arm in self.of(group).filter_map(|(_, r)| r.arm) {
            match kinds.iter_mut().find(|k| k.0 == arm) {
                Some(k) => k.1 += 1,
                None => kinds.push((arm, 1)),
            }
        }
        kinds.sort_by_key(|k| std::cmp::Reverse(k.1));
        let words = kinds.iter().map(|&((one, many), n)| match n {
            1 => format!("1 {one}"),
            _ => format!("{n} {many}"),
        });
        (words.collect::<Vec<_>>().join(", "), kinds.len())
    }

    /// What the list shows: headings, and the rows of those that are not folded.
    pub(super) fn lines(&self) -> Vec<Line> {
        let mut out = Vec::new();
        if !self.search.is_empty() {
            let wanted = self.search.to_lowercase();
            let has = |r: &Row| {
                let words = [&r.title, &r.detail, &r.why];
                words.iter().any(|w| w.to_lowercase().contains(&wanted))
            };
            for group in Group::ALL {
                let mut rows = self.of(group).filter(|(_, r)| has(r)).peekable();
                if rows.peek().is_some() {
                    out.push(Line::Head(group));
                    out.extend(rows.map(|(n, _)| Line::Row(n)));
                }
            }
            return out;
        }
        for group in Group::ALL {
            if self.of(group).next().is_none() {
                continue;
            }
            out.push(Line::Head(group));
            if self.folded.contains(&group) {
                continue;
            }
            if group != Group::Stays {
                for (n, _) in self.of(group) {
                    if self.shares_its_reason(n) == Some(n) {
                        out.push(Line::Why(n));
                    }
                    out.push(Line::Row(n));
                }
                continue;
            }
            // They stand by their places.
            let mut last = None;
            for (n, row) in self.of(group) {
                let at = row.from.unwrap_or_default();
                let more = self.at(at).nth(1).is_some();
                if more && last != Some(at) {
                    out.push(Line::Place(n));
                }
                last = Some(at);
                if !more || self.opened.contains(&at) {
                    out.push(Line::Row(n));
                }
            }
        }
        out
    }

    pub(super) fn find_the_sacrifice(&mut self, helps: bool) {
        let hopeless =
            |r: &Row| r.group == Group::Attacks && r.chance.as_ref().is_some_and(odds::hopeless);
        self.sacrifice = self.rows.iter().position(hopeless).filter(|_| helps);
    }

    /// The first of the rows around this one that have the same reason, if there are more than one.
    pub(super) fn shares_its_reason(&self, n: usize) -> Option<usize> {
        let same = |a: usize, b: usize| match (self.rows.get(a), self.rows.get(b)) {
            (Some(a), Some(b)) => a.group == b.group && a.why == b.why && !a.why.is_empty(),
            _ => false,
        };
        let mut first = n;
        while first > 0 && same(first - 1, n) {
            first -= 1;
        }
        (first < n || same(n + 1, n)).then_some(first)
    }

    /// The rows from this one on that have its reason.
    pub(super) fn with_the_reason(&self, first: usize) -> std::ops::Range<usize> {
        let mut end = first + 1;
        while self.shares_its_reason(end) == Some(first) {
            end += 1;
        }
        first..end
    }

    /// The rows of those at their posts on this square.
    pub(super) fn at(&self, at: (u16, u16)) -> impl Iterator<Item = &Row> {
        let here = move |r: &&Row| r.group == Group::Stays && r.from.unwrap_or_default() == at;
        self.rows.iter().filter(here)
    }

    pub(super) fn tick(&mut self, n: usize) {
        if let Some(r) = self.rows.get_mut(n) {
            r.mark = match r.mark {
                Mark::Yes => Mark::No,
                Mark::No => Mark::Yes,
                Mark::You => Mark::You,
            };
        }
    }

    /// All with the reason of this row; or none, if all are.
    pub(super) fn tick_those(&mut self, first: usize) {
        let rows = self.with_the_reason(first);
        let rows = &mut self.rows[rows];
        let all = rows.iter().all(|r| r.mark != Mark::No);
        let mark = if all { Mark::No } else { Mark::Yes };
        rows.iter_mut()
            .filter(|r| r.mark != Mark::You)
            .for_each(|r| r.mark = mark);
    }

    /// All of a group; or none, if all are.
    pub(super) fn tick_all(&mut self, group: Group) {
        let all = self.of(group).all(|(_, r)| r.mark != Mark::No);
        let mark = if all { Mark::No } else { Mark::Yes };
        let rows = self.rows.iter_mut().filter(|r| r.group == group);
        rows.filter(|r| r.mark != Mark::You)
            .for_each(|r| r.mark = mark);
    }
}

impl Client {
    pub(super) fn plan(&self) -> Option<&Plan> {
        self.together.as_ref()?.plan.as_ref()
    }

    /// A list waits for the person, on the screen or not: nothing of it is done, and the program does nothing.
    pub(in crate::client) fn plan_waits(&self) -> bool {
        self.plan().is_some_and(|p| !p.doing)
    }

    /// The list stands open and waits for the person.
    pub(in crate::client) fn plan_open(&self) -> bool {
        self.plan_waits() && self.plan().is_some_and(|p| p.view == View::Full)
    }

    /// Nothing hides it either.
    pub(super) fn plan_in_full(&self) -> bool {
        self.plan_open() && !self.alone()
    }

    /// The list goes out of sight, becomes a strip, or stands there again as it was. Nothing of it is done by that.
    pub(super) fn show_the_plan(&mut self, view: View) {
        if !self.plan_waits() {
            return;
        }
        let before = self.anchor();
        if view == View::Full {
            self.map_alone = false;
        }
        if let Some(plan) = self.together.as_mut().and_then(|t| t.plan.as_mut()) {
            plan.view = view;
            plan.typing = false;
        }
        self.keep_the_middle(before);
        if view == View::Full {
            // A lower window may have moved its end.
            self.plan_scroll(0);
        }
        self.status = match view {
            View::Full => "The plan of the day. Nothing of it is done yet.",
            _ => PLAN_WAITS,
        }
        .into();
    }

    /// What the person has said once and for all: a city that is theirs, and no sale of buildings. The answer, if the order is
    /// one of these. A sale alone closes nothing: the city's other orders are welcome.
    pub(super) fn never(&self, order: &Value) -> Option<Value> {
        let t = self.together.as_ref()?;
        let city = entity(order, "city").filter(|_| !order["unit"].is_u64())?;
        if t.mine.contains(&city) {
            return Some(refusal(order, "this city is the person's", true));
        }
        let sale = order["action"] == "sell" && self.stops.never_sell;
        sale.then(|| refusal(order, "no building is sold", false))
    }

    /// The city of the row that is looked at, and whether it is the person's for good.
    pub(super) fn city_looked_at(&self) -> Option<(usize, bool)> {
        let plan = self.plan().filter(|p| !p.doing)?;
        match plan.rows.get(plan.chosen?)?.whom {
            Whom::City(city) => {
                let mine = &self.together.as_ref()?.mine;
                Some((city.slot, mine.contains(&city.slot)))
            }
            _ => None,
        }
    }

    pub(super) fn leave_the_city(&mut self) {
        let Some((city, mine)) = self.city_looked_at() else {
            return;
        };
        let Some(t) = &mut self.together else { return };
        let Some(plan) = &mut t.plan else { return };
        let row = plan.chosen.and_then(|n| plan.rows.get_mut(n));
        if mine {
            t.mine.remove(&city);
        } else {
            t.mine.insert(city);
        }
        if let Some(row) = row {
            row.mark = if mine { Mark::Yes } else { Mark::You };
        }
        self.status = match mine {
            true => "The program orders this city again.",
            false => "This city is yours on all turns, until you give it back here.",
        }
        .into();
    }

    /// Unit and place of the row that is looked at.
    pub(super) fn plan_row_chosen(&self) -> Option<About> {
        let plan = self.plan()?;
        let row = plan.rows.get(plan.chosen?)?;
        let unit = match row.whom {
            Whom::Unit(unit) => Some(unit.slot),
            _ => None,
        };
        Some((unit, row.from))
    }

    /// Letters are what the person looks for in the list, and no orders.
    pub(in crate::client) fn plan_typing(&self) -> bool {
        self.plan_open() && self.plan().is_some_and(|p| p.typing)
    }

    /// A key while the list stands open and the person types what to look for.
    pub(super) fn plan_types(&mut self, key: &str) -> bool {
        let Some(plan) = self.together.as_mut().and_then(|t| t.plan.as_mut()) else {
            return false;
        };
        if key == "Shift+f" {
            (plan.typing, plan.first) = (true, 0);
            return true;
        }
        if !plan.typing {
            // Escape first brings the whole list back.
            let back = key == "Escape" && !plan.search.is_empty();
            if back {
                (plan.first, _) = (0, plan.search.clear());
            }
            return back;
        }
        let key = key.strip_prefix("Shift+").unwrap_or(key);
        let mut letters = key.chars();
        match (key, letters.next(), letters.next()) {
            ("Enter", ..) => plan.typing = false,
            ("Escape", ..) => {
                plan.typing = false;
                plan.search.clear();
            }
            ("Backspace", ..) => {
                plan.search.pop();
            }
            (_, Some(c), None) if plan.search.chars().count() < 24 => plan.search.push(c),
            // The keys that go through the list, and the mouse, work as ever.
            _ => return false,
        }
        plan.first = 0;
        true
    }

    /// Unit and place that the program's proposal is about, or the row of the list that is looked at.
    pub(in crate::client) fn spoken_of(&self) -> Option<About> {
        let waiting = self.together.as_ref()?.waiting.as_ref();
        match waiting {
            Some(p) if !p.ends_the_turn() => Some((p.words.unit.map(|u| u.slot), p.words.from)),
            Some(_) => None,
            None => self.plan_row_chosen().filter(|_| self.plan_open()),
        }
    }

    /// "3 of 82" of the plan that is being done.
    pub(in crate::client) fn plan_so_far(&self) -> Option<String> {
        let (done, all) = self.plan().filter(|_| self.plan_goes_on())?.done();
        Some(format!("the plan: {done} of {all}"))
    }

    /// It is being done, step by step.
    pub(in crate::client) fn plan_goes_on(&self) -> bool {
        self.plan()
            .is_some_and(|p| p.doing && !p.quick && !p.halted)
    }

    /// Has the program play its day on a copy from the board as it stands. Whether it can be done now.
    pub(super) fn draft_the_day(&mut self) -> bool {
        let (Some(l), Some(t)) = (&self.loaded, &mut self.together) else {
            return false;
        };
        let Some(mut day) = Day::begin(&l.session, &t.voice) else {
            return false;
        };
        t.begun += 1;
        let paid = paid_today(&l.session);
        t.link
            .say(&json!({"type": "again", "count": t.begun, "paid": paid, "draft": true}));
        t.link.say(&day.morning());
        (t.stale, t.mode) = (true, Mode::Asks);
        (t.asked, t.waiting, t.going, t.stopped) = (None, None, None, None);
        (t.due, t.silent) = (Due::Nothing, Duration::ZERO);
        t.plan = None;
        t.drafting = Some(Box::new(Drafting {
            day,
            adviser: t.dawn.1.clone(),
            seen: Vec::new(),
        }));
        self.moving = false;
        self.status = "The program makes its plan of the day.".into();
        true
    }

    /// An order of the draft.
    pub(super) fn draft_goes_on(&mut self, said: &Value, mut why: String) -> bool {
        let Some(mut drafting) = self.together.as_mut().and_then(|t| t.drafting.take()) else {
            return false;
        };
        if said["action"] == "standard" {
            let advice = drafting.adviser.hear(drafting.day.session(), said);
            if let Some(t) = &mut self.together {
                t.link.say(&advice);
                t.drafting = Some(drafting);
            }
            return true;
        }
        if let Some(no) = self.never(said) {
            if let Some(t) = &mut self.together {
                t.link.say(&no);
                t.drafting = Some(drafting);
            }
            return true;
        }
        let before = drafting.day.orders.len();
        let mut words = self.on_the_copy(&mut drafting.day, |c| c.order_words(said));
        let corrected = (self.together.as_ref()).is_some_and(|t| !t.program.is_standard());
        words.standard = words::standard_alone(&mut why) && corrected;
        let answer = drafting.day.hear(said, why);
        if drafting.day.orders.len() > before {
            let v = drafting.day.session().glance();
            drafting.seen.push((words, v.observation.treasury));
        }
        match answer {
            Answer::Say(answer) => {
                if let Some(t) = &mut self.together {
                    t.link.say(&answer);
                    t.drafting = Some(drafting);
                }
                true
            }
            Answer::Over => {
                let plan = self.plan_of(*drafting);
                let (n, stay) = (plan.rows.len(), plan.stay());
                self.status = format!("The plan of the day: {} to do, {stay} stay.", n - stay);
                let first = plan.rows.first().and_then(|r| r.from);
                if let Some(t) = &mut self.together {
                    t.plan = Some(plan);
                }
                if let Some(at) = first {
                    // The map has become narrower.
                    let (x, y) = self.show_map_of(at);
                    self.center_on(x, y);
                }
                false
            }
        }
    }

    /// Looks at the copy as if it were the game: what it says is what the person knows.
    fn on_the_copy<T>(&mut self, day: &mut Day, look: impl FnOnce(&Self) -> T) -> T {
        let mut swap = |c: &mut Self| {
            if let Some(l) = &mut c.loaded {
                std::mem::swap(&mut l.session, day.session_mut());
            }
        };
        swap(self);
        let out = look(self);
        swap(self);
        out
    }

    fn plan_of(&mut self, drafting: Drafting) -> Plan {
        let Drafting { mut day, seen, .. } = drafting;
        let standard = seen.iter().any(|(words, _)| words.standard);
        let orders = std::mem::take(&mut day.orders);
        let after = self.on_the_copy(&mut day, |c| c.whole_view());
        let now = self.whole_view();
        let mut plan = Plan {
            rows: Vec::new(),
            gold: (0, 0),
            turn: self.turn_now(),
            doing: false,
            halted: false,
            view: View::Full,
            surprise: None,
            first: 0,
            chosen: None,
            folded: BTreeSet::from([Group::Rests, Group::Idle, Group::Stays]),
            opened: BTreeSet::new(),
            quick: false,
            search: String::new(),
            typing: false,
            standard,
            sacrifice: None,
        };
        let (Some(v), Some(after)) = (now, after) else {
            return plan;
        };
        plan.gold = (v.observation.treasury, after.observation.treasury);
        let mut gold = plan.gold.0;
        let mut spent = Vec::new();
        for (_, left) in &seen {
            spent.push(left - gold);
            gold = *left;
        }
        // In the order in which each has its first word.
        let mut whom: Vec<(Whom, Vec<usize>)> = Vec::new();
        for (n, d) in orders.iter().enumerate() {
            let own = |of: &[Entity], slot| of.iter().copied().find(|e| Some(e.slot) == slot);
            let who = match (entity(&d.order, "unit"), entity(&d.order, "city")) {
                (Some(unit), _) => own(&v.units, Some(unit)).map(Whom::Unit),
                (None, Some(city)) => own(&v.cities, Some(city)).map(Whom::City),
                _ => d.order["action"].as_str().map(|a| Whom::Realm(a.into())),
            };
            let Some(who) = who else { continue };
            match whom.iter_mut().find(|w| w.0 == who) {
                Some(w) => w.1.push(n),
                None => whom.push((who, vec![n])),
            }
        }
        let mut moved = BTreeSet::new();
        for (who, own) in whom {
            let given: Vec<(&Drafted, &Words)> =
                own.iter().map(|&n| (&orders[n], &seen[n].0)).collect();
            let row = match who {
                Whom::Unit(unit) => {
                    moved.insert(unit.slot);
                    self.plan_of_unit(&v, unit, &given)
                }
                Whom::City(city) => {
                    let gold: Vec<i32> = own.iter().map(|&n| spent[n]).collect();
                    let Some(row) = self.plan_of_city(&v, &after, city, &given, &gold) else {
                        continue;
                    };
                    row
                }
                Whom::Realm(_) => {
                    let (last, words) = given[given.len() - 1];
                    Row {
                        group: Group::Realm,
                        whom: who,
                        title: words.lines.first().unwrap_or(&words.what).clone(),
                        detail: String::new(),
                        why: last.why.clone(),
                        chance: None,
                        from: None,
                        to: None,
                        mark: Mark::Yes,
                        orders: Vec::new(),
                        given: 0,
                        open: last.open.is_some(),
                        arm: None,
                    }
                }
            };
            let orders = own.iter().map(|&n| orders[n].order.clone()).collect();
            plan.rows.push(Row { orders, ..row });
        }
        // A city that is the person's stays in the list, so that it can be given back.
        let mine = self.together.as_ref().map(|t| t.mine.clone());
        for city in &v.observation.cities {
            let own = v.cities.iter().copied().find(|e| e.slot == city.index);
            let Some(own) = own.filter(|e| mine.as_ref().is_some_and(|m| m.contains(&e.slot)))
            else {
                continue;
            };
            plan.rows.push(Row {
                group: Group::Cities,
                whom: Whom::City(own),
                title: city.name.clone(),
                detail: "is left to you on all turns".into(),
                why: String::new(),
                chance: None,
                from: Some((city.x, city.y)),
                to: None,
                mark: Mark::You,
                orders: Vec::new(),
                given: 0,
                open: false,
                arm: None,
            });
        }
        for &unit in v.units.iter().filter(|u| !moved.contains(&u.slot)) {
            plan.rows.push(self.plan_of_unit(&v, unit, &[]));
        }
        // What has one reason stands together, in the order in which the reasons come.
        let mut reasons: Vec<String> = Vec::new();
        for row in &plan.rows {
            if !reasons.contains(&row.why) {
                reasons.push(row.why.clone());
            }
        }
        let reason = |r: &Row| match r.group {
            Group::Moves | Group::Rests | Group::Idle => reasons.iter().position(|w| *w == r.why),
            _ => None,
        };
        // Those at their posts by their places, the cities first.
        let cities: BTreeSet<_> = (v.observation.cities.iter()).map(|c| (c.x, c.y)).collect();
        plan.rows.sort_by_key(|r| {
            let place = (r.group == Group::Stays).then_some(r.from).flatten();
            (
                r.group,
                reason(r),
                place.map(|at| (!cities.contains(&at), at)),
            )
        });
        let helps = (self.together.as_ref()).is_some_and(|t| t.program.sacrifices_help());
        plan.find_the_sacrifice(helps);
        plan
    }

    fn plan_of_unit(&self, v: &HumanView, unit: Entity, given: &[(&Drafted, &Words)]) -> Row {
        let o = &v.observation;
        let u = o.units.iter().find(|u| u.index == unit.slot);
        let from = u.map(|u| (u.x, u.y));
        let name = u.map_or_else(String::new, |u| self.item_name(u.type_id as i8));
        let place = from.map_or_else(String::new, |at| self.place_words(v, at));
        let mut row = Row {
            group: Group::Stays,
            whom: Whom::Unit(unit),
            title: format!("{name}, {place}"),
            detail: String::new(),
            why: String::new(),
            chance: None,
            from,
            to: None,
            mark: Mark::Yes,
            orders: Vec::new(),
            given: 0,
            open: given.last().is_some_and(|g| g.0.open.is_some()),
            arm: u.map(|u| self.arm(usize::from(u.type_id))),
        };
        const RESTS: [&str; 5] = ["fortify", "sentry", "wake", "skip", "unload"];
        let act =
            |g: &&(&Drafted, &Words)| !RESTS.contains(&g.0.order["action"].as_str().unwrap_or(""));
        let Some((last, words)) = given.iter().rev().find(act).copied() else {
            let ready = self.ready_units(v).contains(&unit);
            row.group = match given.last() {
                _ if !ready => Group::Stays,
                Some(_) => Group::Rests,
                None => Group::Idle,
            };
            row.why = given.last().map_or_else(String::new, |g| g.0.why.clone());
            row.detail = match given.last() {
                Some((_, words)) => words.what.to_lowercase(),
                None => self.why_it_stays(v, unit),
            };
            return row;
        };
        let mut acts = given.iter().rev().filter(act);
        let why = acts.find(|g| !g.0.why.is_empty());
        row.why = why.map_or_else(String::new, |g| g.0.why.clone());
        row.to = words.to.or(words.from);
        let warned = |m| given.iter().any(|g| g.1.matters.contains(&m));
        let warnings = [
            (Matter::Unguarded, " · leaves its city without a guard"),
            (Matter::Treaty, " · breaks a treaty"),
        ];
        let warnings: String = (warnings.iter())
            .filter_map(|&(m, words)| warned(m).then_some(words))
            .collect();
        let fight = given.iter().find(|g| g.1.matters.contains(&Matter::Attack));
        if let Some((_, words)) = fight {
            row.group = Group::Attacks;
            row.chance = words.chance.clone();
            row.to = words.to;
            row.detail = words.lines.get(1).cloned().unwrap_or_default() + &warnings;
            return row;
        }
        row.group = Group::Moves;
        let action = last.order["action"].as_str().unwrap_or("");
        let to = row
            .to
            .map_or_else(String::new, |at| self.place_words(v, at));
        row.detail = match action {
            "move" | "goto" => format!("goes to {to}"),
            "price" => {
                let city = entity(&last.order, "city");
                let city = city.and_then(|n| o.cities.iter().find(|c| c.index == n));
                row.to = city.map(|c| (c.x, c.y));
                let name = city.map_or("a city", |c| c.name.as_str());
                format!("asks what {name} costs, and buys it if it is worth that")
            }
            _ => words.what.clone(),
        };
        if row.open && action != "price" {
            let then = match last.open {
                Some(Unknown::Sight) => "; then as it finds it",
                _ => "; nobody knows what comes of it",
            };
            row.detail.push_str(then);
        }
        row.detail.push_str(&warnings);
        row
    }

    /// What a unit of this kind is called in a heading, one and several.
    fn arm(&self, kind: usize) -> (&'static str, &'static str) {
        let rules = self.loaded.as_ref().map(|l| l.session.rules_in_force());
        let domain = rules.and_then(|r| r.unit_domain(kind));
        let fights = rules.and_then(|r| r.unit_attack(kind)).unwrap_or(0) > 0;
        match domain {
            Some(2) if fights => ("warship", "warships"),
            Some(2) => ("ship", "ships"),
            Some(1) => ("aircraft", "aircraft"),
            _ => ("land unit", "land units"),
        }
    }

    /// Of a unit that the program has no word about.
    fn why_it_stays(&self, v: &HumanView, unit: Entity) -> String {
        let o = &v.observation;
        let Some(u) = o.units.iter().find(|u| u.index == unit.slot) else {
            return String::new();
        };
        let orders = o.unit_orders.iter().find(|x| x.0 == unit.slot);
        let aboard = self
            .loaded
            .as_ref()
            .and_then(|l| l.session.aboard(unit.slot).1);
        let words = match orders.map(|x| x.1 & 15) {
            _ if aboard.is_some() => "aboard a ship",
            Some(1 | 2) => "fortified",
            Some(3) => "asleep",
            Some(4..=10) => "at work",
            Some(12) => "on its way",
            _ if u.moves_left == 0 => "no movement left",
            _ => "the program has no use for it today",
        };
        words.into()
    }

    /// What comes of all orders for a city, not the orders; `None` where nothing does.
    fn plan_of_city(
        &self,
        v: &HumanView,
        after: &HumanView,
        city: Entity,
        given: &[(&Drafted, &Words)],
        gold: &[i32],
    ) -> Option<Row> {
        let of = |v: &HumanView| {
            let mut cities = v.observation.cities.iter();
            cities.find(|c| c.index == city.slot).cloned()
        };
        let (now, then) = (of(v)?, of(after)?);
        let item = |b: Option<i8>| b.map_or_else(|| "nothing".into(), |b| self.item_name(b));
        let sold = given.iter().filter_map(|g| {
            let id = g.0.order["improvement"].as_i64()?;
            (g.0.order["action"] == "sell").then(|| self.item_name(i8::try_from(-id).unwrap_or(0)))
        });
        let sold: Vec<String> = sold.collect();
        let bought = given.iter().any(|g| g.0.order["action"] == "buy");
        let mut parts = Vec::new();
        if !sold.is_empty() {
            parts.push(format!("sells {}", sold.join(", ")));
        }
        if then.building != now.building {
            let (new, old) = (item(then.building), item(now.building));
            let verb = if bought { "buys" } else { "builds" };
            parts.push(format!("{verb} {new} instead of {old}"));
        } else if bought {
            parts.push(format!("buys {}", item(then.building)));
        }
        let work = |g: &(&Drafted, &Words)| {
            let action = g.0.order["action"].as_str();
            matches!(action, Some("work" | "specialist"))
        };
        if given.iter().any(work) {
            parts.push("changes its workers".into());
        }
        let open = given.iter().any(|g| g.0.open.is_some());
        if parts.is_empty() && !open {
            return None;
        }
        let gold: i32 = gold.iter().sum();
        let title = match gold {
            0 => now.name.clone(),
            _ => format!("{}: {gold:+} gold", now.name),
        };
        // The reason of the sale, unless something is ordered for the workshop.
        let why = given.iter().rev().find(|g| !g.0.why.is_empty());
        Some(Row {
            group: Group::Cities,
            whom: Whom::City(city),
            title,
            detail: parts.join(" · "),
            why: why.map_or_else(String::new, |g| g.0.why.clone()),
            chance: None,
            from: Some((now.x, now.y)),
            to: None,
            mark: Mark::Yes,
            orders: Vec::new(),
            given: 0,
            open,
            arm: None,
        })
    }

    /// The person has given orders of their own while the list stood open: whom they were for is theirs today.
    pub(super) fn plan_is_told_of(&mut self, inputs: &[Option<Command>]) {
        let touched: Vec<Value> = (0..inputs.len())
            .filter_map(|n| seat::words::of(inputs, n))
            .collect();
        let Some(plan) = self.together.as_mut().and_then(|t| t.plan.as_mut()) else {
            return;
        };
        for order in &touched {
            if let Some(row) = plan.row_of(order) {
                row.mark = Mark::You;
            }
        }
    }

    /// Does what is ticked: the program begins its day anew, and the plan answers for the person.
    pub(super) fn do_the_plan(&mut self) {
        let Some(mut plan) = self.together.as_mut().and_then(|t| t.plan.take()) else {
            return;
        };
        let ticked = plan.ticked();
        if let (Some(k), Some(l)) = (&mut self.keeper, &self.loaded) {
            k.record.plan(&l.session, plan.told());
        }
        self.go_on(Mode::Asks);
        plan.doing = true;
        if let Some(t) = &mut self.together {
            t.plan = Some(plan);
        }
        self.status = format!("The program does what is ticked: {ticked} of the list.");
    }

    pub(super) fn plan_away(&mut self) {
        if let Some(t) = &mut self.together {
            (t.plan, t.drafting) = (None, None);
        }
    }

    /// A row that is clicked shows its place; clicked again it puts the unit into the person's hand, or opens the city.
    pub(super) fn choose_row(&mut self, n: usize) {
        let Some(plan) = self.together.as_mut().and_then(|t| t.plan.as_mut()) else {
            return;
        };
        let again = plan.chosen == Some(n);
        plan.chosen = Some(n);
        let Some(row) = plan.rows.get(n) else { return };
        let (whom, at) = (row.whom.clone(), row.from);
        if let Some(at) = at {
            self.bring_into_sight(at);
        }
        if !again {
            (self.inspect, self.moving) = (None, false);
        }
        match whom {
            Whom::Unit(unit) if again => {
                let moves = self.whole_view().is_some_and(|v| {
                    let mut units = v.observation.units.iter();
                    units.any(|u| u.index == unit.slot && u.moves_left > 0)
                });
                // As with a click on the unit itself: one that rests is woken by it.
                let taken = moves.then(|| self.action(Action::Unit(unit)));
                self.status = match taken {
                    Some(Ok(())) => {
                        "The unit is in your hand. It is yours for today once you order it.".into()
                    }
                    Some(Err(why)) => why,
                    None => "This unit has no movement left.".into(),
                };
            }
            Whom::City(city) if again => {
                self.city = Some(city);
                if let Err(why) = self.action(Action::OpenCity) {
                    self.status = why;
                }
            }
            _ => {}
        }
    }
}
