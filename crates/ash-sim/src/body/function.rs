//! B3, B4: the functions a part carries, and the value a body gives each of
//! them.

use alloc::vec::Vec;

use crate::body::Body;
use crate::body::plan::BodyPlan;

/// B3: the six functions of this version. A function named "hold" waits for
/// the items design.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Function {
    /// B13: an entity dies when its value is nothing.
    Live,
    /// B14: it divides the cost of a move.
    Walk,
    /// B15: it divides the cost of an attack.
    Strike,
    /// B16: it multiplies the sight reach.
    See,
    /// B17: what the body lost of it raises every cost.
    Think,
    /// B18: it divides the bleeding.
    Retain,
}

/// The number of functions: one slot each in a set of carried functions.
pub const FUNCTIONS: usize = 6;

impl Function {
    /// Every function, in the order of B3.
    pub const ALL: [Self; FUNCTIONS] = [
        Self::Live,
        Self::Walk,
        Self::Strike,
        Self::See,
        Self::Think,
        Self::Retain,
    ];

    /// Its slot in a set of carried functions. A `match`, never a cast
    /// (`.claude/rules/sim.md`).
    fn slot(self) -> usize {
        match self {
            Self::Live => 0,
            Self::Walk => 1,
            Self::Strike => 2,
            Self::See => 3,
            Self::Think => 4,
            Self::Retain => 5,
        }
    }
}

/// B2, B34: the set of functions one part carries. A fixed size: what
/// travels to a character is bounded by the functions, never by a length a
/// reader chooses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Carried([bool; FUNCTIONS]);

impl Carried {
    /// The set holding each function of `functions`.
    pub(crate) fn of(functions: &[Function]) -> Self {
        let mut held = [false; FUNCTIONS];
        for function in functions {
            held[function.slot()] = true;
        }
        Self(held)
    }

    /// Whether it carries `function`.
    pub fn holds(self, function: Function) -> bool {
        self.0[function.slot()]
    }

    /// Whether it carries each function, in the order of `Function::ALL`:
    /// what a character perceives of the part (B34).
    pub fn slots(self) -> [bool; FUNCTIONS] {
        self.0
    }
}

/// B4, reading 3: the value of one function of a body, a fraction of
/// integers over twice the count of its carriers: no float reaches a rule
/// (`.claude/rules/sim.md`). Nothing is a numerator of zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Value {
    numerator: u32,
    denominator: u32,
}

impl Value {
    pub fn numerator(self) -> u32 {
        self.numerator
    }

    pub fn denominator(self) -> u32 {
        self.denominator
    }

    /// B13, B15: whether the body lost the function altogether.
    pub fn is_nothing(self) -> bool {
        self.numerator == 0
    }
}

/// B4: the halves one carrier gives, by its state (B9): 2 unhurt, 1 hurt,
/// none out of use. Halves, so a value stays a fraction of integers.
const HALVES: u32 = 2;

/// B4, B12: the value `body` gives `function` under `plan`: the halves of
/// each carrier, combined as the plan states, over twice the count of the
/// carriers (reading 3). A function of the plan with no carrier crashes
/// through `invariant!` (B5).
pub fn value(plan: BodyPlan, body: Body, function: Function) -> Value {
    let halves: Vec<u32> = plan
        .parts()
        .iter()
        .filter(|planned| planned.carries().holds(function))
        .map(|planned| body.state(plan, planned.part()).halves())
        .collect();
    let numerator = plan.combine(function).numerator(&halves);
    let Ok(carriers) = u32::try_from(halves.len()) else {
        ash_core::invariant!(
            "{} carriers of {function:?} outnumber a count",
            halves.len()
        )
    };
    match carriers.checked_mul(HALVES) {
        Some(denominator) => Value {
            numerator,
            denominator,
        },
        None => ash_core::invariant!("{carriers} carriers of {function:?} overflow a denominator"),
    }
}

#[cfg(test)]
mod tests;
