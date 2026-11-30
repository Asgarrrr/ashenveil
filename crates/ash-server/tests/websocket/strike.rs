//! A6 as a predicate on a draw, for the tests that find their token by the
//! strikes of one attacker (spec 0005, amendment 3).

use ash_core::draw::{self, Purpose};
use ash_core::entity::EntityId;

/// Whether the attack number `index` of `attacker` hits on the world of
/// `seed`: its draw leaves less than the hit chance, 70, modulo 100 (A6).
pub fn strikes(seed: u64, attacker: EntityId, index: u64) -> bool {
    draw::draw(seed, Purpose::Attack, attacker, index) % 100 < 70
}
