//! The own state of an entity: what it knows of itself, and the parameters
//! that apply to it (C39, ADR 0007).

use crate::drive::Drive;
use crate::regard::{self, MemoryOfAHarm, Regard};
use crate::species::{Parameters, Species};

/// ADR 0007, clause 1: the closed, read-only view of one entity that its
/// controller reads. It holds no world and no id, so it gives no access by
/// entity id (clause 2). No choice writes any of its fields yet (clause 3).
pub(crate) struct OwnState<'e> {
    parameters: &'e Parameters,
    memories: &'e [MemoryOfAHarm],
}

impl<'e> OwnState<'e> {
    /// The view of the entity with `parameters`, which holds `memories`.
    pub(crate) fn new(parameters: &'e Parameters, memories: &'e [MemoryOfAHarm]) -> Self {
        Self {
            parameters,
            memories,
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

    /// C11: the memory of a harm by `species`, when the entity holds one.
    pub(crate) fn memory_of_a_harm(&self, species: Species) -> Option<MemoryOfAHarm> {
        self.memories
            .iter()
            .find(|memory| memory.species == species)
            .copied()
    }
}
