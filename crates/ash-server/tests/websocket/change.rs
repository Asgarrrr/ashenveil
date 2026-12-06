//! A perceived change as the simulation names it, as the protocol names it,
//! for the tests that build what the server must send from the simulation
//! alone. It repeats the server's mapping on purpose, like `action.rs`.

use ash_protocol::message::{
    BodyPlan as WirePlan, ChangeKind as WireKind, Condition as WireCondition,
    Disposition as WireDisposition, Outcome as WireOutcome, OwnHealth as WireOwnHealth,
    Part as WirePart, PartPoints as WirePartPoints, PartState as WirePartState, PerceivedBody,
    PerceivedChange as WireChange,
};
use ash_sim::body::PartState as SimPartState;
use ash_sim::body::plan::{BodyPlan as SimPlan, Part as SimPart};
use ash_sim::combat::Condition as SimCondition;
use ash_sim::perception::Disposition as SimDisposition;
use ash_sim::perception::{
    ChangeKind as SimKind, Outcome as SimOutcome, OwnHealth as SimOwnHealth,
    PerceivedChange as SimChange,
};

pub fn to_wire(change: SimChange) -> WireChange {
    WireChange {
        time: change.time,
        entity: change.entity,
        kind: match change.kind {
            SimKind::Act(outcome) => WireKind::Act(outcome_to_wire(outcome)),
            SimKind::Death => WireKind::Death,
            SimKind::Condition(condition) => WireKind::Condition(condition_to_wire(condition)),
            SimKind::Disposition { disposition, .. } => WireKind::Disposition(match disposition {
                SimDisposition::Hostile => WireDisposition::Hostile,
                SimDisposition::Neutral => WireDisposition::Neutral,
                SimDisposition::Warning => WireDisposition::Warning,
            }),
            SimKind::Arrival(position) => WireKind::Arrival(position),
            SimKind::Health(own) => WireKind::Health(own_to_wire(own)),
            SimKind::PartState { part, state } => WireKind::PartState {
                part: part_to_wire(part),
                state: part_state_to_wire(state),
            },
            SimKind::Bleeds(bleeds) => WireKind::Bleeds(bleeds),
            SimKind::Strikes(strikes) => WireKind::Strikes(strikes),
            SimKind::BloodMark(mark) => WireKind::BloodMark(mark.position),
        },
    }
}

pub fn condition_to_wire(condition: SimCondition) -> WireCondition {
    match condition {
        SimCondition::Unhurt => WireCondition::Unhurt,
        SimCondition::Wounded => WireCondition::Wounded,
        SimCondition::BadlyWounded => WireCondition::BadlyWounded,
        SimCondition::Dying => WireCondition::Dying,
    }
}

/// B33: the numbers of a character's own body, part by part of its plan.
pub fn own_to_wire(own: SimOwnHealth) -> WireOwnHealth {
    WireOwnHealth {
        body: PerceivedBody::of_plan(plan_to_wire(own.body.plan()), |part| {
            let points = own
                .body
                .part(part_from_wire(part))
                .expect("the plans hold the same parts");
            WirePartPoints {
                current: points.current,
                max: points.max,
            }
        }),
        blood: own.blood.current,
        blood_max: own.blood.max,
        bleeding: own.drain.bleeding().per_hundred(),
        still_to_drain: own.drain.still(),
    }
}

pub fn plan_to_wire(plan: SimPlan) -> WirePlan {
    match plan {
        SimPlan::Biped => WirePlan::Biped,
        SimPlan::Quadruped => WirePlan::Quadruped,
    }
}

pub fn part_to_wire(part: SimPart) -> WirePart {
    match part {
        SimPart::Head => WirePart::Head,
        SimPart::Eyes => WirePart::Eyes,
        SimPart::Torso => WirePart::Torso,
        SimPart::RightArm => WirePart::RightArm,
        SimPart::LeftArm => WirePart::LeftArm,
        SimPart::RightLeg => WirePart::RightLeg,
        SimPart::LeftLeg => WirePart::LeftLeg,
        SimPart::Jaws => WirePart::Jaws,
        SimPart::FrontRightLeg => WirePart::FrontRightLeg,
        SimPart::FrontLeftLeg => WirePart::FrontLeftLeg,
        SimPart::RearRightLeg => WirePart::RearRightLeg,
        SimPart::RearLeftLeg => WirePart::RearLeftLeg,
    }
}

pub fn part_from_wire(part: WirePart) -> SimPart {
    match part {
        WirePart::Head => SimPart::Head,
        WirePart::Eyes => SimPart::Eyes,
        WirePart::Torso => SimPart::Torso,
        WirePart::RightArm => SimPart::RightArm,
        WirePart::LeftArm => SimPart::LeftArm,
        WirePart::RightLeg => SimPart::RightLeg,
        WirePart::LeftLeg => SimPart::LeftLeg,
        WirePart::Jaws => SimPart::Jaws,
        WirePart::FrontRightLeg => SimPart::FrontRightLeg,
        WirePart::FrontLeftLeg => SimPart::FrontLeftLeg,
        WirePart::RearRightLeg => SimPart::RearRightLeg,
        WirePart::RearLeftLeg => SimPart::RearLeftLeg,
    }
}

pub fn part_state_to_wire(state: SimPartState) -> WirePartState {
    match state {
        SimPartState::Unhurt => WirePartState::Unhurt,
        SimPartState::Hurt => WirePartState::Hurt,
        SimPartState::OutOfUse => WirePartState::OutOfUse,
    }
}

fn outcome_to_wire(outcome: SimOutcome) -> WireOutcome {
    match outcome {
        SimOutcome::Stepped(direction) => WireOutcome::Stepped(direction),
        SimOutcome::Waited => WireOutcome::Waited,
        SimOutcome::Bumped(target) => WireOutcome::Bumped(target),
        SimOutcome::Hit { target, part } => WireOutcome::Hit {
            target,
            part: part_to_wire(part),
        },
        SimOutcome::Missed(target) => WireOutcome::Missed(target),
        SimOutcome::Warned(target) => WireOutcome::Warned(target),
    }
}
