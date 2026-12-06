//! Acceptance of spec 0002, slice S4, over WebSocket, as spec 0008, S2
//! amends it: the character sees the fight. The client perceives the
//! numbers of its own body (B33) and the hostile creature as wounded right
//! after the first hit (B34, A11). No message gives it a number of another
//! body (R18).
//!
//! The client strikes the hostile creature when an attack toward it is
//! offered and chases it otherwise, until a strike hits. A play on the
//! simulation plans the commands; the client sends them and checks each
//! reply against a replay of the accepted commands.

use std::net::SocketAddr;

use ash_core::entity::EntityId;
use ash_core::tile::TilePosition;
use ash_protocol::message::{
    Action, ChangeKind, ClientMessage, Condition, Died, Disposition, Offer, Outcome, OwnHealth,
    PartState, PerceivedChange, PerceivedCorpse, PerceivedEntity, PerceivedHealth, ResumeToken,
    SensedHealth, ServerMessage, Snapshot,
};
use ash_sim::perception::{
    ChangeKind as SimKind, Outcome as SimOutcome, PerceivedHealth as SimHealth,
};
use ash_sim::world::World;

use awaited::turn_of;
use connection::{Socket, send};
use message::receive;
use perceived_changes::changes_since;
use server::start_server;
use strike_or_chase::strike_or_chase;
use turn::receive_turn;

#[path = "websocket/action.rs"]
mod action;
#[path = "websocket/awaited.rs"]
mod awaited;
#[path = "websocket/body.rs"]
#[expect(
    dead_code,
    reason = "the replay gives the numbers after a hit: only `whole`"
)]
mod body;
#[path = "websocket/change.rs"]
mod change;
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
#[path = "websocket/strike_or_chase.rs"]
mod strike_or_chase;
#[path = "websocket/token.rs"]
mod token;
#[path = "websocket/turn.rs"]
mod turn;

/// The hunt gives up after this many commands.
const MOST_COMMANDS: usize = 300;

/// The play of the test on the skeleton world of `seed`, the hunt: the
/// character strikes the hostile creature when an attack toward it is
/// offered and chases it otherwise, until a strike hits. Returns the
/// commands and the rank of that hit among the changes the character
/// perceived, when the character lives before and after it; `None` on a
/// world where the play fails.
fn play(seed: u64) -> Option<(Vec<Action>, usize)> {
    let mut world = World::skeleton(seed);
    let character = world.awaited();
    let hostile = EntityId::new(1);
    let mut commands = Vec::new();
    for _ in 0..MOST_COMMANDS {
        if !world.is_embodied(character) {
            return None;
        }
        let action = strike_or_chase(&world, world.position(character), world.position(hostile));
        let seen = world.perceived_changes_of(character).count();
        assert_eq!(world.submit(action), Ok(()), "{action:?}");
        commands.push(action::to_wire(action));
        let acted = world.perceived_changes_of(character).nth(seen)?;
        // B36: a hit names the part its draw landed on, whichever it is.
        let hit = matches!(
            acted.kind,
            SimKind::Act(SimOutcome::Hit { target, .. }) if target == hostile
        );
        if acted.entity == character && hit {
            return world.is_embodied(character).then_some((commands, seen));
        }
    }
    None
}

/// The token of a world where `play` holds: a predicate on the run (ADR
/// 0006, Consequences).
fn token() -> ResumeToken {
    token::token_where(|seed| play(seed).is_some())
}

fn connect(address: SocketAddr, token: ResumeToken, received: usize) -> Socket {
    let received = u64::try_from(received).expect("a small count");
    connection::connect(address, token, received)
}

/// B33: the numbers of the body of `character` on `replay`, as its own
/// snapshot shows them.
fn own_numbers(replay: &World, character: EntityId) -> OwnHealth {
    let own = replay
        .snapshot(character)
        .entities
        .into_iter()
        .find(|perceived| perceived.entity == character)
        .map(|perceived| perceived.health);
    match own {
        Some(SimHealth::Own(own)) => change::own_to_wire(own),
        other => panic!("expected the numbers of the body of {character:?}, got {other:?}"),
    }
}

/// B33: the numbers the snapshot `message` gives `character` of its own
/// body.
fn own_in(message: &Option<ServerMessage>, character: EntityId) -> OwnHealth {
    let own = healths(message)
        .into_iter()
        .find(|&(entity, _)| entity == character)
        .map(|(_, health)| health);
    match own {
        Some(PerceivedHealth::Own(own)) => own,
        other => panic!("expected the numbers of the body of {character:?}, got {other:?}"),
    }
}

/// B33, B34: what a snapshot says of each entity, in its order: the
/// condition of a body it senses, and no condition for the body it reads as
/// its own, whose numbers `own_in` gives.
fn sensed(message: &Option<ServerMessage>) -> Vec<(EntityId, Option<Condition>)> {
    healths(message)
        .into_iter()
        .map(|(entity, health)| {
            let condition = match health {
                PerceivedHealth::Own(_) => None,
                PerceivedHealth::Sensed(SensedHealth { condition, .. }) => Some(condition),
            };
            (entity, condition)
        })
        .collect()
}

/// What a snapshot says of the health of each entity, in its order.
fn healths(message: &Option<ServerMessage>) -> Vec<(EntityId, PerceivedHealth)> {
    match message {
        Some(ServerMessage::Snapshot(Snapshot { entities, .. })) => entities
            .iter()
            .map(|perceived| (perceived.entity, perceived.health))
            .collect(),
        other => panic!("expected a snapshot, got {other:?}"),
    }
}

/// B34, R18: the entities `message` gives numbers to. The patterns name
/// every field of every message, every condition and every state of a part,
/// so a new field, or a sign that holds a number, fails to compile here.
fn given_numbers(message: &ServerMessage) -> Vec<EntityId> {
    match message {
        ServerMessage::Snapshot(Snapshot {
            time: _,
            width: _,
            terrain: _,
            entities,
            corpses,
            blood_marks,
        }) => {
            // D4: a corpse holds a tile, what died and its entity, never a
            // hit point.
            for corpse in corpses {
                let PerceivedCorpse {
                    position: TilePosition { x: _, y: _, z: _ },
                    died: Died::Character | Died::Creature,
                    entity: _,
                } = *corpse;
            }
            // B24: a blood mark holds its tile alone.
            for mark in blood_marks {
                let TilePosition { x: _, y: _, z: _ } = *mark;
            }
            entities
                .iter()
                .filter_map(|perceived| {
                    let PerceivedEntity {
                        entity,
                        position: TilePosition { x: _, y: _, z: _ },
                        disposition: None | Some(Disposition::Hostile | Disposition::Neutral | Disposition::Warning),
                        health,
                    } = *perceived;
                    match health {
                        PerceivedHealth::Own(OwnHealth {
                            body: _,
                            blood: _,
                            blood_max: _,
                            bleeding: _,
                            still_to_drain: _,
                        }) => Some(entity),
                        // B34, B45: of another body, signs alone: the state of
                        // each part, what it carries, whether it bleeds,
                        // whether it can strike, and a condition.
                        PerceivedHealth::Sensed(SensedHealth {
                            body: _,
                            bleeds: true | false,
                            can_strike: true | false,
                            condition:
                                Condition::Unhurt
                                | Condition::Wounded
                                | Condition::BadlyWounded
                                | Condition::Dying,
                        }) => None,
                    }
                })
                .collect()
        }
        ServerMessage::Awaited {
            time: _,
            entity: _,
            offers,
            // H7: its own healing numbers, never another entity's.
            healing_time: _,
            waiting_time: _,
            time_to_a_whole_body: _,
        } => {
            // R9: an offer holds an action and the cost of the awaited
            // character, never a hit point.
            for offer in offers {
                let Offer { action: _, cost: _ } = *offer;
            }
            Vec::new()
        }
        ServerMessage::Perceived(PerceivedChange {
            time: _,
            entity,
            kind:
                ChangeKind::Health(OwnHealth {
                    body: _,
                    blood: _,
                    blood_max: _,
                    bleeding: _,
                    still_to_drain: _,
                }),
        }) => vec![*entity],
        ServerMessage::Perceived(PerceivedChange {
            time: _,
            entity: _,
            kind:
                ChangeKind::Act(
                    Outcome::Stepped(_)
                    | Outcome::Waited
                    | Outcome::Bumped(_)
                    | Outcome::Hit {
                        target: _,
                        // B36: a part is a place of a body, never a number.
                        part: _,
                    }
                    | Outcome::Missed(_)
                    | Outcome::Warned(_),
                )
                | ChangeKind::Death
                | ChangeKind::Condition(
                    Condition::Unhurt
                    | Condition::Wounded
                    | Condition::BadlyWounded
                    | Condition::Dying,
                )
                | ChangeKind::PartState {
                    part: _,
                    // B9: a state of a part is a kind, never a number.
                    state: PartState::Unhurt | PartState::Hurt | PartState::OutOfUse,
                }
                // B34: whether a body bleeds is a sign, never a number.
                | ChangeKind::Bleeds(true | false)
                // B45: whether a body strikes is a sign, never a number.
                | ChangeKind::Strikes(true | false)
                | ChangeKind::Disposition(
                    Disposition::Hostile | Disposition::Neutral | Disposition::Warning,
                )
                | ChangeKind::Arrival(TilePosition { x: _, y: _, z: _ })
                // B24: a blood mark is a tile, never a number.
                | ChangeKind::BloodMark(TilePosition { x: _, y: _, z: _ }),
        })
        | ServerMessage::Refused
        | ServerMessage::Quarantined
        | ServerMessage::ControllerTaken => Vec::new(),
    }
}

#[test]
fn the_client_perceives_the_numbers_of_its_own_body_and_the_condition_of_the_creature_it_hits() {
    let address = start_server();
    let token = token();
    let seed = ash_server::world_seed(token);
    let (commands, hit) = play(seed).expect("the world of the token plays the test");
    let mut replay = World::skeleton(seed);
    let character = replay.awaited();
    let mut socket = connect(address, token, 0);
    let (unhurt, wounded) = (Some(Condition::Unhurt), Some(Condition::Wounded));

    // B33, B34: the snapshot gives the character the numbers of its own
    // body, whole before any hit (B38), and each creature a condition:
    // unhurt while it is whole.
    let snapshot = receive(&mut socket);
    let (hostile, neutral) = match sensed(&snapshot)[..] {
        [(first, _), (hostile, _), (neutral, _)] if first == character => (hostile, neutral),
        ref other => panic!("expected the character and two creatures: {other:?}"),
    };
    assert_eq!(
        sensed(&snapshot),
        [(character, None), (hostile, unhurt), (neutral, unhurt)]
    );
    assert_eq!(own_in(&snapshot, character), body::whole());
    // Every message the server sends.
    let mut sent: Vec<ServerMessage> = snapshot.into_iter().collect();

    // The hunt: the client strikes the hostile creature until a strike
    // hits. Every change received is the change of the replayed world, in
    // its order (R17).
    let mut received: Vec<PerceivedChange> = Vec::new();
    let mut next = receive(&mut socket);
    for action in commands {
        sent.extend(next.clone());
        turn_of(&next, &replay, character);
        send(
            &mut socket,
            ClientMessage::Command {
                entity: character,
                action,
            },
        );
        let seen = replay.perceived_changes_of(character).count();
        assert_eq!(replay.submit(action::to_sim(action)), Ok(()));
        let (changes, then) = receive_turn(&mut socket);
        assert_eq!(changes, changes_since(&replay, character, seen));
        received.extend(changes);
        next = then;
    }
    // A11, B36: the last command opens with the hit of the character, on
    // the part its draw landed on. A precondition, not a claim: the token
    // search already found this hit at this place, and each reply equals the
    // replay.
    let landed = match received[hit] {
        PerceivedChange {
            entity,
            kind: ChangeKind::Act(Outcome::Hit { target, part }),
            ..
        } if (entity, target) == (character, hostile) => part,
        change => panic!("expected the hit of the character, got {change:?}"),
    };
    sent.extend(received.iter().copied().map(ServerMessage::Perceived));
    sent.extend(next.clone());

    // B34, A11: right after the hit and at its time, the client perceives
    // the signs of the hostile creature, and no others: the state of the
    // part the hit landed on, then its condition. A hit takes 3 points and
    // no part of a quadruped holds more than 6, so the part it lands on
    // leaves its unhurt state, hurt or out of use by the points it keeps
    // (B6, B8, B9).
    let time = received[hit].time;
    let signs: Vec<(usize, PerceivedChange)> = received
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, change)| {
            matches!(
                change.kind,
                ChangeKind::Condition(_) | ChangeKind::PartState { .. }
            )
        })
        .collect();
    let [(at_part, sign), (at_condition, condition)] = signs[..] else {
        panic!("expected the state of a part and a condition, got {signs:?}");
    };
    // B20, B22: the sign of the body that starts to bleed sits between the
    // state of the part and the condition.
    assert_eq!((at_part, at_condition), (hit + 1, hit + 3), "{received:?}");
    assert_eq!(
        condition,
        PerceivedChange {
            time,
            entity: hostile,
            kind: ChangeKind::Condition(Condition::Wounded),
        }
    );
    let ChangeKind::PartState { part, state } = sign.kind else {
        panic!("expected the state of a part, got {sign:?}");
    };
    assert_eq!((sign.time, sign.entity, part), (time, hostile, landed));
    assert_ne!(state, PartState::Unhurt, "{sign:?}");

    // R17, R19: a later connection gets each change it missed once, in
    // order, then a snapshot and the pending turn. The client left before
    // the hit, between it and the change of condition, or after the last
    // change. Each snapshot shows the hostile creature wounded (B34), and
    // the character the numbers of its own body, which the creature may have
    // struck (B33, A13).
    drop(socket);
    let own = own_numbers(&replay, character);
    for held in [hit, hit + 1, received.len()] {
        let mut socket = connect(address, token, held);
        let (missed, snapshot) = receive_turn(&mut socket);
        assert_eq!(missed, received[held..], "{held} changes held");
        assert_eq!(
            sensed(&snapshot),
            [(character, None), (hostile, wounded), (neutral, unhurt)],
            "{held} changes held"
        );
        assert_eq!(own_in(&snapshot, character), own, "{held} changes held");
        sent.extend(snapshot);
        assert_eq!(receive(&mut socket), next);
    }

    // B34, R18: no message gives a number of another body. Only a snapshot
    // and a change of health give any, to the character they are for (B33).
    for message in &sent {
        let given: &[EntityId] = match message {
            ServerMessage::Snapshot(_)
            | ServerMessage::Perceived(PerceivedChange {
                kind: ChangeKind::Health(_),
                ..
            }) => &[character],
            _ => &[],
        };
        assert_eq!(given_numbers(message), given, "{message:?}");
    }
}
