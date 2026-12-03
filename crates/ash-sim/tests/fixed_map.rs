//! Acceptance of spec 0005, slice S2: a larger map (C38).
//!
//! The fixed map, with x to the east and y to the south. The old room keeps
//! its coordinates and gains two doors, at (8, 4) and (4, 5). The character
//! starts at (1, 1), the being hostile by nature at (27, 2) and the neutral
//! creature at (20, 9):
//!
//! ```text
//!     0         1         2
//!     012345678901234567890123456789
//!  0  ##############################
//!  1  #.......#....................#
//!  2  #....#..#....................#
//!  3  #.....#.#.........##.........#
//!  4  #.................##.........#
//!  5  ####.####....................#
//!  6  #.......#....................#
//!  7  #.......#....................#
//!  8  #.......#######.##############
//!  9  #.......#....................#
//! 10  #.......#.##################.#
//! 11  #.......#.#................#.#
//! 12  #.......#.#................#.#
//! 13  #.........#.......##.......#.#
//! 14  #.......#.#.......##.........#
//! 15  #.......#.#................#.#
//! 16  #.......#.#................#.#
//! 17  #.......#.##################.#
//! 18  #.......#....................#
//! 19  ##############################
//! ```

use std::collections::{BTreeSet, VecDeque};

use ash_core::entity::{EntityId, Speed};
use ash_core::tile::{Direction, Terrain, TilePosition};
use ash_sim::action::{Action, Refused};
use ash_sim::controller::Controller;
use ash_sim::perception::{self, ChangeKind, Disposition};
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

use Direction::{East, NorthEast, NorthWest, South, SouthEast, SouthWest};

/// Any seed: no claim here reads a draw.
const SEED: u64 = 0;

/// Turns after which a fight that has not ended fails.
const MOST_TURNS: usize = 2_000;

fn at(x: u32, y: u32) -> TilePosition {
    TilePosition { x, y, z: 0 }
}

/// R4, R11: every tile the lone character of `world` reaches by moves the
/// world accepts, each with the world after a walk of the fewest moves to
/// it. The walk follows the offers: a tile no offer leads to is not reached.
fn reach(world: World) -> Vec<(TilePosition, World)> {
    let character = world.awaited();
    let mut seen = BTreeSet::from([(world.position(character).y, world.position(character).x)]);
    let mut reached = Vec::new();
    let mut frontier = VecDeque::from([world]);
    while let Some(world) = frontier.pop_front() {
        for offer in world.offers() {
            let Action::Move(_) = offer.action else {
                continue;
            };
            let mut next = world.clone();
            assert_eq!(next.submit(offer.action), Ok(()), "{offer:?}");
            let tile = next.position(character);
            if seen.insert((tile.y, tile.x)) {
                frontier.push_back(next);
            }
        }
        reached.push((world.position(character), world));
    }
    reached
}

/// The world after the walk of the fewest moves from the start tile to `to`.
fn walked_to(to: TilePosition) -> World {
    reach(World::new(SEED, Speed::new(1)))
        .into_iter()
        .find_map(|(tile, world)| (tile == to).then_some(world))
        .unwrap_or_else(|| panic!("no walk reaches {to:?}"))
}

/// The count of moves of the walk to `to`.
fn moves_to(to: TilePosition) -> usize {
    walked_to(to).command_log().len()
}

#[test]
fn the_map_is_30_by_20_and_the_start_tile_reaches_its_406_floor_tiles() {
    let world = World::new(SEED, Speed::new(1));
    let character = world.awaited();
    let snapshot = perception::snapshot(&world, character);

    assert_eq!(snapshot.width, 30);
    assert_eq!(snapshot.terrain.len(), 30 * 20);
    let floor: BTreeSet<(u32, u32)> = (0..20_u32)
        .flat_map(|y| (0..30_u32).map(move |x| (y, x)))
        .zip(&snapshot.terrain)
        .filter_map(|(tile, &terrain)| (terrain == Terrain::Floor).then_some(tile))
        .collect();
    assert_eq!(floor.len(), 406);
    // The border is wall: a move off the map would be a crash.
    assert!(
        floor
            .iter()
            .all(|&(y, x)| (1..19).contains(&y) && (1..29).contains(&x))
    );

    let reached: BTreeSet<(u32, u32)> = reach(world)
        .into_iter()
        .map(|(tile, _)| (tile.y, tile.x))
        .collect();
    assert_eq!(reached, floor);
}

/// C38: the layout of the spec, row by row from the north. A tile moved
/// inside the map keeps its count of floor tiles and their reach.
const C38: [&str; 20] = [
    "##############################",
    "#.......#....................#",
    "#....#..#....................#",
    "#.....#.#.........##.........#",
    "#.................##.........#",
    "####.####....................#",
    "#.......#....................#",
    "#.......#....................#",
    "#.......#######.##############",
    "#.......#....................#",
    "#.......#.##################.#",
    "#.......#.#................#.#",
    "#.......#.#................#.#",
    "#.........#.......##.......#.#",
    "#.......#.#.......##.........#",
    "#.......#.#................#.#",
    "#.......#.#................#.#",
    "#.......#.##################.#",
    "#.......#....................#",
    "##############################",
];

#[test]
fn the_map_is_the_layout_of_c38_tile_for_tile() {
    let world = World::new(SEED, Speed::new(1));
    let snapshot = perception::snapshot(&world, world.awaited());

    let rows: Vec<String> = snapshot
        .terrain
        .chunks(30)
        .map(|row| {
            row.iter()
                .map(|&terrain| match terrain {
                    Terrain::Floor => '.',
                    Terrain::Wall => '#',
                })
                .collect()
        })
        .collect();
    assert_eq!(rows, C38);
}

/// C38: the start tiles named with the map.
#[test]
fn the_skeleton_world_starts_its_entities_on_the_named_tiles() {
    let world = World::skeleton(SEED);
    let start = |id| world.position(EntityId::new(id));

    assert_eq!(
        [start(0), start(1), start(2)],
        [at(1, 1), at(27, 2), at(20, 9)]
    );
}

/// C38, C34: the character perceives the being hostile by nature on its
/// start tile and the neutral creature on the other. Both are neutral at
/// the start: neither holds an intention yet (C5).
#[test]
fn the_character_perceives_the_hostile_creature_at_27_2_and_the_neutral_one_at_20_9() {
    let world = World::skeleton(SEED);
    let perceived: Vec<(TilePosition, Option<Disposition>)> =
        perception::snapshot(&world, world.awaited())
            .entities
            .into_iter()
            .map(|entity| (entity.position, entity.disposition))
            .collect();

    assert_eq!(
        perceived,
        [
            (at(1, 1), None),
            (at(27, 2), Some(Disposition::Neutral)),
            (at(20, 9), Some(Disposition::Neutral)),
        ]
    );
}

/// R11: the diagonal from (5, 1) cuts the corner of the wall at (5, 2), so
/// the way to (6, 2) turns at (6, 1).
/// A guard: the old room keeps its coordinates, so this passes before S2.
#[test]
fn the_way_from_the_start_tile_to_6_2_takes_6_moves_around_the_wall_corner() {
    assert_eq!(moves_to(at(6, 2)), 6);
}

/// The doors of the old room: a straight move passes through each, and a
/// diagonal move onto a door tile cuts the corner of a door post (R11).
#[test]
fn a_move_through_each_door_is_allowed_and_a_diagonal_past_a_door_post_is_refused() {
    for (from, through) in [(at(7, 4), [East, East]), (at(4, 4), [South, South])] {
        let mut world = walked_to(from);
        let character = world.awaited();
        for direction in through {
            assert_eq!(world.submit(Action::Move(direction)), Ok(()), "{from:?}");
        }
        let door = from.step(through[0]);
        assert_eq!(world.position(character), door.step(through[1]));
    }

    for (from, direction) in [
        (at(7, 3), SouthEast),
        (at(9, 3), SouthWest),
        (at(9, 5), NorthWest),
        (at(3, 4), SouthEast),
        (at(5, 4), SouthWest),
        (at(3, 6), NorthEast),
        (at(5, 6), NorthWest),
    ] {
        let mut world = walked_to(from);
        let before = world.clone();
        assert_eq!(
            world.submit(Action::Move(direction)),
            Err(Refused),
            "{from:?} {direction:?}"
        );
        assert_eq!(world, before);
    }
}

/// D8: the first character holds the start tile and a striker holds (2, 1).
/// Of the free tiles one move from the start tile, (1, 2) and (2, 2), the
/// stranger takes the first in row order.
/// A guard: these tiles lie in the old room, so this passes before S2.
#[test]
fn with_the_start_tile_held_the_stranger_arrives_on_the_nearest_free_tile_first_in_row_order() {
    let mut world = Setup::new(SEED, Speed::new(1));
    let striker = world.create_entity(
        Species::Character.parameters(),
        at(2, 1),
        Controller::Player,
    );
    let victim = world.create_entity(
        Species::Character.parameters(),
        at(3, 1),
        Controller::Player,
    );
    let mut world = world.start();

    let mut turns = 0;
    let stranger = loop {
        if let Some(stranger) = world.stranger_of(victim) {
            break stranger;
        }
        assert!(turns < MOST_TURNS, "no stranger after {MOST_TURNS} turns");
        turns += 1;
        let action = if world.awaited() == striker && world.is_embodied(victim) {
            Action::Attack(East)
        } else {
            Action::Wait
        };
        assert_eq!(world.submit(action), Ok(()), "{action:?}");
    };

    assert_eq!(world.position(stranger), at(1, 2));
    assert_eq!(
        world.perceived_changes().last().map(|change| change.kind),
        Some(ChangeKind::Arrival(at(1, 2)))
    );
}

/// The being hostile by nature starts at the far end of the hall.
#[test]
fn the_character_walks_from_the_start_tile_to_27_2_in_26_moves() {
    let world = walked_to(at(27, 2));

    assert_eq!(world.position(world.awaited()), at(27, 2));
    assert_eq!(moves_to(at(27, 2)), 26);
    assert!(
        world
            .command_log()
            .iter()
            .all(|action| matches!(action, Action::Move(_)))
    );
}
