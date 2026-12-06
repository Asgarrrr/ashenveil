//! An action as the protocol names it and as the simulation names it, for
//! the tests that build what the server must send from the simulation alone.
//! It repeats the server's mapping on purpose: an oracle that called the
//! server's code would not catch a bug in it.
//!
//! The part mappings below also stand in `websocket/change.rs`: a target
//! that mounts only one of the two modules would warn on the unused half of
//! the other, and `-D warnings` refuses that, so the layout forces the
//! copy (spec 0008, S2 report, item 9).

use ash_protocol::message::{Action as WireAction, Part as WirePart};
use ash_sim::action::Action as SimAction;
use ash_sim::body::plan::Part as SimPart;

pub fn to_wire(action: SimAction) -> WireAction {
    match action {
        SimAction::Move(direction) => WireAction::Move(direction),
        SimAction::Wait => WireAction::Wait,
        // B26: an aimed attack carries the part it names.
        SimAction::Attack { direction, aim } => WireAction::Attack {
            direction,
            aim: aim.map(part_to_wire),
        },
        // C37: no warn is offered to a character.
        SimAction::Warn(target) => panic!("a warn at {target:?} is offered to a character"),
    }
}

pub fn to_sim(action: WireAction) -> SimAction {
    match action {
        WireAction::Move(direction) => SimAction::Move(direction),
        WireAction::Wait => SimAction::Wait,
        WireAction::Attack { direction, aim } => SimAction::Attack {
            direction,
            aim: aim.map(part_from_wire),
        },
    }
}

fn part_to_wire(part: SimPart) -> WirePart {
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

fn part_from_wire(part: WirePart) -> SimPart {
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
