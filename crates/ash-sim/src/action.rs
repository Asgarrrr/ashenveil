//! The actions an entity can take, what they cost (R4 to R6), and the rule
//! that resolves them (ADR 0001, F4).

use alloc::vec::Vec;

use ash_core::entity::{EntityId, Speed};
use ash_core::tile::Direction;
use ash_core::time::{ActionCost, CostFraction};

use crate::belief;
use crate::combat;
use crate::controller::Choice;
use crate::effect::Effect;
use crate::healing;
use crate::intention;
use crate::perception::{ChangeKind, Outcome, PerceivedChange, Perception};
use crate::scheduler::Entry;
use crate::sense::{self, ContactKind};
use crate::warn;
use crate::world::{Draws, Store};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Step to the neighboring tile in a direction.
    Move(Direction),
    /// Let time pass. Always possible (R14).
    Wait,
    /// Strike the entity on the adjacent tile in a direction (A3).
    Attack(Direction),
    /// Tell this entity that it stands too close (C29). Never offered to a
    /// character (C37).
    Warn(EntityId),
}

impl Action {
    /// R6, B12: the base cost (R5, A5, C29) divided by the entity's speed,
    /// rounded up once. No factor reaches a cost yet.
    pub fn cost(self, speed: Speed) -> ActionCost {
        let base_cost = match self {
            Self::Move(_) | Self::Attack(_) => ActionCost::new(100),
            Self::Wait | Self::Warn(_) => ActionCost::new(50),
        };
        CostFraction::of(base_cost).rounded_up(speed)
    }
}

/// A move or an attack the rules refuse (R10, R11, A3). It is not an action:
/// it costs nothing, and nothing in the world changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refused;

/// An action offered to the awaited character, with the cost it would pay (R9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offer {
    pub action: Action,
    pub cost: ActionCost,
}

/// R10, R11, R14, A3, C30: whether the rules let `actor` take `action`,
/// judged on what it perceives and, for a warn, on the parameters and the
/// regards of its own state that no choice writes (ADR 0007, clause 4). The
/// offers are the actions it allows, so an offered action is never refused.
pub(crate) fn allowed(
    store: &Store,
    perception: &Perception<'_>,
    actor: EntityId,
    action: Action,
) -> bool {
    let from = perception.position(actor);
    match action {
        Action::Wait => true,
        Action::Move(direction) => perception.map().allows_move(from, direction),
        // A3: an attack strikes an adjacent tile only, so never across a
        // wall corner (#37).
        Action::Attack(direction) => {
            perception.map().allows_move(from, direction)
                && perception.occupant(from.step(direction)).is_some()
        }
        Action::Warn(target) => warn::offered(store, perception, actor).contains(&target),
    }
}

/// R14, C30: every action `actor` is allowed, the wait first, then the
/// moves and the attacks clockwise from the north, then the warns in the
/// creation order of their targets. The same for every controller (R3).
pub(crate) fn offered(store: &Store, perception: &Perception<'_>, actor: EntityId) -> Vec<Action> {
    let moves = Direction::ALL.map(Action::Move);
    let attacks = Direction::ALL.map(Action::Attack);
    core::iter::once(Action::Wait)
        .chain(moves)
        .chain(attacks)
        .filter(|&action| allowed(store, perception, actor, action))
        .chain(
            warn::offered(store, perception, actor)
                .into_iter()
                .map(Action::Warn),
        )
        .collect()
}

/// R9, A1, A5: the action that `submitted`, which the rules allow `actor`,
/// becomes, with the cost the world charges for it. The offers and
/// `resolve` both read it, so an offer shows the cost its entity pays.
pub(crate) fn becomes(
    store: &Store,
    perception: &Perception<'_>,
    actor: EntityId,
    submitted: Action,
) -> (Action, ActionCost) {
    // A1: a character's move into a creature it perceives as hostile is the
    // attack on it, with the attack's outcome and cost (A5).
    let action = match submitted {
        Action::Move(direction) if combat::move_attacks(store, perception, actor, direction) => {
            Action::Attack(direction)
        }
        other => other,
    };
    (action, action.cost(store.speed(actor)))
}

/// F4: what the choice of `actor` changes, or `Refused` when `allowed`
/// says no to its action. Pure: the refusal reads `perception` and, for a
/// warn, the own state of `actor` that no choice writes (ADR 0007, clause
/// 4); the outcome reads the true `store` and cannot fail. The write of the
/// choice comes first, with the changes of disposition it causes, then the
/// effects of the action (ADR 0007, clause 3, C6). Every draw comes from
/// `draws`, the handle of `actor`. The world keeps the handle, so the
/// counts it consumed reach `apply` whatever the rule returns (issue #98).
/// A refusal writes nothing and draws nothing (ADR 0006, clause 6).
pub(crate) fn resolve(
    store: &Store,
    perception: &Perception<'_>,
    actor: EntityId,
    choice: Choice,
    draws: &mut Draws,
) -> Result<Vec<Effect>, Refused> {
    let Choice {
        action,
        intention,
        ignored,
    } = choice;
    // R2, R8: `EndTurn` ends the turn of the scheduler's next entity.
    if store.head().1 != Entry::Turn(actor) {
        ash_core::invariant!("{actor:?} acts out of its turn");
    }
    if !allowed(store, perception, actor, action) {
        return Err(Refused);
    }
    let (action, cost) = becomes(store, perception, actor, action);
    let mut in_order: Vec<Effect> = intention::ignoring_written(store, actor, ignored)
        .into_iter()
        .collect();
    in_order.extend(intention::written(store, actor, intention));
    let outcome = match action {
        Action::Wait => Outcome::Waited,
        Action::Move(direction) => {
            let to = store.position(actor).step(direction);
            // R13, A2, C14: a move into any other occupied tile is a bump.
            // The mover stays and pays the move; nothing else changes but
            // the contact that the bumped entity senses.
            match store.occupant(to) {
                Some(occupant) => {
                    in_order.push(sense::touched(store, actor, occupant, ContactKind::Bump));
                    Outcome::Bumped(occupant)
                }
                None => {
                    in_order.push(Effect::Place {
                        entity: actor,
                        position: to,
                    });
                    Outcome::Stepped(direction)
                }
            }
        }
        Action::Attack(direction) => combat::attack(store, actor, direction, draws),
        // C29: a warn has no other effect.
        Action::Warn(target) => Outcome::Warned(target),
    };
    // R7: the effect happens now; the cost delays the actor's next turn.
    in_order.push(Effect::Perceive(PerceivedChange {
        time: store.clock(),
        entity: actor,
        kind: ChangeKind::Act(outcome),
    }));
    // A11: what an attack does to its target is perceived after the hit or
    // the miss.
    in_order.extend(combat::struck(store, actor, outcome));
    // H1, H6: only a wait heals, and what it heals is perceived after it.
    if action == Action::Wait {
        in_order.extend(healing::waited(store, actor, cost));
    }
    // C18, C39: the belief follows the writes of the choice, from the
    // senses of the turn.
    in_order.extend(belief::written(
        store, perception, actor, intention, &in_order,
    ));
    // C14: what the entity sensed by contact lasts until the end of its
    // turn.
    in_order.extend(sense::ended(store, actor));
    in_order.push(Effect::EndTurn {
        due: store.clock().after(cost),
    });
    Ok(in_order)
}

#[cfg(test)]
mod tests;
