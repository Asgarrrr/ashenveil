//! Acceptance of spec 0004, slice S1, over WebSocket: a struck character
//! heals by waiting (H4, H6), and each turn carries its healing numbers to
//! its own controller (H7, H10).
//!
//! On the test entry, the world of `token()` holds the client's character on
//! the start tile (1, 1), and a second character east of it that the server
//! drives: whenever the world awaits it, it attacks west, toward the start
//! tile, or waits when no entity stands there. Both have speed 1: a wait
//! costs 50, a move and an attack 100 (R6, A5).

use std::net::{SocketAddr, TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

use ash_core::entity::EntityId;
use ash_core::tile::Direction;
use ash_core::time::Time;
use ash_protocol::message::{
    Action, ChangeKind, ClientMessage, Outcome, PerceivedChange, ResumeToken, ServerMessage,
};
use tungstenite::{Message, WebSocket};

#[path = "websocket/strike.rs"]
mod strike;
#[path = "websocket/token.rs"]
mod token;

type Socket = WebSocket<TcpStream>;

/// The second character, created after the client's (F2).
const SECOND: EntityId = EntityId::new(1);

/// The token of a world where the first strike of the second character
/// hits (A6).
fn token() -> ResumeToken {
    token::token_where(|seed| strike::strikes(seed, SECOND, 0))
}

fn start_server() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free local port");
    let address = listener.local_addr().expect("a bound address");
    let token = token();
    thread::spawn(move || ash_server::serve_with_struck_character(listener, token));
    address
}

/// Connects with `token()`, having received `received` perceived changes.
fn connect(address: SocketAddr, received: usize) -> Socket {
    let stream = TcpStream::connect(address).expect("the server accepts");
    // A missing reply fails the test instead of hanging it.
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("a read timeout");
    let (mut socket, _) =
        tungstenite::client(format!("ws://{address}/"), stream).expect("a WebSocket handshake");
    let received = u64::try_from(received).expect("a small count");
    send(
        &mut socket,
        ClientMessage::Hello {
            token: token(),
            received,
        },
    );
    socket
}

fn send(socket: &mut Socket, message: ClientMessage) {
    socket
        .send(Message::binary(message.encode()))
        .expect("the server reads");
}

/// Every message of one greeting or one reply, up to the turn of the
/// client's character or a refusal, both included.
fn reply(socket: &mut Socket) -> Vec<ServerMessage> {
    let mut messages = Vec::new();
    loop {
        let message = match socket.read() {
            Ok(Message::Binary(bytes)) => ServerMessage::decode(&bytes).ok(),
            Ok(Message::Ping(_) | Message::Pong(_) | Message::Frame(_)) => continue,
            Ok(Message::Text(_) | Message::Close(_)) | Err(_) => None,
        };
        match message {
            Some(message @ (ServerMessage::Awaited { .. } | ServerMessage::Refused)) => {
                messages.push(message);
                return messages;
            }
            Some(message) => messages.push(message),
            None => return messages,
        }
    }
}

/// A reply split into its perceived changes and the turn that ends it: its
/// time, its entity, then its healing time, its waiting time and its time
/// to full hit points.
fn split(messages: &[ServerMessage]) -> (Vec<PerceivedChange>, (Time, EntityId, [u64; 3])) {
    let Some((
        ServerMessage::Awaited {
            time,
            entity,
            healing_time,
            waiting_time,
            time_to_full_hit_points,
            ..
        },
        rest,
    )) = messages.split_last()
    else {
        panic!("expected a reply that ends with a turn, got {messages:?}");
    };
    let changes = rest
        .iter()
        .map(|message| match message {
            ServerMessage::Perceived(change) => *change,
            other => panic!("expected a perceived change, got {other:?}"),
        })
        .collect();
    let numbers = [*healing_time, *waiting_time, *time_to_full_hit_points];
    (changes, (*time, *entity, numbers))
}

/// The client's side of the session.
struct Session {
    address: SocketAddr,
    socket: Socket,
    character: EntityId,
    /// The perceived changes received on every connection.
    received: usize,
}

impl Session {
    /// A first connection: its greeting is the snapshot of the client's
    /// character, then its turn at full hit points.
    fn open() -> Self {
        let address = start_server();
        let mut socket = connect(address, 0);
        let greeting = reply(&mut socket);
        let [ServerMessage::Snapshot(_), ref turn] = greeting[..] else {
            panic!("expected a snapshot and a turn, got {greeting:?}");
        };
        let (_, (time, character, numbers)) = split(std::slice::from_ref(turn));
        // H2, H5: the healing time of a character, at full hit points.
        assert_eq!((time, numbers), (Time::ZERO, [1000, 0, 0]));
        Self {
            address,
            socket,
            character,
            received: 0,
        }
    }

    /// The character takes `action`: the changes of the reply and its turn.
    fn command(&mut self, action: Action) -> (Vec<PerceivedChange>, (Time, EntityId, [u64; 3])) {
        let entity = self.character;
        send(&mut self.socket, ClientMessage::Command { entity, action });
        let reply = reply(&mut self.socket);
        let split = split(&reply);
        self.received += split.0.len();
        split
    }
}

fn change(time: u64, entity: EntityId, kind: ChangeKind) -> PerceivedChange {
    PerceivedChange {
        time: Time::new(time),
        entity,
        kind,
    }
}

fn waited(time: u64, entity: EntityId) -> PerceivedChange {
    change(time, entity, ChangeKind::Act(Outcome::Waited))
}

#[test]
fn a_struck_client_heals_on_its_20th_wait_and_each_turn_carries_its_healing_numbers() {
    let mut session = Session::open();
    let character = session.character;

    // The client waits at full hit points; the second character strikes it
    // to 7 of 10 at the same time (A6, A9). 3 hit points lack, at 1000 each.
    let (changes, turn) = session.command(Action::Wait);
    assert_eq!(
        changes,
        [
            waited(0, character),
            change(0, SECOND, ChangeKind::Act(Outcome::Hit(character))),
            change(
                0,
                character,
                ChangeKind::HitPoints {
                    current: 7,
                    max: 10
                }
            ),
        ]
    );
    assert_eq!(turn, (Time::new(50), character, [1000, 0, 3000]));

    // H1: the client steps off the start tile. The move adds no waiting
    // time, and the second character has nothing left to strike: it waits.
    let (changes, turn) = session.command(Action::Move(Direction::South));
    assert_eq!(
        changes,
        [
            change(
                50,
                character,
                ChangeKind::Act(Outcome::Stepped(Direction::South))
            ),
            waited(100, SECOND),
        ]
    );
    assert_eq!(turn, (Time::new(150), character, [1000, 0, 3000]));

    // H3, H4: each wait adds 50 to the waiting time, and each turn carries
    // it. The client's wait comes first at each time: it became due first.
    for wait in 1..20 {
        let time = 100 + 50 * wait;
        let (changes, turn) = session.command(Action::Wait);
        assert_eq!(
            changes,
            [waited(time, character), waited(time, SECOND)],
            "wait {wait}"
        );
        let waiting = 50 * wait;
        assert_eq!(
            turn,
            (
                Time::new(time + 50),
                character,
                [1000, waiting, 3000 - waiting]
            ),
            "wait {wait}"
        );
        if wait == 10 {
            // A greeting ends with the turn as it is now: the numbers so
            // far, and no change the client holds.
            session.socket = connect(session.address, session.received);
            let greeting = reply(&mut session.socket);
            let [ServerMessage::Snapshot(_), ref turn] = greeting[..] else {
                panic!("expected a snapshot and a turn, got {greeting:?}");
            };
            assert_eq!(
                split(std::slice::from_ref(turn)).1,
                (Time::new(650), character, [1000, 500, 2500])
            );
        }
    }

    // H4, H6, A9: the 20th wait brings the waiting time to 1000. Its reply
    // holds the wait, then 8 of 10, at its time. The next turn carries a
    // waiting time of zero, and 2 hit points to regain.
    let (changes, turn) = session.command(Action::Wait);
    assert_eq!(
        changes,
        [
            waited(1100, character),
            change(
                1100,
                character,
                ChangeKind::HitPoints {
                    current: 8,
                    max: 10
                }
            ),
            waited(1100, SECOND),
        ]
    );
    assert_eq!(turn, (Time::new(1150), character, [1000, 0, 2000]));
}
