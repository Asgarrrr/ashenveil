//! Acceptance of spec 0002, slice S1, over WebSocket: the character strikes
//! the creature on purpose, and the client perceives each strike as a hit or
//! a miss, never with its odds (A11, A12).
//!
//! The client attacks whenever an attack is offered and chases the creature
//! otherwise. A play on the simulation plans the commands; the client sends
//! them and checks each reply against a replay of the accepted commands.

use std::net::SocketAddr;

use ash_core::entity::EntityId;
use ash_core::tile::Direction;
use ash_protocol::message::{
    Action, ClientMessage, Offer, Outcome, PerceivedChange, ResumeToken, ServerMessage,
};
use ash_sim::perception::{ChangeKind as SimKind, Outcome as SimOutcome};
use ash_sim::world::World;

use change_parts::change_parts;
use connection::{Socket, send};
use message::receive;
use perceived_changes::changes_since;
use server::start_server;
use standing::standing;
use strike_or_chase::strike_or_chase;
use turn::receive_turn;

#[path = "websocket/action.rs"]
mod action;
#[path = "websocket/change.rs"]
mod change;
#[path = "websocket/change_parts.rs"]
mod change_parts;
#[path = "websocket/chase.rs"]
mod chase;
#[path = "websocket/connection.rs"]
mod connection;
#[path = "websocket/message.rs"]
mod message;
#[path = "websocket/perceived_changes.rs"]
mod perceived_changes;
#[path = "websocket/server.rs"]
mod server;
#[path = "websocket/standing.rs"]
mod standing;
#[path = "websocket/strike_or_chase.rs"]
mod strike_or_chase;
#[path = "websocket/token.rs"]
mod token;
#[path = "websocket/turn.rs"]
mod turn;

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
        let hit = strikes
            .iter()
            .any(|&strike| matches!(strike, SimOutcome::Hit { target, .. } if target == CREATURE));
        if hit && strikes.contains(&SimOutcome::Missed(CREATURE)) {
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

fn connect(address: SocketAddr, token: ResumeToken) -> Socket {
    connection::connect(address, token, 0)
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
            action: Action::Attack {
                direction: Direction::North,
                aim: None,
            },
        },
    );
    assert_eq!(receive(&mut socket), Some(ServerMessage::Refused));

    let mut received: Vec<PerceivedChange> = Vec::new();
    // The outcomes of the character's own acts in the replies to its attacks.
    let mut struck_by_attacks: Vec<Outcome> = Vec::new();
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
        if matches!(action, Action::Attack { .. }) {
            struck_by_attacks.extend(
                changes
                    .iter()
                    .map(change_parts)
                    .filter(|&(entity, _)| entity == character)
                    .filter_map(|(_, outcome)| outcome),
            );
        }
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
        .filter(|outcome| matches!(outcome, Outcome::Hit { .. } | Outcome::Missed(_)))
        .collect();
    // B36: a hit names the part its draw landed on, whichever it is.
    let hits = |outcomes: &[Outcome]| {
        outcomes
            .iter()
            .any(|&outcome| matches!(outcome, Outcome::Hit { target, .. } if target == creature))
    };
    assert!(
        hits(&strikes) && strikes.contains(&Outcome::Missed(creature)),
        "{received:?}"
    );
    assert!(
        strikes.iter().all(|&strike| {
            matches!(strike, Outcome::Hit { target, .. } if target == creature)
                || strike == Outcome::Missed(creature)
        }),
        "{strikes:?}"
    );
    // A3: the character strikes on purpose. Its attacks alone show the
    // client a hit and a miss, not its moves into the creature (A1).
    assert!(
        hits(&struck_by_attacks) && struck_by_attacks.contains(&Outcome::Missed(creature)),
        "{struck_by_attacks:?}"
    );
}
