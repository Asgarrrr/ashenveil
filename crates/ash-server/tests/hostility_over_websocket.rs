//! Acceptance of spec 0002, slice S2, over WebSocket: the snapshot carries
//! the disposition of each creature (A4). A move into a creature that the
//! client perceives hostile is perceived as a hit or a miss, a move into
//! any other creature as a bump (A1, A2). The client perceives the being
//! hostile by nature neutral at first, and hostile from the change it
//! receives once the creature pursues its character (C5, C6).
//!
//! The client only moves. It chases the hostile creature until a move
//! strikes it, then the neutral creature until a move bumps it, planning
//! each command on the simulation; it sends them and checks each reply
//! against a replay of the accepted commands.

use std::net::SocketAddr;

use ash_core::entity::EntityId;
use ash_core::tile::TilePosition;
use ash_protocol::message::{
    Action, ChangeKind, ClientMessage, Disposition, Outcome, PerceivedChange, PerceivedEntity,
    ResumeToken, ServerMessage, Snapshot,
};
use ash_sim::action::Action as SimAction;
use ash_sim::perception::Disposition as SimDisposition;
use ash_sim::world::World;

use connection::{Socket, send};
use message::receive;
use server::start_server;
use turn::receive_turn;

#[path = "websocket/action.rs"]
mod action;
#[path = "websocket/change.rs"]
mod change;
#[path = "websocket/connection.rs"]
mod connection;
#[path = "websocket/disposition.rs"]
mod disposition;
#[path = "websocket/health.rs"]
mod health;
#[path = "websocket/message.rs"]
mod message;
#[path = "websocket/server.rs"]
mod server;
#[path = "websocket/token.rs"]
mod token;
#[path = "websocket/turn.rs"]
mod turn;

/// The chase gives up after this many commands.
const MOST_COMMANDS: usize = 200;

/// The token of a world where the chase of the test moves into the hostile
/// creature, then into the neutral creature, while the character lives: a
/// predicate on the run (ADR 0006, Consequences).
fn token() -> ResumeToken {
    token::token_where(|seed| play(seed).is_some())
}

/// One command of the test, and the entity that stood on the tile its move
/// enters, if any.
type Step = (Action, Option<EntityId>);

/// The play of the test on the skeleton world of `seed`, the chase: the
/// character moves toward the hostile creature until a move enters its
/// tile while the character perceives it hostile, then toward the neutral
/// creature until a move enters its tile. `None` on a world where the play
/// fails.
fn play(seed: u64) -> Option<Vec<Step>> {
    let mut world = World::skeleton(seed);
    let character = world.awaited();
    let (hostile, neutral) = (EntityId::new(1), EntityId::new(2));
    let (mut struck, mut bumped) = (false, false);
    let mut steps = Vec::new();
    for _ in 0..MOST_COMMANDS {
        if !world.is_embodied(character) {
            return None;
        }
        if struck && bumped {
            return Some(steps);
        }
        let from = world.position(character);
        let target = if struck { neutral } else { hostile };
        let action = chase(&world, from, world.position(target));
        // Read from the snapshot: on the way to the neutral creature, a
        // move may strike the hostile one again, and kill it (A8).
        let ahead = match action {
            SimAction::Move(direction) => ash_sim::perception::snapshot(&world, character)
                .entities
                .iter()
                .find(|perceived| perceived.position == from.step(direction))
                .map(|perceived| (perceived.entity, perceived.disposition)),
            SimAction::Wait | SimAction::Attack(_) => None,
        };
        assert_eq!(world.submit(action), Ok(()), "{action:?}");
        struck |= ahead == Some((hostile, Some(SimDisposition::Hostile)));
        bumped |= ahead.is_some_and(|(entity, _)| entity == neutral);
        steps.push((action::to_wire(action), ahead.map(|(entity, _)| entity)));
    }
    None
}

fn connect(address: SocketAddr, token: ResumeToken) -> Socket {
    connection::connect(address, token, 0)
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

/// The entities of the snapshot of `world`, as the server must send them.
fn snapshot_entities(world: &World) -> Vec<PerceivedEntity> {
    ash_sim::perception::snapshot(world, world.awaited())
        .entities
        .iter()
        .map(|perceived| PerceivedEntity {
            entity: perceived.entity,
            position: perceived.position,
            disposition: perceived.disposition.map(disposition::to_wire),
            health: health::to_wire(perceived.health),
        })
        .collect()
}

/// The move `world` offers that brings `from` closest to `target`: the move
/// onto its tile once adjacent. A wait when no move is offered.
fn chase(world: &World, from: TilePosition, target: TilePosition) -> SimAction {
    let distance = |position: TilePosition| {
        position
            .x
            .abs_diff(target.x)
            .max(position.y.abs_diff(target.y))
    };
    world
        .offers()
        .into_iter()
        .filter_map(|offer| match offer.action {
            SimAction::Move(direction) => Some(direction),
            SimAction::Wait | SimAction::Attack(_) => None,
        })
        .min_by_key(|&direction| distance(from.step(direction)))
        .map_or(SimAction::Wait, SimAction::Move)
}

#[test]
fn the_client_perceives_dispositions_and_strikes_the_hostile_creature_by_moving_into_it() {
    let address = start_server();
    let token = token();
    let seed = ash_server::world_seed(token);
    let steps = play(seed).expect("the world of the token plays the test");
    let mut replay = World::skeleton(seed);
    let character = replay.awaited();
    let mut socket = connect(address, token);

    // A4, R16: the snapshot gives the character no disposition, then the
    // hostile creature and the neutral creature theirs, in their order of
    // creation (F2). C5: neither holds an intention yet, so both are
    // neutral to the character.
    let entities = match receive(&mut socket) {
        Some(ServerMessage::Snapshot(Snapshot { entities, .. })) => entities,
        other => panic!("expected a snapshot, got {other:?}"),
    };
    assert_eq!(entities, snapshot_entities(&replay));
    let dispositions: Vec<(EntityId, Option<Disposition>)> = entities
        .iter()
        .map(|perceived| (perceived.entity, perceived.disposition))
        .collect();
    let (hostile, neutral) = (EntityId::new(1), EntityId::new(2));
    assert_eq!(
        dispositions,
        [
            (character, None),
            (hostile, Some(Disposition::Neutral)),
            (neutral, Some(Disposition::Neutral)),
        ]
    );
    // What the client perceives of each creature: the snapshot, then each
    // change of disposition it receives.
    let mut perceived = dispositions;

    let (mut struck, mut bumped) = (false, false);
    let mut next = receive(&mut socket);
    for (action, ahead) in steps {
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
        // R9, R14: the turn offers what the simulation offers, at its costs.
        let parts: Vec<(Action, u64)> = offers
            .iter()
            .map(|offer| (offer.action, offer.cost.units()))
            .collect();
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
        let (sent_at, seen) = (
            replay.clock(),
            replay.perceived_changes_of(character).count(),
        );
        assert_eq!(replay.submit(action::to_sim(action)), Ok(()));
        // R17: the changes since the command, in the order they happened.
        let (changes, then) = receive_turn(&mut socket);
        assert_eq!(changes, changes_since(&replay, character, seen));

        let disposition = |entity| {
            perceived
                .iter()
                .find(|&&(held, _)| held == entity)
                .and_then(|&(_, disposition)| disposition)
        };
        let ahead = ahead.map(|entity| (entity, disposition(entity)));
        for change in &changes {
            if let ChangeKind::Disposition(changed) = change.kind {
                for (entity, disposition) in &mut perceived {
                    if *entity == change.entity {
                        *disposition = Some(changed);
                    }
                }
            }
        }

        let did = changes.first().and_then(|change| match change.kind {
            ChangeKind::Act(outcome) => Some((change.entity, outcome)),
            ChangeKind::Death
            | ChangeKind::Condition(_)
            | ChangeKind::Disposition(_)
            | ChangeKind::Arrival(_)
            | ChangeKind::Wound(_)
            | ChangeKind::HitPoints { .. } => None,
        });
        if let Some((target, Some(Disposition::Hostile))) = ahead {
            // A1, A5: the move into a creature the client perceives hostile
            // is a hit or a miss of it, and the next turn comes 100 later.
            assert!(
                did == Some((character, Outcome::Hit(target)))
                    || did == Some((character, Outcome::Missed(target))),
                "{action:?} into the hostile creature gave {did:?}"
            );
            match &then {
                Some(ServerMessage::Awaited { time, .. }) => {
                    assert_eq!(time.units() - sent_at.units(), 100);
                }
                other => panic!("expected the character's turn, got {other:?}"),
            }
            struck |= target == hostile;
        } else if let Some((target, _)) = ahead {
            // A2: the move into any other creature is a bump.
            assert_eq!(did, Some((character, Outcome::Bumped(target))));
            bumped |= target == neutral;
        }
        next = then;
    }
    // A precondition, not a claim: the token search already requires a
    // strike and a bump. The claims are the assertions inside the loop.
    assert!(struck && bumped, "no strike and bump by a move");
}
