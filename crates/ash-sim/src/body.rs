//! B1, B2: the body of an entity: the current points of each part of its
//! plan and its blood reserve. Plain data in its own module (ADR 0001,
//! point 7); the rules that read it take `&Store` (ADR 0008, clause 3).
//!
//! There is no total of points, current or maximum (B8).

pub mod bleeding;
pub mod blood;
pub mod combine;
pub mod function;
pub mod mark;
pub mod plan;
pub mod wound;

use alloc::vec::Vec;

use ash_core::entity::EntityId;
use ash_core::time::Time;

use bleeding::Drain;
use blood::{Blood, Remainder};
use plan::{BodyPlan, PARTS, Part};
use wound::Wound;

use crate::combat;
use crate::death;
use crate::effect::Effect;
use crate::world::Store;

/// B8: the points a hit removes from the part it lands on.
const DAMAGE: u32 = 3;

/// B38, B39: the points one reach of the healing time gives.
const REGAINED: u32 = 1;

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

    /// B21: this body with `blood` in place of its reserve, which the loss
    /// of a bleeding leaves.
    pub fn with_blood(self, blood: Blood) -> Self {
        Self { blood, ..self }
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

/// B20, B33: what the wounds of `entity` drain at `at`: its bleeding and the
/// blood the reserve will still lose (ADR 0008, clause 3). The loss is
/// counted up to `at` first, so the hundredths it carries are the ones of
/// `at` (B21, reading 9).
pub(crate) fn drain_of(store: &Store, entity: EntityId, at: Time) -> Drain {
    Drain::of(
        store.body_plan(entity),
        store.body(entity),
        store.wounds(entity).iter().copied(),
        counted(store, entity, at),
        at,
    )
}

/// B23, reading 8: the next event of the body `body` of `plan`: the earliest
/// of a wound of `wounds` that stops and the time a whole blood point leaves
/// at the bleeding of its wounds. `None` when that body holds no event. It
/// is always later than the time `remainder` is counted to, so one body
/// never falls due twice at one time.
pub(crate) fn next_event(
    plan: BodyPlan,
    body: Body,
    wounds: &[Wound],
    remainder: Remainder,
) -> Option<Time> {
    let counted = remainder.counted();
    let bleeding = Drain::of(plan, body, wounds.iter().copied(), remainder, counted).bleeding();
    let stop = wounds
        .iter()
        .map(|wound| wound.stops())
        .filter(|&stop| stop > counted)
        .min();
    match (stop, remainder.next_point(bleeding)) {
        (Some(stop), Some(point)) => Some(stop.min(point)),
        (only, None) | (None, only) => only,
    }
}

/// B23, reading 8: the entry of the body of `entity` after the change the
/// effects of a rule leave it: due at its next event, or no entry at all.
pub(crate) fn rescheduled(
    plan: BodyPlan,
    entity: EntityId,
    body: Body,
    wounds: &[Wound],
    remainder: Remainder,
) -> Effect {
    Effect::ScheduleBody {
        entity,
        due: next_event(plan, body, wounds, remainder),
    }
}

/// B21, reading 9: the remainder of `entity` with the loss of its bleeding
/// counted up to `at`, which every change of its body counts first. No whole
/// blood point leaves here: the event of a body comes before every turn of
/// its time (B23), so a point that was due has already left, and one that
/// leaves here crashes through `invariant!`.
pub(crate) fn counted(store: &Store, entity: EntityId, at: Time) -> Remainder {
    let (plan, body) = (store.body_plan(entity), store.body(entity));
    let remainder = store.remainder(entity);
    let bleeding = Drain::of(
        plan,
        body,
        store.wounds(entity).iter().copied(),
        remainder,
        remainder.counted(),
    )
    .bleeding();
    let (blood, counted) = remainder.lost(body.blood(), bleeding, at);
    if blood != body.blood() {
        ash_core::invariant!("a blood point of {entity:?} left outside the event of its body")
    }
    counted
}

/// B21 to B23: the effects of the event of the body of `entity`, which is
/// due now, in the order B23 gives: the wounds that stop, the blood lost,
/// then the death of an entity whose blood reached zero. The loss over the
/// interval that ends now is counted before any wound of this time is
/// dropped (reading 9), and a wound that stopped leaves the store
/// (reading 7). It reads no map and no tile (B47), and draws nothing
/// (ADR 0006).
pub(crate) fn event(store: &Store, entity: EntityId) -> Vec<Effect> {
    let at = store.clock();
    let (plan, before) = (store.body_plan(entity), store.body(entity));
    let (wounds, remainder) = (store.wounds(entity), store.remainder(entity));
    // Reading 9: the bleeding of the interval is the one its wounds gave
    // when its loss was last counted.
    let during = Drain::of(
        plan,
        before,
        wounds.iter().copied(),
        remainder,
        remainder.counted(),
    );
    let (blood, remainder) = remainder.lost(before.blood(), during.bleeding(), at);
    let body = before.with_blood(blood);
    let left: Vec<Wound> = wounds
        .iter()
        .copied()
        .filter(|wound| wound.bleeds_at(at))
        .collect();
    let drain = Drain::of(plan, body, left.iter().copied(), remainder, at);
    let mut effects = Vec::new();
    if left.len() != wounds.len() {
        effects.push(Effect::StopWounds { entity, at });
    }
    effects.push(Effect::Bleed {
        entity,
        body,
        remainder,
    });
    if body.blood().current == 0 {
        // B22, B36, D5: an entity dies at the exact time its blood runs out,
        // and its last blood point and its own death are the last changes a
        // character perceives.
        effects.extend(combat::perceived_numbers(store, entity, at, body, drain));
        effects.extend(death::effects(store, entity, at, death::Cause::Blood));
        return effects;
    }
    effects.push(rescheduled(plan, entity, body, &left, remainder));
    effects.extend(combat::perceived_health(
        store,
        entity,
        at,
        (before, during),
        (body, drain),
    ));
    effects
}

#[cfg(test)]
mod tests;
