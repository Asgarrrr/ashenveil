//! Acceptance of spec 0005, slice S6, over WebSocket: the reply holds the
//! change of the creature to warning, then its warn, which names the
//! character (C5, C6, C29).
//!
//! The client plays the commands of the web fixture `attack.json` on the
//! near entry of the server, then steps back: two steps bring the character
//! on (3, 3), next to the neutral creature on (2, 2), and it strikes it.
//! The creature strikes back. Then the character steps south-east to
//! (4, 4), 2 moves from the creature: in its band (C24, C25). A replay of
//! those commands plans the test.

use ash_core::entity::EntityId;
use ash_core::tile::TilePosition;
use ash_protocol::message::{
    Action, ChangeKind, ClientMessage, Direction, Disposition, Outcome, PerceivedChange,
    ServerMessage,
};
use ash_sim::perception::{ChangeKind as SimKind, Outcome as SimOutcome};

use connection::{connect, send};
use message::receive;
use near::start_near_server;
use turn::receive_turn;

#[path = "websocket/action.rs"]
mod action;
#[path = "websocket/change.rs"]
mod change;
#[path = "websocket/connection.rs"]
mod connection;
#[path = "websocket/message.rs"]
mod message;
#[path = "websocket/near.rs"]
mod near;
#[path = "websocket/token.rs"]
mod token;
#[path = "websocket/turn.rs"]
mod turn;

/// Two steps toward the neutral creature, an attack on it, then a step
/// away from it.
const COMMANDS: [Action; 4] = [
    Action::Move(Direction::SouthEast),
    Action::Move(Direction::SouthEast),
    Action::Attack {
        direction: Direction::NorthWest,
        aim: None,
    },
    Action::Move(Direction::SouthEast),
];

/// F2: the neutral creature is the third entity created.
const NEUTRAL: EntityId = EntityId::new(2);

/// Whether the play of `COMMANDS` on the near world of `seed` sets the
/// test up, whatever the creature does in its band: the simulation accepts
/// each command, the attack hits the creature on (2, 2), the character
/// still stands to step, and its step reaches (4, 4). The creature then
/// stands 2 moves from the character, and acts before its next turn.
fn plays(seed: u64) -> bool {
    let mut world = near::world(seed);
    let character = world.awaited();
    let (attack, step) = (2, 3);
    for (rank, action) in COMMANDS.into_iter().enumerate() {
        let seen = world.perceived_changes_of(character).count();
        if world.awaited() != character || world.submit(action::to_sim(action)).is_err() {
            return false;
        }
        let reply: Vec<_> = world.perceived_changes_of(character).skip(seen).collect();
        let Some(first) = reply.first() else {
            return false;
        };
        // B36: a hit names the part its draw landed on, whichever it is.
        let matched = match rank {
            r if r == attack => {
                matches!(first.kind, SimKind::Act(SimOutcome::Hit { target, .. }) if target == NEUTRAL)
            }
            r if r == step => first.kind == SimKind::Act(SimOutcome::Stepped(sim_direction())),
            _ => true,
        };
        if !matched || first.entity != character {
            return false;
        }
        if rank == attack && world.position(NEUTRAL) != (TilePosition { x: 2, y: 2, z: 0 }) {
            return false;
        }
        if rank == step
            && !reply
                .iter()
                .any(|change| change.entity == NEUTRAL && matches!(change.kind, SimKind::Act(_)))
        {
            return false;
        }
    }
    true
}

/// The direction of the last command, as the simulation names it.
fn sim_direction() -> ash_core::tile::Direction {
    match action::to_sim(COMMANDS[3]) {
        ash_sim::action::Action::Move(direction) => direction,
        other => panic!("the last command is no move: {other:?}"),
    }
}

#[test]
fn the_reply_holds_the_change_to_warning_then_the_warn_that_names_the_character() {
    let token = token::token_where(plays);
    let address = start_near_server(token);
    let seed = ash_server::world_seed(token);
    let mut replay = near::world(seed);
    let character = replay.awaited();
    let mut socket = connect(address, token, 0);

    let Some(ServerMessage::Snapshot(first)) = receive(&mut socket) else {
        panic!("expected the first snapshot");
    };
    assert_eq!(first.entities[2].entity, NEUTRAL);

    let mut reply = Vec::new();
    let mut turn = receive(&mut socket);
    for action in COMMANDS {
        let Some(ServerMessage::Awaited { entity, offers, .. }) = turn else {
            panic!("expected the character's turn before {action:?}, got {turn:?}");
        };
        assert_eq!(entity, character);
        // The server and the replay agree on the offers, which hold no
        // warn: none is offered to a character (C37).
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
        // R17: the server sends what the character perceived, in order.
        (reply, turn) = receive_turn(&mut socket);
        let expected: Vec<PerceivedChange> = replay
            .perceived_changes_of(character)
            .skip(seen)
            .map(change::to_wire)
            .collect();
        assert_eq!(reply, expected, "after {action:?}");
    }

    // C6, C25, C29: at its first turn after the step, the creature turns
    // warning, right before its first warn, at the time of that turn. It
    // then warns the character at each of its turns, 25 apart (C30).
    // B20, B34: the signs of its own body are no act of it. A wound of the
    // creature closes while it warns, and the end of a bleeding is the claim
    // of `bleeding_over_websocket`.
    let of_the_creature: Vec<PerceivedChange> = reply
        .iter()
        .filter(|change| change.entity == NEUTRAL)
        .filter(|change| {
            !matches!(
                change.kind,
                ChangeKind::Bleeds(_) | ChangeKind::PartState { .. }
            )
        })
        .copied()
        .collect();
    let Some(&PerceivedChange { time, .. }) = of_the_creature.first() else {
        panic!("the creature does not act after the step: {reply:?}");
    };
    let warns = (0..of_the_creature.len().saturating_sub(1)).map(|rank| PerceivedChange {
        time: ash_core::time::Time::new(time.units() + 25 * u64::try_from(rank).expect("small")),
        entity: NEUTRAL,
        kind: ChangeKind::Act(Outcome::Warned(character)),
    });
    let turned = PerceivedChange {
        time,
        entity: NEUTRAL,
        kind: ChangeKind::Disposition(Disposition::Warning),
    };
    let expected: Vec<PerceivedChange> = [turned].into_iter().chain(warns).collect();
    assert!(expected.len() >= 2, "{reply:?}");
    assert_eq!(of_the_creature, expected, "{reply:?}");
}
