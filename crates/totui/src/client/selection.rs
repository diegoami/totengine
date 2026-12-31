//! Presentation selection uses only the human view; never advances the session.
use super::*;
use engine::player::UnitView;

impl Client {
    pub(super) fn active_position(&self) -> Option<(u16, u16)> {
        let v = self.view()?;
        let e = self.active?;
        v.observation
            .units
            .iter()
            .find(|u| u.index == e.slot)
            .map(|u| (u.x, u.y))
    }

    fn select_saved_focus(&mut self, anchor: Option<(u16, u16)>) -> bool {
        let selected = anchor.and_then(|at| self.loaded.as_ref()?.session.saved_initial_focus(at));
        if let Some(unit) = selected {
            self.active = Some(unit);
        }
        selected.is_some()
    }

    pub(super) fn schedule_turn_from_inspection(&mut self) {
        let focused = self.select_saved_focus(self.inspect);
        self.schedule_unit(None, !focused);
    }

    /// The person's units that wait for an order: they can still move, and neither rest by one nor work by themselves.
    pub(super) fn ready_units(&self, v: &HumanView) -> Vec<Entity> {
        v.units
            .iter()
            .copied()
            .filter(|e| {
                v.observation
                    .units
                    .iter()
                    .any(|u| u.index == e.slot && u.moves_left > 0)
                    && !v.automated.contains(&e.slot)
                    && v.observation
                        .unit_orders
                        .iter()
                        .all(|&(i, o)| i != e.slot || engine::unit_orders::awaits_orders(o))
            })
            .collect()
    }

    /// Keep a ready actor, otherwise advance after its slot. Explicit end-turn
    /// remains the owner's default; selection itself never submits an order.
    pub(super) fn schedule_unit(&mut self, after: Option<Entity>, new_turn: bool) {
        let Some(v) = self.whole_view() else { return };
        if v.phase != Phase::Human || v.decision.is_some() || self.long_move().is_some() {
            self.moving = false;
            return;
        }
        let ready = self.ready_units(&v);
        let old = self.active;
        if new_turn || !self.active.is_some_and(|e| ready.contains(&e)) {
            let next = after
                .and_then(|a| ready.iter().find(|e| e.slot > a.slot))
                .or(ready.first())
                .copied();
            // Keep an exhausted identity inspectable when no ready units remain.
            self.active = next.or_else(|| old.filter(|e| v.units.contains(e)));
        }
        self.moving = self.active.is_some_and(|e| ready.contains(&e));
        if self.moving || old != self.active {
            let map = self.map_shown;
            self.show_map_of_active();
            self.inspect = self.active_position();
            // The map stays while the unit stands well inside of it.
            let seen = |at| self.comfortably_in_view(self.there(at), true);
            if self.map_shown != map || !self.inspect.is_some_and(seen) {
                self.center();
            }
        }
        self.focus_end_if_idle();
    }

    /// Make Enter's default action visible when returning to an exhausted map.
    /// Called on transitions only, so Tab can still choose another action.
    pub(super) fn focus_end_if_idle(&mut self) {
        if self.modal.is_some() || self.city_open {
            return;
        }
        let Some(v) = self.whole_view() else { return };
        if v.phase == Phase::Human
            && v.decision.is_none()
            && !v
                .observation
                .units
                .iter()
                .any(|u| u.owner == v.observation.civ && u.moves_left > 0)
        {
            if let Some(i) = self
                .buttons()
                .iter()
                .position(|b| matches!(b.action, Action::End))
            {
                self.focus_button = i;
            }
        }
    }

    pub(super) fn select_at(&mut self, at: (u16, u16)) -> Result<(), String> {
        let v = self.view().ok_or("Start a game first")?;
        let units: Vec<_> = v
            .units
            .iter()
            .copied()
            .filter(|e| {
                v.observation
                    .units
                    .iter()
                    .any(|u| u.index == e.slot && (u.x, u.y) == at)
            })
            .collect();
        self.inspect = Some(at);
        match units.as_slice() {
            [unit] => self.action(Action::Unit(*unit)),
            [] => Err("No own unit at the inspection cursor".into()),
            _ => {
                self.open(Modal::Units { at, units });
                Ok(())
            }
        }
    }

    /// Draw exactly one unit per occupied tile. The selected member wins; the
    /// active stack is on top. The reverse of this same order is used for hits.
    /// One unit per tile: the active unit where it stands, else the head of
    /// the tile's stack (#563: a ship is drawn above its cargo).
    pub(super) fn display_units<'a>(&self, v: &'a HumanView) -> Vec<&'a UnitView> {
        let place = |u: &UnitView| {
            v.unit_stack
                .iter()
                .find(|(slot, _)| *slot == u.index)
                .map_or(u16::MAX, |&(_, pos)| pos)
        };
        let active = |u: &UnitView| self.active.is_some_and(|e| e.slot == u.index);
        // A city stands over its garrison; only the unit that waits for its order is seen there.
        let cities: std::collections::BTreeSet<_> =
            v.observation.cities.iter().map(|c| (c.y, c.x)).collect();
        let shown = |u: &&UnitView| active(u) || !cities.contains(&(u.y, u.x));
        let mut tiles = BTreeMap::new();
        for u in v.observation.units.iter().filter(shown) {
            let key = (u.y, u.x);
            if tiles
                .get(&key)
                .is_none_or(|old: &&UnitView| !active(old) && (active(u) || place(u) < place(old)))
            {
                tiles.insert(key, u);
            }
        }
        let mut units: Vec<_> = tiles.into_values().collect();
        units.sort_by_key(|u| (self.active.is_some_and(|e| e.slot == u.index), u.y, u.x));
        units
    }

    pub(super) fn hit_own_city<'a>(
        &self,
        v: &'a HumanView,
        x: f64,
        y: f64,
    ) -> Option<&'a engine::player::CityView> {
        for c in v
            .observation
            .cities
            .iter()
            .rev()
            .filter(|c| c.owner == v.observation.civ)
        {
            let px0 = self.pan.0 + f64::from(c.x) * 32. * self.zoom;
            let py = self.pan.1 + f64::from(c.y) * 16. * self.zoom;
            for px in self.copies(&v.observation, px0) {
                if !self.in_view(px, py) {
                    continue;
                }
                let sx = (x - (px - 32. * self.zoom)) / (64. * self.zoom);
                let sy = (y - (py - 34. * self.zoom)) / (48. * self.zoom);
                if !(0.0..1.0).contains(&sx) || !(0.0..1.0).contains(&sy) {
                    continue;
                }
                let name = self.city_sprite(c.owner, c.size, (c.x, c.y), c.size > 4);
                let sprite = self.atlas()?.sprites.get(&name)?;
                let col = (sx * f64::from(sprite.w)) as usize;
                let row = (sy * f64::from(sprite.h)) as usize;
                if sprite.rgba[(row * sprite.w as usize + col) * 4 + 3] > 0 {
                    return Some(c);
                }
            }
        }
        None
    }
    pub(super) fn hit_unit<'a>(&self, v: &'a HumanView, x: f64, y: f64) -> Option<&'a UnitView> {
        for u in self.display_units(v).into_iter().rev() {
            let px0 = self.pan.0 + f64::from(u.x) * 32. * self.zoom;
            let py = self.pan.1 + f64::from(u.y) * 16. * self.zoom;
            // Match the exact culling and sprite rectangle used by map_draw.
            for px in self.copies(&v.observation, px0) {
                if !self.in_view(px, py) {
                    continue;
                }
                let sx = (x - (px - 32. * self.zoom)) / (64. * self.zoom);
                let sy = (y - (py - 48. * self.zoom)) / (64. * self.zoom);
                if !(0.0..1.0).contains(&sx) || !(0.0..1.0).contains(&sy) {
                    continue;
                }
                let sprite = self.atlas()?.sprites.get(&format!("unit-{}", u.type_id))?;
                let col = (sx * f64::from(sprite.w)) as usize;
                let row = (sy * f64::from(sprite.h)) as usize;
                // Use source alpha, not the current animated frame: a hidden blink
                // never makes a unit disappear from pointer selection.
                if sprite.rgba[(row * sprite.w as usize + col) * 4 + 3] > 0 {
                    return Some(u);
                }
            }
        }
        None
    }
}
