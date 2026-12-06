//! What the controller of a character learns, as protocol messages: the
//! perception the world computes (R15 to R18), in the types of
//! `ash_sim::perception`, translated.

use ash_core::entity::EntityId;
use ash_core::time::Time;
use ash_protocol::message::{
    BodyPlan, Carried, ChangeKind, Condition, Died, Disposition, Function, Offer, Outcome,
    OwnHealth, Part, PartPoints, PartSigns, PartState, PerceivedBody, PerceivedChange,
    PerceivedCorpse, PerceivedEntity, PerceivedHealth, SensedHealth, ServerMessage, Snapshot,
};
use ash_sim::body::PartState as SimPartState;
use ash_sim::body::function::Function as SimFunction;
use ash_sim::body::plan::{BodyPlan as SimPlan, Part as SimPart};
use ash_sim::combat::Condition as SimCondition;
use ash_sim::death::Died as SimDied;
use ash_sim::perception::Disposition as SimDisposition;
use ash_sim::perception::{
    ChangeKind as SimKind, Outcome as SimOutcome, OwnHealth as SimOwnHealth,
    PerceivedChange as SimChange, PerceivedHealth as SimHealth, SensedHealth as SimSensedHealth,
    Turn,
};
use ash_sim::world::{ChangeCount, World};

use crate::action;

/// R16: what `character` perceives, as a protocol message. The numbers of a
/// body for `character` alone (B33): every other entity shows the signs of
/// B34 and B35. Every corpse shows what died, and the dead entity when
/// `character` recognizes it (D4). Every blood mark shows its tile alone
/// (B24).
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
        blood_marks: snapshot
            .blood_marks
            .into_iter()
            .map(|mark| mark.position)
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
        time_to_a_whole_body: turn.time_to_a_whole_body,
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
            SimKind::Health(own) => ChangeKind::Health(own_to_wire(own)),
            SimKind::PartState { part, state } => ChangeKind::PartState {
                part: part_to_wire(part),
                state: part_state_to_wire(state),
            },
            SimKind::Bleeds(bleeds) => ChangeKind::Bleeds(bleeds),
            SimKind::Strikes(strikes) => ChangeKind::Strikes(strikes),
            SimKind::BloodMark(mark) => ChangeKind::BloodMark(mark.position),
        },
    }
}

fn outcome_to_wire(outcome: SimOutcome) -> Outcome {
    match outcome {
        SimOutcome::Stepped(direction) => Outcome::Stepped(direction),
        SimOutcome::Waited => Outcome::Waited,
        SimOutcome::Bumped(target) => Outcome::Bumped(target),
        SimOutcome::Hit { target, part } => Outcome::Hit {
            target,
            part: part_to_wire(part),
        },
        SimOutcome::Missed(target) => Outcome::Missed(target),
        SimOutcome::Warned(target) => Outcome::Warned(target),
    }
}

fn health_to_wire(health: SimHealth) -> PerceivedHealth {
    match health {
        SimHealth::Own(own) => PerceivedHealth::Own(own_to_wire(own)),
        SimHealth::Sensed(sensed) => PerceivedHealth::Sensed(sensed_to_wire(sensed)),
    }
}

/// B33: the numbers of a character's own body, part by part of its plan.
fn own_to_wire(own: SimOwnHealth) -> OwnHealth {
    OwnHealth {
        body: PerceivedBody::of_plan(plan_to_wire(own.body.plan()), |part| {
            match own.body.part(part_from_wire(part)) {
                Some(points) => PartPoints {
                    current: points.current,
                    max: points.max,
                },
                None => ash_core::invariant!("the plans disagree on {part:?}"),
            }
        }),
        blood: own.blood.current,
        blood_max: own.blood.max,
        bleeding: own.drain.bleeding().per_hundred(),
        still_to_drain: own.drain.still(),
    }
}

/// B34, B35, B45: the signs another body shows, part by part of its plan,
/// and whether it can strike.
fn sensed_to_wire(sensed: SimSensedHealth) -> SensedHealth {
    SensedHealth {
        can_strike: sensed.can_strike,
        body: PerceivedBody::of_plan(plan_to_wire(sensed.body.plan()), |part| {
            match sensed.body.part(part_from_wire(part)) {
                Some(signs) => PartSigns {
                    state: part_state_to_wire(signs.state),
                    carries: carried_to_wire(signs.carries),
                },
                None => ash_core::invariant!("the plans disagree on {part:?}"),
            }
        }),
        bleeds: sensed.bleeds,
        condition: condition_to_wire(sensed.condition),
    }
}

fn plan_to_wire(plan: SimPlan) -> BodyPlan {
    match plan {
        SimPlan::Biped => BodyPlan::Biped,
        SimPlan::Quadruped => BodyPlan::Quadruped,
    }
}

pub(crate) fn part_to_wire(part: SimPart) -> Part {
    match part {
        SimPart::Head => Part::Head,
        SimPart::Eyes => Part::Eyes,
        SimPart::Torso => Part::Torso,
        SimPart::RightArm => Part::RightArm,
        SimPart::LeftArm => Part::LeftArm,
        SimPart::RightLeg => Part::RightLeg,
        SimPart::LeftLeg => Part::LeftLeg,
        SimPart::Jaws => Part::Jaws,
        SimPart::FrontRightLeg => Part::FrontRightLeg,
        SimPart::FrontLeftLeg => Part::FrontLeftLeg,
        SimPart::RearRightLeg => Part::RearRightLeg,
        SimPart::RearLeftLeg => Part::RearLeftLeg,
    }
}

pub(crate) fn part_from_wire(part: Part) -> SimPart {
    match part {
        Part::Head => SimPart::Head,
        Part::Eyes => SimPart::Eyes,
        Part::Torso => SimPart::Torso,
        Part::RightArm => SimPart::RightArm,
        Part::LeftArm => SimPart::LeftArm,
        Part::RightLeg => SimPart::RightLeg,
        Part::LeftLeg => SimPart::LeftLeg,
        Part::Jaws => SimPart::Jaws,
        Part::FrontRightLeg => SimPart::FrontRightLeg,
        Part::FrontLeftLeg => SimPart::FrontLeftLeg,
        Part::RearRightLeg => SimPart::RearRightLeg,
        Part::RearLeftLeg => SimPart::RearLeftLeg,
    }
}

fn part_state_to_wire(state: SimPartState) -> PartState {
    match state {
        SimPartState::Unhurt => PartState::Unhurt,
        SimPartState::Hurt => PartState::Hurt,
        SimPartState::OutOfUse => PartState::OutOfUse,
    }
}

/// B34: the functions a part carries, in the order of B3. The two sets index
/// their slots the same way, and this translation holds them to it.
fn carried_to_wire(carried: ash_sim::body::function::Carried) -> Carried {
    let mut held = [false; ash_protocol::message::FUNCTIONS];
    for (slot, function) in Function::ALL.into_iter().enumerate() {
        held[slot] = carried.holds(match function {
            Function::Live => SimFunction::Live,
            Function::Walk => SimFunction::Walk,
            Function::Strike => SimFunction::Strike,
            Function::See => SimFunction::See,
            Function::Think => SimFunction::Think,
            Function::Retain => SimFunction::Retain,
        });
    }
    Carried::of(held)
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
