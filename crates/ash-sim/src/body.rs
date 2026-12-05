//! B1, B2: the body of an entity: the current points of each part of its
//! plan and its blood reserve. Plain data in its own module (ADR 0001,
//! point 7); the rules that read it take `&Store` (ADR 0008, clause 3).
//!
//! There is no total of points, current or maximum (B8).

pub mod combine;
pub mod function;
pub mod plan;

use plan::{BodyPlan, PARTS, Part};

/// B8: the points a hit removes from the part it lands on.
const DAMAGE: u32 = 3;

/// B38, B39: the points one reach of the healing time gives.
const REGAINED: u32 = 1;

/// B19: the blood reserve of an entity: a current number and a maximum. Its
/// species sets the maximum (C34).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Blood {
    pub current: u32,
    pub max: u32,
}

/// B9: the state of one part. Derived from its points and its maximum,
/// never saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartState {
    /// Twice its points is more than its maximum.
    Unhurt,
    /// Its points are above zero, and twice its points is its maximum or
    /// less.
    Hurt,
    /// Its points are zero.
    OutOfUse,
}

impl PartState {
    /// B4: the halves one carrier in this state gives: 1 unhurt, a half
    /// hurt, nothing out of use.
    pub(crate) fn halves(self) -> u32 {
        match self {
            Self::Unhurt => 2,
            Self::Hurt => 1,
            Self::OutOfUse => 0,
        }
    }
}

/// B2, B19: the body of one entity: the current points of each part of its
/// plan and its blood. A slot of a part its plan does not hold is never
/// read (reading 12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Body {
    points: [u32; PARTS],
    blood: Blood,
}

impl Body {
    /// B1, B19, B38: the body an entity of `plan` receives when it is
    /// created: every part of the plan and its blood at their maximum, so it
    /// is whole.
    pub fn whole(plan: BodyPlan, blood: u32) -> Self {
        let mut points = [0; PARTS];
        for planned in plan.parts() {
            points[planned.part().slot()] = planned.maximum();
        }
        Self {
            points,
            blood: Blood {
                current: blood,
                max: blood,
            },
        }
    }

    /// B19: its blood reserve.
    pub fn blood(self) -> Blood {
        self.blood
    }

    /// B2: the current points of `part`. A part `plan` does not hold
    /// crashes through `invariant!`: a rule names a part of its own plan.
    pub fn points(self, plan: BodyPlan, part: Part) -> u32 {
        if plan.planned(part).is_none() {
            ash_core::invariant!("{plan:?} holds no {part:?}")
        }
        self.points[part.slot()]
    }

    /// B9: the state of `part`, which `plan` must hold. A product that
    /// saturates is above every maximum, like the product it stands for.
    pub fn state(self, plan: BodyPlan, part: Part) -> PartState {
        let (points, maximum) = (self.points(plan, part), self.maximum(plan, part));
        if points == 0 {
            PartState::OutOfUse
        } else if points.saturating_mul(2) > maximum {
            PartState::Unhurt
        } else {
            PartState::Hurt
        }
    }

    /// B8, B10: this body after a hit on `part`, which `plan` must hold: 3
    /// points fewer, never below zero. A part out of use loses none.
    pub fn hit(self, plan: BodyPlan, part: Part) -> Self {
        let mut points = self.points;
        points[part.slot()] = self.points(plan, part).saturating_sub(DAMAGE);
        Self { points, ..self }
    }

    /// B38, B39: this body after one point regained. The point goes to the
    /// blood while the blood is below its maximum; else to the part of
    /// `plan` that misses the most points, the first in plan order among
    /// equals. A part out of use heals like any other. A whole body is
    /// unchanged.
    pub fn healed(self, plan: BodyPlan) -> Self {
        if self.blood.current < self.blood.max {
            return Self {
                blood: Blood {
                    current: self.blood.current.saturating_add(REGAINED),
                    ..self.blood
                },
                ..self
            };
        }
        let missing = |part| {
            self.maximum(plan, part)
                .saturating_sub(self.points(plan, part))
        };
        // B39: the first in plan order among equals, so a later part takes
        // the point only when it misses strictly more.
        let healed = plan.parts().iter().map(|planned| planned.part()).fold(
            None,
            |best: Option<Part>, part| match best {
                Some(best) if missing(best) >= missing(part) => Some(best),
                _ => Some(part),
            },
        );
        match healed.filter(|&part| missing(part) > 0) {
            Some(part) => {
                let mut points = self.points;
                points[part.slot()] = self.points(plan, part).saturating_add(REGAINED);
                Self { points, ..self }
            }
            None => self,
        }
    }

    /// B38: whether its blood and every part of `plan` are at their
    /// maximum.
    pub fn is_whole(self, plan: BodyPlan) -> bool {
        self.blood.current >= self.blood.max
            && plan
                .parts()
                .iter()
                .all(|planned| self.points[planned.part().slot()] >= planned.maximum())
    }

    /// B2: the maximum of points of `part`. A part `plan` does not hold
    /// crashes through `invariant!`: a rule names a part of its own plan.
    fn maximum(self, plan: BodyPlan, part: Part) -> u32 {
        match plan.planned(part) {
            Some(planned) => planned.maximum(),
            None => ash_core::invariant!("{plan:?} holds no {part:?}"),
        }
    }
}

#[cfg(test)]
mod tests;
