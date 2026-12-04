//! What drives an entity: a player connection or the simulation (C1). Every
//! controller chooses under the same rules (R3).

use alloc::vec::Vec;

use ash_core::entity::EntityId;

use crate::action::{Action, Offer};
use crate::intention::Intention;
use crate::own_state::OwnState;
use crate::perception::Perception;
use crate::world::Draws;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Controller {
    /// A player connection: the entity is a character. Time stops while the
    /// world awaits its command (R2).
    Player,
    /// The simulation: one rule chooses for every creature (C1). It chooses
    /// at once, so time never waits for it.
    Simulation,
}

/// ADR 0007, clause 3: a choice is an action, with the new values of the
/// fields a choice writes: the intention and the ignored entities (C4,
/// C33, C39). It names no entity to write: the rule that resolves it writes
/// to the entity that chose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Choice {
    pub(crate) action: Action,
    pub(crate) intention: Option<Intention>,
    /// The whole set of the entities it ignores after the turn, in the
    /// order it began to ignore them.
    pub(crate) ignored: Vec<EntityId>,
}

/// C1, C21: the choice of the simulation for the entity that `perception`
/// names as its viewer: the choice of its highest-ranked active drive. It
/// reads the perception, the own state and the offers of that entity, and
/// draws from its handle (ADR 0006, ADR 0007). The roam is always active,
/// so a ranking without it crashes through `invariant!`.
pub(crate) fn choose(
    perception: &Perception<'_>,
    own_state: &OwnState<'_>,
    draws: &mut Draws,
    offers: &[Offer],
) -> Choice {
    let chosen = own_state
        .drives()
        .iter()
        .find_map(|drive| drive.chosen(perception, own_state, draws, offers));
    match chosen {
        Some(choice) => choice,
        None => ash_core::invariant!("no drive of {:?} is active", perception.viewer()),
    }
}
