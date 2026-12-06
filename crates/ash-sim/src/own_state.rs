//! The own state of an entity: what it knows of itself, and the parameters
//! that apply to it (C39, ADR 0007).

use ash_core::entity::EntityId;
use ash_core::time::Time;

use crate::belief::Belief;
use crate::body::function::Function;
use crate::drive::Drive;
use crate::intention::{Distance, Intention};
use crate::regard::{self, MemoryOfAHarm, Regard};
use crate::species::{Parameters, Species};

/// ADR 0007, clause 1: the closed, read-only view of one entity that its
/// controller reads. It holds no world, so it gives no access by entity id
/// (clause 2): the ids it holds, a target and the ignored entities, reach
/// only what the perception answers for them. The choice writes the
/// intention and the ignored entities alone (clause 3). It does not expose
/// the contacts (C40).
pub(crate) struct OwnState<'e> {
    parameters: &'e Parameters,
    memories: &'e [MemoryOfAHarm],
    intention: Option<Intention>,
    belief: Option<Belief>,
    last_attack: Option<Time>,
    ignored: &'e [EntityId],
    strikes: bool,
}

impl<'e> OwnState<'e> {
    /// The view of the entity with `parameters`, which holds `memories`,
    /// `intention` and `belief`, made its last attack at `last_attack`,
    /// ignores `ignored` and strikes something or nothing (`strikes`).
    pub(crate) fn new(
        parameters: &'e Parameters,
        memories: &'e [MemoryOfAHarm],
        intention: Option<Intention>,
        belief: Option<Belief>,
        last_attack: Option<Time>,
        ignored: &'e [EntityId],
        strikes: bool,
    ) -> Self {
        Self {
            parameters,
            memories,
            intention,
            belief,
            last_attack,
            ignored,
            strikes,
        }
    }

    /// B15, B45: whether its body strikes anything. A body that strikes
    /// nothing holds no attack, and a rule of its choice reads that here:
    /// it is what the entity knows of itself (B33, ADR 0007, clause 1).
    pub(crate) fn strikes(&self) -> bool {
        self.strikes
    }

    /// B43, C39: the aim of its species, which no rule and no choice writes.
    /// A creature reads it (the design's Decisions).
    pub(crate) fn aim(&self) -> Option<Function> {
        self.parameters.aim
    }

    /// C21: the drives of the entity, the highest-ranked first.
    pub(crate) fn drives(&self) -> &'e [Drive] {
        &self.parameters.drives
    }

    /// C9, C12, C13: how the entity regards `species` at `now`: a threat
    /// while a memory of a harm by it lasts, its base regard otherwise.
    pub(crate) fn regard(&self, species: Species, now: Time) -> Regard {
        regard::regard(
            self.parameters.base_regard(species),
            self.memory_of_a_harm(species),
            self.parameters.memory_duration,
            now,
        )
    }

    /// C24: the alert distance of the entity. `None` for a character: it
    /// holds none (C37).
    pub(crate) fn alert_distance(&self) -> Option<Distance> {
        self.parameters.alert_distance
    }

    /// C24: the critical distance of the entity. `None` for a character: it
    /// holds none (C37).
    pub(crate) fn critical_distance(&self) -> Option<Distance> {
        self.parameters.critical_distance
    }

    /// C4: the intention the entity holds, written by its last choice.
    pub(crate) fn intention(&self) -> Option<Intention> {
        self.intention
    }

    /// C18: the belief about the target of its intention, written by the
    /// rules (C39).
    pub(crate) fn belief(&self) -> Option<Belief> {
        self.belief
    }

    /// C20: its patience. `None` for a character (C37).
    pub(crate) fn patience(&self) -> Option<u64> {
        self.parameters.patience
    }

    /// C33: its give-up time. `None` for an entity that never pursues (C34,
    /// C37).
    pub(crate) fn give_up_time(&self) -> Option<u64> {
        self.parameters.give_up_time
    }

    /// C33, C39: the time of the last attack it made, hit or miss, whatever
    /// its target, written by the rules. `None` before its first.
    pub(crate) fn last_attack(&self) -> Option<Time> {
        self.last_attack
    }

    /// C33, C39: the entities it ignores, written by its last choice.
    pub(crate) fn ignored(&self) -> &'e [EntityId] {
        self.ignored
    }

    /// C11: the memory of a harm by `species`, when the entity holds one.
    pub(crate) fn memory_of_a_harm(&self, species: Species) -> Option<MemoryOfAHarm> {
        self.memories
            .iter()
            .find(|memory| memory.species == species)
            .copied()
    }
}
