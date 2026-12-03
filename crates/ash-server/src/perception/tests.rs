use ash_core::entity::Speed;
use ash_core::tile::{Direction, TilePosition};
use ash_sim::action::Action;
use ash_sim::controller::Controller;
use ash_sim::species::Species;
use ash_sim::world::Setup;

use super::*;

/// Turns after which a fight that has not landed its next hit fails.
const STRIKE_TURNS: usize = 2_000;

/// A world whose character has acted, so it awaits a second entity that
/// another player connection controls. Returns both entities.
pub fn world_awaiting_another_player() -> (World, EntityId, EntityId) {
    let mut world = Setup::new(0, Speed::new(1));
    let character = world.awaited();
    let other = world.create_entity(
        Species::Character.parameters().with_speed(Speed::new(2)),
        TilePosition { x: 3, y: 1, z: 0 },
        Controller::Player,
    );
    let mut world = world.start();
    assert_eq!(world.submit(Action::Wait), Ok(()));
    assert_eq!(world.awaited(), other);
    (world, character, other)
}

#[test]
fn the_turn_of_another_entity_never_reaches_this_controller() {
    let (world, character, other) = world_awaiting_another_player();
    assert_eq!(awaited(&world, character), None);
    assert!(matches!(
        awaited(&world, other),
        Some(ServerMessage::Awaited { entity, .. }) if entity == other
    ));
}

/// H7: a turn goes out with the healing numbers it carries. Every
/// character of a world has a healing time of 1000 (H2), so this turn
/// is built by hand, with the numbers of a creature.
#[test]
fn a_turn_goes_out_with_its_own_healing_numbers() {
    let turn = Turn {
        offers: Vec::new(),
        healing_time: 100,
        waiting_time: 25,
        time_to_full_hit_points: 275,
    };
    assert_eq!(
        turn_to_wire(Time::new(75), EntityId::new(1), turn),
        ServerMessage::Awaited {
            time: Time::new(75),
            entity: EntityId::new(1),
            offers: Vec::new(),
            healing_time: 100,
            waiting_time: 25,
            time_to_full_hit_points: 275,
        }
    );
}

/// No WebSocket test shows a client every condition of another entity: a
/// creature dies before it is badly wounded (A7), and a client's own
/// struck character shows its hit points instead (A9). Here the striker
/// perceives every condition of the struck character.
#[test]
fn a_struck_character_gets_its_hit_points_and_shows_each_condition_to_another() {
    let mut world = Setup::new(0, Speed::new(1));
    let attacker = world.awaited();
    let east = TilePosition { x: 2, y: 1, z: 0 };
    let target = world.create_entity(
        Species::Character.parameters().with_speed(Speed::new(2)),
        east,
        Controller::Player,
    );
    let mut world = world.start();
    let health = |world: &World, viewer: EntityId| match snapshot(world, viewer) {
        ServerMessage::Snapshot(snapshot) => snapshot
            .entities
            .iter()
            .find(|perceived| perceived.entity == target)
            .map(|perceived| perceived.health),
        _ => None,
    };

    // A6, A7, A10: 10 hit points, less 3 at each hit.
    let hits = [
        (7, Condition::Wounded),
        (4, Condition::BadlyWounded),
        (1, Condition::Dying),
    ];
    for (left, condition) in hits {
        // The attacker strikes until a hit, which changes the condition.
        let mut turns = 0;
        let changed = loop {
            assert!(
                turns < STRIKE_TURNS,
                "no hit leaves {left} hit points in {STRIKE_TURNS} turns"
            );
            turns += 1;
            if world.awaited() == target {
                assert_eq!(world.submit(Action::Wait), Ok(()));
                continue;
            }
            let (time, seen) = (world.clock(), changes_since(&world, attacker, 0).count());
            assert_eq!(world.submit(Action::Attack(Direction::East)), Ok(()));
            if let [_, ServerMessage::Perceived(change)] =
                changes_since(&world, attacker, seen).collect::<Vec<_>>()[..]
            {
                break (time, change);
            }
        };
        assert_eq!(
            changed.1,
            PerceivedChange {
                time: changed.0,
                entity: target,
                kind: ChangeKind::Condition(condition),
            }
        );
        assert_eq!(
            health(&world, target),
            Some(PerceivedHealth::HitPoints {
                current: left,
                max: 10,
            })
        );
        assert_eq!(
            health(&world, attacker),
            Some(PerceivedHealth::Condition(condition))
        );
    }
}

/// D10: the arrival reaches the wire on the tile of the stranger, x then
/// y. On the test entry the stranger always arrives on (1, 1), where no
/// swap shows. Here the first character, on the start tile, strikes the
/// victim east of it until it dies, then waits through the ellipsis
/// (D19), and the stranger takes (2, 1).
#[test]
fn the_wire_arrival_names_the_tile_of_the_stranger() {
    let mut world = Setup::new(0, Speed::new(1));
    let striker = world.awaited();
    let east = TilePosition { x: 2, y: 1, z: 0 };
    let victim = world.create_entity(Species::Character.parameters(), east, Controller::Player);
    let mut world = world.start();

    let mut turns = 0;
    while world.stranger_of(victim).is_none() {
        assert!(turns < STRIKE_TURNS, "no death in {STRIKE_TURNS} turns");
        turns += 1;
        let action = if world.awaited() == striker && world.is_embodied(victim) {
            Action::Attack(Direction::East)
        } else {
            Action::Wait
        };
        assert_eq!(world.submit(action), Ok(()), "{action:?}");
    }

    let stranger = world.stranger_of(victim).expect("the loop ended on it");
    assert_eq!(world.position(stranger), east);
    let time = world.clock();
    assert_eq!(
        changes_since(&world, striker, 0).last(),
        Some(ServerMessage::Perceived(PerceivedChange {
            time,
            entity: stranger,
            kind: ChangeKind::Arrival(east),
        }))
    );
}

/// D2: the corpses reach the wire in the order of the deaths. The two
/// victims are characters, so they never move nor strike back: a striker
/// north of the one at (7, 4), then one west of the one at (5, 3),
/// strikes until it dies. No creature acts, whatever the seed.
#[test]
fn the_wire_snapshot_keeps_the_corpses_in_the_order_of_the_deaths() {
    let mut world = Setup::new(0, Speed::new(1));
    let viewer = world.awaited();
    let at = |x, y| TilePosition { x, y, z: 0 };
    // Created first, the second victim has the lower id.
    world.create_entity(
        Species::Character.parameters(),
        at(5, 3),
        Controller::Player,
    );
    let second_striker = world.create_entity(
        Species::Character.parameters(),
        at(4, 3),
        Controller::Player,
    );
    let first_striker = world.create_entity(
        Species::Character.parameters(),
        at(7, 3),
        Controller::Player,
    );
    world.create_entity(
        Species::Character.parameters(),
        at(7, 4),
        Controller::Player,
    );
    let mut world = world.start();

    let mut died = 0;
    for _ in 0..STRIKE_TURNS {
        died = perception::snapshot(&world, viewer).corpses.len();
        if died == 2 {
            break;
        }
        let action = match (died, world.awaited()) {
            (0, awaited) if awaited == first_striker => Action::Attack(Direction::South),
            (1, awaited) if awaited == second_striker => Action::Attack(Direction::East),
            _ => Action::Wait,
        };
        assert_eq!(world.submit(action), Ok(()), "{action:?}");
    }
    assert_eq!(died, 2, "no two deaths in {STRIKE_TURNS} turns");

    let ServerMessage::Snapshot(wire) = snapshot(&world, viewer) else {
        panic!("a snapshot message")
    };
    let expected: Vec<PerceivedCorpse> = perception::snapshot(&world, viewer)
        .corpses
        .into_iter()
        .map(|corpse| PerceivedCorpse {
            position: corpse.position,
            died: died_to_wire(corpse.died),
            entity: corpse.entity,
        })
        .collect();
    assert_eq!(wire.corpses, expected);
}
