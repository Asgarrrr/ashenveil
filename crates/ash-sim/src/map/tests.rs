use super::*;

fn moves(from: TilePosition, to: TilePosition) -> Option<u32> {
    Map::skeleton()
        .moves_from(from)
        .into_iter()
        .find(|&(tile, _)| tile == to)
        .map(|(_, moves)| moves)
}

/// The walk `Map::moves_from` replaced, which scans every reached tile
/// for each neighbour: its time grows with the square of the tiles.
fn quadratic_moves_from(map: &Map, from: TilePosition) -> Vec<(TilePosition, u32)> {
    let mut reached = alloc::vec![(from, 0)];
    let mut frontier = alloc::vec![from];
    let mut moves: u32 = 0;
    while !frontier.is_empty() {
        moves = moves.checked_add(1).expect("fewer moves than a u32");
        let mut next_frontier = Vec::new();
        for tile in frontier {
            for direction in Direction::ALL {
                let to = tile.step(direction);
                if map.allows_move(tile, direction) && !reached.iter().any(|&(seen, _)| seen == to)
                {
                    reached.push((to, moves));
                    next_frontier.push(to);
                }
            }
        }
        frontier = next_frontier;
    }
    reached
}

/// A walk in row order: a walk promises the place of its first tile alone.
fn sorted(mut walk: Vec<(TilePosition, u32)>) -> Vec<(TilePosition, u32)> {
    walk.sort_by_key(|&(tile, _)| (tile.y, tile.x));
    walk
}

#[test]
fn the_walk_from_the_start_tile_counts_the_moves_of_the_walk_it_replaces() {
    let map = Map::skeleton();
    let start = TilePosition { x: 1, y: 1, z: 0 };

    let walk = map.moves_from(start);
    assert_eq!(walk.first(), Some(&(start, 0)));
    assert_eq!(sorted(walk), sorted(quadratic_moves_from(&map, start)));
}

/// A walk that stops at a count of moves reaches every tile of the whole
/// walk up to that count, with the same counts, and no tile past it. The
/// furthest tile is 51 moves from the start tile.
#[test]
fn a_walk_that_stops_at_a_count_of_moves_reaches_the_tiles_up_to_it_alone() {
    let map = Map::skeleton();
    let start = TilePosition { x: 1, y: 1, z: 0 };
    let whole = map.moves_from(start);
    assert_eq!(whole.iter().map(|&(_, moves)| moves).max(), Some(51));

    for most in [0, 1, 6, 8, 50, 51, 52] {
        let up_to: Vec<(TilePosition, u32)> = whole
            .iter()
            .copied()
            .filter(|&(_, moves)| moves <= most)
            .collect();
        let walk = map.moves_within(start, most);
        assert_eq!(walk.first(), Some(&(start, 0)), "{most} moves");
        assert_eq!(sorted(walk), sorted(up_to), "{most} moves");
    }
}

/// R11 lengthens the way to (6, 2): the diagonal from (5, 1) cuts the
/// corner of the wall at (5, 2), so the way turns at (6, 1).
#[test]
fn a_wall_corner_lengthens_the_moves_to_a_tile() {
    let start = TilePosition { x: 1, y: 1, z: 0 };
    assert_eq!(moves(start, TilePosition { x: 6, y: 2, z: 0 }), Some(6));
    // A diagonal is one move (R4), not two.
    assert_eq!(moves(start, TilePosition { x: 2, y: 2, z: 0 }), Some(1));
    assert_eq!(moves(start, start), Some(0));
    // A wall is no tile a move reaches.
    assert_eq!(moves(start, TilePosition { x: 5, y: 2, z: 0 }), None);
}

/// The tile east of the last one of a row. Its index is the first tile
/// of the next row: without the bound, a wall would answer.
#[test]
#[should_panic(expected = "is outside the map")]
fn a_position_east_of_the_map_crashes() {
    let map = Map::skeleton();
    let _ = map.terrain(TilePosition {
        x: map.width(),
        y: 0,
        z: 0,
    });
}

/// The map holds level 0 alone. Without the bound, the floor below
/// would answer.
#[test]
#[should_panic(expected = "is outside the map")]
fn a_position_above_level_0_crashes() {
    let _ = Map::skeleton().terrain(TilePosition { x: 1, y: 1, z: 1 });
}

#[test]
#[should_panic(expected = "is outside the map")]
fn a_position_south_of_the_map_crashes() {
    let _ = Map::skeleton().terrain(TilePosition { x: 1, y: 20, z: 0 });
}

/// The first tile of the row below the map: its index is the count of
/// tiles, one past the last. Without the exact bound, the slice index
/// would crash instead of `invariant!`.
#[test]
#[should_panic(expected = "is outside the map")]
fn the_first_position_past_the_last_tile_crashes() {
    let _ = Map::skeleton().terrain(TilePosition { x: 0, y: 20, z: 0 });
}
