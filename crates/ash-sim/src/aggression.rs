//! The aggression: the controller of a hostile creature (A13, A14).

use ash_core::entity::EntityId;
use ash_core::rng::Rng;

use crate::action::{Action, Offer};
use crate::perception::Perception;
use crate::wander;

/// The action `creature` chooses among `offers`, read on what it perceives
/// alone (ADR 0001, point 4). Returns the RNG state after the draw and
/// leaves `rng` as it was (F4).
///
/// A13: one draw picks among the offered attacks on a character, in the
/// order of the offers, clockwise from the north, even when there is one.
/// With no such offer, the creature chooses as the wander does, with the
/// same draw. An attack on a creature is never picked.
pub(crate) fn choose(
    perception: &Perception<'_>,
    creature: EntityId,
    rng: &Rng,
    offers: &[Offer],
) -> (Action, Rng) {
    let from = perception.position(creature);
    // A character is the entity with no disposition (A4).
    let on_a_character = |direction| {
        perception
            .occupant(from.step(direction))
            .is_some_and(|target| perception.disposition(target).is_none())
    };
    let attacks = offers
        .iter()
        .map(|offer| offer.action)
        .filter(|&action| matches!(action, Action::Attack(direction) if on_a_character(direction)));
    if attacks.clone().next().is_none() {
        return wander::choose(rng, offers);
    }
    match wander::pick_evenly(rng, attacks) {
        Some(chosen) => chosen,
        None => ash_core::invariant!("the aggression of {creature:?} has no attack to choose"),
    }
}
