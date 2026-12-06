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

use ash_core::draw::Purpose;
use ash_core::entity::EntityId;
use ash_core::tile::Direction;
use ash_core::time::{ActionCost, Time};
use ash_protocol::message::{
    Action, ChangeKind, ClientMessage, Offer, Outcome, PerceivedChange, PerceivedEntity,
    PerceivedHealth, ResumeToken, ServerMessage, Snapshot,
};
use ash_sim::world::World;

use Direction::{East, North, South, SouthEast};

use connection::{Socket, connect, send};
use message::receive;
use server::start_server;
use tile::at;
use turn::receive_turn;

#[path = "websocket/action.rs"]
mod action;
#[path = "websocket/body.rs"]
#[expect(dead_code, reason = "no creature hurts the walker: only `whole`")]
mod body;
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
#[path = "websocket/tile.rs"]
mod tile;
#[path = "websocket/turn.rs"]
mod turn;

/// The claims on its world hold on every seed: the character steps east
/// at 0 and 100 onto tiles no creature reaches by then, and no creature
/// can kill it before 300.
const TOKEN: ResumeToken = ResumeToken(0x0123_4567_89ab_cdef);

fn command(entity: EntityId, action: Action) -> ClientMessage {
    ClientMessage::Command { entity, action }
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
    let snapshot = world.snapshot(world.awaited());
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
        // A walk kills nothing, and wounds nothing that could bleed.
        corpses: Vec::new(),
        blood_marks: Vec::new(),
    })
}

/// B33, B38: the numbers of the character's own whole body, which no
/// creature reaches during this walk.
fn whole() -> PerceivedHealth {
    PerceivedHealth::Own(body::whole())
}

fn expected_awaited(world: &World) -> ServerMessage {
    let turn = world.turn(world.awaited()).expect("the world awaits it");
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
        time_to_a_whole_body: turn.time_to_a_whole_body,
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
                health: whole(),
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
            // H2, H5, B38: the healing time of a character, whose body is
            // whole.
            healing_time: 200,
            waiting_time: 0,
            time_to_a_whole_body: 0,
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
                health: whole(),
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

/// Issue #79, under the entry `serve`, which no other test runs: what a
/// client perceives differs from what it predicts with the seed it derives
/// from its token.
///
/// A false failure needs the secret seed to repeat every pick of the
/// derived world. Each roam draw of the derived world picks among at least
/// two actions, and each action is a different perceived act. Under a
/// random key, Threefry draws as independent uniform values, so each pick
/// repeats with a probability of at most 1/2 + 2^-64. After `ROAMS` roam
/// draws, a false failure has a probability below 2^-39.
///
/// Every other claim holds on every seed. The greeting draws nothing. The
/// character waits at most `MAX_WAITS` times, until 2000. The hostile
/// creature starts 26 tiles away and moves for 100 at speed 1, so it
/// strikes at 2500 at the earliest.
#[test]
fn the_entry_serve_starts_no_world_a_client_derives_from_its_token() {
    const ROAMS: u64 = 40;
    /// The derived world of `token` draws `ROAMS` times in 23 waits. The
    /// bound keeps a broken count from hanging the test.
    const MAX_WAITS: u64 = 40;
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free local port");
    let address = listener.local_addr().expect("a bound address");
    thread::spawn(move || ash_server::serve(listener));
    let token = ResumeToken(0x5eed);
    let mut derived = World::skeleton(ash_server::world_seed(token));
    let character = derived.awaited();
    let entities: Vec<_> = derived
        .snapshot(character)
        .entities
        .iter()
        .map(|perceived| perceived.entity)
        .collect();
    let roams = |world: &World| {
        entities
            .iter()
            .map(|&entity| world.draw_count(entity, Purpose::Roam))
            .sum::<u64>()
    };

    let mut socket = connect(address, token, 0);
    assert_eq!(receive(&mut socket), Some(expected_snapshot(&derived)));
    assert_eq!(receive(&mut socket), Some(expected_awaited(&derived)));
    let mut perceived = Vec::new();
    let mut waits = 0;
    while roams(&derived) < ROAMS {
        assert!(
            waits < MAX_WAITS,
            "the world of {token:?} stopped roaming after {waits} waits, at {} roams",
            roams(&derived)
        );
        send(&mut socket, command(character, Action::Wait));
        let (changes, awaited) = receive_turn(&mut socket);
        assert!(
            matches!(awaited, Some(ServerMessage::Awaited { entity, .. }) if entity == character),
            "expected the next turn of the character, got {awaited:?}"
        );
        perceived.extend(changes);
        assert_eq!(derived.submit(action::to_sim(Action::Wait)), Ok(()));
        waits += 1;
    }
    assert!(
        perceived != wire_changes(&derived),
        "the client predicts its world from its token"
    );
}
