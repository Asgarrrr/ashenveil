//! The numbers or the signs of a perceived body as the simulation names
//! them, as the protocol names them, for the tests that build what the
//! server must send from the simulation alone. It repeats the server's
//! mapping on purpose, like `action.rs`. A test that mounts it mounts
//! `change.rs` too: the mapping of a condition and of a part lives there.

use ash_protocol::message::{
    Carried as WireCarried, FUNCTIONS, Function as WireFunction, PartSigns as WirePartSigns,
    PerceivedBody, PerceivedHealth as WireHealth, SensedHealth as WireSensedHealth,
};
use ash_sim::body::function::{Carried as SimCarried, Function as SimFunction};
use ash_sim::perception::{PerceivedHealth as SimHealth, SensedHealth as SimSensedHealth};

use crate::change;

pub fn to_wire(health: SimHealth) -> WireHealth {
    match health {
        SimHealth::Own(own) => WireHealth::Own(change::own_to_wire(own)),
        SimHealth::Sensed(sensed) => WireHealth::Sensed(sensed_to_wire(sensed)),
    }
}

/// B34, B35, B45: the signs another body shows, part by part of its plan,
/// and whether it can strike.
fn sensed_to_wire(sensed: SimSensedHealth) -> WireSensedHealth {
    WireSensedHealth {
        can_strike: sensed.can_strike,
        body: PerceivedBody::of_plan(change::plan_to_wire(sensed.body.plan()), |part| {
            let signs = sensed
                .body
                .part(change::part_from_wire(part))
                .expect("the plans hold the same parts");
            WirePartSigns {
                state: change::part_state_to_wire(signs.state),
                carries: carried_to_wire(signs.carries),
            }
        }),
        bleeds: sensed.bleeds,
        condition: change::condition_to_wire(sensed.condition),
    }
}

/// B34: the functions a part carries, in the order of B3.
fn carried_to_wire(carried: SimCarried) -> WireCarried {
    let mut held = [false; FUNCTIONS];
    for (slot, function) in WireFunction::ALL.into_iter().enumerate() {
        held[slot] = carried.holds(match function {
            WireFunction::Live => SimFunction::Live,
            WireFunction::Walk => SimFunction::Walk,
            WireFunction::Strike => SimFunction::Strike,
            WireFunction::See => SimFunction::See,
            WireFunction::Think => SimFunction::Think,
            WireFunction::Retain => SimFunction::Retain,
        });
    }
    WireCarried::of(held)
}
