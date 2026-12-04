//! What the controller of a character learns, as protocol messages: the
//! perception the world computes (R15 to R18), in the types of
//! `ash_sim::perception`, translated.

use ash_core::entity::EntityId;
use ash_core::time::Time;
use ash_protocol::message::{
    ChangeKind, Condition, Died, Disposition, Offer, Outcome, PerceivedChange, PerceivedCorpse,
    PerceivedEntity, PerceivedHealth, ServerMessage, Snapshot,
};
use ash_sim::combat::Condition as SimCondition;
use ash_sim::death::Died as SimDied;
use ash_sim::perception::Disposition as SimDisposition;
use ash_sim::perception::{
    ChangeKind as SimKind, Outcome as SimOutcome, PerceivedChange as SimChange,
    PerceivedHealth as SimHealth, Turn,
};
use ash_sim::world::{ChangeCount, World};

use crate::action;

/// R16: what `character` perceives, as a protocol message. Hit points for
/// `character` alone (A9): every other entity shows a condition (A10). Every
/// corpse shows what died, and the dead entity when `character` recognizes
/// it (D4).
pub fn snapshot(world: &World, character: EntityId) -> ServerMessage {
    let snapshot = world.snapshot(character);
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
                disposition: perceived.disposition.map(disposition_to_wire),
                health: health_to_wire(perceived.health),
            })
            .collect(),
        corpses: snapshot
            .corpses
            .into_iter()
            .map(|corpse| PerceivedCorpse {
                position: corpse.position,
                died: died_to_wire(corpse.died),
                entity: corpse.entity,
            })
            .collect(),
    })
}

/// R9, H7, H10: the turn of `character`, with its healing numbers, for its
/// controller only (R18).
pub fn awaited(world: &World, character: EntityId) -> Option<ServerMessage> {
    world
        .turn(character)
        .map(|turn| turn_to_wire(world.clock(), character, turn))
}

fn turn_to_wire(time: Time, character: EntityId, turn: Turn) -> ServerMessage {
    ServerMessage::Awaited {
        time,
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

/// D6: the character the controller of `drove` drives now: `drove`, a
/// character it drove, or the last stranger that followed it.
pub fn driven(world: &World, drove: EntityId) -> EntityId {
    let mut character = drove;
    while let Some(stranger) = world.stranger_of(character) {
        character = stranger;
    }
    character
}

/// R17, D11: the changes the controller of `first` perceived after the
/// first `seen`: those of each character it drove, in turn, in the order
/// they happened.
pub fn changes_since(
    world: &World,
    first: EntityId,
    seen: usize,
) -> impl Iterator<Item = ServerMessage> + '_ {
    std::iter::successors(Some(first), |&character| world.stranger_of(character))
        .flat_map(|character| world.perceived_changes_of(character))
        .skip(seen)
        .map(|change| ServerMessage::Perceived(change_to_wire(change)))
}

/// R17, D11: the changes the controller of `driven` perceived among those
/// of the world after `earlier`: those of `driven`, the character it drove
/// when the world held `earlier` changes, then of each stranger that
/// followed it. They cost only the later changes: what the controller
/// held before is never walked again.
pub fn changes_after(
    world: &World,
    driven: EntityId,
    earlier: ChangeCount,
) -> impl Iterator<Item = ServerMessage> + '_ {
    std::iter::successors(Some(driven), |&character| world.stranger_of(character))
        .flat_map(move |character| world.perceived_changes_of_after(character, earlier))
        .map(|change| ServerMessage::Perceived(change_to_wire(change)))
}

fn change_to_wire(change: SimChange) -> PerceivedChange {
    PerceivedChange {
        time: change.time,
        entity: change.entity,
        kind: match change.kind {
            SimKind::Act(outcome) => ChangeKind::Act(outcome_to_wire(outcome)),
            SimKind::Death => ChangeKind::Death,
            SimKind::Condition(condition) => ChangeKind::Condition(condition_to_wire(condition)),
            SimKind::Disposition { disposition, .. } => {
                ChangeKind::Disposition(disposition_to_wire(disposition))
            }
            SimKind::Arrival(position) => ChangeKind::Arrival(position),
            SimKind::HitPoints { current, max } => ChangeKind::HitPoints { current, max },
        },
    }
}

fn outcome_to_wire(outcome: SimOutcome) -> Outcome {
    match outcome {
        SimOutcome::Stepped(direction) => Outcome::Stepped(direction),
        SimOutcome::Waited => Outcome::Waited,
        SimOutcome::Bumped(target) => Outcome::Bumped(target),
        SimOutcome::Hit(target) => Outcome::Hit(target),
        SimOutcome::Missed(target) => Outcome::Missed(target),
        SimOutcome::Warned(target) => Outcome::Warned(target),
    }
}

fn health_to_wire(health: SimHealth) -> PerceivedHealth {
    match health {
        SimHealth::HitPoints { current, max } => PerceivedHealth::HitPoints { current, max },
        SimHealth::Condition(condition) => PerceivedHealth::Condition(condition_to_wire(condition)),
    }
}

fn condition_to_wire(condition: SimCondition) -> Condition {
    match condition {
        SimCondition::Unhurt => Condition::Unhurt,
        SimCondition::Wounded => Condition::Wounded,
        SimCondition::BadlyWounded => Condition::BadlyWounded,
        SimCondition::Dying => Condition::Dying,
    }
}

fn died_to_wire(died: SimDied) -> Died {
    match died {
        SimDied::Character => Died::Character,
        SimDied::Creature => Died::Creature,
    }
}

fn disposition_to_wire(disposition: SimDisposition) -> Disposition {
    match disposition {
        SimDisposition::Hostile => Disposition::Hostile,
        SimDisposition::Neutral => Disposition::Neutral,
        SimDisposition::Warning => Disposition::Warning,
    }
}

#[cfg(test)]
pub mod tests;
