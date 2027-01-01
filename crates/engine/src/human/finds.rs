//! What lies on a square besides its ground: a resource, a grassland's shield, a village, a transporter. The files keep none
//! of it but the transporters; seed and place decide the rest ([`crate::yields::special`]).
use super::HumanSession;
use crate::several_maps::{row_on, without_map};

/// On a square that the person knows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Find {
    /// 0 is none, else the ground's first or second one: the rows of `@TERRAIN` after the grounds.
    pub resource: u8,
    pub shield: bool,
    pub village: bool,
    /// Which of the three pictures a transporter here has ([`HumanSession::transporter_kind`]).
    pub transporter: Option<u8>,
}

impl HumanSession {
    /// The logical width and the height of each map, and whether it has no end across, without the work of a whole view.
    pub fn map_shape(&self) -> (u16, u16, bool) {
        let world = &self.game.world;
        let (wide, high) = (2 * world.map.stored_w, world.map.stored_h);
        (wide as u16, high as u16, world.wraps())
    }

    /// Nothing on a square that the person has not seen. As the original paints it (`0x464ebc`), a village is there as
    /// long as nobody has entered the square, seen or not.
    pub fn find_at(&self, map: usize, x: u16, y: u16) -> Find {
        let place = (x, row_on(map, y));
        let world = &self.game.world;
        let index = world.map.stored_index(place.0, place.1);
        let known = index.and_then(|i| Some((i, (*self.known_tiles.get(i)?)?)));
        let Some((i, tile)) = known else {
            return Find::default();
        };
        let byte = tile.terrain & 0x0f | if tile.special { 0x40 } else { 0 };
        let (tx, ty) = (i32::from(place.0), i32::from(place.1));
        let own_row = i32::from(without_map(place.1));
        let shown = world
            .map
            .improvements
            .get(i)
            .is_some_and(|b| b & 0x82 == 0x82);
        Find {
            resource: world.map.special_at(byte, tx, ty) as u8,
            shield: tile.terrain & 0x0f == crate::yields::GRASSLAND
                && crate::yields::grassland_shield(tx, own_row),
            village: world.map.hut_at(place.0, place.1),
            transporter: shown.then(|| self.transporter_kind(map, (x, y)).unwrap_or(0)),
        }
    }
}
