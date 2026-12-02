//! The aggression: the controller of a hostile creature (A13, A14).

use ash_core::draw::{Draws, Purpose};
use ash_core::entity::EntityId;

use crate::action::{Action, Offer};
use crate::perception::Perception;
use crate::wander;

/// The action `creature` chooses among `offers`, read on what it perceives
/// alone (ADR 0001, point 4), with draws from its handle (ADR 0006).
///
/// A13: a draw for the purpose target picks among the offered attacks on a
/// character, in the order of the offers, clockwise from the north. A pick
/// among one attack draws nothing (C22, C25, C27). With no such offer, the
/// creature chooses as the wander does. An attack on a creature is never
/// picked.
pub(crate) fn choose(
    perception: &Perception<'_>,
    creature: EntityId,
    draws: &mut Draws,
    offers: &[Offer],
) -> Action {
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
    match wander::pick_evenly(draws, Purpose::Target, attacks) {
        Some(attack) => attack,
        None => wander::choose(draws, offers),
    }
}
