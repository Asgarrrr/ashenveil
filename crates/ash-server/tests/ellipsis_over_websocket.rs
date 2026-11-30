//! Acceptance of spec 0004, slice S2, over WebSocket: the controller of a
//! dead character perceives nothing of its ellipsis (D10, D17).
//!
//! The client walks the character of the skeleton world, its only
//! character, to the hostile creature, and waits next to it until it dies.
//! It plans each command on a replay of the world, which gives every
//! message the server must send.

use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::OnceLock;
use std::thread;
use std::time::Duration;

use ash_core::entity::EntityId;
use ash_core::tile::TilePosition;
use ash_core::time::Time;
use ash_protocol::message::{
    Action, ClientMessage, Died, Offer, PerceivedCorpse, PerceivedEntity, ResumeToken,
    ServerMessage, Snapshot,
};
use ash_sim::action::Action as SimAction;
use ash_sim::controller::Disposition as SimDisposition;
use ash_sim::death::Died as SimDied;
use ash_sim::perception::{self, ChangeKind, Outcome, PerceivedChange};
use ash_sim::world::World;
use tungstenite::{Message, WebSocket};

#[path = "websocket/action.rs"]
mod action;
#[path = "websocket/change.rs"]
mod change;
#[path = "websocket/disposition.rs"]
mod disposition;
#[path = "websocket/health.rs"]
mod health;
#[path = "websocket/token.rs"]
mod token;

type Socket = WebSocket<TcpStream>;

/// D18: a stranger has 10 hit points and a healing time of 1000.
const ELLIPSIS: u64 = 10_000;

/// The commands after which a character that has not died fails the test.
const MOST_COMMANDS: usize = 200;

/// The token of a world where the character of the test dies, and no
/// entity is due at the arrival, after it, before the stranger: the arrival
/// is the last change its controller perceives. A predicate on the run
/// (ADR 0006, Consequences).
fn token() -> ResumeToken {
    // Each connection of the test names it: the search runs once.
    static TOKEN: OnceLock<ResumeToken> = OnceLock::new();
    *TOKEN.get_or_init(|| {
        token::token_where(|seed| {
            let mut world = World::skeleton(seed);
            let first = world.awaited();
            let hostile = EntityId::new(1);
            for _ in 0..MOST_COMMANDS {
                if let Some(stranger) = world.stranger_of(first) {
                    return world
                        .perceived_changes_of(first)
                        .chain(world.perceived_changes_of(stranger))
                        .last()
                        .is_some_and(|change| {
                            change.entity == stranger
                                && matches!(change.kind, ChangeKind::Arrival(_))
                        });
                }
                let action = toward_the_hostile(&world, first, hostile);
                assert_eq!(world.submit(action::to_sim(action)), Ok(()), "{action:?}");
            }
            false
        })
    })
}

fn start_server() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free local port");
    let address = listener.local_addr().expect("a bound address");
    thread::spawn(move || ash_server::serve(listener));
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

/// Every message of one greeting or one reply: up to the turn of the
/// client's character, included.
fn reply(socket: &mut Socket) -> Vec<ServerMessage> {
    let mut messages = Vec::new();
    loop {
        match receive(socket) {
            Some(message @ ServerMessage::Awaited { .. }) => {
                messages.push(message);
                return messages;
            }
            Some(message) => messages.push(message),
            None => panic!("the server sent {messages:?}, then nothing"),
        }
    }
}

/// The offered move that brings `first` closest to `hostile`; a wait once
/// it stands next to it, or when no move is offered.
fn toward_the_hostile(world: &World, first: EntityId, hostile: EntityId) -> Action {
    let from = world.position(first);
    let target = world.position(hostile);
    let distance = |position: TilePosition| {
        position
            .x
            .abs_diff(target.x)
            .max(position.y.abs_diff(target.y))
    };
    if distance(from) == 1 {
        return Action::Wait;
    }
    world
        .offers()
        .into_iter()
        .filter_map(|offer| match offer.action {
            SimAction::Move(direction) => Some(direction),
            SimAction::Wait | SimAction::Attack(_) => None,
        })
        .min_by_key(|&direction| distance(from.step(direction)))
        .map_or(Action::Wait, Action::Move)
}

fn perceived(change: PerceivedChange) -> ServerMessage {
    ServerMessage::Perceived(change::to_wire(change))
}

/// The client's side of the session and the replay that predicts it.
struct Session {
    socket: Socket,
    world: World,
    /// The first character the client's controller drove.
    first: EntityId,
    hostile: EntityId,
}

impl Session {
    /// Opens the session: the greeting is the snapshot of the character and
    /// its turn.
    fn open(address: SocketAddr) -> Self {
        let world = World::skeleton(ash_server::world_seed(token()));
        let first = world.awaited();
        let hostile = perception::snapshot(&world, first)
            .entities
            .iter()
            .find(|perceived| perceived.disposition == Some(SimDisposition::Hostile))
            .map(|perceived| perceived.entity)
            .expect("the skeleton world holds a hostile creature");
        let mut socket = connect(address, 0);
        let greeting = reply(&mut socket);
        let session = Self {
            socket,
            world,
            first,
            hostile,
        };
        assert_eq!(greeting, [session.snapshot(first), session.awaited(first)]);
        session
    }

    /// R17, D11: the changes of each character the client's controller
    /// drove, in turn, on the replay.
    fn controller(&self) -> Vec<PerceivedChange> {
        std::iter::successors(Some(self.first), |&character| {
            self.world.stranger_of(character)
        })
        .flat_map(|character| self.world.perceived_changes_of(character))
        .collect()
    }

    /// The changes of the controller after the first `seen`, as the server
    /// must send them.
    fn changes_since(&self, seen: usize) -> Vec<ServerMessage> {
        self.controller()[seen..]
            .iter()
            .map(|&change| perceived(change))
            .collect()
    }

    /// The first character takes `action`; returns the reply.
    fn command(&mut self, action: Action) -> Vec<ServerMessage> {
        let entity = self.first;
        send(&mut self.socket, ClientMessage::Command { entity, action });
        let reply = reply(&mut self.socket);
        assert_eq!(self.world.submit(action::to_sim(action)), Ok(()));
        reply
    }

    /// The snapshot of `character` as the server must send it.
    fn snapshot(&self, character: EntityId) -> ServerMessage {
        let snapshot = perception::snapshot(&self.world, character);
        ServerMessage::Snapshot(Snapshot {
            time: snapshot.time,
            width: snapshot.width,
            terrain: snapshot.terrain,
            entities: snapshot
                .entities
                .into_iter()
                .map(|perceived| PerceivedEntity {
                    entity: perceived.entity,
                    position: perceived.position,
                    disposition: perceived.disposition.map(disposition::to_wire),
                    health: health::to_wire(perceived.health),
                })
                .collect(),
            corpses: snapshot
                .corpses
                .into_iter()
                .map(|corpse| PerceivedCorpse {
                    position: corpse.position,
                    died: match corpse.died {
                        SimDied::Character => Died::Character,
                        SimDied::Creature => Died::Creature,
                    },
                    entity: corpse.entity,
                })
                .collect(),
        })
    }

    /// The turn of `character` as the server must send it.
    fn awaited(&self, character: EntityId) -> ServerMessage {
        assert_eq!(self.world.awaited(), character);
        let turn = perception::turn(&self.world, character).expect("the world awaits it");
        ServerMessage::Awaited {
            time: self.world.clock(),
            entity: character,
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

    /// The first character walks to the hostile creature and waits next to
    /// it until it dies. Returns the count of changes before the lethal
    /// command, and the reply to it.
    fn until_dead(&mut self) -> (usize, Vec<ServerMessage>) {
        for _ in 0..MOST_COMMANDS {
            let seen = self.controller().len();
            let action = toward_the_hostile(&self.world, self.first, self.hostile);
            let reply = self.command(action);
            if !self.world.is_embodied(self.first) {
                return (seen, reply);
            }
        }
        panic!("the character lives after {MOST_COMMANDS} commands");
    }
}

#[test]
fn the_lethal_reply_holds_the_hit_the_death_the_arrival_10_000_later_and_the_stranger() {
    let mut session = Session::open(start_server());
    let first = session.first;
    let (seen, lethal) = session.until_dead();
    let stranger = session.world.stranger_of(first).expect("a stranger");

    // D10, D17: the changes since the command end with the lethal hit, the
    // death and the arrival, stamped 10 000 later. The snapshot of the
    // stranger and its turn follow. Nothing between the death and the
    // arrival reaches the client.
    let died = session
        .world
        .perceived_changes()
        .iter()
        .find(|change| change.entity == first && change.kind == ChangeKind::Death)
        .map(|change| change.time.units())
        .expect("the character died");
    let arrival = session.world.position(stranger);
    let mut expected = session.changes_since(seen);
    expected.push(session.snapshot(stranger));
    expected.push(session.awaited(stranger));
    assert_eq!(lethal, expected);
    assert_eq!(
        lethal[lethal.len() - 5..lethal.len() - 2],
        [
            perceived(PerceivedChange {
                time: Time::new(died),
                entity: session.hostile,
                kind: ChangeKind::Act(Outcome::Hit(first)),
            }),
            perceived(PerceivedChange {
                time: Time::new(died),
                entity: first,
                kind: ChangeKind::Death,
            }),
            perceived(PerceivedChange {
                time: Time::new(died + ELLIPSIS),
                entity: stranger,
                kind: ChangeKind::Arrival(arrival),
            }),
        ]
    );
    // D19: the world ran meanwhile. Each creature acted when due through
    // the whole ellipsis: from 50 after the death at the latest, to 25
    // before the arrival, its last turn before it, never more than 50
    // apart, the cost of a move at speed 2.
    let neutral = perception::snapshot(&session.world, stranger)
        .entities
        .iter()
        .find(|perceived| perceived.disposition == Some(SimDisposition::Neutral))
        .map(|perceived| perceived.entity)
        .expect("the skeleton world holds a neutral creature");
    let span = |entity| {
        let times: Vec<u64> = session
            .world
            .perceived_changes()
            .iter()
            .filter(|change| change.entity == entity)
            .map(|change| change.time.units())
            .filter(|time| (died + 1..died + ELLIPSIS).contains(time))
            .collect();
        let longest = times
            .windows(2)
            .map(|pair| match pair[1].checked_sub(pair[0]) {
                Some(gap) => gap,
                None => panic!("the time went back: {pair:?}"),
            })
            .max();
        (times.first().copied(), times.last().copied(), longest)
    };
    for entity in [session.hostile, neutral] {
        let (first_act, last_act, longest) = span(entity);
        assert!(
            first_act.is_some_and(|time| time <= died + 50)
                && last_act == Some(died + ELLIPSIS - 25)
                && longest.is_some_and(|gap| gap <= 50),
            "{entity:?}: {:?}",
            span(entity)
        );
    }
}

#[test]
fn a_later_connection_at_each_count_receives_the_rest_through_the_arrival() {
    let address = start_server();
    let mut session = Session::open(address);
    let first = session.first;
    let (_, lethal) = session.until_dead();
    let stranger = session.world.stranger_of(first).expect("a stranger");
    let now = &lethal[lethal.len() - 2..];

    // R17, D11: at each count, the rest of the changes, the last of them
    // the arrival, then the snapshot of the stranger and its turn.
    let all = session.controller();
    assert!(
        matches!(all.last(), Some(change) if change.entity == stranger
            && matches!(change.kind, ChangeKind::Arrival(_))),
        "{all:?}"
    );
    for received in 0..=all.len() {
        session.socket = connect(address, received);
        let mut expected = session.changes_since(received);
        expected.extend_from_slice(now);
        assert_eq!(reply(&mut session.socket), expected, "{received} held");
    }
}
