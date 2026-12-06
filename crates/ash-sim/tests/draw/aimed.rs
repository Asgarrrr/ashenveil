//! B43, B44 and B46 as a predicate on a draw, for the tests that find their
//! seed by the part the being hostile by nature names. Sibling of
//! `draw/location.rs`.

use core::num::NonZeroU64;

use ash_core::draw::{self, Purpose};
use ash_core::entity::EntityId;
use ash_sim::body::plan::Part;

/// B6, B44: the parts that carry live, in plan order, in both plans.
const LIVE: [Part; 2] = [Part::Head, Part::Torso];

/// B43, B44, B46: the part the aim draw number `index` of `creature`, which
/// aims at live, names on the world of `seed`. A living body holds both
/// carriers of live in use (B13), so each attack on one draws once, and
/// `index` counts those attacks, hit or miss.
pub fn aims_at(seed: u64, creature: EntityId, index: u64) -> Part {
    let two = NonZeroU64::new(2).expect("2 is not zero");
    let drawn = draw::below(draw::draw(seed, Purpose::Aim, creature, index), two);
    match drawn {
        0 => LIVE[0],
        _ => LIVE[1],
    }
}
