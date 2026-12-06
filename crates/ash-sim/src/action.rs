//! The actions an entity can take, what they cost (R4 to R6), and the rule
//! that resolves them (ADR 0001, F4).

use alloc::vec::Vec;

use ash_core::entity::{EntityId, Speed};
use ash_core::tile::Direction;
use ash_core::time::{ActionCost, CostFraction};

use crate::belief;
use crate::body::Body;
use crate::body::function::{self, Function};
use crate::body::mark;
use crate::body::plan::{BodyPlan, Part};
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
    /// Strike the entity on the adjacent tile in a direction (A3). `aim`
    /// names the part the blow lands on: an aimed attack (B26). A plain
    /// attack names none and draws its part instead (B25).
    Attack {
        direction: Direction,
        aim: Option<Part>,
    },
    /// Tell this entity that it stands too close (C29). Never offered to a
    /// character (C37).
    Warn(EntityId),
}

impl Action {
    /// A3, B32: the plain attack toward `direction`, which names no part.
    pub const fn attack(direction: Direction) -> Self {
        Self::Attack {
            direction,
            aim: None,
        }
    }

    /// R6, B12, B27: the base cost (R5, A5, C29) plus `extra`, times every
    /// factor the body `body` of `plan` applies, divided by the entity's
    /// speed and rounded up once (reading 4). `extra` is the extra base cost
    /// an aim adds, and nothing for every other action: it reads the weight
    /// of the named part in the plan of the target, which `self` does not
    /// carry, so `becomes` is the one rule that computes it. Every part of a
    /// plan weighs at least 1, so an aim adds 150 at the least and every
    /// other action adds nothing. Both halves of that are invariants, not
    /// costs: an extra on an action that names no part, and an aim with no
    /// extra, which would charge a named blow the price of a drawn one.
    ///
    /// The factors: think, which every action pays (B17), then walk for a
    /// move (B14) and strike for an attack (B15). The aim is an addend, so a
    /// hurt arm raises it too (B27, Open readings).
    pub fn cost(self, plan: BodyPlan, body: Body, speed: Speed, extra: ActionCost) -> ActionCost {
        if (extra.units() != 0) != matches!(self, Self::Attack { aim: Some(_), .. }) {
            ash_core::invariant!("{self:?} and {extra:?} price each other wrong");
        }
        let base: u64 = match self {
            Self::Move(_) | Self::Attack { .. } => 100,
            Self::Wait | Self::Warn(_) => 50,
        };
        let Some(base) = base.checked_add(extra.units()) else {
            ash_core::invariant!("the base cost of {self:?} and {extra:?} overflow")
        };
        let fraction =
            function::think(plan, body).applied_to(CostFraction::of(ActionCost::new(base)));
        let fraction = match self {
            Self::Move(_) => function::walk(plan, body).applied_to(fraction),
            Self::Attack { .. } => function::strike(plan, body).applied_to(fraction),
            Self::Wait | Self::Warn(_) => fraction,
        };
        fraction.rounded_up(speed)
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
        // wall corner (#37). B15, B45: the rules offer no attack at all to an
        // entity that strikes nothing.
        Action::Attack { direction, aim } => {
            strikes(store, actor)
                && perception.map().allows_move(from, direction)
                && match (perception.occupant(from.step(direction)), aim) {
                    (None, _) => false,
                    (Some(_), None) => true,
                    // B30, B31: an aimed attack names a part of the plan of
                    // its target, out of use or not, and only an actor that
                    // sees and strikes holds one.
                    (Some(target), Some(part)) => {
                        aims(store, actor) && perception.body_plan(target).planned(part).is_some()
                    }
                }
        }
        Action::Warn(target) => warn::offered(store, perception, actor).contains(&target),
    }
}

/// R14, C30: every action `actor` is allowed, the wait first, then the
/// moves and the plain attacks clockwise from the north, then the aimed
/// attacks, then the warns in the creation order of their targets. The same
/// for every controller (R3).
pub(crate) fn offered(store: &Store, perception: &Perception<'_>, actor: EntityId) -> Vec<Action> {
    let moves = Direction::ALL.map(Action::Move);
    let attacks = Direction::ALL.map(Action::attack);
    core::iter::once(Action::Wait)
        .chain(moves)
        .chain(attacks)
        .filter(|&action| allowed(store, perception, actor, action))
        .chain(aimed_attacks(store, perception, actor))
        .chain(
            warn::offered(store, perception, actor)
                .into_iter()
                .map(Action::Warn),
        )
        .collect()
}

/// B30, R14: one aimed attack per part of the plan of each adjacent entity,
/// every part of the plan, out of use or not, clockwise from the north by
/// its tile and in plan order within one tile. None at all for an actor
/// that does not see or does not strike (B15, B31): every hit it makes is
/// drawn. It reads the perception and the own body of `actor`, which no
/// choice writes (ADR 0007, clause 4).
fn aimed_attacks(store: &Store, perception: &Perception<'_>, actor: EntityId) -> Vec<Action> {
    if !aims(store, actor) {
        return Vec::new();
    }
    let from = perception.position(actor);
    Direction::ALL
        .into_iter()
        .filter(|&direction| perception.map().allows_move(from, direction))
        .filter_map(|direction| {
            perception
                .occupant(from.step(direction))
                .map(|target| (direction, perception.body_plan(target)))
        })
        .flat_map(|(direction, plan)| {
            plan.parts().iter().map(move |planned| Action::Attack {
                direction,
                aim: Some(planned.part()),
            })
        })
        .collect()
}

/// B15, B31, B37: whether `actor` can aim: it holds a value of see, so it
/// can name a part, and a value of strike, so it can attack at all. Its own
/// body, which no choice writes (ADR 0007, clause 4).
fn aims(store: &Store, actor: EntityId) -> bool {
    let (plan, body) = (store.body_plan(actor), store.body(actor));
    strikes(store, actor) && !function::value(plan, body, Function::See).is_nothing()
}

/// B15, B45: whether `actor` can strike: the value of strike of its own
/// body, which no choice writes (ADR 0007, clause 4).
fn strikes(store: &Store, actor: EntityId) -> bool {
    function::strikes(store.body_plan(actor), store.body(actor))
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
    // A1, B32: a character's move into a creature it perceives as hostile is
    // the plain attack on it, with the attack's outcome and cost (A5).
    let action = match submitted {
        Action::Move(direction) if combat::move_attacks(store, perception, actor, direction) => {
            Action::attack(direction)
        }
        other => other,
    };
    let extra = extra_base_cost(perception, actor, action);
    let cost = action.cost(
        store.body_plan(actor),
        store.body(actor),
        store.speed(actor),
        extra,
    );
    (action, cost)
}

/// B27: the extra base cost the aim of `action` adds, by the weight of the
/// part it names in the plan of its target: nothing for every other action.
/// The rules allowed `action`, so the tile it strikes holds a target whose
/// plan holds that part.
fn extra_base_cost(perception: &Perception<'_>, actor: EntityId, action: Action) -> ActionCost {
    let Action::Attack {
        direction,
        aim: Some(part),
    } = action
    else {
        return ActionCost::new(0);
    };
    let to = perception.position(actor).step(direction);
    let Some(target) = perception.occupant(to) else {
        ash_core::invariant!("{actor:?} aims at {to:?}, which no entity holds")
    };
    match perception.body_plan(target).planned(part) {
        Some(planned) => planned.extra_base_cost(),
        None => ash_core::invariant!("the plan of {target:?} holds no {part:?}"),
    }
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
        Action::Attack { direction, aim } => combat::attack(store, actor, direction, aim, draws),
        // C29: a warn has no other effect.
        Action::Warn(target) => Outcome::Warned(target),
    };
    // R7: the effect happens now; the cost delays the actor's next turn.
    in_order.push(Effect::Perceive(PerceivedChange {
        time: store.clock(),
        entity: actor,
        kind: ChangeKind::Act(outcome),
    }));
    // B24, R13: a step leaves the tile its entity stood on, which the store
    // still holds; a bump leaves none.
    if let Outcome::Stepped(_) = outcome {
        in_order.extend(mark::left(store, actor, store.position(actor)));
    }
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
