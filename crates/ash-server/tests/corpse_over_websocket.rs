//! Acceptance of spec 0003, slice S1, over WebSocket: a death leaves a
//! corpse, and the snapshot of a later connection holds it (D2, D4).
//!
//! The client plays the commands of the web fixture `death.json` on the
//! near entry of the server: on the world of this token, the second of two
//! strikes kills the hostile creature. A play of those commands on the
//! simulation gives the tile of the death.

use std::net::{SocketAddr, TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

use ash_core::entity::EntityId;
use ash_core::tile::TilePosition;
use ash_protocol::message::{
    Action, ClientMessage, Died, Direction, Disposition, PerceivedChange, PerceivedCorpse,
    ResumeToken, ServerMessage, Snapshot,
};
use ash_sim::perception::{self, ChangeKind};
use tungstenite::{Message, WebSocket};

#[path = "websocket/action.rs"]
mod action;
#[path = "websocket/change.rs"]
mod change;
#[path = "websocket/near.rs"]
mod near;
#[path = "websocket/token.rs"]
mod token;

type Socket = WebSocket<TcpStream>;

/// Two steps toward the hostile creature, then two strikes: both hit, and
/// the second kills it.
const COMMANDS: [Action; 4] = [
    Action::Move(Direction::East),
    Action::Move(Direction::SouthEast),
    Action::Attack(Direction::SouthEast),
    Action::Attack(Direction::SouthEast),
];

/// The play of the test on the near world of `seed`: `COMMANDS`. When the
/// simulation accepts each of them and they kill the hostile creature
/// and no other entity, returns that creature and the tile of its death:
/// where it stood when the lethal strike resolved, before any other entity
/// acted (R2). `None` otherwise.
fn play(seed: u64) -> Option<(EntityId, TilePosition)> {
    let mut world = near::world(seed);
    let character = world.awaited();
    let hostile = EntityId::new(1);
    let mut died_at = None;
    for action in COMMANDS {
        died_at = Some(
            perception::snapshot(&world, character)
                .entities
                .iter()
                .find(|perceived| perceived.entity == hostile)?
                .position,
        );
        world.submit(action::to_sim(action)).ok()?;
    }
    let killed = world
        .perceived_changes()
        .iter()
        .filter(|change| change.kind == ChangeKind::Death)
        .map(|change| change.entity)
        .eq([hostile]);
    killed.then_some((hostile, died_at?))
}

/// The token of a world where `play` holds: a predicate on the run (ADR
/// 0006, Consequences).
fn token() -> ResumeToken {
    token::token_where(|seed| play(seed).is_some())
}

/// A server whose world of `token` is that of the near entry: its creatures
/// start near the character (`near::world`).
fn start_near_server(token: ResumeToken) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free local port");
    let address = listener.local_addr().expect("a bound address");
    thread::spawn(move || ash_server::serve_with_near_creatures(listener, token));
    address
}

/// Connects with `token`, having received `received` perceived changes of
/// its world.
fn connect(address: SocketAddr, token: ResumeToken, received: u64) -> Socket {
    let stream = TcpStream::connect(address).expect("the server accepts");
    // A missing reply fails the test instead of hanging it.
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("a read timeout");
    let (mut socket, _) =
        tungstenite::client(format!("ws://{address}/"), stream).expect("a WebSocket handshake");
    send(&mut socket, ClientMessage::Hello { token, received });
    socket
}

fn send(socket: &mut Socket, message: ClientMessage) {
    socket
        .send(Message::binary(message.encode()))
        .expect("the server reads");
}

/// The next message from the server; `None` when the connection ended or the
/// bytes do not decode.
fn receive(socket: &mut Socket) -> Option<ServerMessage> {
    loop {
        match socket.read() {
            Ok(Message::Binary(bytes)) => return ServerMessage::decode(&bytes).ok(),
            Ok(Message::Ping(_) | Message::Pong(_) | Message::Frame(_)) => {}
            Ok(Message::Text(_) | Message::Close(_)) | Err(_) => return None,
        }
    }
}

/// The perceived changes the server sends in a row, then the message after
/// them.
fn receive_turn(socket: &mut Socket) -> (Vec<PerceivedChange>, Option<ServerMessage>) {
    let mut changes = Vec::new();
    loop {
        match receive(socket) {
            Some(ServerMessage::Perceived(change)) => changes.push(change),
            other => return (changes, other),
        }
    }
}

/// The snapshot `message` is.
fn snapshot(message: Option<ServerMessage>) -> Snapshot {
    match message {
        Some(ServerMessage::Snapshot(snapshot)) => snapshot,
        other => panic!("expected a snapshot, got {other:?}"),
    }
}

#[test]
fn the_snapshot_of_a_later_connection_holds_the_corpse_of_the_killed_creature() {
    let token = token();
    let address = start_near_server(token);
    let seed = ash_server::world_seed(token);
    let (killed, died_at) = play(seed).expect("the world of the token plays the test");
    let mut replay = near::world(seed);
    let character = replay.awaited();
    let mut socket = connect(address, token, 0);

    let first = snapshot(receive(&mut socket));
    assert_eq!(first.corpses, []);
    let hostile = first
        .entities
        .iter()
        .find(|perceived| perceived.disposition == Some(Disposition::Hostile))
        .map(|perceived| perceived.entity)
        .expect("the world holds a hostile creature");
    assert_eq!(hostile, killed);

    let mut turn = receive(&mut socket);
    for action in COMMANDS {
        // The server and the replay agree: the same turn, the same offers.
        let Some(ServerMessage::Awaited { entity, offers, .. }) = &turn else {
            panic!("expected the character's turn before {action:?}, got {turn:?}");
        };
        assert_eq!(*entity, character);
        let offered: Vec<Action> = offers.iter().map(|offer| offer.action).collect();
        let expected: Vec<Action> = replay
            .offers()
            .into_iter()
            .map(|offer| action::to_wire(offer.action))
            .collect();
        assert_eq!(offered, expected, "before {action:?}");
        send(
            &mut socket,
            ClientMessage::Command {
                entity: character,
                action,
            },
        );
        let seen = replay.perceived_changes_of(character).count();
        assert_eq!(replay.submit(action::to_sim(action)), Ok(()));
        // R17, D11: the server sends what the character perceived, in order.
        let changes;
        (changes, turn) = receive_turn(&mut socket);
        let expected: Vec<PerceivedChange> = replay
            .perceived_changes_of(character)
            .skip(seen)
            .map(change::to_wire)
            .collect();
        assert_eq!(changes, expected, "after {action:?}");
    }
    drop(socket);

    // D2, D4, A8: a later connection, at each count of changes it holds,
    // perceives the creature no more, and its corpse on the tile of the
    // death: a creature, the dead id.
    let changes = u64::try_from(replay.perceived_changes().len()).expect("a small count");
    for received in [0, changes] {
        let mut socket = connect(address, token, received);
        let later = snapshot(receive_turn(&mut socket).1);
        assert!(
            later
                .entities
                .iter()
                .all(|perceived| perceived.entity != hostile),
            "{received} changes held: {later:?}"
        );
        assert_eq!(
            later.corpses,
            [PerceivedCorpse {
                position: died_at,
                died: Died::Creature,
                entity: Some(hostile),
            }],
            "{received} changes held"
        );
    }
}
