//! Acceptance of spec 0002, slice S1, over WebSocket: the character strikes
//! the creature on purpose, and the client perceives each strike as a hit or
//! a miss, never with its odds (A11, A12).
//!
//! The client attacks whenever an attack is offered and chases the creature
//! otherwise. A play on the simulation plans the commands; the client sends
//! them and checks each reply against a replay of the accepted commands.

use std::net::{SocketAddr, TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

use ash_core::entity::EntityId;
use ash_core::tile::{Direction, TilePosition};
use ash_protocol::message::{
    Action, ChangeKind, ClientMessage, Offer, Outcome, PerceivedChange, ResumeToken, ServerMessage,
};
use ash_sim::action::Action as SimAction;
use ash_sim::perception::{ChangeKind as SimKind, Outcome as SimOutcome};
use ash_sim::world::World;
use tungstenite::{Message, WebSocket};

#[path = "websocket/action.rs"]
mod action;
#[path = "websocket/change.rs"]
mod change;
#[path = "websocket/token.rs"]
mod token;

type Socket = WebSocket<TcpStream>;

/// The fight gives up after this many commands.
const MOST_COMMANDS: usize = 200;
/// The hostile creature of the skeleton world, created after the character
/// (F2).
const CREATURE: EntityId = EntityId::new(1);

/// The play of the test on the skeleton world of `seed`: the character
/// attacks the creature whenever an attack toward it is offered, and chases
/// it otherwise. Returns the commands up to the one that shows the client
/// both a hit and a miss, before the creature dies at its second hit (A8)
/// and before the character dies; `None` on a world where the play fails.
fn play(seed: u64) -> Option<Vec<Action>> {
    let mut world = World::skeleton(seed);
    let character = world.awaited();
    let mut commands = Vec::new();
    let mut strikes = Vec::new();
    for _ in 0..MOST_COMMANDS {
        if strikes.contains(&SimOutcome::Hit(CREATURE))
            && strikes.contains(&SimOutcome::Missed(CREATURE))
        {
            return Some(commands);
        }
        let target = standing(&world, CREATURE)?;
        if !world.is_embodied(character) {
            return None;
        }
        let action = strike_or_chase(&world, world.position(character), target);
        let seen = world.perceived_changes_of(character).count();
        assert_eq!(world.submit(action), Ok(()), "{action:?}");
        commands.push(action::to_wire(action));
        strikes.extend(
            world
                .perceived_changes_of(character)
                .skip(seen)
                .filter(|change| change.entity == character)
                .filter_map(|change| match change.kind {
                    SimKind::Act(outcome) => Some(outcome),
                    _ => None,
                }),
        );
    }
    None
}

/// The token of a world where `play` holds: a predicate on the run (ADR
/// 0006, Consequences).
fn token() -> ResumeToken {
    token::token_where(|seed| play(seed).is_some())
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

/// The changes `character` perceived on `world` after the first `seen`, as
/// the server must send them to its controller (D11).
fn changes_since(world: &World, character: EntityId, seen: usize) -> Vec<PerceivedChange> {
    world
        .perceived_changes_of(character)
        .skip(seen)
        .map(change::to_wire)
        .collect()
}

/// Where the characters of `world` perceive `entity`; `None` once it died
/// and left the world (A8).
fn standing(world: &World, entity: EntityId) -> Option<TilePosition> {
    ash_sim::perception::snapshot(world, world.awaited())
        .entities
        .iter()
        .find(|perceived| perceived.entity == entity)
        .map(|perceived| perceived.position)
}

/// The attack `world` offers toward `target`, if any; otherwise the offered
/// move that brings `from` closest to `target`.
fn strike_or_chase(world: &World, from: TilePosition, target: TilePosition) -> SimAction {
    let distance = |position: TilePosition| {
        position
            .x
            .abs_diff(target.x)
            .max(position.y.abs_diff(target.y))
    };
    let actions: Vec<SimAction> = world
        .offers()
        .into_iter()
        .map(|offer| offer.action)
        .collect();
    actions
        .iter()
        .copied()
        .find(
            |action| matches!(action, SimAction::Attack(direction) if from.step(*direction) == target),
        )
        .or_else(|| {
            actions.iter().copied().min_by_key(|action| match action {
                SimAction::Move(direction) => distance(from.step(*direction)),
                SimAction::Wait | SimAction::Attack(_) => distance(from),
            })
        })
        .unwrap_or(SimAction::Wait)
}

/// A12, R18: everything a change says besides its time: the entity it
/// names and, for an act, the outcome. The patterns name every field, so a
/// new one, such as odds, fails to compile here.
fn change_parts(change: &PerceivedChange) -> (EntityId, Option<Outcome>) {
    let PerceivedChange {
        time: _,
        entity,
        kind,
    } = *change;
    let outcome = match kind {
        ChangeKind::Act(outcome) => Some(outcome),
        ChangeKind::Death => None,
        // A condition is a kind, never a number (A10).
        ChangeKind::Condition(_) => None,
        // A disposition is a kind, never a number (A4).
        ChangeKind::Disposition(_) => None,
        ChangeKind::Arrival(_) => None,
        // A9: hit points reach their own character alone.
        ChangeKind::HitPoints { .. } => None,
    };
    (entity, outcome)
}

/// A12: everything an offer says. The pattern names every field, so odds
/// beside the cost fail to compile here.
fn offer_parts(offer: &Offer) -> (Action, u64) {
    let Offer { action, cost } = *offer;
    (action, cost.units())
}

#[test]
fn the_client_perceives_its_strikes_as_hits_and_misses() {
    let address = start_server();
    let token = token();
    let seed = ash_server::world_seed(token);
    let commands = play(seed).expect("the world of the token plays the test");
    let mut replay = World::skeleton(seed);
    let character = replay.awaited();
    let creature = CREATURE;
    let mut socket = connect(address, token);
    assert!(matches!(
        receive(&mut socket),
        Some(ServerMessage::Snapshot(_))
    ));
    let mut next = receive(&mut socket);

    // R10, A3: an attack toward the wall north of the start is refused.
    send(
        &mut socket,
        ClientMessage::Command {
            entity: character,
            action: Action::Attack(Direction::North),
        },
    );
    assert_eq!(receive(&mut socket), Some(ServerMessage::Refused));

    let mut received: Vec<PerceivedChange> = Vec::new();
    for action in commands {
        // R9, R14: the turn is the character's, offering what the
        // simulation offers, an attack for 100 next to the creature (A5).
        let offers = match next {
            Some(ServerMessage::Awaited {
                time,
                entity,
                offers,
                ..
            }) => {
                assert_eq!((time, entity), (replay.clock(), character));
                offers
            }
            other => panic!("expected the character's turn, got {other:?}"),
        };
        let parts: Vec<(Action, u64)> = offers.iter().map(offer_parts).collect();
        let expected: Vec<(Action, u64)> = replay
            .offers()
            .into_iter()
            .map(|offer| (action::to_wire(offer.action), offer.cost.units()))
            .collect();
        assert_eq!(parts, expected);

        send(
            &mut socket,
            ClientMessage::Command {
                entity: character,
                action,
            },
        );
        let seen = replay.perceived_changes_of(character).count();
        assert_eq!(replay.submit(action::to_sim(action)), Ok(()));
        // R17: the changes since the command carry their outcomes.
        let (changes, then) = receive_turn(&mut socket);
        assert_eq!(changes, changes_since(&replay, character, seen));
        received.extend(changes);
        next = then;
    }

    // A11, A12: every strike the client perceived names the creature. The
    // first assertion is a precondition, not a claim: the token search
    // already requires a hit and a miss, and each reply equals the replay.
    let strikes: Vec<Outcome> = received
        .iter()
        .map(change_parts)
        .filter(|&(entity, _)| entity == character)
        .filter_map(|(_, outcome)| outcome)
        .filter(|outcome| matches!(outcome, Outcome::Hit(_) | Outcome::Missed(_)))
        .collect();
    assert!(
        strikes.contains(&Outcome::Hit(creature)) && strikes.contains(&Outcome::Missed(creature)),
        "{received:?}"
    );
    assert!(
        strikes
            .iter()
            .all(|&strike| strike == Outcome::Hit(creature) || strike == Outcome::Missed(creature)),
        "{strikes:?}"
    );
}
