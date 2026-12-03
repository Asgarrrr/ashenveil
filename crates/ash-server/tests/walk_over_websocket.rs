//! Acceptance of spec 0001, slice S4: the character walks over WebSocket.
//!
//! The old room of the fixed map, with x to the east and y to the south;
//! the character starts at (1, 1). The doors at (8, 4) and (4, 5) lead to
//! the rest of the 30 by 20 map (`crates/ash-sim/tests/fixed_map.rs`):
//!
//! ```text
//!   012345678
//! 0 #########
//! 1 #.......#
//! 2 #....#..#
//! 3 #.....#.#
//! 4 #........
//! 5 ####.####
//! ```

use std::net::TcpListener;
use std::thread;

use ash_core::entity::EntityId;
use ash_core::tile::{Direction, TilePosition};
use ash_core::time::{ActionCost, Time};
use ash_protocol::message::{
    Action, ChangeKind, ClientMessage, Offer, Outcome, PerceivedChange, PerceivedEntity,
    PerceivedHealth, ResumeToken, ServerMessage, Snapshot,
};
use ash_sim::perception;
use ash_sim::world::World;

use Direction::{East, North, South, SouthEast};

use connection::{Socket, connect, send};
use message::receive;
use server::start_server;
use turn::receive_turn;

#[path = "websocket/action.rs"]
mod action;
#[path = "websocket/change.rs"]
mod change;
#[path = "websocket/connection.rs"]
mod connection;
#[path = "websocket/disposition.rs"]
mod disposition;
#[path = "websocket/health.rs"]
mod health;
#[path = "websocket/message.rs"]
mod message;
#[path = "websocket/server.rs"]
mod server;
#[path = "websocket/turn.rs"]
mod turn;

/// The claims on its world hold on every seed: the character steps east
/// at 0 and 100 onto tiles no creature reaches by then, and no creature
/// can kill it before 300.
const TOKEN: ResumeToken = ResumeToken(0x0123_4567_89ab_cdef);

fn command(entity: EntityId, action: Action) -> ClientMessage {
    ClientMessage::Command { entity, action }
}

fn at(x: u32, y: u32) -> TilePosition {
    TilePosition { x, y, z: 0 }
}

fn offer(action: Action, cost: u64) -> Offer {
    Offer {
        action,
        cost: ActionCost::new(cost),
    }
}

/// Every perceived change of `world`, as the server sends it.
fn wire_changes(world: &World) -> Vec<PerceivedChange> {
    world
        .perceived_changes()
        .iter()
        .copied()
        .map(change::to_wire)
        .collect()
}

/// What the server must send for `world`, built from the simulation alone.
fn expected_snapshot(world: &World) -> ServerMessage {
    let snapshot = ash_sim::perception::snapshot(world, world.awaited());
    ServerMessage::Snapshot(Snapshot {
        time: snapshot.time,
        width: snapshot.width,
        terrain: snapshot.terrain,
        entities: snapshot
            .entities
            .iter()
            .map(|perceived| PerceivedEntity {
                entity: perceived.entity,
                position: perceived.position,
                disposition: perceived.disposition.map(disposition::to_wire),
                health: health::to_wire(perceived.health),
            })
            .collect(),
        // A walk kills nothing.
        corpses: Vec::new(),
    })
}

/// A9: the hit points of the character, which no creature reaches during
/// this walk.
const FULL: PerceivedHealth = PerceivedHealth::HitPoints {
    current: 10,
    max: 10,
};

fn expected_awaited(world: &World) -> ServerMessage {
    let turn = perception::turn(world, world.awaited()).expect("the world awaits it");
    ServerMessage::Awaited {
        time: world.clock(),
        entity: world.awaited(),
        offers: turn
            .offers
            .into_iter()
            .map(|offer| Offer {
                action: action::to_wire(offer.action),
                cost: offer.cost,
            })
            .collect(),
        healing_time: turn.healing_time,
        waiting_time: turn.waiting_time,
        time_to_full_hit_points: turn.time_to_full_hit_points,
    }
}

/// The time of a snapshot, and the entry of `entity` in it.
fn snapshot_parts(
    message: &Option<ServerMessage>,
    entity: EntityId,
) -> (Time, Option<PerceivedEntity>) {
    match message {
        Some(ServerMessage::Snapshot(snapshot)) => (
            snapshot.time,
            snapshot
                .entities
                .iter()
                .find(|perceived| perceived.entity == entity)
                .copied(),
        ),
        other => panic!("expected a snapshot, got {other:?}"),
    }
}

#[test]
fn a_client_walks_disconnects_and_finds_its_world_unchanged() {
    let address = start_server();
    let start = World::skeleton(ash_server::world_seed(TOKEN));
    let character = start.awaited();
    let mut socket = connect(address, TOKEN, 0);

    // R16: the snapshot holds the whole map and every entity, stamped at
    // time zero.
    let snapshot = receive(&mut socket);
    assert_eq!(snapshot, Some(expected_snapshot(&start)));
    assert_eq!(
        snapshot_parts(&snapshot, character),
        (
            Time::ZERO,
            Some(PerceivedEntity {
                entity: character,
                position: at(1, 1),
                disposition: None,
                health: FULL,
            })
        )
    );

    // R9: the awaited character's controller learns each action and its
    // cost before choosing; the client hardcodes none.
    assert_eq!(
        receive(&mut socket),
        Some(ServerMessage::Awaited {
            time: Time::ZERO,
            entity: character,
            offers: vec![
                offer(Action::Wait, 50),
                offer(Action::Move(East), 100),
                offer(Action::Move(SouthEast), 100),
                offer(Action::Move(South), 100),
            ],
            // H2, H5: the healing time of a character, at full hit points.
            healing_time: 1000,
            waiting_time: 0,
            time_to_full_hit_points: 0,
        })
    );

    // R17: each accepted command comes back as a perceived change stamped
    // with its time, then the changes of the creature, then the next turn.
    let mut received_changes = Vec::new();
    let mut accepted = Vec::new();
    let mut last_awaited = None;
    let mut accept =
        |socket: &mut Socket, action: Action, outcome: Outcome, time: u64, then: u64| {
            send(socket, command(character, action));
            let change = PerceivedChange {
                time: Time::new(time),
                entity: character,
                kind: ChangeKind::Act(outcome),
            };
            let (changes, awaited) = receive_turn(socket);
            assert_eq!(changes.first(), Some(&change));
            match &awaited {
                Some(ServerMessage::Awaited { time, entity, .. }) => {
                    assert_eq!((*time, *entity), (Time::new(then), character));
                }
                other => panic!("expected the next turn, got {other:?}"),
            }
            received_changes.extend(changes);
            accepted.push(action);
            last_awaited = awaited;
        };
    accept(
        &mut socket,
        Action::Move(East),
        Outcome::Stepped(East),
        0,
        100,
    );
    accept(
        &mut socket,
        Action::Move(East),
        Outcome::Stepped(East),
        100,
        200,
    );

    // R10: a move into a wall is refused and advances nothing. So is a
    // command for an entity this controller does not drive.
    send(&mut socket, command(character, Action::Move(North)));
    assert_eq!(receive(&mut socket), Some(ServerMessage::Refused));
    send(&mut socket, command(EntityId::new(99), Action::Wait));
    assert_eq!(receive(&mut socket), Some(ServerMessage::Refused));

    // The wait is stamped 200: the refusals moved no clock.
    accept(&mut socket, Action::Wait, Outcome::Waited, 200, 250);

    // R19: the controller leaves while its character is awaited.
    drop(socket);
    let received = u64::try_from(received_changes.len()).expect("a small count");
    let mut socket = connect(address, TOKEN, received);

    let snapshot = receive(&mut socket);
    assert_eq!(
        snapshot_parts(&snapshot, character),
        (
            Time::new(250),
            Some(PerceivedEntity {
                entity: character,
                position: at(3, 1),
                disposition: None,
                health: FULL,
            })
        )
    );
    let pending_turn = receive(&mut socket);
    assert_eq!(pending_turn, last_awaited);

    // The hosted world equals a replay of the accepted commands.
    let mut replay = World::skeleton(ash_server::world_seed(TOKEN));
    for &action in &accepted {
        assert_eq!(replay.submit(action::to_sim(action)), Ok(()));
    }
    assert_eq!(snapshot, Some(expected_snapshot(&replay)));
    assert_eq!(pending_turn, Some(expected_awaited(&replay)));
    assert_eq!(received_changes, wire_changes(&replay));

    // The stream goes on from the pending turn: no change is sent twice.
    send(&mut socket, command(character, Action::Wait));
    let (changes, awaited) = receive_turn(&mut socket);
    assert_eq!(
        changes.first(),
        Some(&PerceivedChange {
            time: Time::new(250),
            entity: character,
            kind: ChangeKind::Act(Outcome::Waited),
        })
    );
    match awaited {
        Some(ServerMessage::Awaited { time, entity, .. }) => {
            assert_eq!((time, entity), (Time::new(300), character));
        }
        other => panic!("expected the next turn, got {other:?}"),
    }
}

#[test]
fn a_turn_the_client_never_read_reaches_it_on_reconnect() {
    /// The claims on its world hold on every seed: the character acts
    /// first, at 0, and nothing stands east of the start tile then.
    const LOST: ResumeToken = ResumeToken(0x1057);
    let address = start_server();
    let mut replay = World::skeleton(ash_server::world_seed(LOST));
    let character = replay.awaited();
    let mut socket = connect(address, LOST, 0);
    assert_eq!(receive(&mut socket), Some(expected_snapshot(&replay)));
    assert_eq!(receive(&mut socket), Some(expected_awaited(&replay)));

    send(&mut socket, command(character, Action::Move(East)));
    // The server sent its reply, so the turn is committed; the client
    // leaves without reading it.
    socket
        .get_ref()
        .peek(&mut [0])
        .expect("the reply reaches the client");
    drop(socket);
    assert_eq!(replay.submit(action::to_sim(Action::Move(East))), Ok(()));

    // R17: a client that received no change gets every one, in order, then
    // the present state and its turn.
    let mut socket = connect(address, LOST, 0);
    let (changes, snapshot) = receive_turn(&mut socket);
    assert_eq!(changes, wire_changes(&replay));
    assert_eq!(snapshot, Some(expected_snapshot(&replay)));
    assert_eq!(receive(&mut socket), Some(expected_awaited(&replay)));
}

/// The entry `serve`, not a test entry: no test knows the seed of its
/// worlds (issue #79), so every claim here holds on every seed. The world
/// draws nothing before the first turn of the character, at 0, and nothing
/// stands east of the start tile then.
#[test]
fn the_entry_serve_keeps_a_world_whose_seed_no_test_knows_across_connections() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free local port");
    let address = listener.local_addr().expect("a bound address");
    thread::spawn(move || ash_server::serve(listener));
    let token = ResumeToken(0x5eed);
    let start = World::skeleton(0);
    let character = start.awaited();
    let mut socket = connect(address, token, 0);
    assert_eq!(receive(&mut socket), Some(expected_snapshot(&start)));
    assert_eq!(receive(&mut socket), Some(expected_awaited(&start)));

    send(&mut socket, command(character, Action::Move(East)));
    let (changes, awaited) = receive_turn(&mut socket);
    assert_eq!(
        changes.first(),
        Some(&PerceivedChange {
            time: Time::ZERO,
            entity: character,
            kind: ChangeKind::Act(Outcome::Stepped(East)),
        })
    );

    // R19: the token finds the same world, not a new one.
    drop(socket);
    let received = u64::try_from(changes.len()).expect("a small count");
    let mut socket = connect(address, token, received);
    let snapshot = receive(&mut socket);
    let (_, entry) = snapshot_parts(&snapshot, character);
    assert_eq!(entry.map(|perceived| perceived.position), Some(at(2, 1)));
    assert_eq!(receive(&mut socket), awaited);
}
