//! An action as the protocol names it and as the simulation names it. Both
//! directions sit together, so a new action changes one place.

use ash_protocol::message::Action as WireAction;
use ash_sim::action::Action as SimAction;

pub fn to_wire(action: SimAction) -> WireAction {
    match action {
        SimAction::Move(direction) => WireAction::Move(direction),
        SimAction::Wait => WireAction::Wait,
        SimAction::Attack(direction) => WireAction::Attack(direction),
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
        WireAction::Attack(direction) => SimAction::Attack(direction),
    }
}
