//! Acceptance of spec 0004, slice S1, over WebSocket: a struck character
//! heals by waiting (H4, H6), and each turn carries its healing numbers to
//! its own controller (H7, H10).
//!
//! On the test entry, the world of `token()` holds the client's character on
//! the start tile (1, 1), and a second character east of it that the server
//! drives: whenever the world awaits it, it attacks west, toward the start
//! tile, or waits when no entity stands there. Both have speed 1: a wait
//! costs 50, a move and an attack 100 (R6, A5).

use std::net::SocketAddr;

use ash_core::entity::EntityId;
use ash_core::tile::{Direction, TilePosition};
use ash_core::time::Time;
use ash_protocol::message::{
    Action, ChangeKind, ClientMessage, Outcome, Part, PerceivedChange, ResumeToken, ServerMessage,
};
use ash_sim::body::plan::{BodyPlan, Part as SimPart};

use connection::{Socket, send};
use location::lands_on;
use reply_or_refusal::reply;
use struck::start_struck_server;

#[path = "websocket/body.rs"]
#[expect(dead_code, reason = "the test pins one hurt part: only `with`")]
mod body;
#[path = "websocket/connection.rs"]
mod connection;
#[path = "websocket/location.rs"]
mod location;
#[path = "websocket/message.rs"]
mod message;
#[path = "websocket/reply_or_refusal.rs"]
mod reply_or_refusal;
#[path = "websocket/strike.rs"]
mod strike;
#[path = "websocket/struck.rs"]
mod struck;
#[path = "websocket/token.rs"]
mod token;

/// The second character, created after the client's (F2).
const SECOND: EntityId = EntityId::new(1);

/// The token of a world where the first strike of the second character
/// hits (A6) and lands on the torso of the client's character (B25), so
/// the points the test pins are literal. A strike hits at 0.7 and a torso
/// weighs 7 of the 20 weights of a biped, so a token serves at about one
/// in four.
fn token() -> ResumeToken {
    token::token_where(|seed| {
        strike::strikes(seed, SECOND, 0)
            && lands_on(seed, SECOND, 0, BodyPlan::Biped) == SimPart::Torso
    })
}

fn start_server() -> SocketAddr {
    start_struck_server(token())
}

fn connect(address: SocketAddr, received: usize) -> Socket {
    let received = u64::try_from(received).expect("a small count");
    connection::connect(address, token(), received)
}

/// A reply split into its perceived changes and the turn that ends it: its
/// time, its entity, then its healing time, its waiting time and its time
/// to a whole body.
fn split(messages: &[ServerMessage]) -> (Vec<PerceivedChange>, (Time, EntityId, [u64; 3])) {
    let Some((
        ServerMessage::Awaited {
            time,
            entity,
            healing_time,
            waiting_time,
            time_to_a_whole_body,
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
    let numbers = [*healing_time, *waiting_time, *time_to_a_whole_body];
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
    /// character, then its turn with a whole body.
    fn open() -> Self {
        let address = start_server();
        let mut socket = connect(address, 0);
        let greeting = reply(&mut socket);
        let [ServerMessage::Snapshot(_), ref turn] = greeting[..] else {
            panic!("expected a snapshot and a turn, got {greeting:?}");
        };
        let (_, (time, character, numbers)) = split(std::slice::from_ref(turn));
        // H2, H5, B38: the healing time of a character, whose body is whole.
        assert_eq!((time, numbers), (Time::ZERO, [200, 0, 0]));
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
fn a_struck_client_heals_on_its_4th_wait_and_each_turn_carries_its_healing_numbers() {
    let mut session = Session::open();
    let character = session.character;

    // The client waits with a whole body; the second character strikes its
    // torso to 5 of 8 at the same time (A6, B6, B8, B33). 3 points lack, at
    // 200 each (B38, B41).
    let (changes, turn) = session.command(Action::Wait);
    assert_eq!(
        changes,
        [
            waited(0, character),
            change(
                0,
                SECOND,
                ChangeKind::Act(Outcome::Hit {
                    target: character,
                    part: Part::Torso,
                })
            ),
            // B20, B21: the wound on an unhurt torso drains 1 of blood per
            // 100 time units, 3 in all.
            change(
                0,
                character,
                ChangeKind::Health(body::draining(
                    body::with(Part::Torso, 5),
                    body::BLOOD,
                    1,
                    3
                ))
            ),
        ]
    );
    assert_eq!(turn, (Time::new(50), character, [200, 0, 600]));

    // H1: the client steps off the start tile. The move adds no waiting
    // time, and the second character has nothing left to strike: it waits.
    // B20, B23: the wound drains its first point of blood at 100, before the
    // turns of that time. B24: it bleeds, so the step leaves blood on the
    // start tile.
    let (changes, turn) = session.command(Action::Move(Direction::South));
    assert_eq!(
        changes,
        [
            change(
                50,
                character,
                ChangeKind::Act(Outcome::Stepped(Direction::South))
            ),
            change(
                50,
                character,
                ChangeKind::BloodMark(TilePosition { x: 1, y: 1, z: 0 })
            ),
            change(
                100,
                character,
                ChangeKind::Health(body::draining(body::with(Part::Torso, 5), 19, 1, 2))
            ),
            waited(100, SECOND),
        ]
    );
    // B41: the body misses the 3 points of its torso and the point of blood
    // its wound drained, 4 at 200 each.
    assert_eq!(turn, (Time::new(150), character, [200, 0, 800]));

    // H3, H4: each wait adds 50 to the waiting time, and each turn carries
    // it. The client's wait comes first at each time: it became due first.
    // B20, B21, B23: the wound drains its second point of blood at 200 and
    // its last at 300, each before the turns of its time. B41: the time to a
    // whole body counts 200 for each point the body misses, parts and blood
    // alike, less the waiting time it already holds.
    for (wait, drained, blood) in [(1, Some((1, 1)), 18), (2, None, 18), (3, Some((0, 0)), 17)] {
        let time = 100 + 50 * wait;
        let (changes, turn) = session.command(Action::Wait);
        let mut expected = vec![waited(time, character), waited(time, SECOND)];
        if let Some((bleeding, still)) = drained {
            expected.push(change(
                time + 50,
                character,
                ChangeKind::Health(body::draining(
                    body::with(Part::Torso, 5),
                    blood,
                    bleeding,
                    still,
                )),
            ));
        }
        assert_eq!(changes, expected, "wait {wait}");
        let waiting = 50 * wait;
        let missing = 3 + (body::BLOOD - blood);
        assert_eq!(
            turn,
            (
                Time::new(time + 50),
                character,
                [200, waiting, 200 * u64::from(missing) - waiting]
            ),
            "wait {wait}"
        );
        if wait == 2 {
            // A greeting ends with the turn as it is now: the numbers so
            // far, and no change the client holds.
            session.socket = connect(session.address, session.received);
            let greeting = reply(&mut session.socket);
            let [ServerMessage::Snapshot(_), ref turn] = greeting[..] else {
                panic!("expected a snapshot and a turn, got {greeting:?}");
            };
            assert_eq!(
                split(std::slice::from_ref(turn)).1,
                (Time::new(250), character, [200, 100, 900])
            );
        }
    }

    // H4, H6, B33, B39: the 4th wait brings the waiting time to 200. The
    // point it regains goes to the blood, which a whole body needs before
    // any part, so the torso still holds 5 of 8 and the blood 18 of 20. The
    // next turn carries a waiting time of zero, and 5 points to regain.
    let (changes, turn) = session.command(Action::Wait);
    assert_eq!(
        changes,
        [
            waited(300, character),
            change(
                300,
                character,
                ChangeKind::Health(body::draining(body::with(Part::Torso, 5), 18, 0, 0))
            ),
            waited(300, SECOND),
        ]
    );
    assert_eq!(turn, (Time::new(350), character, [200, 0, 1_000]));
}
