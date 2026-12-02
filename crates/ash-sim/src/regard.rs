//! Regard: how an entity stands toward a species (C9), and the memory of a
//! harm that makes a species a threat (C10 to C12).

use ash_core::time::Time;

use crate::species::Species;

/// C9: how an entity stands toward a species. Indifferent is the default.
/// Prey and rival wait for the drive that reads them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Regard {
    /// The entity does not react.
    Indifferent,
    /// A species the entity fights.
    Threat,
}

/// C11: what an entity keeps of an attack on it, hit or miss. It holds at
/// most one per species, and recognizes no individual. Until spec 0005, S8,
/// it lasts for good.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MemoryOfAHarm {
    /// The species of the attacker.
    pub(crate) species: Species,
    /// The time of the last harm by that species. Spec 0005, S8 reads it.
    pub(crate) time: Time,
}

/// C12: the regard toward a species, from the base regard toward it and the
/// memory of a harm by it: while the memory lasts, the species is a threat.
pub(crate) fn regard(base: Regard, memory: Option<MemoryOfAHarm>) -> Regard {
    match memory {
        Some(_) => Regard::Threat,
        None => base,
    }
}
