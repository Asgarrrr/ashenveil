//! B25 and B46 as a predicate on a draw, for the tests that find their
//! token by the part a hit of one attacker lands on. Sibling of
//! `websocket/strike.rs`.

use ash_core::draw::{self, Purpose};
use ash_core::entity::EntityId;
use ash_sim::body::plan::{BodyPlan, Part};

/// B25, B46: the part the hit number `index` of `attacker` lands on, in a
/// target of `plan`, on the world of `seed`. Only a hit draws a location,
/// so `index` counts the hits of `attacker`, never its attacks: `strikes`
/// of `websocket/strike.rs` gives which attacks hit.
pub fn lands_on(seed: u64, attacker: EntityId, index: u64, plan: BodyPlan) -> Part {
    let drawn = draw::draw(seed, Purpose::HitLocation, attacker, index);
    plan.part_of_a_hit(draw::below(drawn, plan.total_weight()))
}
