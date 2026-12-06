//! B33, B34: what a character perceives of a biped body, as the protocol
//! names it, for the tests that build what the server must send. The plan
//! of B6 is written out here once, so a plan that changes fails every
//! target that mounts this module.

use ash_protocol::message::{
    BodyPlan, Carried, Condition, FUNCTIONS, Function, OwnHealth, Part, PartPoints, PartSigns,
    PartState, PerceivedBody, SensedHealth,
};

/// B6: each part of a biped in plan order, with its maximum of points and
/// the functions it carries.
pub const BIPED: [(Part, u32, &[Function]); 7] = [
    (Part::Head, 4, &[Function::Live, Function::Think]),
    (Part::Eyes, 2, &[Function::See]),
    (Part::Torso, 8, &[Function::Live, Function::Retain]),
    (Part::RightArm, 4, &[Function::Strike]),
    (Part::LeftArm, 4, &[Function::Strike]),
    (Part::RightLeg, 4, &[Function::Walk]),
    (Part::LeftLeg, 4, &[Function::Walk]),
];

/// B19: the whole blood of a character.
pub const BLOOD: u32 = 20;

/// B38: the numbers of a whole biped body: every part at its maximum, and
/// whole blood.
pub fn whole() -> OwnHealth {
    of(|_, max| max)
}

/// The numbers of a biped body whose `part` holds `current` points, every
/// other part at its maximum.
pub fn with(part: Part, current: u32) -> OwnHealth {
    of(|held, max| if held == part { current } else { max })
}

/// B20, B21, B33: `numbers` as a body that bleeds carries them: `blood`
/// left, `bleeding` drained per 100 time units, and `still` to drain before
/// its wounds close.
pub fn draining(numbers: OwnHealth, blood: u32, bleeding: u64, still: u32) -> OwnHealth {
    OwnHealth {
        blood,
        bleeding,
        still_to_drain: still,
        ..numbers
    }
}

/// The numbers of a biped body whose each part holds what `points` gives
/// it, from the part and its maximum. Its blood is whole and nothing
/// drains: a body that bleeds overrides `blood`, `bleeding` and
/// `still_to_drain` (B33).
pub fn of(points: impl Fn(Part, u32) -> u32) -> OwnHealth {
    OwnHealth {
        body: PerceivedBody::of_plan(BodyPlan::Biped, |part| {
            let max = maximum(part);
            PartPoints {
                current: points(part, max),
                max,
            }
        }),
        blood: BLOOD,
        blood_max: BLOOD,
        bleeding: 0,
        still_to_drain: 0,
    }
}

/// B34, B38, B45: the signs a whole biped body shows: every part unhurt,
/// each naming the functions it carries, no bleeding, `condition`, and the
/// strike its whole arms give it.
pub fn sensed_whole(condition: Condition) -> SensedHealth {
    SensedHealth {
        body: PerceivedBody::of_plan(BodyPlan::Biped, |part| PartSigns {
            state: PartState::Unhurt,
            carries: carried(part),
        }),
        bleeds: false,
        condition,
        can_strike: true,
    }
}

/// B6: the maximum of points of `part` in the biped plan.
pub fn maximum(part: Part) -> u32 {
    row(part).1
}

/// B6: the functions `part` carries in the biped plan, as a set.
pub fn carried(part: Part) -> Carried {
    let carries = row(part).2;
    let mut held = [false; FUNCTIONS];
    for (slot, function) in Function::ALL.into_iter().enumerate() {
        held[slot] = carries.contains(&function);
    }
    Carried::of(held)
}

fn row(part: Part) -> (Part, u32, &'static [Function]) {
    BIPED
        .into_iter()
        .find(|&(planned, _, _)| planned == part)
        .unwrap_or_else(|| panic!("the biped plan holds no {part:?}"))
}
