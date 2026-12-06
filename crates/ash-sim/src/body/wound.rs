//! B11, B20: a wound, what a hit opens on the part it lands on. It bleeds
//! for a time from its hit, then stops by itself. Plain data in its own
//! module (ADR 0001, point 7).

use ash_core::time::Time;

use crate::body::plan::Part;

/// B20: the time units a wound bleeds from its hit before it stops.
const BLEEDS_FOR: u64 = 300;

/// B11, B20: one wound: the part it opened on and the time of its hit. A
/// wound that stopped is dropped, so a saved wound is one that bleeds
/// (reading 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wound {
    part: Part,
    opened: Time,
}

impl Wound {
    /// B7, B11: the wound a hit on `part` at `at` opens. A hit on a part out
    /// of use opens one too (B10).
    pub fn opened(part: Part, at: Time) -> Self {
        Self { part, opened: at }
    }

    /// B11: the part it opened on, which its body's plan holds.
    pub fn part(self) -> Part {
        self.part
    }

    /// B20: the time it stops by itself, 300 time units after its hit. A
    /// stop past the last time crashes through `invariant!`.
    pub fn stops(self) -> Time {
        match self.opened.units().checked_add(BLEEDS_FOR) {
            Some(units) => Time::new(units),
            None => ash_core::invariant!("the wound opened at {:?} stops past time", self.opened),
        }
    }

    /// B20, reading 10: whether it bleeds at `at`: from its hit, and until
    /// it stops. The interval is half-open, so a wound opened at zero drains
    /// its last point at 300, at the same time as its stop.
    pub fn bleeds_at(self, at: Time) -> bool {
        self.opened <= at && at < self.stops()
    }

    /// B33: the time units it will still bleed after `at`; none once it has
    /// stopped.
    pub fn bleeds_for(self, at: Time) -> u64 {
        if !self.bleeds_at(at) {
            return 0;
        }
        match self.stops().units().checked_sub(at.units()) {
            Some(units) => units,
            None => ash_core::invariant!(
                "the wound opened at {:?} stopped before {at:?}",
                self.opened
            ),
        }
    }
}

#[cfg(test)]
mod tests;
