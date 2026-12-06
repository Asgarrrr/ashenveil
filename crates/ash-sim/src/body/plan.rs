//! B2, B6: a body plan: the parts it lists, in plan order, and for each
//! part the functions it carries, its weight for being hit and its maximum
//! of points. The plan of an entity is a parameter of its species (B1).

use core::num::NonZeroU64;

use ash_core::draw::Purpose;
use ash_core::time::ActionCost;

use crate::body::PartState;
use crate::body::combine::Combine;
use crate::body::function::{Carried, Function};
use crate::drive;
use crate::world::Draws;

/// B2: one part of a body. A body addresses a part by this id, never by its
/// position in a plan (the design's "For the spec"). The variants are the
/// union of the two plans of this version (B6), so a perceived body has one
/// slot for each (reading 12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Head,
    Eyes,
    Torso,
    RightArm,
    LeftArm,
    RightLeg,
    LeftLeg,
    Jaws,
    FrontRightLeg,
    FrontLeftLeg,
    RearRightLeg,
    RearLeftLeg,
}

/// The parts of the union of the plans: the slots of a body and of a
/// perceived body (reading 12).
pub const PARTS: usize = 12;

impl Part {
    /// Every part. No order of this list is a plan order: a plan gives its
    /// own (B39).
    pub const ALL: [Self; PARTS] = [
        Self::Head,
        Self::Eyes,
        Self::Torso,
        Self::RightArm,
        Self::LeftArm,
        Self::RightLeg,
        Self::LeftLeg,
        Self::Jaws,
        Self::FrontRightLeg,
        Self::FrontLeftLeg,
        Self::RearRightLeg,
        Self::RearLeftLeg,
    ];

    /// Its slot among the parts of a body. A `match`, never a cast
    /// (`.claude/rules/sim.md`). No API exposes it (ADR 0001, point 5).
    pub(crate) fn slot(self) -> usize {
        match self {
            Self::Head => 0,
            Self::Eyes => 1,
            Self::Torso => 2,
            Self::RightArm => 3,
            Self::LeftArm => 4,
            Self::RightLeg => 5,
            Self::LeftLeg => 6,
            Self::Jaws => 7,
            Self::FrontRightLeg => 8,
            Self::FrontLeftLeg => 9,
            Self::RearRightLeg => 10,
            Self::RearLeftLeg => 11,
        }
    }
}

/// B2, B6: one row of a plan's table: the part, the functions it carries,
/// its weight for being hit (B25) and its maximum of points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlannedPart {
    part: Part,
    carries: &'static [Function],
    weight: u64,
    maximum: u32,
}

impl PlannedPart {
    pub fn part(self) -> Part {
        self.part
    }

    /// B2, B34: the functions it carries.
    pub fn carries(self) -> Carried {
        Carried::of(self.carries)
    }

    /// B25: its weight among the weights of its plan.
    pub fn weight(self) -> u64 {
        self.weight
    }

    /// B2: its maximum of points, which it holds in a whole body (B38).
    pub fn maximum(self) -> u32 {
        self.maximum
    }

    /// B27: the extra base cost an aimed attack at this part adds to the base
    /// cost of the attack. The smaller the named part, the higher the cost. A
    /// part of no weight is no part B27 prices, and crashes through
    /// `invariant!`.
    pub fn extra_base_cost(self) -> ActionCost {
        match self.weight {
            3.. => ActionCost::new(150),
            2 => ActionCost::new(200),
            1 => ActionCost::new(250),
            0 => ash_core::invariant!("{:?} weighs nothing: B27 prices no such part", self.part),
        }
    }
}

/// The plan of the characters (B6), in plan order.
const BIPED: &[PlannedPart] = &[
    PlannedPart {
        part: Part::Head,
        carries: &[Function::Live, Function::Think],
        weight: 2,
        maximum: 4,
    },
    PlannedPart {
        part: Part::Eyes,
        carries: &[Function::See],
        weight: 1,
        maximum: 2,
    },
    PlannedPart {
        part: Part::Torso,
        carries: &[Function::Live, Function::Retain],
        weight: 7,
        maximum: 8,
    },
    PlannedPart {
        part: Part::RightArm,
        carries: &[Function::Strike],
        weight: 2,
        maximum: 4,
    },
    PlannedPart {
        part: Part::LeftArm,
        carries: &[Function::Strike],
        weight: 2,
        maximum: 4,
    },
    PlannedPart {
        part: Part::RightLeg,
        carries: &[Function::Walk],
        weight: 3,
        maximum: 4,
    },
    PlannedPart {
        part: Part::LeftLeg,
        carries: &[Function::Walk],
        weight: 3,
        maximum: 4,
    },
];

/// The plan of the two creatures (B6), in plan order. The four legs are four
/// rows, and the order among them is observable: B39 breaks a healing tie by
/// plan order.
const QUADRUPED: &[PlannedPart] = &[
    PlannedPart {
        part: Part::Head,
        carries: &[Function::Live, Function::Think],
        weight: 2,
        maximum: 4,
    },
    PlannedPart {
        part: Part::Eyes,
        carries: &[Function::See],
        weight: 1,
        maximum: 1,
    },
    PlannedPart {
        part: Part::Jaws,
        carries: &[Function::Strike],
        weight: 1,
        maximum: 4,
    },
    PlannedPart {
        part: Part::Torso,
        carries: &[Function::Live, Function::Retain],
        weight: 8,
        maximum: 6,
    },
    PlannedPart {
        part: Part::FrontRightLeg,
        carries: &[Function::Walk],
        weight: 2,
        maximum: 2,
    },
    PlannedPart {
        part: Part::FrontLeftLeg,
        carries: &[Function::Walk],
        weight: 2,
        maximum: 2,
    },
    PlannedPart {
        part: Part::RearRightLeg,
        carries: &[Function::Walk],
        weight: 2,
        maximum: 2,
    },
    PlannedPart {
        part: Part::RearLeftLeg,
        carries: &[Function::Walk],
        weight: 2,
        maximum: 2,
    },
];

/// B6: the two body plans of this version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyPlan {
    /// The body of the characters.
    Biped,
    /// The body of the two creatures.
    Quadruped,
}

impl BodyPlan {
    pub const ALL: [Self; 2] = [Self::Biped, Self::Quadruped];

    /// B6: its parts, in plan order.
    pub fn parts(self) -> &'static [PlannedPart] {
        match self {
            Self::Biped => BIPED,
            Self::Quadruped => QUADRUPED,
        }
    }

    /// B2: the row of `part`; `None` for a part this plan does not hold.
    pub fn planned(self, part: Part) -> Option<PlannedPart> {
        self.parts()
            .iter()
            .copied()
            .find(|planned| planned.part == part)
    }

    /// B4, reading 2: how the carriers of `function` combine in this plan.
    /// The tables of B6 print the column on the part rows, where both arms
    /// carry strike with the same combine, so the combine belongs to the
    /// function.
    pub fn combine(self, function: Function) -> Combine {
        match (self, function) {
            (_, Function::Walk) | (Self::Biped, Function::Strike) => Combine::AShareEach,
            (Self::Quadruped, Function::Strike)
            | (_, Function::Live | Function::See | Function::Think | Function::Retain) => {
                Combine::AllOfThem
            }
        }
    }

    /// B6, B25: the sum of the weights of its parts, the range of a hit
    /// location draw. An overflow, or a plan of no weight, crashes through
    /// `invariant!`.
    pub fn total_weight(self) -> NonZeroU64 {
        let total = self.parts().iter().fold(0_u64, |sum, planned| {
            match sum.checked_add(planned.weight) {
                Some(sum) => sum,
                None => ash_core::invariant!("the weights of {self:?} overflow"),
            }
        });
        match NonZeroU64::new(total) {
            Some(total) => total,
            None => ash_core::invariant!("{self:?} weighs nothing"),
        }
    }

    /// B25: the part that a hit location draw of `value`, below
    /// `total_weight`, lands on. The plan is walked in plan order, and each
    /// part holds the values of its weight. A part out of use keeps its
    /// weight. A value at or above the total crashes through `invariant!`.
    pub fn part_of_a_hit(self, value: u64) -> Part {
        let mut rest = value;
        for planned in self.parts() {
            match rest.checked_sub(planned.weight) {
                None => return planned.part,
                Some(left) => rest = left,
            }
        }
        ash_core::invariant!("{value} is no hit location of {self:?}")
    }

    /// B43, B46: the part an aim at `aim` names in a body of this plan, whose
    /// parts are in the states `state` gives: one that carries `aim` and is
    /// not out of use. Among several, one draw for the purpose aim from
    /// `draws`, the handle of the creature that aims, picks evenly in plan
    /// order. A pick among one consumes no index. `None` with no such part:
    /// nothing is drawn.
    pub(crate) fn aimed(
        self,
        aim: Function,
        state: impl Fn(Part) -> PartState,
        draws: &mut Draws,
    ) -> Option<Part> {
        let qualified = self
            .parts()
            .iter()
            .filter(|planned| planned.carries().holds(aim))
            .map(|planned| planned.part)
            .filter(|&part| state(part) != PartState::OutOfUse);
        drive::pick_evenly(draws, Purpose::Aim, qualified)
    }
}

#[cfg(test)]
mod tests;
