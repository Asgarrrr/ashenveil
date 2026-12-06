//! B3, B4: the functions a part carries, and the value a body gives each of
//! them.

use alloc::vec::Vec;

use ash_core::time::CostFraction;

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

/// B14: the factor a body with no walk pays for a move: it crawls. It is
/// also the cap of the factor of a walk that is worth less (reading 5).
const CRAWL: u64 = 5;

/// B17: what a whole body gives of think, in the halves of its value, so
/// `2 - think` leaves a whole body's cost unchanged (reading 4).
const WHOLE_THINK: u64 = 2;

/// B12, reading 4: a factor the body of an entity applies to a cost, as a
/// fraction of time units. It is the one path from the value of a function
/// to a cost, so no call site transposes a numerator and a denominator
/// (spec 0008, S1 report, item 6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Factor {
    numerator: u64,
    denominator: u64,
}

impl Factor {
    /// B12: `cost` times this factor, still unrounded: the rounding comes
    /// once, after every factor and after the speed (B12, R6).
    pub(crate) fn applied_to(self, cost: CostFraction) -> CostFraction {
        cost.times(self.numerator, self.denominator)
    }
}

/// B14, reading 5: the factor walk applies to the cost of a move: the
/// smaller of the inverse of walk and the crawl. A body with no walk crawls,
/// so no inverse of nothing divides. The cap is on the factor, not on the
/// cost, so it composes with every other factor (reading 5).
pub(crate) fn walk(plan: BodyPlan, body: Body) -> Factor {
    let walk = value(plan, body, Function::Walk);
    let (numerator, denominator) = (u64::from(walk.numerator()), u64::from(walk.denominator()));
    let Some(crawling) = numerator.checked_mul(CRAWL) else {
        ash_core::invariant!("the walk {walk:?} overflows the crawl")
    };
    if denominator > crawling {
        return Factor {
            numerator: CRAWL,
            denominator: 1,
        };
    }
    Factor {
        numerator: denominator,
        denominator: numerator,
    }
}

/// B15: the factor strike applies to the cost of an attack: the inverse of
/// strike. The rules offer no attack to a body that strikes nothing (B15,
/// B45), so a value of nothing prices no attack and crashes through
/// `invariant!`.
pub(crate) fn strike(plan: BodyPlan, body: Body) -> Factor {
    let strike = value(plan, body, Function::Strike);
    if strike.is_nothing() {
        ash_core::invariant!("a body that strikes nothing prices no attack")
    }
    Factor {
        numerator: u64::from(strike.denominator()),
        denominator: u64::from(strike.numerator()),
    }
}

/// B17, reading 4: the factor think applies to every cost, the wait and the
/// warn included: `2 - think`, the share of think the body lost added to
/// one. A hurt head costs half more.
pub(crate) fn think(plan: BodyPlan, body: Body) -> Factor {
    let think = value(plan, body, Function::Think);
    let denominator = u64::from(think.denominator());
    let (Some(whole), numerator) = (
        denominator.checked_mul(WHOLE_THINK),
        u64::from(think.numerator()),
    ) else {
        ash_core::invariant!("the think {think:?} overflows a factor")
    };
    match whole.checked_sub(numerator) {
        Some(numerator) => Factor {
            numerator,
            denominator,
        },
        None => ash_core::invariant!("the think {think:?} is worth more than a whole body's"),
    }
}

/// B15, B45: whether `body` can strike under `plan`. The rules offer no
/// attack to a body that cannot, a move of a character into a hostile
/// creature is then a bump (A1), and a hostile creature that cannot strike
/// cannot attack (B45, H9).
pub(crate) fn strikes(plan: BodyPlan, body: Body) -> bool {
    !value(plan, body, Function::Strike).is_nothing()
}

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
