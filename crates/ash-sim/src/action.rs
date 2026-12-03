//! The actions an entity can take, what they cost (R4 to R6), and the rule
//! that resolves them (ADR 0001, F4).

use ash_core::draw::Draws;
use ash_core::entity::{EntityId, Speed};
use ash_core::tile::Direction;
use ash_core::time::ActionCost;

use crate::body::{Body, Part};
use crate::combat;
use crate::controller::Choice;
use crate::effect::{Effect, Effects};
use crate::healing;
use crate::intention;
use crate::perception::{ChangeKind, Outcome, PerceivedChange, Perception};
use crate::scheduler::Entry;
use crate::world::World;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Step to the neighboring tile in a direction.
    Move(Direction),
    /// Let time pass. Always possible (R14).
    Wait,
    /// Strike the entity on the neighboring tile in a direction (A3).
    Attack(Direction),
}

impl Action {
    /// R6: the base cost (R5, A5) divided by the entity's speed.
    pub fn cost(self, speed: Speed) -> ActionCost {
        let base_cost = match self {
            Self::Move(_) | Self::Attack(_) => ActionCost::new(100),
            Self::Wait => ActionCost::new(50),
        };
        base_cost.divided_by(speed)
    }

    /// PROTOTYPE 0010: the cost for an entity with this `body`. A wounded
    /// leg doubles the base cost of a move. Only a whole multiple is
    /// expressible: `divided_by` crashes on an inexact division, so "half
    /// again as slow" (150 at speed 2 is exact, 75 at speed 2 is not) has no
    /// rule to round it.
    pub fn cost_with(self, speed: Speed, body: Body) -> ActionCost {
        match self {
            Self::Move(_) if body.is_wounded(Part::Leg) => ActionCost::new(200).divided_by(speed),
            action => action.cost(speed),
        }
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

/// R10, R11, R14, A3: whether the rules let `actor` take `action`, judged on
/// what it perceives alone. The offers are the actions it allows, so an
/// offered action is never refused.
pub(crate) fn allowed(perception: &Perception<'_>, actor: EntityId, action: Action) -> bool {
    let from = perception.position(actor);
    match action {
        Action::Wait => true,
        Action::Move(direction) => perception.map().allows_move(from, direction),
        Action::Attack(direction) => perception.occupant(from.step(direction)).is_some(),
    }
}

/// R14: every action `actor` is allowed, the wait first, then the moves and
/// the attacks clockwise from the north. The same for every controller (R3).
pub(crate) fn offered<'p>(
    perception: &'p Perception<'_>,
    actor: EntityId,
) -> impl Iterator<Item = Action> + 'p {
    let moves = Direction::ALL.map(Action::Move);
    let attacks = Direction::ALL.map(Action::Attack);
    core::iter::once(Action::Wait)
        .chain(moves)
        .chain(attacks)
        .filter(move |&action| allowed(perception, actor, action))
}

/// F4: what the choice of `actor` changes, or `Refused` when `allowed`
/// says no to its action. Pure: the refusal reads only `perception`, the
/// outcome reads the true `world` and cannot fail. The write of the choice
/// comes first, with the changes of disposition it causes, then the effects
/// of the action (ADR 0007, clause 3, C6). Every draw comes from `draws`,
/// the handle of `actor`, and the effects carry it with the counts it
/// consumed. A refusal writes nothing and draws nothing (ADR 0006, clause
/// 6).
pub(crate) fn resolve(
    world: &World,
    perception: &Perception<'_>,
    actor: EntityId,
    choice: Choice,
    mut draws: Draws,
) -> Result<Effects, Refused> {
    let Choice { action, intention } = choice;
    // R2, R8: `EndTurn` ends the turn of the scheduler's next entity.
    if world.head().1 != Entry::Turn(actor) {
        ash_core::invariant!("{actor:?} acts out of its turn");
    }
    if !allowed(perception, actor, action) {
        return Err(Refused);
    }
    // A1: a character's move into a creature it perceives as hostile is the
    // attack on it, with the attack's outcome and cost (A5).
    let action = match action {
        Action::Move(direction) if combat::move_attacks(world, perception, actor, direction) => {
            Action::Attack(direction)
        }
        submitted => submitted,
    };
    let mut in_order = intention::written(world, actor, intention);
    let outcome = match action {
        Action::Wait => Outcome::Waited,
        Action::Move(direction) => {
            let to = world.position(actor).step(direction);
            // R13, A2: a move into any other occupied tile is a bump. The
            // mover stays and pays the move; nothing else changes.
            match world.occupant(to) {
                Some(occupant) => Outcome::Bumped(occupant),
                None => {
                    in_order.push(Effect::Place {
                        entity: actor,
                        position: to,
                    });
                    Outcome::Stepped(direction)
                }
            }
        }
        Action::Attack(direction) => combat::attack(world, actor, direction, &mut draws),
    };
    // R7: the effect happens now; the cost delays the actor's next turn.
    in_order.push(Effect::Perceive(PerceivedChange {
        time: world.clock(),
        entity: actor,
        kind: ChangeKind::Act(outcome),
    }));
    // A11: what an attack does to its target is perceived after the hit or
    // the miss.
    in_order.extend(combat::struck(world, actor, outcome, &mut draws));
    let cost = action.cost_with(world.speed(actor), world.body(actor));
    // H1, H6: only a wait heals, and what it heals is perceived after it.
    if action == Action::Wait {
        in_order.extend(healing::waited(world, actor, cost));
    }
    in_order.push(Effect::EndTurn {
        due: world.clock().after(cost),
    });
    Ok(Effects {
        in_order,
        draws: Some(draws),
    })
}

#[cfg(test)]
mod tests;
