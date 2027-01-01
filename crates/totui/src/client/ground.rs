//! One tile of the map with everything that lies on it, in the order in which the original paints it (`0x464ebc`): the
//! ground, coast and river mouths, woods or hills, river, irrigation, a grassland's shield, the resource, roads, mine,
//! pollution, village, fortress, airbase, transporter, and over them the dots of the unexplored. The map and the city
//! window's squares are painted by it, as there (`0x466bba`, `0x4de2fb`).
use super::*;
use engine::human::Find;
use std::collections::BTreeSet;

/// What all tiles of a picture have in common.
pub(super) struct Ground<'a> {
    o: &'a engine::player::Observation,
    /// How large, across and down.
    zoom: (f64, f64),
    /// In steps of the original's zoom, from which it leaves things out.
    pub(super) level: f64,
    /// View > Show Hidden Terrain is open (a presentation pass only).
    pub(super) bare: bool,
    /// Its diamond is outlined (View > Show Map Grid).
    outlined: bool,
    original_art: bool,
    soft_edges: bool,
    /// The tiles with an aircraft in view: an airbase shows it (#568).
    air_tiles: BTreeSet<(u16, u16)>,
    city_tiles: BTreeSet<(i32, i32)>,
}

impl<'a> Ground<'a> {
    pub(super) fn of(
        client: &Client,
        v: &'a HumanView,
        zoom: (f64, f64),
        bare: bool,
        outlined: bool,
    ) -> Self {
        let o = &v.observation;
        let atlas = client.atlas();
        let rules = client.loaded.as_ref().map(|l| &l.resources.rules);
        let flies = |u: &&engine::player::UnitView| {
            rules.is_some_and(|r| r.unit_domain(usize::from(u.type_id)) == Some(1))
        };
        Self {
            o,
            zoom,
            level: (zoom.0 - 1.) / ZOOM_STEP,
            bare,
            outlined,
            original_art: atlas.is_some_and(|a| a.sprites.contains_key("road-0")),
            soft_edges: atlas.is_some_and(atlas::Atlas::soft_edges),
            air_tiles: o.units.iter().filter(flies).map(|u| (u.x, u.y)).collect(),
            city_tiles: (o.cities.iter())
                .map(|c| (i32::from(c.x), i32::from(c.y)))
                .collect(),
        }
    }

    fn find(&self, client: &Client, at: (u16, u16)) -> Find {
        client.find_at(at)
    }
}

impl Client {
    /// What lies on a known square of the map that is shown.
    pub(super) fn find_at(&self, (x, y): (u16, u16)) -> Find {
        let loaded = self.loaded.as_ref();
        loaded.map_or_else(Find::default, |l| l.session.find_at(self.map_shown, x, y))
    }

    /// The stored tile `i` at (`x`, `y`), its middle at (`px`, `py`).
    pub(super) fn tile_draw(
        &self,
        draws: &mut Vec<Draw>,
        ground: &Ground,
        (i, x, y): (usize, u16, u16),
        (px, py): (f64, f64),
    ) {
        let o = ground.o;
        let Some(tile) = o.seen.get(i).and_then(Option::as_ref) else {
            return;
        };
        let grid = (o.w2, o.h, o.wraps);
        let (zx, zy) = ground.zoom;
        let (level, bare) = (ground.level, ground.bare);
        let (original_art, soft_edges) = (ground.original_art, ground.soft_edges);
        // What the original leaves out of a small map (its zoom argument): rivers at level -7, buildings and pollution
        // from -5 down, coasts under -4, the rest from -4 down.
        let (rivers, buildings, coasts, details) =
            (level > -7., level > -5., level >= -4., level > -4.);
        let variant = atlas::ground_variant(x, y);
        let edges = if soft_edges {
            let at = (i32::from(x), i32::from(y));
            Edges::of(grid, &o.seen, at.0, at.1, tile.terrain, level)
        } else {
            Edges::default()
        };
        draws.push(Draw::Sprite {
            x: px - 32. * zx,
            y: py - 16. * zy,
            w: 64. * zx,
            h: 32. * zy,
            sprite: format!("terrain-{}-{variant}{}", tile.terrain, edges.ground),
        });
        if ground.outlined {
            // The tile's diamond outline (View > Show Map Grid).
            let (hw, hh) = (32. * zx, 16. * zy);
            let corners = [(px, py - hh), (px + hw, py), (px, py + hh), (px - hw, py)];
            for k in 0..4 {
                let (a, b) = (corners[k], corners[(k + 1) % 4]);
                draws.push(Draw::Line {
                    x: a.0,
                    y: a.1,
                    x2: b.0,
                    y2: b.1,
                    color: style::fixed::INSET.into(),
                    width: 1.,
                });
            }
        }
        if tile.terrain == 10 && original_art && coasts {
            for (k, (variant, (ox, oy))) in coast_cells(grid, &o.seen, i32::from(x), i32::from(y))
                .into_iter()
                .zip(COAST_PLACES)
                .enumerate()
            {
                draws.push(Draw::Sprite {
                    x: px + (ox - 32.) * zx,
                    y: py + (oy - 16.) * zy,
                    w: 32. * zx,
                    h: 16. * zy,
                    sprite: format!("coast-{}-{variant}", ["u", "d", "l", "r"][k]),
                });
            }
        }
        if tile.terrain == 10 && original_art && rivers && coasts && !bare {
            for k in river_mouths(grid, &o.seen, i32::from(x), i32::from(y)) {
                draws.push(Draw::Sprite {
                    x: px - 32. * zx,
                    y: py - 16. * zy,
                    w: 64. * zx,
                    h: 32. * zy,
                    sprite: format!("mouth-{k}"),
                });
            }
        }
        let same = |n: &engine::player::TileView| n.terrain == tile.terrain;
        let joined = diagonals(grid, &o.seen, i32::from(x), i32::from(y), same);
        // A tall one stands on the tile's lower edge.
        if let Some((sprite, height)) = self.overlay(tile.terrain, joined, variant) {
            draws.push(Draw::Sprite {
                x: px - 32. * zx,
                y: py + (16. - height) * zy,
                w: 64. * zx,
                h: height * zy,
                sprite,
            });
        }
        let river = tile.river && rivers && !bare;
        if river && original_art {
            draws.push(Draw::Sprite {
                x: px - 32. * zx,
                y: py - 16. * zy,
                w: 64. * zx,
                h: 32. * zy,
                sprite: format!(
                    "river-{}",
                    river_piece(grid, &o.seen, i32::from(x), i32::from(y))
                ),
            });
        } else if river {
            draws.push(Draw::Line {
                x: px - 12. * zx,
                y: py,
                x2: px + 12. * zx,
                y2: py,
                color: style::fixed::RIVER.into(),
                width: 2. * zx,
            });
        }
        // Pollution is no building: it stays while the box is open.
        let imp = o.improvements.get(i).copied().unwrap_or(0)
            & if bare { 0x82 } else { 0xff }
            & if details { 0xff } else { 0xc2 }
            & if buildings { 0xff } else { 0 };
        let (fx, fy, fw, fh) = (px - 32. * zx, py - 16. * zy, 64. * zx, 32. * zy);
        let overlay = |sprite: String| Draw::Sprite {
            x: fx,
            y: fy,
            w: fw,
            h: fh,
            sprite,
        };
        let find = ground.find(self, (x, y));
        let cell = |sprite: &str| overlay(sprite.into());
        // A tall picture of the sheet `Cities` stands on the tile's lower edge.
        let tall = |sprite: String| Draw::Sprite {
            x: fx,
            y: fy - 16. * zy,
            w: fw,
            h: 48. * zy,
            sprite,
        };
        let mark = |dx: f64, dy: f64, w: f64, h: f64, color: &str| Draw::Rect {
            x: px + dx * zx,
            y: py + dy * zy,
            w: w * zx,
            h: h * zy,
            color: color.into(),
        };
        // Without the original's sheets (the Open demo) the improvements are marks of our own.
        match imp & 0x0c {
            0x04 if original_art => draws.push(cell("irrigation")),
            0x0c if original_art => draws.push(cell("farmland")),
            0x04 | 0x0c => {
                let color = if imp & 0x0c == 0x0c {
                    style::fixed::FIELDS[0]
                } else {
                    style::fixed::FIELDS[1]
                };
                for k in 0..3 {
                    draws.push(mark(-10. + 7. * f64::from(k), -6., 5., 1.5, color));
                }
            }
            _ => {}
        }
        // What the ground bears is seen on the bare land too.
        if details && find.shield {
            draws.push(cell("shield"));
        }
        if details && find.resource > 0 {
            draws.push(overlay(format!(
                "special-{}-{}",
                tile.terrain, find.resource
            )));
        }
        if original_art && details && !bare {
            let at = (i32::from(x), i32::from(y));
            for name in road_pieces(grid, &o.seen, &ground.city_tiles, at.0, at.1, tile) {
                draws.push(overlay(name));
            }
        } else if (tile.road || tile.rail) && details && !bare {
            draws.push(Draw::Line {
                x: px - 8. * zx,
                y: py + 3. * zy,
                x2: px + 8. * zx,
                y2: py + 3. * zy,
                color: if tile.rail {
                    style::fixed::ROADS[1]
                } else {
                    style::fixed::ROADS[0]
                }
                .into(),
                width: if tile.rail { 3. } else { 2. } * zx,
            });
        }
        if imp & 0x0c == 0x08 {
            draws.push(match original_art {
                true => cell("mine"),
                false => mark(-3., -8., 6., 5., style::fixed::MINE),
            });
        }
        if imp & 0x82 == 0x80 {
            draws.push(match original_art {
                true => cell("pollution"),
                false => mark(6., -10., 4., 4., style::fixed::POLLUTION),
            });
        }
        if find.village && buildings && !bare {
            draws.push(cell("village"));
        }
        // A fortress is tile bits 0x40, an airbase 0x42 (the city bit with it; a city is 0x02 with neither 0xC0
        // bit, `0x57042e`), a transporter 0x82.
        match imp & 0xC2 {
            0x40 if original_art => draws.push(tall("fortress".into())),
            0x42 if original_art => {
                let used = ground.air_tiles.contains(&(x, y));
                draws.push(tall(format!("airbase-{}", u8::from(used))));
            }
            0x40 => draws.push(mark(-12., 6., 24., 1.5, style::fixed::FORTRESS)),
            0x42 => draws.push(mark(-12., 6., 24., 1.5, style::fixed::AIRBASE)),
            _ => {}
        }
        if let Some(n) = find.transporter.filter(|_| buildings && !bare) {
            let name = format!("transporter-{n}");
            let there = (self.atlas()).is_some_and(|a| a.sprites.contains_key(&name));
            // A scenario's own sheet may end before the pictures.
            draws.push(match there {
                true => tall(name),
                false => mark(-6., -8., 12., 12., style::fixed::TRANSPORTER),
            });
        }
        // Over everything on the tile.
        if edges.dark != 0 {
            draws.push(overlay(format!("dark-{}", edges.dark)));
        }
    }
}
