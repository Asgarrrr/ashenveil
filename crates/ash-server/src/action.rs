//! An action as the protocol names it and as the simulation names it. Both
//! directions sit together, so a new action changes one place.

use ash_protocol::message::Action as WireAction;
use ash_sim::action::Action as SimAction;

use crate::perception::{part_from_wire, part_to_wire};

pub fn to_wire(action: SimAction) -> WireAction {
    match action {
        SimAction::Move(direction) => WireAction::Move(direction),
        SimAction::Wait => WireAction::Wait,
        // B26: an aimed attack carries the part it names.
        SimAction::Attack { direction, aim } => WireAction::Attack {
            direction,
            aim: aim.map(part_to_wire),
        },
        // C37: the rules offer no warn to a character, so no controller of a
        // character learns of one.
        SimAction::Warn(target) => {
            ash_core::invariant!("a warn at {target:?} is offered to a character")
        }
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
