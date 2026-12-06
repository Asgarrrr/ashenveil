//! The outcomes of the acts of one entity, as the characters perceived
//! them.

use ash_core::entity::EntityId;
use ash_sim::perception::{ChangeKind, Outcome};
use ash_sim::world::World;

/// What `entity` did, in order: the outcome of each of its acts.
pub fn outcomes_of(world: &World, entity: EntityId) -> Vec<Outcome> {
    world
        .perceived_changes()
        .iter()
        .filter(|change| change.entity == entity)
        .filter_map(|change| match change.kind {
            ChangeKind::Act(outcome) => Some(outcome),
            ChangeKind::Death
            | ChangeKind::Condition(_)
            | ChangeKind::Disposition { .. }
            | ChangeKind::Arrival(_)
            | ChangeKind::PartState { .. }
            | ChangeKind::Bleeds(_)
            | ChangeKind::Strikes(_)
            | ChangeKind::BloodMark(_)
            | ChangeKind::Health(_) => None,
        })
        .collect()
}
