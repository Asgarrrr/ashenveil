//! The fixed map of the skeleton: floor and walls on one level.

use alloc::vec::Vec;

use ash_core::tile::{Direction, Terrain, TilePosition};

const WIDTH: usize = 30;

/// Row by row from the north, `#` a wall and `.` floor, on level 0. The
/// border is wall: a move off the map would be a crash, not a refusal. The
/// map of spec 0005 (C38): the old room keeps its coordinates and gains two
/// doors, at (8, 4) and (4, 5).
const SKELETON: [&[u8; WIDTH]; 20] = [
    b"##############################",
    b"#.......#....................#",
    b"#....#..#....................#",
    b"#.....#.#.........##.........#",
    b"#.................##.........#",
    b"####.####....................#",
    b"#.......#....................#",
    b"#.......#....................#",
    b"#.......#######.##############",
    b"#.......#....................#",
    b"#.......#.##################.#",
    b"#.......#.#................#.#",
    b"#.......#.#................#.#",
    b"#.........#.......##.......#.#",
    b"#.......#.#.......##.........#",
    b"#.......#.#................#.#",
    b"#.......#.#................#.#",
    b"#.......#.##################.#",
    b"#.......#....................#",
    b"##############################",
];

/// Where the character stands when the world begins: a floor tile of the
/// fixed map. The first character of every world starts there (D8).
pub(crate) const CHARACTER_START: TilePosition = TilePosition { x: 1, y: 1, z: 0 };

/// Where the being hostile by nature stands when the world begins: a floor
/// tile of the fixed map, at the far end of the hall, 26 moves from the
/// character (C38).
pub(crate) const HOSTILE_START: TilePosition = TilePosition { x: 27, y: 2, z: 0 };

/// Where the neutral creature stands when the world begins: a floor tile of
/// the fixed map, in the corridor (C38).
pub(crate) const NEUTRAL_START: TilePosition = TilePosition { x: 20, y: 9, z: 0 };

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Map {
    width: u32,
    /// Row by row from the north, each row from the west.
    terrain: Vec<Terrain>,
}

impl Map {
    /// The fixed map of the skeleton.
    pub fn skeleton() -> Self {
        let Ok(width) = u32::try_from(WIDTH) else {
            ash_core::invariant!("the map is wider than the coordinate range")
        };
        let terrain = SKELETON
            .iter()
            .flat_map(|row| row.iter())
            .map(|&tile| match tile {
                b'#' => Terrain::Wall,
                b'.' => Terrain::Floor,
                _ => ash_core::invariant!("the map holds the unknown tile {tile:?}"),
            })
            .collect();
        Self { width, terrain }
    }

    /// Throwaway measurement entry of `docs/plans/0009-performance-analysis.md`,
    /// never merged: `width` by `height` tiles of floor in a border of wall.
    /// With a `room` above zero, walls also run along every row and column
    /// that is a multiple of `room`, with a door in the middle of each wall.
    #[expect(
        clippy::arithmetic_side_effects,
        reason = "throwaway measurement entry"
    )]
    pub(crate) fn measured(width: u32, height: u32, room: u32) -> Self {
        let mut terrain = Vec::new();
        for y in 0..height {
            for x in 0..width {
                let border = x == 0 || y == 0 || x == width - 1 || y == height - 1;
                let inner = room > 0
                    && ((x % room == 0 && y % room != room / 2)
                        || (y % room == 0 && x % room != room / 2));
                terrain.push(if border || inner {
                    Terrain::Wall
                } else {
                    Terrain::Floor
                });
            }
        }
        Self { width, terrain }
    }

    /// The number of tiles in each row.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Every tile of level 0, row by row from the north, each row from the
    /// west.
    pub fn tiles(&self) -> &[Terrain] {
        &self.terrain
    }

    /// Whether the rules let an entity standing at `from` move in
    /// `direction`. Under whole-map perception (R16), the character perceives
    /// every wall, so a move onto one is refused (R10). A move between two
    /// tiles may not cut a wall corner (R11).
    pub fn allows_move(&self, from: TilePosition, direction: Direction) -> bool {
        let to = from.step(direction);
        // A diagonal passes between (to.x, from.y) and (from.x, to.y). For a
        // straight move these are `to` and `from`, where the entity stands
        // on floor, so one check covers every direction.
        [
            to,
            TilePosition { y: from.y, ..to },
            TilePosition { x: from.x, ..to },
        ]
        .into_iter()
        .all(|tile| self.terrain(tile) == Terrain::Floor)
    }

    /// R4, R11: every floor tile that moves reach from `from`, a floor tile,
    /// with the fewest moves to it. Every entity is ignored. `from` comes
    /// first, at zero moves; no other order is promised. The time is linear
    /// in the tiles of the map.
    pub(crate) fn moves_from(&self, from: TilePosition) -> Vec<(TilePosition, u32)> {
        self.moves_within(from, u32::MAX)
    }

    /// The tiles of `moves_from` that `most` moves or fewer reach, with the
    /// same counts. The walk stops there: it visits no tile further away.
    pub(crate) fn moves_within(&self, from: TilePosition, most: u32) -> Vec<(TilePosition, u32)> {
        // Prototype P4 of `docs/plans/0009-performance-analysis.md`: a move
        // changes each coordinate by one at most, so the walk stays in the
        // square of `most` around `from`. `seen` covers that square, clipped
        // to the map, instead of the whole map.
        let rows = self
            .terrain
            .len()
            .checked_div(usize::try_from(self.width).unwrap_or(usize::MAX));
        let Some(height) = rows.and_then(|rows| u32::try_from(rows).ok()) else {
            ash_core::invariant!("the map has no height")
        };
        let low_x = from.x.saturating_sub(most);
        let low_y = from.y.saturating_sub(most);
        let high_x = from
            .x
            .saturating_add(most)
            .min(self.width.saturating_sub(1));
        let high_y = from.y.saturating_add(most).min(height.saturating_sub(1));
        let side = |low: u32, high: u32| {
            usize::try_from(high.saturating_sub(low).saturating_add(1)).unwrap_or(usize::MAX)
        };
        let window_width = side(low_x, high_x);
        let window = |tile: TilePosition| -> usize {
            let x = usize::try_from(tile.x.saturating_sub(low_x)).unwrap_or(usize::MAX);
            let y = usize::try_from(tile.y.saturating_sub(low_y)).unwrap_or(usize::MAX);
            match y
                .checked_mul(window_width)
                .and_then(|row| row.checked_add(x))
            {
                Some(index) => index,
                None => ash_core::invariant!("{tile:?} is outside the walk"),
            }
        };
        let mut seen = alloc::vec![false; window_width.saturating_mul(side(low_y, high_y))];
        seen[window(from)] = true;
        let mut reached = alloc::vec![(from, 0)];
        // The tiles first reached at the last count of moves.
        let mut frontier = alloc::vec![from];
        for moves in 1..=most {
            if frontier.is_empty() {
                break;
            }
            let mut next_frontier = Vec::new();
            for tile in frontier {
                for direction in Direction::ALL {
                    let to = tile.step(direction);
                    let seen = &mut seen[window(to)];
                    if !*seen && self.allows_move(tile, direction) {
                        *seen = true;
                        reached.push((to, moves));
                        next_frontier.push(to);
                    }
                }
            }
            frontier = next_frontier;
        }
        reached
    }

    /// The terrain at `position`. A position outside the map crashes through
    /// `invariant!`.
    pub fn terrain(&self, position: TilePosition) -> Terrain {
        self.terrain[self.index(position)]
    }

    /// The index of `position` in `terrain`. A position outside the map
    /// crashes through `invariant!`.
    pub(crate) fn index(&self, position: TilePosition) -> usize {
        match self.checked_index(position) {
            Some(index) => index,
            None => ash_core::invariant!("{position:?} is outside the map"),
        }
    }

    /// The index of `position` in `terrain`; `None` outside the map.
    pub(crate) fn checked_index(&self, position: TilePosition) -> Option<usize> {
        (position.z == 0 && position.x < self.width)
            .then(|| position.y.checked_mul(self.width)?.checked_add(position.x))
            .flatten()
            .and_then(|index| usize::try_from(index).ok())
            .filter(|&index| index < self.terrain.len())
    }
}

#[cfg(test)]
mod tests;
