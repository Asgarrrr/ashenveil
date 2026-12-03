//! THROWAWAY PROTOTYPE of docs/plans/0010: the smallest body with parts and
//! wounds. No design backs it: it exists to measure what the code resists.
//!
//! A body has four parts. A hit that leaves its target alive wounds one
//! part, chosen by a keyed draw. A wounded arm halves the hit chance of its
//! owner; a wounded leg doubles the cost of its moves.

/// One part of a body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Head,
    Torso,
    Arm,
    Leg,
}

impl Part {
    /// Every part, in the order a location draw maps to.
    pub const ALL: [Self; 4] = [Self::Head, Self::Torso, Self::Arm, Self::Leg];

    fn rank(self) -> usize {
        match self {
            Self::Head => 0,
            Self::Torso => 1,
            Self::Arm => 2,
            Self::Leg => 3,
        }
    }
}

/// The wounds of one body: whether each part is wounded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Body {
    wounded: [bool; Part::ALL.len()],
}

impl Body {
    /// A body with no wound.
    pub const WHOLE: Self = Self {
        wounded: [false; Part::ALL.len()],
    };

    pub fn is_wounded(self, part: Part) -> bool {
        self.wounded[part.rank()]
    }

    /// This body, with `part` wounded.
    pub(crate) fn wounded(mut self, part: Part) -> Self {
        self.wounded[part.rank()] = true;
        self
    }
}
