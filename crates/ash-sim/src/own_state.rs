//! The own state of an entity: what it knows of itself, and the parameters
//! that apply to it (C39, ADR 0007).

use crate::belief::Belief;
use crate::drive::Drive;
use crate::intention::{Distance, Intention};
use crate::regard::{self, MemoryOfAHarm, Regard};
use crate::species::{Parameters, Species};

/// ADR 0007, clause 1: the closed, read-only view of one entity that its
/// controller reads. It holds no world and no id, so it gives no access by
/// entity id (clause 2). The choice writes the intention alone (clause 3).
pub(crate) struct OwnState<'e> {
    parameters: &'e Parameters,
    memories: &'e [MemoryOfAHarm],
    intention: Option<Intention>,
    belief: Option<Belief>,
}

impl<'e> OwnState<'e> {
    /// The view of the entity with `parameters`, which holds `memories` and
    /// `intention` and `belief`.
    pub(crate) fn new(
        parameters: &'e Parameters,
        memories: &'e [MemoryOfAHarm],
        intention: Option<Intention>,
        belief: Option<Belief>,
    ) -> Self {
        Self {
            parameters,
            memories,
            intention,
            belief,
        }
    }

    /// C21: the drives of the entity, the highest-ranked first.
    pub(crate) fn drives(&self) -> &'e [Drive] {
        &self.parameters.drives
    }

    /// C9, C12: how the entity regards `species`: a threat while it
    /// remembers a harm by it, its base regard otherwise.
    pub(crate) fn regard(&self, species: Species) -> Regard {
        regard::regard(
            self.parameters.base_regard(species),
            self.memory_of_a_harm(species),
        )
    }

    /// C24: the alert distance of the entity. `None` for a character: it
    /// holds none (C37).
    #[expect(dead_code, reason = "spec 0005, S6: the offer of a warn reads it")]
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

    /// C11: the memory of a harm by `species`, when the entity holds one.
    pub(crate) fn memory_of_a_harm(&self, species: Species) -> Option<MemoryOfAHarm> {
        self.memories
            .iter()
            .find(|memory| memory.species == species)
            .copied()
    }
}
