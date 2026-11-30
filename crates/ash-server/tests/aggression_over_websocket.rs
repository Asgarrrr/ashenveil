//! Acceptance of spec 0003, slice S6, over WebSocket: the hostile creature
//! of the skeleton world strikes the client's character, and kills it (A13,
//! D9).
//!
//! The client walks its character to the hostile creature and keeps it
//! there, waiting. A play on the simulation plans the commands; the client
//! sends them and checks each reply against a replay of the world, which
//! gives every message the server must send.

use std::net::{SocketAddr, TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

use ash_core::entity::EntityId;
use ash_core::tile::{Direction, TilePosition};
use ash_core::time::Time;
use ash_protocol::message::{
    Action, ChangeKind as WireKind, ClientMessage, Died, Offer, Outcome as WireOutcome,
    PerceivedCorpse, PerceivedEntity, ResumeToken, ServerMessage, Snapshot,
};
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

/// The commands after which a character that has not died fails the test.
const MOST_COMMANDS: usize = 200;

/// The token of a world where the character of the test dies, and the
/// neutral creature, due at the time of the stranger's arrival, acts before
/// the stranger (D9): the last change its controller perceives before the
/// stranger's turn. A predicate on the run (ADR 0006, Consequences).
fn token() -> ResumeToken {
    token::token_where(|seed| play(seed).is_some())
}

/// The commands of the test.
struct Play {
    /// `toward_the_hostile` for the first character, up to the command
    /// that kills it.
    commands: Vec<Action>,
    /// The rank in `commands` of the first command whose reply holds a hit
    /// of the hostile creature on the character.
    first_hit: usize,
    /// The step the stranger takes then, onto a tile no creature holds.
    step: Direction,
}

/// The play of the test on the skeleton world of `seed`. `None` on a world
/// where the character does not die, or where the stranger's turn is not
/// the one the token asks for.
fn play(seed: u64) -> Option<Play> {
    let mut world = World::skeleton(seed);
    let first = world.awaited();
    let (hostile, neutral) = (EntityId::new(1), EntityId::new(2));
    let mut commands = Vec::new();
    let mut first_hit = None;
    for _ in 0..MOST_COMMANDS {
        if let Some(stranger) = world.stranger_of(first) {
            let controller: Vec<PerceivedChange> = world
                .perceived_changes_of(first)
                .chain(world.perceived_changes_of(stranger))
                .collect();
            let ordered = matches!(
                controller[..],
                [.., arrival, act] if arrival.entity == stranger
                    && matches!(arrival.kind, ChangeKind::Arrival(_))
                    && act.entity == neutral
                    && act.time == arrival.time
                    && matches!(act.kind, ChangeKind::Act(_))
            );
            let from = world.position(stranger);
            let held = [world.position(hostile), world.position(neutral)];
            let step = world
                .offers()
                .into_iter()
                .find_map(|offer| match offer.action {
                    ash_sim::action::Action::Move(direction)
                        if !held.contains(&from.step(direction)) =>
                    {
                        Some(direction)
                    }
                    _ => None,
                })?;
            return ordered.then_some(Play {
                commands,
                first_hit: first_hit?,
                step,
            });
        }
        let seen = world.perceived_changes_of(first).count();
        let action = toward_the_hostile(&world, first, hostile);
        assert_eq!(world.submit(action::to_sim(action)), Ok(()), "{action:?}");
        let hit = world.perceived_changes_of(first).skip(seen).any(|change| {
            (change.entity, change.kind) == (hostile, ChangeKind::Act(Outcome::Hit(first)))
        });
        if hit && first_hit.is_none() {
            first_hit = Some(commands.len());
        }
        commands.push(action);
    }
    None
}

fn start_server() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free local port");
    let address = listener.local_addr().expect("a bound address");
    thread::spawn(move || ash_server::serve(listener));
    address
}

fn connect(address: SocketAddr, token: ResumeToken) -> Socket {
    let stream = TcpStream::connect(address).expect("the server accepts");
    // A missing reply fails the test instead of hanging it.
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("a read timeout");
    let (mut socket, _) =
        tungstenite::client(format!("ws://{address}/"), stream).expect("a WebSocket handshake");
    send(&mut socket, ClientMessage::Hello { token, received: 0 });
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

/// The client's side of the session and the replay that predicts it.
struct Session {
    socket: Socket,
    world: World,
    /// The first character the client's controller drove.
    first: EntityId,
    /// The creatures of the skeleton world, hostile then neutral.
    hostile: EntityId,
    neutral: EntityId,
}

impl Session {
    /// Opens the session: the greeting is the snapshot of the character and
    /// its turn. Returns it with the play of the test on its world.
    fn open(address: SocketAddr) -> (Self, Play) {
        let token = token();
        let seed = ash_server::world_seed(token);
        let play = play(seed).expect("the world of the token plays the test");
        let world = World::skeleton(seed);
        let first = world.awaited();
        let creature = |disposition| {
            perception::snapshot(&world, first)
                .entities
                .iter()
                .find(|perceived| perceived.disposition == Some(disposition))
                .map(|perceived| perceived.entity)
                .expect("the skeleton world holds a creature of each disposition")
        };
        let (hostile, neutral) = (
            creature(SimDisposition::Hostile),
            creature(SimDisposition::Neutral),
        );
        let mut socket = connect(address, token);
        let greeting = reply(&mut socket);
        let session = Self {
            socket,
            world,
            first,
            hostile,
            neutral,
        };
        assert_eq!(greeting, [session.snapshot(first), session.awaited()]);
        (session, play)
    }

    /// The character the client's controller drives now (D6).
    fn driven(&self) -> EntityId {
        let mut character = self.first;
        while let Some(stranger) = self.world.stranger_of(character) {
            character = stranger;
        }
        character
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

    /// The driven character takes `action`. Returns the reply, after
    /// checking it against the replay: the changes since the command, the
    /// snapshot of a stranger that arrived meanwhile, then its turn.
    fn command(&mut self, action: Action) -> Vec<ServerMessage> {
        let entity = self.driven();
        let seen = self.controller().len();
        send(&mut self.socket, ClientMessage::Command { entity, action });
        let reply = reply(&mut self.socket);
        assert_eq!(self.world.submit(action::to_sim(action)), Ok(()));

        let mut expected: Vec<ServerMessage> = self.controller()[seen..]
            .iter()
            .map(|&change| ServerMessage::Perceived(change::to_wire(change)))
            .collect();
        let driven = self.driven();
        if driven != entity {
            expected.push(self.snapshot(driven));
        }
        expected.push(self.awaited());
        assert_eq!(reply, expected, "after {action:?}");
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

    /// The turn of the driven character as the server must send it.
    fn awaited(&self) -> ServerMessage {
        let character = self.driven();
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
}

/// The offered move that brings `driven` closest to `hostile`; a wait once
/// it stands next to it, or when no move is offered.
fn toward_the_hostile(world: &World, driven: EntityId, hostile: EntityId) -> Action {
    let from = world.position(driven);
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
            ash_sim::action::Action::Move(direction) => Some(direction),
            ash_sim::action::Action::Wait | ash_sim::action::Action::Attack(_) => None,
        })
        .min_by_key(|&direction| distance(from.step(direction)))
        .map_or(Action::Wait, Action::Move)
}

fn perceived(change: PerceivedChange) -> ServerMessage {
    ServerMessage::Perceived(change::to_wire(change))
}

#[test]
fn a_reply_holds_a_hit_by_the_creature_then_the_hit_points_of_the_character() {
    let (mut session, play) = Session::open(start_server());
    let (character, hostile) = (session.first, session.hostile);
    let is_hit = |message: &ServerMessage| {
        matches!(message, ServerMessage::Perceived(change)
            if change.entity == hostile
                && change.kind == WireKind::Act(WireOutcome::Hit(character)))
    };

    let mut reply = Vec::new();
    for &action in &play.commands[..=play.first_hit] {
        reply = session.command(action);
    }

    // A9, A11: right after the first hit, its 7 hit points of 10, at the
    // time of the hit.
    let hit = reply.iter().position(is_hit);
    assert!(hit.is_some(), "the creature did not hit the character");
    let hit = hit.expect("asserted above");
    let ServerMessage::Perceived(hit_change) = reply[hit] else {
        unreachable!("the position matched a perceived change");
    };
    assert_eq!(
        reply[hit + 1],
        perceived(PerceivedChange {
            time: hit_change.time,
            entity: character,
            kind: ChangeKind::HitPoints {
                current: 7,
                max: 10
            },
        }),
        "{reply:?}"
    );
}

#[test]
fn the_lethal_reply_holds_the_act_of_the_neutral_creature_before_the_turn_of_the_stranger() {
    let (mut session, play) = Session::open(start_server());
    let character = session.first;

    let mut reply = Vec::new();
    for action in play.commands {
        reply = session.command(action);
    }
    let stranger = session.driven();

    // D9, D10: the lethal hit and the death at one time, the arrival 10 000
    // later (D18), then the act of the neutral creature, due at the time of
    // the arrival. The snapshot of the stranger and its turn come last.
    let died = session
        .world
        .perceived_changes()
        .iter()
        .find(|change| (change.entity, change.kind) == (character, ChangeKind::Death))
        .map(|change| change.time)
        .expect("the character died");
    let time = Time::new(died.units() + 10_000);
    assert_eq!(session.world.clock(), time);
    let arrival = session.world.position(stranger);
    let [.., hit, death, arrived, neutral_act, snapshot, turn] = &reply[..] else {
        panic!("{reply:?}");
    };
    assert_eq!(
        [hit, death, arrived],
        [
            &perceived(PerceivedChange {
                time: died,
                entity: session.hostile,
                kind: ChangeKind::Act(Outcome::Hit(character)),
            }),
            &perceived(PerceivedChange {
                time: died,
                entity: character,
                kind: ChangeKind::Death,
            }),
            &perceived(PerceivedChange {
                time,
                entity: stranger,
                kind: ChangeKind::Arrival(arrival),
            }),
        ]
    );
    assert!(
        matches!(neutral_act, ServerMessage::Perceived(change)
            if change.time == time
                && change.entity == session.neutral
                && matches!(change.kind, WireKind::Act(_))),
        "{neutral_act:?}"
    );
    assert_eq!(snapshot, &session.snapshot(stranger));
    assert!(
        matches!(turn, ServerMessage::Awaited { entity, .. } if *entity == stranger),
        "{turn:?}"
    );

    // The next command moves the stranger.
    let reply = session.command(Action::Move(play.step));
    assert_eq!(
        reply.first(),
        Some(&perceived(PerceivedChange {
            time,
            entity: stranger,
            kind: ChangeKind::Act(Outcome::Stepped(play.step)),
        })),
        "{reply:?}"
    );
    assert_eq!(session.world.position(stranger), arrival.step(play.step));
}
