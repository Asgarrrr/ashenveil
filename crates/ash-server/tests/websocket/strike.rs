//! A6 as a predicate on a draw, for the tests that find their token by the
//! strikes of one attacker.

use core::num::NonZeroU64;

use ash_core::draw::{self, Purpose};
use ash_core::entity::EntityId;

/// A6: an attack hits when its draw, mapped to one of 100 values, leaves
/// less than 70.
const PERCENT: NonZeroU64 = NonZeroU64::new(100).expect("100 is not zero");
const HIT_CHANCE: u64 = 70;

/// Whether the attack number `index` of `attacker` hits on the world of
/// `seed` (A6, C42).
pub fn strikes(seed: u64, attacker: EntityId, index: u64) -> bool {
    draw::below(draw::draw(seed, Purpose::Attack, attacker, index), PERCENT) < HIT_CHANCE
}
