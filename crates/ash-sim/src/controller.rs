//! What drives an entity: a player connection or the simulation (C1). Every
//! controller chooses under the same rules (R3).

use ash_core::draw::Draws;
use ash_core::entity::EntityId;

use crate::action::{self, Action, Offer};
use crate::effect::Effects;
use crate::own_state::OwnState;
use crate::perception::Perception;
use crate::world::World;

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

/// C1, ADR 0001: the turn of `entity`, which the simulation drives: its
/// choice, then the resolution of that choice, as effects for `apply`. It
/// reads `world` and writes nothing. A choice the rules refuse crashes
/// through `invariant!`.
pub(crate) fn simulation_turn(world: &World, entity: EntityId) -> Effects {
    let perception = Perception::whole_map(world, entity);
    // One handle for the turn: the choice and the resolution draw from the
    // same counts.
    let mut draws = world.draws_of(entity);
    let action = choose(
        &perception,
        &world.own_state(entity),
        &mut draws,
        &world.offers_of(entity),
    );
    let Ok(effects) = action::resolve(world, &perception, entity, action, draws) else {
        ash_core::invariant!(
            "the {:?} of {entity:?} chose a refused action",
            Controller::Simulation
        )
    };
    effects
}
