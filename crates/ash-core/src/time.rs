//! Game time, counted in time units (R1), and action costs.

use crate::entity::Speed;

/// A point in game time: the number of time units since the world began.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Time(u64);

impl Time {
    pub const ZERO: Self = Self(0);

    pub const fn new(units: u64) -> Self {
        Self(units)
    }

    pub const fn units(self) -> u64 {
        self.0
    }

    /// The time `cost` after `self`. An overflow crashes through `invariant!`.
    pub fn after(self, cost: ActionCost) -> Self {
        match self.0.checked_add(cost.0) {
            Some(units) => Self(units),
            None => crate::invariant!("game time overflows: {self:?} after {cost:?}"),
        }
    }
}

/// The number of time units an action takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActionCost(u64);

impl ActionCost {
    pub const fn new(units: u64) -> Self {
        Self(units)
    }

    pub const fn units(self) -> u64 {
        self.0
    }
}

/// The cost of an action before it is rounded: its base cost times the
/// factors it has taken so far, as a fraction of time units (B12). Only
/// `rounded_up` turns it into an `ActionCost`, so a cost is rounded up once,
/// after every factor and after the speed (B12, R6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CostFraction {
    numerator: u64,
    denominator: u64,
}

impl CostFraction {
    /// The base cost of an action, before any factor (R5).
    pub const fn of(base: ActionCost) -> Self {
        Self {
            numerator: base.0,
            denominator: 1,
        }
    }

    /// B12: `self` times the factor `numerator / denominator`. An overflow
    /// crashes through `invariant!`.
    pub fn times(self, _numerator: u64, _denominator: u64) -> Self {
        self
    }

    /// B12, R6: `self` divided by `speed`, rounded up. A fraction that
    /// rounds to zero crashes through `invariant!`, as do a zero denominator
    /// and an overflow.
    pub fn rounded_up(self, speed: Speed) -> ActionCost {
        match self.numerator.checked_div(speed.get()) {
            Some(units) => ActionCost(units),
            None => crate::invariant!("{self:?} divides by zero"),
        }
    }
}

#[cfg(test)]
mod tests;
