//! B4: how the carriers of one function of a plan combine into its value.

/// B4: how a plan combines the values of the carriers of one function. Each
/// function of a plan states its own (reading 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Combine {
    /// The lowest value among its carriers.
    AllOfThem,
    /// The highest value among its carriers. No plan of this version uses
    /// it; B4 states the three.
    AnyOfThem,
    /// The mean of the values of its carriers.
    AShareEach,
}

impl Combine {
    /// B4, reading 3: the numerator of the value of a function whose
    /// carriers give `halves` halves each, over the denominator twice their
    /// count. The lowest and the highest are scaled to that denominator, so
    /// the three combines share it. No carrier at all, or an overflow,
    /// crashes through `invariant!` (B5).
    pub(crate) fn numerator(self, halves: &[u32]) -> u32 {
        if halves.is_empty() {
            ash_core::invariant!("a function with no carrier combines nothing")
        }
        let picked = match self {
            Self::AllOfThem => halves.iter().copied().min(),
            Self::AnyOfThem => halves.iter().copied().max(),
            Self::AShareEach => {
                return halves
                    .iter()
                    .fold(0, |sum, &half| match sum.checked_add(half) {
                        Some(sum) => sum,
                        None => {
                            ash_core::invariant!("the halves of {} carriers overflow", halves.len())
                        }
                    });
            }
        };
        let (Some(picked), Ok(carriers)) = (picked, u32::try_from(halves.len())) else {
            ash_core::invariant!("{} carriers combine into no value", halves.len())
        };
        match picked.checked_mul(carriers) {
            Some(numerator) => numerator,
            None => ash_core::invariant!("{picked} halves over {carriers} carriers overflows"),
        }
    }
}

#[cfg(test)]
mod tests;
