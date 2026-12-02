//! What drives an entity: a player connection or the simulation (C1). Every
//! controller chooses under the same rules (R3).

use ash_core::draw::Draws;

use crate::action::{Action, Offer};
use crate::own_state::OwnState;
use crate::perception::Perception;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Controller {
    /// A player connection: the entity is a character. Time stops while the
    /// world awaits its command (R2).
    Player,
    /// The simulation: one rule chooses for every creature (C1). It chooses
    /// at once, so time never waits for it.
    Simulation,
}

/// C1, C21: the choice of the simulation for the entity that `perception`
/// names as its viewer: the action of its highest-ranked active drive. It
/// reads the perception, the own state and the offers of that entity, and
/// draws from its handle (ADR 0006, ADR 0007). The roam is always active,
/// so a ranking without it crashes through `invariant!`.
pub(crate) fn choose(
    perception: &Perception<'_>,
    own_state: &OwnState<'_>,
    draws: &mut Draws,
    offers: &[Offer],
) -> Action {
    let chosen = own_state
        .drives()
        .iter()
        .find_map(|drive| drive.chosen(perception, own_state, draws, offers));
    match chosen {
        Some(action) => action,
        None => ash_core::invariant!("no drive of {:?} is active", perception.viewer()),
    }
}

/// C5: what a character perceives of a creature: a kind, never a number
/// (R18). Spec 0005, S3: hostile when the creature regards the species of
/// the characters as a threat, neutral otherwise. Derived, never stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disposition {
    /// A character's move into the creature is an attack on it (A1).
    Hostile,
    /// A character's move into the creature is a bump (A2).
    Neutral,
}
