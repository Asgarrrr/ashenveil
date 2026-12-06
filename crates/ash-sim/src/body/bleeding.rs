//! B20: the bleeding of an entity: the blood it loses per 100 time units,
//! one for each wound that bleeds, divided by its value of retain (B18).
//! Plain data in its own module (ADR 0001, point 7).

use ash_core::time::Time;

use crate::body::Body;
use crate::body::blood::Remainder;
use crate::body::function::{self, Function};
use crate::body::plan::BodyPlan;
use crate::body::wound::Wound;

/// B20, reading 6: the time units a bleeding counts its blood over. It is
/// also the hundredths of a blood point that a bleeding of 1 drains in one
/// time unit: the two numbers are the same, so one integer serves the
/// display of B33 and the accumulation of B21.
pub const OVER: u64 = 100;

/// B20: the blood an entity loses per `OVER` time units.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Bleeding(u64);

impl Bleeding {
    /// B33: the blood it drains per `OVER` time units, which is also the
    /// hundredths of a point it drains per time unit (reading 6).
    pub fn per_hundred(self) -> u64 {
        self.0
    }

    /// B34: whether the body bleeds at all.
    pub fn is_nothing(self) -> bool {
        self.0 == 0
    }
}

/// B20, B33: what the wounds of a body drain: its bleeding, and the blood
/// they will still drain at its present value of retain. Derived from the
/// wounds and the body, never saved (F6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Drain {
    bleeding: Bleeding,
    still: u32,
}

impl Drain {
    /// B18, B20, B33: what the wounds of `wounds` that bleed at `at` drain
    /// from a body of `plan`: one blood per `OVER` time units each, divided
    /// by the value of retain that `body` gives. `remainder` is the
    /// hundredths the body carries at `at`, which join what the wounds have
    /// left to drain (B21). A remainder counted to another time crashes
    /// through `invariant!`: every rule counts the loss up to its own time
    /// first (reading 9).
    pub(crate) fn of(
        plan: BodyPlan,
        body: Body,
        wounds: impl IntoIterator<Item = Wound>,
        remainder: Remainder,
        at: Time,
    ) -> Self {
        if remainder.counted() != at {
            ash_core::invariant!(
                "a drain at {at:?} reads a remainder counted to {:?}",
                remainder.counted()
            )
        }
        let per_wound = per_wound(plan, body);
        let (wounds, units) = wounds.into_iter().filter(|wound| wound.bleeds_at(at)).fold(
            (0_u64, 0_u64),
            |(wounds, units), wound| {
                let (Some(wounds), Some(units)) = (
                    wounds.checked_add(1),
                    units.checked_add(wound.bleeds_for(at)),
                ) else {
                    ash_core::invariant!("the wounds of one body outnumber a count")
                };
                (wounds, units)
            },
        );
        let (Some(bleeding), Some(hundredths)) =
            (wounds.checked_mul(per_wound), units.checked_mul(per_wound))
        else {
            ash_core::invariant!("{wounds} wounds at {per_wound} hundredths overflow")
        };
        let Some(still) = hundredths
            .checked_add(remainder.hundredths())
            .and_then(|hundredths| hundredths.checked_div(OVER))
        else {
            ash_core::invariant!("a bleeding counts no blood over {OVER} time units")
        };
        let Ok(still) = u32::try_from(still) else {
            ash_core::invariant!("{still} blood outnumbers a reserve")
        };
        Self {
            bleeding: Bleeding(bleeding),
            still,
        }
    }

    /// B20, B33: the blood the body loses per `OVER` time units.
    pub fn bleeding(self) -> Bleeding {
        self.bleeding
    }

    /// B33: the whole blood points the reserve will still lose at its
    /// present value of retain: what its wounds have left to drain plus the
    /// hundredths the body already carries (B21). The player subtracts this
    /// number from its blood, so a point the two make together counts.
    pub fn still(self) -> u32 {
        self.still
    }

    /// B34: whether the body bleeds, the sign every other character
    /// perceives.
    pub fn bleeds(self) -> bool {
        !self.bleeding.is_nothing()
    }
}

/// B18, B20, reading 6: the hundredths of a blood point one wound drains per
/// time unit: one blood per `OVER` time units divided by the value of
/// retain, which trades the numerator and the denominator of the fraction. A
/// value of retain that makes it fractional crashes through `invariant!`, so
/// a plan that a later version adds fails `cargo xtask verify` instead.
fn per_wound(plan: BodyPlan, body: Body) -> u64 {
    let retain = function::value(plan, body, Function::Retain);
    let (numerator, denominator) = (
        u64::from(retain.numerator()),
        u64::from(retain.denominator()),
    );
    let (Some(per_wound), Some(0)) = (
        denominator.checked_div(numerator),
        denominator.checked_rem(numerator),
    ) else {
        ash_core::invariant!(
            "a retain of {numerator} over {denominator} makes the bleeding of {plan:?} fractional"
        )
    };
    per_wound
}

#[cfg(test)]
mod tests;
