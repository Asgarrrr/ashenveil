//! The chase of a target on the simulation, for the tests that plan a
//! session where the character walks to a creature across the map.

use std::collections::VecDeque;

use ash_core::tile::{Direction, Terrain, TilePosition};
use ash_sim::action::Action as SimAction;
use ash_sim::perception;
use ash_sim::world::World;

/// The move `world` offers that leaves `from`, the tile of the awaited
/// character, the fewest straight moves to `target`, around the walls: the
/// move onto its tile once adjacent. A wait when no move is offered.
///
/// The offers decide which moves exist, the terrain only how far each one
/// leaves the target. Straight moves measure it because no rule on wall
/// corners (R11) refuses one onto floor: from every other floor tile, one
/// straight move lowers the count by one, so the chase never stalls against
/// a wall.
pub fn chase(world: &World, from: TilePosition, target: TilePosition) -> SimAction {
    let left = straight_moves_to(world, target);
    world
        .offers()
        .into_iter()
        .filter_map(|offer| match offer.action {
            SimAction::Move(direction) => Some(direction),
            SimAction::Wait | SimAction::Attack(_) => None,
        })
        .min_by_key(|&direction| left(from.step(direction)))
        .map_or(SimAction::Wait, SimAction::Move)
}

/// The count of straight moves from each floor tile to `target` on the
/// terrain the awaited character perceives (R16), entities ignored.
fn straight_moves_to(world: &World, target: TilePosition) -> impl Fn(TilePosition) -> u32 {
    let snapshot = perception::snapshot(world, world.awaited());
    let width = snapshot.width;
    // A step off the west or north side crashes in `step`, off the south
    // side on the terrain. A step off the east side would wrap to the next
    // row: it crashes here instead.
    let index = move |tile: TilePosition| {
        assert!(tile.x < width, "{tile:?} is east of the map");
        usize::try_from(tile.y * width + tile.x).expect("a tile of the map has an index")
    };
    let mut moves: Vec<Option<u32>> = vec![None; snapshot.terrain.len()];
    moves[index(target)] = Some(0);
    let mut frontier = VecDeque::from([target]);
    while let Some(tile) = frontier.pop_front() {
        let next = moves[index(tile)].map(|count| count + 1);
        for direction in [
            Direction::North,
            Direction::East,
            Direction::South,
            Direction::West,
        ] {
            let to = tile.step(direction);
            if snapshot.terrain[index(to)] == Terrain::Floor && moves[index(to)].is_none() {
                moves[index(to)] = next;
                frontier.push_back(to);
            }
        }
    }
    move |tile| moves[index(tile)].expect("every floor tile reaches the target")
}
