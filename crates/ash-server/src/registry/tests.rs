use std::net::TcpListener;

use ash_sim::perception::{ChangeKind, Outcome};

use super::*;
use crate::perception::driven;

fn controller(listener: &TcpListener) -> PlayerConnection {
    let address = listener.local_addr().expect("a bound address");
    let stream = TcpStream::connect(address).expect("the listener accepts");
    PlayerConnection::new(&stream).expect("a clone of the stream")
}

#[test]
fn only_the_newest_connection_controls_the_character() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free local port");
    let (older, newer) = (controller(&listener), controller(&listener));
    let mut controlled = Controlled {
        world: World::skeleton(0),
        controller: None,
    };
    controlled.take(&older);
    controlled.take(&newer);
    assert!(
        !controlled.is_controlled_by(&older),
        "the older still controls"
    );
    assert!(
        controlled.is_controlled_by(&newer),
        "the newer does not control"
    );
}

#[test]
fn a_quarantined_world_stays_registered_and_replays_from_its_seed_and_log() {
    let registry = Registry::default();
    // The claims hold on every seed: two waits, then a replay.
    let token = ResumeToken(7);
    let faulted = registry.world(token).run(|controlled| {
        assert_eq!(controlled.world.submit(Action::Wait), Ok(()));
        assert_eq!(controlled.world.submit(Action::Wait), Ok(()));
        ash_core::invariant!("a test fault");
    });
    assert!(faulted.is_err());

    let hosted = registry.world(token);
    assert!(hosted.run(|_| ()).is_err(), "the quarantined world steps");
    let Err(poisoned) = hosted.controlled.lock() else {
        panic!("the quarantined world was replaced");
    };
    let world = poisoned.into_inner().world.clone();
    assert_eq!(world.command_log(), [Action::Wait, Action::Wait]);
    let mut replay = World::skeleton(world_seed(token));
    for &action in world.command_log() {
        assert_eq!(replay.submit(action), Ok(()));
    }
    assert_eq!(replay, world);
}

/// The claim holds on every seed, so the tokens are literals.
#[test]
fn only_the_world_of_the_near_entry_holds_its_creatures_on_their_tiles_before_s2() {
    let at = |x, y| TilePosition { x, y, z: 0 };
    let (near, other) = (ResumeToken(3), ResumeToken(4));
    let registry = Registry::with_near_creatures(near);
    let world = |token| {
        let Ok(world) = registry
            .world(token)
            .run(|controlled| controlled.world.clone())
        else {
            panic!("the world of {token:?} is in quarantine");
        };
        world
    };
    // Spec 0005, S2, amendment 1: the skeleton world, except that the
    // creatures stand where they stood on the map before S2.
    let mut expected = World::new(world_seed(near), Speed::new(1));
    expected.create_entity(
        Species::BeingHostileByNature.parameters(),
        at(7, 4),
        Controller::Simulation,
    );
    expected.create_entity(
        Species::NeutralCreature.parameters(),
        at(1, 4),
        Controller::Simulation,
    );
    assert_eq!(world(near), expected);
    assert_eq!(world(other), World::skeleton(world_seed(other)));
}

/// The two tokens are literals, not found by a predicate: the claim is
/// that the seed of a token reaches the draws of its world, and a
/// predicate on those draws would restate it. If a change of the draws
/// makes these two worlds behave the same, take another pair: the
/// claim stands.
#[test]
fn worlds_of_different_tokens_differ() {
    let registry = Registry::default();
    let [first, second] = [ResumeToken(1), ResumeToken(2)].map(|token| {
        let hosted = registry.world(token);
        let stream = hosted.run(|controlled| {
            for _ in 0..10 {
                assert_eq!(controlled.world.submit(Action::Wait), Ok(()));
            }
            controlled.world.perceived_changes().to_vec()
        });
        (world_seed(token), stream.ok())
    });
    assert_ne!(first.0, second.0, "two worlds share a seed");
    assert_ne!(first.1, second.1, "two worlds behave the same");
}

/// Issue #63, death rule 6: the controller that drove the second character
/// of the test entry drives each stranger that follows it, by the same
/// rule. The world then never awaits a character that no controller
/// drives. The client's controller attacks east when it can, or waits. On
/// seed 0 the second character and its first stranger die within
/// `MOST_COMMANDS`; if a change of the draws breaks that, take another
/// seed: the claim stands.
#[test]
fn the_server_drives_each_stranger_of_the_second_character_of_the_test_entry() {
    const MOST_COMMANDS: usize = 1_000;
    let (mut world, second) = struck_world(0);
    let first = world.awaited();
    let attack = Action::Attack(Direction::East);
    let struck = |world: &World, striker: EntityId| {
        world.perceived_changes().iter().any(|change| {
            change.entity == striker
                && matches!(
                    change.kind,
                    ChangeKind::Act(Outcome::Hit(_) | Outcome::Missed(_))
                )
        })
    };
    let strangers = |world: &World| -> Vec<EntityId> {
        std::iter::successors(world.stranger_of(second), |&stranger| {
            world.stranger_of(stranger)
        })
        .collect()
    };
    let mut commands = 0;
    while !strangers(&world)
        .get(1)
        .is_some_and(|&stranger| struck(&world, stranger))
    {
        assert!(
            commands < MOST_COMMANDS,
            "no second stranger of {second:?} struck in {MOST_COMMANDS} commands"
        );
        commands += 1;
        assert_eq!(
            world.awaited(),
            driven(&world, first),
            "the world awaits a character that no controller drives"
        );
        let offered = world.offers().iter().any(|offer| offer.action == attack);
        let action = if offered { attack } else { Action::Wait };
        assert_eq!(world.submit(action), Ok(()));
        strike(&mut world, second);
    }
    assert_eq!(world.awaited(), driven(&world, first));
    for stranger in strangers(&world) {
        assert!(struck(&world, stranger), "{stranger:?} never struck");
    }
}
