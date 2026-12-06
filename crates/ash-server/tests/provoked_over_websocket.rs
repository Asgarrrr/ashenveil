//! Acceptance of spec 0003, slice S2, over WebSocket, as spec 0005, S4
//! amends it: the change of disposition of an attacked neutral creature
//! reaches the client at the creature's next turn, right before its strike,
//! and a later snapshot shows the creature as hostile (C5 to C7).
//!
//! The client plays the commands of the web fixture `attack.json` on the
//! near entry of the server: on the world of this token, two steps bring
//! the character next to the neutral creature, then it attacks it. A replay
//! of those commands plans the test.

use ash_core::entity::EntityId;
use ash_protocol::message::{
    Action, ChangeKind, ClientMessage, Condition, Direction, Disposition, Outcome, PartState,
    PerceivedChange, ResumeToken, ServerMessage, Snapshot,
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

/// Two steps toward the neutral creature, then an attack on it.
const COMMANDS: [Action; 3] = [
    Action::Move(Direction::SouthEast),
    Action::Move(Direction::SouthEast),
    Action::Attack {
        direction: Direction::NorthWest,
        aim: None,
    },
];

/// The play of the test on the near world of `seed`: `COMMANDS`.
/// Returns the neutral creature when the simulation accepts each of them,
/// the attack hits it, and another entity acts after the attack and before
/// the first act of the creature: a change of disposition at the attack
/// and one at the creature's turn then come apart. `None` otherwise.
fn play(seed: u64) -> Option<EntityId> {
    let mut world = near::world(seed);
    let character = world.awaited();
    // F2: the neutral creature is the third entity created.
    let neutral = EntityId::new(2);
    let mut seen = 0;
    for action in COMMANDS {
        seen = world.perceived_changes_of(character).count();
        world.submit(action::to_sim(action)).ok()?;
    }
    let reply: Vec<_> = world.perceived_changes_of(character).skip(seen).collect();
    // B36: a hit names the part its draw landed on, whichever it is.
    let hit = matches!(
        reply.first()?.kind,
        SimKind::Act(SimOutcome::Hit { target, .. }) if target == neutral
    );
    let first_act = reply
        .iter()
        .position(|change| change.entity == neutral && matches!(change.kind, SimKind::Act(_)))?;
    let another_acts = reply[1..first_act]
        .iter()
        .any(|change| change.entity != neutral && matches!(change.kind, SimKind::Act(_)));
    (hit && another_acts).then_some(neutral)
}

/// The token of a world where `play` holds: a predicate on the run (ADR
/// 0006, Consequences).
fn token() -> ResumeToken {
    token::token_where(|seed| play(seed).is_some())
}

/// The rank in `changes` of the first act of `creature`.
fn acts_first(changes: &[PerceivedChange], creature: EntityId) -> usize {
    changes
        .iter()
        .position(|change| change.entity == creature && matches!(change.kind, ChangeKind::Act(_)))
        .unwrap_or_else(|| panic!("{creature:?} does not act: {changes:?}"))
}

/// The disposition the snapshot `message` shows for `creature`.
fn disposition(message: Option<ServerMessage>, creature: EntityId) -> Option<Disposition> {
    let Some(ServerMessage::Snapshot(Snapshot { entities, .. })) = message else {
        panic!("expected a snapshot, got {message:?}");
    };
    entities
        .iter()
        .find(|perceived| perceived.entity == creature)
        .and_then(|perceived| perceived.disposition)
}

#[test]
fn the_change_of_disposition_reaches_the_client_and_a_later_snapshot_shows_it() {
    let token = token();
    let address = start_near_server(token);
    let seed = ash_server::world_seed(token);
    let struck = play(seed).expect("the world of the token plays the test");
    let mut replay = near::world(seed);
    let character = replay.awaited();
    let mut socket = connect(address, token, 0);

    let Some(ServerMessage::Snapshot(first)) = receive(&mut socket) else {
        panic!("expected the first snapshot");
    };
    let neutral = struck;
    assert_eq!(first.entities[2].entity, neutral);

    let mut received = Vec::new();
    let mut reply = Vec::new();
    let mut turn = receive(&mut socket);
    for action in COMMANDS {
        let Some(ServerMessage::Awaited { entity, offers, .. }) = turn else {
            panic!("expected the character's turn before {action:?}, got {turn:?}");
        };
        assert_eq!(entity, character);
        // The server and the replay agree: the same turn, the same offers.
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
        (reply, turn) = receive_turn(&mut socket);
        let expected: Vec<PerceivedChange> = replay
            .perceived_changes_of(character)
            .skip(seen)
            .map(change::to_wire)
            .collect();
        assert_eq!(reply, expected, "after {action:?}");
        received.extend(reply.iter().copied());
    }

    // C7, A11: the reply to the attack opens with its hit and the change of
    // condition it causes, and no change of disposition. C6, A13: at its
    // next turn the creature turns hostile, then strikes the character, at
    // the time of that turn.
    let at = acts_first(&reply, neutral);
    let (attacked, strike) = (reply[0].time, reply[at]);
    let ChangeKind::Act(Outcome::Hit { target, .. } | Outcome::Missed(target)) = strike.kind else {
        panic!("the first act of the creature is no strike: {reply:?}");
    };
    assert_eq!(target, character, "{reply:?}");
    let turned = PerceivedChange {
        time: strike.time,
        entity: neutral,
        kind: ChangeKind::Disposition(Disposition::Hostile),
    };
    // B36: the hit names the part its draw landed on, whichever it is.
    let ChangeKind::Act(Outcome::Hit {
        target: struck,
        part: landed,
    }) = reply[0].kind
    else {
        panic!("the reply opens with no hit: {reply:?}");
    };
    assert_eq!(
        (reply[0].time, reply[0].entity, struck),
        (attacked, character, neutral)
    );
    let of_the_creature: Vec<PerceivedChange> = reply
        .iter()
        .filter(|change| change.entity == neutral)
        .take(5)
        .copied()
        .collect();
    // B34, R18: of another body the client perceives signs, never numbers.
    // The hit shows the state of the part it landed on, at its time; which
    // state depends on the points that part holds in the quadruped plan
    // (B9), so the test pins it as hurt or out of use.
    let [sign, after @ ..] = &of_the_creature[..] else {
        panic!("the creature shows no sign of the hit: {reply:?}");
    };
    let ChangeKind::PartState { part, state } = sign.kind else {
        panic!("the creature shows no sign of the hit: {reply:?}");
    };
    assert_eq!((sign.time, sign.entity, part), (attacked, neutral, landed));
    assert_ne!(state, PartState::Unhurt, "{reply:?}");
    assert_eq!(
        *after,
        [
            // B20, B22: the wound makes the body bleed, and that sign comes
            // before its condition.
            PerceivedChange {
                time: attacked,
                entity: neutral,
                kind: ChangeKind::Bleeds(true),
            },
            PerceivedChange {
                time: attacked,
                entity: neutral,
                kind: ChangeKind::Condition(Condition::Wounded),
            },
            turned,
            strike,
        ],
        "{reply:?}"
    );
    // Right before the strike, after the act of another entity.
    assert_eq!(reply[at - 1], turned, "{reply:?}");
    drop(socket);

    // A later connection, at each count of changes it holds, perceives the
    // creature as hostile (A4, R16).
    let count = u64::try_from(received.len()).expect("a small count");
    for held in [0, count] {
        let mut socket = connect(address, token, held);
        let (changes, snapshot) = receive_turn(&mut socket);
        let skipped = usize::try_from(held).expect("a small count");
        assert_eq!(changes, received[skipped..], "{held} changes held");
        assert_eq!(
            disposition(snapshot, neutral),
            Some(Disposition::Hostile),
            "{held} changes held"
        );
    }
}
