//! Species: the kinds of entity, and the parameters each gives an entity
//! when it is created (C2, C34).

use core::num::NonZeroU64;

use ash_core::entity::Speed;

use crate::drive::Drive;
use crate::regard::Regard;

/// C2: a kind of entity. The characters are one species.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Species {
    /// The entities that players control (C37).
    Character,
    /// The creature whose base regard toward the characters is threat (C35).
    BeingHostileByNature,
    /// The creature that regards every species as indifferent until it
    /// remembers a harm (C34).
    NeutralCreature,
}

/// The number of species: one base regard each.
const SPECIES: usize = 3;

impl Species {
    /// The rank of this species among the base regards of an entity.
    fn rank(self) -> usize {
        match self {
            Self::Character => 0,
            Self::BeingHostileByNature => 1,
            Self::NeutralCreature => 2,
        }
    }

    /// C2, C34: the parameters an entity of this species receives when it
    /// is created. Provisional numbers. C36: the being hostile by nature
    /// keeps speed 2 until its pursuit (spec 0005, S4).
    pub fn parameters(self) -> Parameters {
        let (speed, hit_points, healing_time) = match self {
            Self::Character => (1, 10, 1000),
            Self::BeingHostileByNature | Self::NeutralCreature => (2, 6, 100),
        };
        let mut regards = [Regard::Indifferent; SPECIES];
        if self == Self::BeingHostileByNature {
            regards[Self::Character.rank()] = Regard::Threat;
        }
        let Some(healing_time) = NonZeroU64::new(healing_time) else {
            ash_core::invariant!("{self:?} has no healing time")
        };
        Parameters {
            species: self,
            speed: Speed::new(speed),
            hit_points,
            healing_time,
            regards,
            drives: [Drive::AnswerAThreat, Drive::Roam],
        }
    }
}

/// C2, C39: the parameters of one entity, its own copy of those of its
/// species. Set when it is created; no rule and no choice changes them,
/// nor a change of controller (ADR 0007, clause 6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Parameters {
    pub(crate) species: Species,
    /// R6: the divisor of its base costs.
    pub(crate) speed: Speed,
    /// A7: its maximum hit points, all of which it has when it is created.
    pub(crate) hit_points: u32,
    /// H2: the waiting that gives it one hit point.
    pub(crate) healing_time: NonZeroU64,
    /// C9: its base regard toward each species, by rank.
    pub(crate) regards: [Regard; SPECIES],
    /// C21: its drives, the highest-ranked first.
    pub(crate) drives: [Drive; 2],
}

impl Parameters {
    /// C2: these parameters, with an individual speed.
    pub fn with_speed(self, speed: Speed) -> Self {
        Self { speed, ..self }
    }

    /// C2, C9: these parameters, with an individual base regard toward
    /// `species`.
    pub fn with_regard(mut self, species: Species, regard: Regard) -> Self {
        self.regards[species.rank()] = regard;
        self
    }

    /// C9: the base regard toward `species`, whatever the entity remembers.
    pub(crate) fn base_regard(&self, species: Species) -> Regard {
        self.regards[species.rank()]
    }
}
