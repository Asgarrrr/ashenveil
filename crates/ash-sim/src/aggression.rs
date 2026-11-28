//! The aggression: the controller of a hostile creature (A13, A14).

use ash_core::entity::EntityId;
use ash_core::rng::Rng;

use crate::action::{Action, Offer};
use crate::perception::Perception;
use crate::wander;

/// The action `creature` chooses among `offers`, read on what it perceives
/// alone (ADR 0001, point 4). Returns the RNG state after the draw and
/// leaves `rng` as it was (F4). It chooses as the wander does, for now.
pub(crate) fn choose(
    _perception: &Perception<'_>,
    _creature: EntityId,
    rng: &Rng,
    offers: &[Offer],
) -> (Action, Rng) {
    wander::choose(rng, offers)
}
