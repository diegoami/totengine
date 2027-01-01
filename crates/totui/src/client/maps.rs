//! A game on several maps ([`engine::several_maps`]) in the clients: one map is shown at a time. [`Client::view`] is the
//! view of that map with plain places, and [`Client::order`] and the previews get the map back ([`Client::there`]).
//! What goes by a unit's or a city's number and not by a place takes [`Client::whole_view`].

use super::*;
use engine::several_maps::{place_on, split};
use std::borrow::Cow;

/// How a map other than the first looks: its pictures, and the Rules with its own table of terrains.
pub(super) struct Look {
    atlas: Atlas,
    rules: tot_kit::Rules,
    /// A colour for each terrain on the overview, the mean of its picture: the first map's fixed ones go by the
    /// ordinary terrains, and here number 10 need not be a sea.
    colors: Vec<String>,
}

/// The looks of the second map and on; none in a game on one map.
pub(super) fn others(resources: &Resources) -> Result<Vec<Look>, String> {
    (1..resources.map_names.len())
        .map(|map| look_of(resources.for_map(map)))
        .collect()
}

fn look_of(here: Resources) -> Result<Look, String> {
    let atlas = Atlas::load(&here)?;
    let colors = (0..16)
        .map(|t| {
            atlas
                .sprites
                .get(&format!("terrain-{t}-0"))
                .map_or("#000000".into(), mean)
        })
        .collect();
    Ok(Look {
        atlas,
        rules: here.rules,
        colors,
    })
}

fn mean(sprite: &atlas::Sprite) -> String {
    let seen: Vec<_> = (sprite.rgba.as_chunks::<4>().0.iter())
        .filter(|p| p[3] > 0)
        .collect();
    let of = |i: usize| seen.iter().map(|p| usize::from(p[i])).sum::<usize>() / seen.len().max(1);
    format!("#{:02x}{:02x}{:02x}", of(0), of(1), of(2))
}

impl Client {
    /// Shows the names and pictures of the author's files in force ([`engine::file_sets`]). Pictures that are not there or do
    /// not fit leave the ones shown, with a line in the messages.
    pub(super) fn sync_files(&mut self) {
        let home = self.home.clone();
        let Some(loaded) = &mut self.loaded else {
            return;
        };
        if loaded.scenario_snapshot.is_none() {
            return;
        }
        // A scenario that begins with its last part has none to follow, and pictures all the same.
        let way = loaded.session.way().unwrap_or(engine::file_sets::Way {
            part: 0,
            events: Vec::new(),
            rules: None,
        });
        if loaded.files_shown.as_ref() == Some(&way.events) {
            return;
        }
        let began = loaded.files_shown.is_none();
        loaded.show_first_files();
        loaded.files_shown = Some(way.events.clone());
        let resources = &mut loaded.resources;
        let start = resources.sources.get("scenario");
        let start = start.map_or("", |s| s.relative.rsplit('/').next().unwrap_or(""));
        let files = crate::resources::pictures_on(start, &way);
        if began && way.events.is_empty() && files.is_none() {
            return;
        }
        let sheets = files.map(|f| resources.exchanged_pictures(Path::new(&home), f));
        let (sheets, mut trouble) = match sheets.transpose() {
            Ok(sheets) => (sheets.unwrap_or_default(), None),
            Err(why) => (Vec::new(), Some(why)),
        };
        let rules = way.rules.filter(|_| !way.events.is_empty()).map(|rules| {
            let mut rules = (*rules).clone();
            rules.city_lists.clone_from(&resources.rules.city_lists);
            rules
        });
        let mut first = super::FirstFiles {
            rules: resources.rules.clone(),
            sheets: Vec::new(),
        };
        if let Some(rules) = rules {
            resources.rules = rules;
        }
        for (key, sheet) in sheets {
            if let Some(old) = resources.sheets.insert(key.into(), sheet) {
                first.sheets.push((key, old));
            }
        }
        let looks = Atlas::load(resources).and_then(|a| others(resources).map(|o| (a, o)));
        match looks {
            Ok((atlas, others)) => (loaded.atlas, loaded.others) = (atlas, others),
            Err(why) => {
                for (key, sheet) in first.sheets.drain(..) {
                    resources.sheets.insert(key.into(), sheet);
                }
                trouble = Some(why);
            }
        }
        loaded.first_files = Some(first);
        if let Some(why) = trouble {
            let turn = loaded.session.view().observation.turn;
            let line = format!("The scenario's next pictures cannot be shown: {why}");
            self.notice_log
                .push((turn, line.chars().take(200).collect()));
        }
        // The adapters keep pictures by name; under another mark they ask again.
        self.assets = storage::nonce().unwrap_or_else(|_| format!("{}-", self.assets));
    }

    /// Puts on the ground what the scenario's scripts have chosen: summer or winter. Sheets that are not there, or that do
    /// not fit, leave it as it is, with a line in the messages.
    pub(super) fn sync_ground(&mut self) {
        for map in 0..self.maps() {
            let Some(loaded) = &mut self.loaded else {
                return;
            };
            let wanted = loaded.session.ground_pictures(map);
            self.ground_shown
                .resize(self.ground_shown.len().max(map + 1), None);
            if wanted.is_none() || wanted == self.ground_shown[map] {
                continue;
            }
            self.ground_shown[map].clone_from(&wanted);
            let names = wanted.unwrap_or_default();
            let known = &loaded.resources.told_pictures;
            let sheet = |name: &String| known.get(&engine::scripts::plain(name)).cloned();
            let put = |here: &mut Resources, [first, second]: [image::RgbaImage; 2]| {
                here.sheets.insert("terrain1".into(), first);
                here.sheets.insert("terrain2".into(), second);
            };
            let done = match (sheet(&names[0]), sheet(&names[1])) {
                (Some(first), Some(second)) if map == 0 => {
                    let resources = &mut loaded.resources;
                    let old =
                        ["terrain1", "terrain2"].map(|key| resources.sheets.get(key).cloned());
                    put(resources, [first, second]);
                    match Atlas::load(resources) {
                        Ok(atlas) => {
                            loaded.atlas = atlas;
                            true
                        }
                        Err(_) => {
                            if let [Some(first), Some(second)] = old {
                                put(resources, [first, second]);
                            }
                            false
                        }
                    }
                }
                (Some(first), Some(second)) => {
                    let mut here = loaded.resources.for_map(map);
                    put(&mut here, [first, second]);
                    let look = look_of(here).ok();
                    let place = loaded.others.get_mut(map - 1);
                    look.zip(place).map(|(look, place)| *place = look).is_some()
                }
                _ => false,
            };
            if done {
                // The adapters keep pictures by name; under another mark they ask again.
                self.assets = storage::nonce().unwrap_or_else(|_| format!("{}-", self.assets));
            } else {
                let turn = loaded.session.view().observation.turn;
                let line = format!(
                    "The scenario's ground cannot be shown: {}",
                    names.join(", ")
                );
                self.notice_log
                    .push((turn, line.chars().take(200).collect()));
            }
        }
    }

    #[cfg(test)]
    pub(super) fn atlas_of(&self, map: usize) -> &Atlas {
        &self.loaded.as_ref().unwrap().others[map - 1].atlas
    }

    pub(super) fn maps(&self) -> usize {
        self.loaded.as_ref().map_or(1, |l| l.session.maps())
    }

    fn look(&self) -> Option<&Look> {
        let other = self.map_shown.checked_sub(1)?;
        self.loaded.as_ref()?.others.get(other)
    }

    pub fn atlas(&self) -> Option<&Atlas> {
        let first = || self.loaded.as_ref().map(|l| &l.atlas);
        self.look().map(|l| &l.atlas).or_else(first)
    }

    /// The pictures' mark for the adapters, another for each map: they keep pictures by name.
    pub(super) fn assets_shown(&self) -> String {
        match self.map_shown {
            0 => self.assets.clone(),
            map => format!("{}-{map}", self.assets),
        }
    }

    /// The Rules with the table of terrains of the map shown.
    pub(super) fn rules_here(&self) -> Option<&tot_kit::Rules> {
        let first = || self.loaded.as_ref().map(|l| &l.resources.rules);
        self.look().map(|l| &l.rules).or_else(first)
    }

    /// A terrain's colour on the overview of another map than the first.
    pub(super) fn ground_color(&self, terrain: u8) -> Option<&str> {
        self.look()?
            .colors
            .get(usize::from(terrain))
            .map(String::as_str)
    }

    /// What the person's side knows, of all maps; a place has its map in it ([`split`]).
    pub(super) fn whole_view(&self) -> Option<HumanView> {
        self.loaded.as_ref().map(|l| l.session.view())
    }

    /// What it knows of the map shown.
    pub fn view(&self) -> Option<HumanView> {
        let view = self.whole_view()?;
        Some(if self.maps() > 1 {
            view.on_map(self.map_shown)
        } else {
            view
        })
    }

    /// What the person has on all maps, for a figure or a question that is not about the map in sight, whose view is `v`.
    pub(super) fn all_of<'a>(&self, v: &'a HumanView) -> Cow<'a, HumanView> {
        match self.whole_view().filter(|_| self.maps() > 1) {
            Some(whole) => Cow::Owned(whole),
            None => Cow::Borrowed(v),
        }
    }

    /// An own unit, on whichever map, has moves left.
    pub(super) fn can_still_move(&self, v: &HumanView) -> bool {
        let o = &self.all_of(v).observation;
        (o.units.iter()).any(|u| u.owner == o.civ && u.moves_left > 0)
    }

    /// The place on the map shown, for the game.
    pub(super) fn there(&self, at: (u16, u16)) -> (u16, u16) {
        place_on(self.map_shown, at)
    }

    pub(super) fn show_map(&mut self, map: usize) {
        if map < self.maps() && map != self.map_shown {
            self.map_shown = map;
            self.inspect = None;
            self.pending_city_click = None;
        }
    }

    /// Shows the map of a place that has it in it, and gives the plain one.
    pub(super) fn show_map_of(&mut self, at: (u16, u16)) -> (u16, u16) {
        let (map, at) = split(at);
        self.show_map(map);
        at
    }

    pub(super) fn show_map_of_active(&mut self) {
        let Some(active) = self.active.filter(|_| self.maps() > 1) else {
            return;
        };
        let units = self.whole_view().map(|v| v.observation.units);
        let unit = units.into_iter().flatten().find(|u| u.index == active.slot);
        if let Some(u) = unit {
            self.show_map_of((u.x, u.y));
        }
    }

    pub(super) fn show_map_of_city(&mut self) {
        let Some(city) = self.city.filter(|_| self.maps() > 1) else {
            return;
        };
        let cities = self.whole_view().map(|v| v.observation.cities);
        let city = cities.into_iter().flatten().find(|c| c.index == city.slot);
        if let Some(c) = city {
            self.show_map_of((c.x, c.y));
        }
    }

    /// `.`, or the key at the small map: the next map, at the same place.
    pub(super) fn next_map(&mut self) -> Result<(), String> {
        let maps = self.maps();
        if maps < 2 {
            return Err("This game is played on one map.".into());
        }
        self.show_map((self.map_shown + 1) % maps);
        // Orders are for the unit in sight; V goes back to it.
        self.moving &= self.active_position().is_some();
        self.status = format!("{}.", self.map_words());
        Ok(())
    }

    /// "Undersea World (map 2 of 4)".
    fn map_words(&self) -> String {
        let (nth, maps) = (self.map_shown + 1, self.maps());
        match self.map_name(self.map_shown) {
            name if name == format!("Map {nth}") => format!("Map {nth} of {maps}"),
            name => format!("{name} (map {nth} of {maps})"),
        }
    }

    pub(super) fn map_name(&self, map: usize) -> String {
        let names = self.loaded.as_ref().map(|l| &l.resources.map_names);
        let name = names.and_then(|n| n.get(map)).cloned();
        name.unwrap_or(format!("Map {}", map + 1))
    }

    /// On the first turn: that there are more worlds than the one in sight, and how to look at them.
    pub(super) fn tell_of_the_worlds(&mut self) {
        let (shown, maps) = (self.map_shown, self.maps());
        let Some(v) = self.whole_view().filter(|_| maps > 1) else {
            return;
        };
        let names = |all: Vec<usize>| {
            let names = all.into_iter().map(|m| self.map_name(m));
            names.collect::<Vec<_>>().join(", ")
        };
        let worlds = match maps {
            2 => format!("the other world, {}", names(vec![1 - shown])),
            _ => format!(
                "the next of the {maps} worlds: {}",
                names((0..maps).collect())
            ),
        };
        let words = format!(
            "The key {}/{maps} at the small map, or the full stop, shows {worlds}.",
            shown + 1
        );
        self.notice_log.push((v.observation.turn, words.clone()));
        if self.own_list() {
            self.list_event(&v, &words);
        }
    }

    /// What the title line adds in a game on several maps.
    pub(super) fn map_title(&self) -> Option<String> {
        (self.maps() > 1).then(|| self.map_name(self.map_shown))
    }

    /// The original's "Move To Another World" (`n`): asks where to, of the ways that are open here.
    pub(super) fn open_crossing(&mut self) -> Result<(), String> {
        let unit = self.active.ok_or("Select an own unit first")?;
        let loaded = self.loaded.as_ref().ok_or("Start a game first")?;
        // In a city it is the original's "Select Target City For Transport".
        let ways = match loaded.session.ways_across(unit) {
            Err(engine::crossing::IN_A_CITY) => return self.open_city_transport(unit),
            ways => ways?,
        };
        if !ways.iter().any(|w| w.1) {
            return Err(engine::crossing::NOT_LET_IN.into());
        }
        let open: Vec<usize> = ways.iter().filter(|w| w.1).map(|w| w.0).collect();
        self.open(Modal::Crossing { unit, ways });
        // The only way is chosen already.
        self.choice = (open.len() == 1).then(|| open[0] as i32);
        Ok(())
    }

    fn open_city_transport(&mut self, unit: Entity) -> Result<(), String> {
        let loaded = self.loaded.as_ref().ok_or("Start a game first")?;
        // The building has another name in most scenarios.
        let name = self.item_name(-(engine::city_transporter::TRANSPORTER as i8));
        let list = loaded.session.transporter_cities(unit);
        let list = list.map_err(|why| why.replace("Transporter", &name))?;
        let v = self.whole_view().ok_or("No running game")?;
        let cities: Vec<(Entity, String)> = (list.into_iter())
            .map(|city| {
                let mut known = v.observation.cities.iter();
                let label = known.find(|c| c.index == city.slot).map(|c| {
                    let (map, _) = split((c.x, c.y));
                    format!("{} — {}", c.name, self.map_name(map))
                });
                (city, label.unwrap_or_else(|| format!("City {}", city.slot)))
            })
            .collect();
        let only = (cities.len() == 1).then(|| cities[0].0.slot as i32);
        self.page = 0;
        self.open(Modal::CityTransport { unit, cities });
        self.choice = only;
        Ok(())
    }

    /// The original's "Build Teleporter" (`q`): asks where to, of the places where one can stand.
    pub(super) fn open_transporter(&mut self) -> Result<(), String> {
        let unit = self.active.ok_or("Select an own unit first")?;
        let loaded = self.loaded.as_ref().ok_or("Start a game first")?;
        let maps = loaded.session.transporters_to_build(unit)?;
        // The original's two menus, of maps and of its three kinds, in one.
        let several = |kinds: &[u8]| kinds.len() > 1;
        let entries: Vec<(i32, String)> = (maps.iter().filter(|to| to.open))
            .flat_map(|to| to.kinds.iter().map(move |&kind| (to, kind)))
            .map(|(to, kind)| {
                let mut label = self.map_name(to.map);
                if several(&to.kinds) {
                    label += &format!(", type {kind}");
                }
                (to.map as i32 | i32::from(kind) << 4, label)
            })
            .collect();
        if entries.is_empty() {
            return Err("at this place on the other map no transporter can stand".into());
        }
        let only = (entries.len() == 1).then(|| entries[0].0);
        self.open(Modal::Transporter { unit, entries });
        self.choice = only;
        Ok(())
    }
}
