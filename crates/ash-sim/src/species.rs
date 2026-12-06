//! Species: the kinds of entity, and the parameters each gives an entity
//! when it is created (C2, C34).

use core::num::NonZeroU64;

use ash_core::entity::Speed;

use crate::body::function::Function;
use crate::body::plan::BodyPlan;
use crate::drive::Drive;
use crate::intention::Distance;
use crate::regard::{Duration, Regard};
use crate::sense::Sight;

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
    /// has speed 1, so a character can flee it.
    pub fn parameters(self) -> Parameters {
        // B1, B6, B19, B38: the characters are the biped, both creatures the
        // quadruped; the blood maxima and the healing times are B6 and B38.
        let (speed, body_plan, blood, healing_time) = match self {
            Self::Character => (1, BodyPlan::Biped, 20, 200),
            Self::BeingHostileByNature => (1, BodyPlan::Quadruped, 16, 20),
            Self::NeutralCreature => (2, BodyPlan::Quadruped, 16, 20),
        };
        // C34, C35, C37: the being hostile by nature pursues and has no band,
        // the neutral creature warns and holds its place, a character has no
        // distance.
        let (alert_distance, critical_distance) = match self {
            Self::Character => (None, None),
            Self::BeingHostileByNature => (Some(Distance::new(6, 8)), Some(Distance::new(6, 8))),
            Self::NeutralCreature => (Some(Distance::new(3, 4)), Some(Distance::new(1, 1))),
        };
        // C14, C17, C20, C33, C34, C37: a character perceives the whole map
        // and holds no patience. Only the being hostile by nature pursues,
        // so only it has a give-up time.
        let (sight, patience, give_up_time) = match self {
            Self::Character => (Sight::WholeMap, None, None),
            Self::BeingHostileByNature => (Sight::Reach(8), Some(600), Some(800)),
            Self::NeutralCreature => (Sight::Reach(6), Some(200), None),
        };
        // C34, spec 0005, S8, amendment 3: C34 and C37 give no duration to
        // the being hostile by nature and the characters, and every attack
        // still leaves a memory in them, so theirs never fades.
        let memory_duration = match self {
            Self::Character | Self::BeingHostileByNature => Duration::NeverFades,
            Self::NeutralCreature => Duration::TimeUnits(20_000),
        };
        // B43, B44: the being hostile by nature aims at live; the neutral
        // creature has none. A character has none either: its player names
        // the part of each aimed attack (B26).
        let aim = match self {
            Self::BeingHostileByNature => Some(Function::Live),
            Self::Character | Self::NeutralCreature => None,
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
            body_plan,
            blood,
            healing_time,
            aim,
            regards,
            memory_duration,
            alert_distance,
            critical_distance,
            sight,
            patience,
            give_up_time,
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
    /// B1: the body plan of its species, which its body follows.
    pub(crate) body_plan: BodyPlan,
    /// B19: its maximum of blood, all of which it has when it is created.
    pub(crate) blood: u32,
    /// H2, B38: the waiting that gives it one point.
    pub(crate) healing_time: NonZeroU64,
    /// B43: the function whose carriers it names when it attacks. `None`
    /// when it names none.
    pub(crate) aim: Option<Function>,
    /// C9: its base regard toward each species, by rank.
    pub(crate) regards: [Regard; SPECIES],
    /// C13: how long a memory of a harm lasts in it.
    pub(crate) memory_duration: Duration,
    /// C24: the distance at which it starts to answer a threat.
    pub(crate) alert_distance: Option<Distance>,
    /// C24: the distance at which it sets out to attack a threat.
    pub(crate) critical_distance: Option<Distance>,
    /// C14, C17: what it perceives of the other entities.
    pub(crate) sight: Sight,
    /// C20: the age, in time units, beyond which a belief ends its
    /// intention. `None` for a character (C37).
    pub(crate) patience: Option<u64>,
    /// C33: the time, in time units, after which a pursuit with no attack
    /// on its target is fruitless. `None` for an entity that never pursues:
    /// the neutral creature and a character (C34, C37).
    pub(crate) give_up_time: Option<u64>,
    /// C21: its drives, the highest-ranked first.
    pub(crate) drives: [Drive; 2],
}

impl Parameters {
    /// C2: these parameters, with an individual speed.
    pub fn with_speed(self, speed: Speed) -> Self {
        Self { speed, ..self }
    }

    /// C2, B1: these parameters, with an individual body plan.
    pub fn with_body_plan(self, body_plan: BodyPlan) -> Self {
        Self { body_plan, ..self }
    }

    /// C2, C14: these parameters, with an individual sight reach, in tiles.
    pub fn with_sight_reach(self, reach: u32) -> Self {
        Self {
            sight: Sight::Reach(reach),
            ..self
        }
    }

    /// C2, C33: these parameters, with an individual give-up time, in time
    /// units.
    pub fn with_give_up_time(self, give_up_time: u64) -> Self {
        Self {
            give_up_time: Some(give_up_time),
            ..self
        }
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
