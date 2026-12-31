//! Map tooltips (#284 item 2, opt-in under Settings): a short description of
//! each known tile, city and unit stack, built only from the civilization's
//! filtered view. The clients show a tip's draws when the pointer rests on
//! its area; hovering never reaches the engine.
use super::*;

/// Tips per frame at most; a full map at the smallest zoom stays well below.
const MAX_TIPS: usize = 1200;
const LINE_H: f64 = 17.;
const PAD: f64 = 7.;
/// Stack lines listed before a "+N more" line.
const STACK_LINES: usize = 4;

/// Moves left as whole moves, counted in `parts` of one (3 in most games): 3 → "1", 4 → "1 1/3", 2 → "2/3".
pub(super) fn moves_text(left: u32, parts: u32) -> String {
    match (left / parts, left % parts) {
        (whole, 0) => whole.to_string(),
        (0, part) => format!("{part}/{parts}"),
        (whole, part) => format!("{whole} {part}/{parts}"),
    }
}

/// The figure the original's panel appends to `Moves:` for a unit whose type
/// has a range (#564): ` (N)`, N the whole moves it can still fly before its
/// fuel runs out. Empty for every other unit.
pub(super) fn fuel_text(fuel: &[(usize, i32)], unit: usize) -> String {
    fuel.iter()
        .find(|(slot, _)| *slot == unit)
        .map_or_else(String::new, |(_, n)| format!(" ({n})"))
}

/// A ground as the Rules name it.
pub(super) fn ground_name(rules: &tot_kit::Rules, terrain: u8) -> String {
    let names = rules.ground_names();
    let name = names.get(usize::from(terrain)).filter(|n| !n.is_empty());
    name.map_or_else(|| "Terrain".into(), ToString::to_string)
}

impl Client {
    /// A square's ground, and what lies on it by the names of the Rules: "Ocean, Whales".
    pub(super) fn ground_words(&self, terrain: u8, at: (u16, u16)) -> String {
        let Some(rules) = self.rules_here() else {
            return "Terrain".into();
        };
        let find = self.find_at(at);
        let mut words = vec![ground_name(rules, terrain)];
        let rows = rules.section("TERRAIN").map_or(&[][..], |s| &s.rows);
        let grounds = rules.ground_names().len();
        let row = usize::from(terrain) + usize::from(find.resource) * grounds;
        let resource = rows.get(row).and_then(|r| r.first()).map(|n| n.trim());
        if let Some(name) = resource.filter(|n| find.resource > 0 && !n.is_empty()) {
            words.push(name.into());
        }
        for (there, name) in [
            (find.shield, "shield"),
            (find.village, "village"),
            (find.transporter.is_some(), "transporter"),
        ] {
            words.extend(there.then(|| name.to_string()));
        }
        words.join(", ")
    }

    pub(super) fn tip_lines(&self, v: &HumanView, x: u16, y: u16) -> Option<Vec<String>> {
        let o = &v.observation;
        let at = usize::from(y) * (usize::from(o.w2) / 2) + usize::from(x) / 2;
        let tile = o.seen.get(at).copied().flatten()?;
        let rules = self.rules_here()?;
        let terrain = self.ground_words(tile.terrain, (x, y));
        let mut lines = vec![format!("{terrain} ({x}, {y})")];
        let features: Vec<&str> = [
            (tile.river, "river"),
            (tile.road && !tile.rail, "road"),
            (tile.rail, "railroad"),
        ]
        .into_iter()
        .filter_map(|(on, name)| on.then_some(name))
        .collect();
        if !features.is_empty() {
            lines.push(features.join(" · "));
        }
        if let Some(c) = o.cities.iter().find(|c| (c.x, c.y) == (x, y)) {
            lines.push(if c.owner == o.civ {
                format!("{} · size {} · yours", c.name, c.size)
            } else {
                format!("{} · size {} · civ {}", c.name, c.size, c.owner)
            });
        }
        let names = rules.unit_names();
        let units: Vec<_> = o.units.iter().filter(|u| (u.x, u.y) == (x, y)).collect();
        for u in units.iter().take(STACK_LINES) {
            let name = names
                .get(u.type_id as usize)
                .map_or_else(|| format!("Unit {}", u.type_id), ToString::to_string);
            let vet = if u.veteran { " (veteran)" } else { "" };
            lines.push(if u.owner == o.civ {
                format!(
                    "{}{name}{vet} #{} · moves {}",
                    chrome::auto(v, u.index),
                    u.index,
                    moves_text(u.moves_left, o.movement_parts)
                )
            } else {
                format!("{name}{vet} · civ {}", u.owner)
            });
        }
        if units.len() > STACK_LINES {
            lines.push(format!("+{} more units", units.len() - STACK_LINES));
        }
        Some(lines)
    }

    /// The box for `lines` beside the tile at `(px, py)`, kept on the map.
    fn tip_box(lines: &[String], px: f64, py: f64) -> Vec<Draw> {
        let chars = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
        let w = (chars as f64 * f64::from(style::TYPE_SMALL) * 0.58 + 2. * PAD).ceil();
        let h = lines.len() as f64 * LINE_H + 2. * PAD - 3.;
        let x = (px + 26.).min(748. - w).max(16.);
        let y = if py + 14. + h <= 676. {
            py + 14.
        } else {
            (py - 30. - h).max(104.)
        };
        let mut draws = vec![
            rect(x - 1., y - 1., w + 2., h + 2., style::GOLD),
            rect(x, y, w, h, style::INSET),
        ];
        for (i, line) in lines.iter().enumerate() {
            draws.push(text(
                x + PAD,
                y + PAD - 1. + i as f64 * LINE_H,
                line,
                style::TYPE_SMALL,
                if i == 0 {
                    style::TEXT_BRIGHT
                } else {
                    style::TEXT
                },
            ));
        }
        draws
    }

    /// Tips for the visible map, when map tooltips or the path preview are
    /// on and the map is the active surface (no dialog, no city window), with
    /// the route steps the path-preview tips point into.
    pub(super) fn map_tips(&self, v: &HumanView) -> (Vec<Tip>, Vec<RouteStep>) {
        // The nearest of kin: what an attack would come to stands before what lies on the square.
        let odds = self.forecast_tips(v);
        let e = &self.enhancements;
        if !(e.map_tooltips || e.path_preview)
            || self.modal.is_some()
            || self.city_open
            || self.menu.is_some()
        {
            return (odds, Vec::new());
        }
        let o = &v.observation;
        let plan = self.path_plan(v);
        let mut tree = plan.as_ref().map(paths::RouteTree::new);
        let point = |x: u16, y: u16| {
            (
                self.pan.0 + f64::from(x) * 32. * self.zoom,
                self.pan.1 + f64::from(y) * 16. * self.zoom,
            )
        };
        let screen = |i: usize| {
            let (x, y) = paths::logical(o, i);
            let (px, py) = point(x, y);
            self.on_map(px, py).then_some((px, py))
        };
        // The description and route for one tile; `None` when it has neither.
        let mut tip = |x: u16, y: u16, area: (f64, f64, f64, f64, bool)| -> Option<Tip> {
            let mut lines = if e.map_tooltips {
                self.tip_lines(v, x, y)?
            } else {
                o.seen
                    .get(paths::stored(o, x, y))
                    .copied()
                    .flatten()
                    .map(|_| Vec::new())?
            };
            let (px, py) = point(x, y);
            let mut draws = Vec::new();
            let mut route = None;
            if let (Some(p), Some(t)) = (plan.as_ref(), tree.as_mut()) {
                if let Some(line) = paths::path_line(p, o, x, y) {
                    let target = paths::stored(o, x, y);
                    if p.reach.get(target).copied().flatten().is_some() {
                        route = t.before(target, screen);
                        draws.extend(paths::target_draws(px, py));
                    }
                    lines.push(line);
                }
            }
            if lines.is_empty() {
                return None;
            }
            draws.extend(Self::tip_box(&lines, px, py));
            let (tx, ty, hw, hh, diamond) = area;
            Some(Tip {
                x: tx,
                y: ty,
                hw,
                hh,
                diamond,
                draws,
                route,
            })
        };
        let mut sprites = odds;
        let mut tiles = Vec::new();
        // Unit and city sprites stand above their tile; their rectangles win
        // over the diamonds of the tiles they overlap.
        let mut stacks: Vec<(u16, u16)> = o.units.iter().map(|u| (u.x, u.y)).collect();
        stacks.extend(o.cities.iter().map(|c| (c.x, c.y)));
        stacks.sort_unstable();
        stacks.dedup();
        for (x, y) in stacks {
            let (px, py) = point(x, y);
            if !self.in_view(px, py) {
                continue;
            }
            let z = self.zoom;
            sprites.extend(tip(
                x,
                y,
                (px - 18. * z, py - 44. * z, 18. * z, 22. * z, false),
            ));
        }
        for (i, known) in o.seen.iter().enumerate() {
            if known.is_none() || sprites.len() + tiles.len() >= MAX_TIPS {
                continue;
            }
            let (x, y) = paths::logical(o, i);
            let (px, py) = point(x, y);
            if !self.on_map(px, py) {
                continue;
            }
            let z = self.zoom;
            tiles.extend(tip(x, y, (px, py, 32. * z, 16. * z, true)));
        }
        sprites.extend(tiles);
        let route = tree.map(|t| t.steps).unwrap_or_default();
        (sprites, route)
    }

    /// The route plan for the unit selected to move, when the path preview
    /// is on.
    fn path_plan(&self, v: &HumanView) -> Option<paths::Plan> {
        if !self.enhancements.path_preview || !self.moving {
            return None;
        }
        let o = &v.observation;
        let active = self.active?;
        let unit = o
            .units
            .iter()
            .find(|u| u.owner == o.civ && u.index == active.slot)?;
        let rules = self.rules_here()?;
        Some(paths::plan(rules, o, unit))
    }
}
