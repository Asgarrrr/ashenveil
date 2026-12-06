//! The current points of one part of a body, as the entity it belongs to
//! reads them (B2, B33). A test that mounts it mounts `world/duel.rs` too.

use ash_core::entity::EntityId;
use ash_sim::body::plan::Part;
use ash_sim::world::World;

use crate::duel::own;

/// B2, B33: the current points of `part` of `entity`, which reads its own
/// numbers. A part its plan does not hold fails by assertion.
#[track_caller]
pub fn points(world: &World, entity: EntityId, part: Part) -> u32 {
    match own(world, entity).body.part(part) {
        Some(points) => points.current,
        None => panic!("the plan of {entity:?} holds no {part:?}"),
    }
}
