use std::net::TcpListener;

use super::*;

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
    // The seed the registry keeps, which no client can derive.
    let mut replay = World::skeleton(hosted.seed);
    for &action in world.command_log() {
        assert_eq!(replay.submit(action), Ok(()));
    }
    assert_eq!(replay, world);
}

/// The world `registry` starts for `token`. A world at its creation differs
/// from another only by its seed. Compare two with `assert!`, never with
/// `assert_ne!`: the `Debug` of a world prints its seed.
fn created(registry: &Registry, token: ResumeToken) -> World {
    let Ok(world) = registry
        .world(token)
        .run(|controlled| controlled.world.clone())
    else {
        panic!("a new world is in quarantine");
    };
    world
}

/// Issue #79, ADR 0006, clause 5: a client knows its token, so a seed that
/// derives from the token gives it every draw of its world in advance. The
/// claim holds on every token, so the token is a literal.
#[test]
fn no_client_derives_the_seed_of_its_world_from_its_token() {
    let token = ResumeToken(7);
    let [first, second] =
        [Registry::default(), Registry::default()].map(|registry| created(&registry, token));
    // The derivation that the test entries keep: a client computes it.
    assert!(
        first != World::skeleton(world_seed(token)),
        "the client derives the seed of its world"
    );
    // Any function of the token gives both registries one seed.
    assert!(first != second, "the seed is a function of the token");
}

/// Spec 0001, S7: each world gets its own seed, so worlds differ. A seed
/// drawn once per registry would give every world of a server the same
/// draws. The claim holds on every token, so the tokens are literals.
#[test]
fn each_world_of_a_registry_starts_from_its_own_seed() {
    let registry = Registry::default();
    let [one, two] = [ResumeToken(1), ResumeToken(2)].map(|token| created(&registry, token));
    assert!(one != two, "two worlds of one registry share a seed");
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
    let mut expected = Setup::new(world_seed(near), Speed::new(1));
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
    assert_eq!(world(near), expected.start());
    assert_eq!(world(other), World::skeleton(world_seed(other)));
}

/// The two tokens are literals, not found by a predicate: the claim is
/// that the seed of a token reaches the draws of its world under the test
/// entries, and a predicate on those draws would restate it. If a change
/// of the draws makes these two worlds behave the same, take another pair:
/// the claim stands.
#[test]
fn worlds_of_different_tokens_differ() {
    let registry = Registry::with_token_seeds();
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
