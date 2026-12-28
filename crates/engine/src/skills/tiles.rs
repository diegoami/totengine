//! What the skills ask of the map: who stands where, and how far it is by land and by sea.

pub(crate) use super::{apart, around, at, Tile};
use crate::movement::OCEAN_TERRAIN;
use crate::player::Observation;
use std::collections::VecDeque;

/// No way leads there.
pub(crate) const FAR: u16 = u16::MAX;

/// Who stands where: units and cities by their place in the observation.
pub(crate) struct Tiles {
    pub(crate) own: Vec<Vec<usize>>,
    pub(crate) foreign: Vec<Vec<usize>>,
    pub(crate) city: Vec<Option<usize>>,
}

impl Tiles {
    pub(crate) fn of(obs: &Observation) -> Self {
        let n = obs.seen.len();
        let mut tiles = Self {
            own: vec![Vec::new(); n],
            foreign: vec![Vec::new(); n],
            city: vec![None; n],
        };
        for (k, u) in obs.units.iter().enumerate() {
            if let Some(i) = at(obs, (u.x, u.y)) {
                if u.owner == obs.civ {
                    tiles.own[i].push(k);
                } else {
                    tiles.foreign[i].push(k);
                }
            }
        }
        for (k, c) in obs.cities.iter().enumerate() {
            if let Some(i) = at(obs, (c.x, c.y)) {
                tiles.city[i] = Some(k);
            }
        }
        tiles
    }

    /// Whether a city of the civ, or of another, is on the tile.
    pub(crate) fn city_of(&self, obs: &Observation, i: usize, ours: bool) -> bool {
        self.city[i].is_some_and(|c| (obs.cities[c].owner == obs.civ) == ours)
    }
}

/// Sea, or not known.
pub(crate) fn ocean(obs: &Observation, i: usize) -> bool {
    obs.seen[i].is_none_or(|t| t.terrain == OCEAN_TERRAIN)
}

/// Every tile, on every map there is.
pub(crate) fn all(obs: &Observation) -> impl Iterator<Item = Tile> + '_ {
    let map = (usize::from(obs.w2) * usize::from(obs.h) / 2).max(1);
    let maps = (obs.seen.len() / map).max(1) as u16;
    (0..maps).flat_map(move |m| {
        (0..obs.h).flat_map(move |y| {
            (y % 2..obs.w2)
                .step_by(2)
                .map(move |x| (x, crate::several_maps::ROWS_APART * m + y))
        })
    })
}

/// Steps by land from the nearest of `from` to every known tile, `cost` ahead for each.
pub(crate) fn by_land(
    obs: &Observation,
    tiles: &Tiles,
    from: impl IntoIterator<Item = (Tile, u16)>,
    most: u16,
) -> Vec<u16> {
    let mut far = vec![FAR; obs.seen.len()];
    let mut starts: Vec<(u16, Tile)> = from.into_iter().map(|(t, c)| (c, t)).collect();
    starts.sort_unstable();
    let mut starts = starts.into_iter().peekable();
    let mut queue: VecDeque<(u16, Tile)> = VecDeque::new();
    loop {
        // The later starts join when the wave has come as far.
        let next = match (queue.front(), starts.peek()) {
            (Some(q), Some(s)) if s.0 <= q.0 => starts.next(),
            (None, Some(_)) => starts.next(),
            _ => None,
        };
        if let Some((cost, tile)) = next {
            if let Some(i) = at(obs, tile).filter(|&i| far[i] > cost) {
                far[i] = cost;
                queue.push_front((cost, tile));
            }
            continue;
        }
        let Some((cost, tile)) = queue.pop_front() else {
            break;
        };
        if cost >= most {
            continue;
        }
        for to in around(obs, tile) {
            let Some(i) = at(obs, to) else { continue };
            if far[i] <= cost + 1 || ocean(obs, i) || !tiles.foreign[i].is_empty() {
                continue;
            }
            far[i] = cost + 1;
            queue.push_back((cost + 1, to));
        }
    }
    far
}

/// Steps by sea from `from` to every known tile at sea with no foreigner on it.
pub(crate) fn by_sea(obs: &Observation, tiles: &Tiles, from: &[Tile]) -> Vec<u16> {
    let mut far = vec![FAR; obs.seen.len()];
    let mut queue = VecDeque::new();
    for &t in from {
        if let Some(i) = at(obs, t) {
            far[i] = 0;
            queue.push_back((t, 0));
        }
    }
    while let Some((tile, cost)) = queue.pop_front() {
        for to in around(obs, tile) {
            let Some(i) = at(obs, to) else { continue };
            let open = obs.seen[i].is_some() && ocean(obs, i);
            if far[i] > cost + 1 && open && tiles.foreign[i].is_empty() {
                far[i] = cost + 1;
                queue.push_back((to, cost + 1));
            }
        }
    }
    far
}

/// The landmass of every tile that is not sea, by number.
pub(crate) fn lands(obs: &Observation) -> Vec<u16> {
    let mut lands = vec![FAR; obs.seen.len()];
    let mut next = 0;
    let mut queue = VecDeque::new();
    for start in all(obs) {
        queue.push_back(start);
        let mut grew = false;
        while let Some(tile) = queue.pop_front() {
            let Some(i) = at(obs, tile) else { continue };
            if lands[i] != FAR || ocean(obs, i) {
                continue;
            }
            lands[i] = next;
            grew = true;
            queue.extend(around(obs, tile));
        }
        next += u16::from(grew);
    }
    lands
}
