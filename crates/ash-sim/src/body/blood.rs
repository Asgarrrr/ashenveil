//! B19, B21: the blood reserve of an entity and the loss a bleeding drains
//! from it. Plain data in its own module (ADR 0001, point 7).

use ash_core::time::Time;

use crate::body::bleeding::{self, Bleeding};

/// B19: the blood reserve of an entity: a current number and a maximum. Its
/// species sets the maximum (C34).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Blood {
    pub current: u32,
    pub max: u32,
}

/// B21: what the bleeding of an entity drained short of a whole blood point,
/// in hundredths of a point, and the time up to which its loss is counted.
/// Saved state (C39): the loss is counted again from that time whenever the
/// bleeding changes (reading 9), which keeps the result the same at any step
/// size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Remainder {
    hundredths: u64,
    counted: Time,
}

impl Remainder {
    /// The remainder of an entity created at `at`: nothing drained yet.
    pub fn none_at(at: Time) -> Self {
        Self {
            hundredths: 0,
            counted: at,
        }
    }

    /// B21: the time up to which its loss is counted.
    pub fn counted(self) -> Time {
        self.counted
    }

    /// B21, B33: the hundredths of a blood point drained short of a whole
    /// one at that time. Below one point, so a reserve never owes a point
    /// no event took (reading 8).
    pub fn hundredths(self) -> u64 {
        self.hundredths
    }

    /// B21: `blood` and this remainder after the loss of `bleeding` from the
    /// time this remainder is counted up to `at`. A point leaves the reserve
    /// as soon as it is whole, and the remainder stays below one point. A
    /// time before the counted one crashes through `invariant!`.
    pub fn lost(self, blood: Blood, bleeding: Bleeding, at: Time) -> (Blood, Self) {
        let Some(elapsed) = at.units().checked_sub(self.counted.units()) else {
            ash_core::invariant!(
                "a loss up to {at:?} follows one counted to {:?}",
                self.counted
            )
        };
        let drained = bleeding
            .per_hundred()
            .checked_mul(elapsed)
            .and_then(|drained| drained.checked_add(self.hundredths));
        let Some(drained) = drained else {
            ash_core::invariant!("the loss of {bleeding:?} over {elapsed} time units overflows")
        };
        let (Some(points), Some(hundredths)) = (
            drained.checked_div(bleeding::OVER),
            drained.checked_rem(bleeding::OVER),
        ) else {
            ash_core::invariant!("a blood point holds no {} hundredths", bleeding::OVER)
        };
        // A loss above the whole reserve empties it: the entity dies then
        // (B22), and no reserve goes below zero.
        let Ok(current) = u32::try_from(u64::from(blood.current).saturating_sub(points)) else {
            ash_core::invariant!("a reserve under {} is no blood", blood.current)
        };
        (
            Blood { current, ..blood },
            Self {
                hundredths,
                counted: at,
            },
        )
    }

    /// B21, reading 8: the time the next whole blood point leaves the
    /// reserve at `bleeding`; none when nothing bleeds. It is always later
    /// than the time this remainder is counted to, so a body event never
    /// falls due twice at one time.
    pub fn next_point(self, bleeding: Bleeding) -> Option<Time> {
        let rate = bleeding.per_hundred();
        if bleeding.is_nothing() {
            return None;
        }
        let Some(needed) = bleeding::OVER.checked_sub(self.hundredths) else {
            ash_core::invariant!(
                "a remainder of {} hundredths is a whole point",
                self.hundredths
            )
        };
        // The point leaves as soon as it is whole, so the time units that
        // bring the remainder there are rounded up.
        let elapsed = needed
            .checked_add(rate)
            .and_then(|up| up.checked_sub(1))
            .and_then(|up| up.checked_div(rate));
        let next = elapsed.and_then(|elapsed| self.counted.units().checked_add(elapsed));
        match next {
            Some(units) => Some(Time::new(units)),
            None => ash_core::invariant!("the next blood point of {bleeding:?} leaves past time"),
        }
    }
}

#[cfg(test)]
mod tests;
