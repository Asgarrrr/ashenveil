//! Attacks between entities, the part a hit lands on and the condition of a
//! body (A1 to A11, B7 to B10, B35). The module `death` holds what a lethal
//! hit changes.

use alloc::vec::Vec;

use core::num::NonZeroU64;

use ash_core::draw::{self, Purpose};
use ash_core::entity::EntityId;
use ash_core::tile::Direction;
use ash_core::time::Time;

use crate::body::bleeding::Drain;
use crate::body::function::{self, Function};
use crate::body::plan::{BodyPlan, Part};
use crate::body::wound::Wound;
use crate::body::{self, Body};
use crate::death;
use crate::effect::Effect;
use crate::perception::{self, ChangeKind, Disposition, Outcome, PerceivedChange, Perception};
use crate::regard::MemoryOfAHarm;
use crate::sense::{self, ContactKind};
use crate::species::Species;
use crate::world::{Draws, Store};

/// A6: the percentage of attacks that hit.
const HIT_CHANCE: u64 = 70;

/// The range a hit chance is a part of.
const PERCENT: NonZeroU64 = NonZeroU64::new(100).unwrap();

/// B35: what a character perceives of another entity's body besides the
/// state of its parts: the sign of its blood, and unhurt only for a whole
/// body. Derived, never stored (F6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Condition {
    /// Its body is whole (B38).
    Unhurt,
    /// Any other state.
    Wounded,
    /// Twice its blood is less than its maximum.
    BadlyWounded,
    /// Four times its blood is less than its maximum.
    Dying,
}

/// B35: the condition `body` shows under `plan`. The rows of B35 in its own
/// order, the lowest that holds winning. A product that saturates is above
/// every maximum, like the product it stands for.
pub(crate) fn condition(plan: BodyPlan, body: Body) -> Condition {
    let blood = body.blood();
    if blood.current.saturating_mul(4) < blood.max {
        Condition::Dying
    } else if blood.current.saturating_mul(2) < blood.max {
        Condition::BadlyWounded
    } else if body.is_whole(plan) {
        Condition::Unhurt
    } else {
        Condition::Wounded
    }
}

/// A1: whether the move of `mover` toward `direction` is an attack on the
/// entity there: `mover` is a character, it can strike, and it perceives
/// that entity as a hostile creature. A creature's move never is (A13). The
/// move of a character that strikes nothing is a bump (B15).
pub(crate) fn move_attacks(
    store: &Store,
    perception: &Perception<'_>,
    mover: EntityId,
    direction: Direction,
) -> bool {
    let to = perception.position(mover).step(direction);
    store.species(mover) == Species::Character
        && function::strikes(store.body_plan(mover), store.body(mover))
        && perception
            .occupant(to)
            .and_then(|occupant| perception.disposition(occupant))
            == Some(Disposition::Hostile)
}

/// The outcome of `attacker` striking toward `direction`, which the rules
/// allowed, naming the part of `aim` when it is an aimed attack (B26). One
/// draw for the purpose attack decides whether it hits, at the same odds
/// either way (A6, B29, C42). A plain hit draws its location once, for the
/// purpose hit location (B25, B46); an aimed hit lands on the part it names
/// and draws none (B26, ADR 0006, clause 4). Never on a miss. Every draw
/// comes from the handle of the attacker.
pub(crate) fn attack(
    store: &Store,
    attacker: EntityId,
    direction: Direction,
    aim: Option<Part>,
    draws: &mut Draws,
) -> Outcome {
    let from = store.position(attacker);
    let to = from.step(direction);
    if !store.map().allows_move(from, direction) {
        ash_core::invariant!("{attacker:?} attacks {to:?}, which is not adjacent")
    }
    // The rules allowed the attack on an entity the attacker senses on
    // `to`, and the store is the one they read: the target is there.
    let Some(target) = store.occupant(to) else {
        ash_core::invariant!("{attacker:?} attacks {to:?}, which no entity holds")
    };
    if draws.subject() != attacker {
        ash_core::invariant!(
            "{attacker:?} strikes with the draws of {:?}",
            draws.subject()
        );
    }
    if draw::below(draws.next(Purpose::Attack), PERCENT) < HIT_CHANCE {
        let part = aim.unwrap_or_else(|| {
            let plan = store.body_plan(target);
            plan.part_of_a_hit(draw::below(
                draws.next(Purpose::HitLocation),
                plan.total_weight(),
            ))
        });
        Outcome::Hit { target, part }
    } else {
        Outcome::Missed(target)
    }
}

/// A11: what the attack of `attacker` that ended in `outcome` changes after
/// its hit or its miss, in order: what a hit does to its target, then the
/// memory of the harm, then the contact of the strike (C14), then the time
/// of the last attack of `attacker`, whatever its target (C33, C39). A
/// target that dies of the attack remembers nothing and holds no contact.
/// Any other outcome changes nothing more: a bump and a warn are no harm
/// (C10, C29).
pub(crate) fn struck(store: &Store, attacker: EntityId, outcome: Outcome) -> Vec<Effect> {
    let (target, mut effects) = match outcome {
        Outcome::Hit { target, part } => (target, hit(store, target, part)),
        Outcome::Missed(target) => (target, Vec::new()),
        Outcome::Stepped(_) | Outcome::Waited | Outcome::Bumped(_) | Outcome::Warned(_) => {
            return Vec::new();
        }
    };
    let died = effects
        .iter()
        .any(|effect| matches!(effect, Effect::Remove { entity } if *entity == target));
    if !died {
        effects.push(harmed(store, attacker, target));
        effects.push(sense::touched(store, attacker, target, ContactKind::Strike));
    }
    effects.push(Effect::LastAttack {
        entity: attacker,
        time: store.clock(),
    });
    effects
}

/// C10 to C12: what an attack of `attacker` on `target`, which lives on,
/// leaves. `target` remembers the harm: the species of `attacker` and the
/// time. From then on it regards that species as a threat. No disposition
/// changes at the attack: the intention of `target` changes at its next
/// turn (C7).
fn harmed(store: &Store, attacker: EntityId, target: EntityId) -> Effect {
    Effect::Remember {
        entity: target,
        memory: MemoryOfAHarm {
            species: store.species(attacker),
            time: store.clock(),
        },
    }
}

/// B7 to B11, B13, B21, B36: what a hit on `part` of `target` changes, in
/// order. The loss of its bleeding up to the hit is counted first
/// (reading 9); the part then loses 3 points, never below zero, and a part
/// out of use loses none. The hit opens a wound on that part, whatever its
/// state (B10, B11), and the next event of its body follows it. The target
/// dies when the value of live becomes nothing, a character or a creature
/// alike, with the effects of a death (D1). A target that lives on is
/// perceived through `perceived_health`, at the time of the hit.
fn hit(store: &Store, target: EntityId, part: Part) -> Vec<Effect> {
    let at = store.clock();
    let plan = store.body_plan(target);
    let before = store.body(target);
    let body = before.hit(plan, part);
    let remainder = body::counted(store, target, at);
    let mut effects = alloc::vec![Effect::Damage {
        entity: target,
        body,
        remainder,
    }];
    if function::value(plan, body, Function::Live).is_nothing() {
        effects.extend(death::effects(store, target, at, death::Cause::Hit));
        return effects;
    }
    let wound = Wound::opened(part, at);
    let during = Drain::of(
        plan,
        before,
        store.wounds(target).iter().copied(),
        remainder,
        at,
    );
    let mut wounds = store.wounds(target).to_vec();
    wounds.push(wound);
    let drain = Drain::of(plan, body, wounds.iter().copied(), remainder, at);
    effects.push(Effect::Wound {
        entity: target,
        wound,
    });
    effects.push(body::rescheduled(plan, target, body, &wounds, remainder));
    effects.extend(perceived_health(
        store,
        target,
        at,
        (before, during),
        (body, drain),
    ));
    effects
}

/// B33, H6: the new numbers of the body of `entity` at `at`, which only its
/// own controller receives, and only when it is a character (R18, B34).
pub(crate) fn perceived_numbers(
    store: &Store,
    entity: EntityId,
    at: Time,
    body: Body,
    drain: Drain,
) -> Option<Effect> {
    let plan = store.body_plan(entity);
    (store.species(entity) == Species::Character).then(|| {
        Effect::Perceive(PerceivedChange {
            time: at,
            entity,
            kind: ChangeKind::Health(perception::own_health(plan, body, drain)),
        })
    })
}

/// B33 to B36, H6: what is perceived of `entity`, which lives on, when its
/// body and what its wounds drain go from `before` to `after`, in order, at
/// `at`. A character perceives its own new numbers, when one of them
/// changed; then every other character perceives the new state of each part
/// that changed state, in plan order, a body that starts or stops striking
/// (B45), a body that starts or stops bleeding, and the new condition, if it
/// changed. A hit and a wait both come through here, so the sign of strike
/// follows the parts both ways.
pub(crate) fn perceived_health(
    store: &Store,
    entity: EntityId,
    at: Time,
    before: (Body, Drain),
    after: (Body, Drain),
) -> impl Iterator<Item = Effect> {
    let (was, drained) = before;
    let (body, drain) = after;
    let perceived = move |kind| {
        Effect::Perceive(PerceivedChange {
            time: at,
            entity,
            kind,
        })
    };
    let plan = store.body_plan(entity);
    let health = ((body, drain) != (was, drained))
        .then(|| perceived_numbers(store, entity, at, body, drain))
        .flatten();
    let states: Vec<Effect> = plan
        .parts()
        .iter()
        .map(|planned| planned.part())
        .filter(|&part| body.state(plan, part) != was.state(plan, part))
        .map(|part| {
            perceived(ChangeKind::PartState {
                part,
                state: body.state(plan, part),
            })
        })
        .collect();
    let strikes = function::strikes(plan, body);
    let strike =
        (strikes != function::strikes(plan, was)).then(|| perceived(ChangeKind::Strikes(strikes)));
    let bleeds =
        (drain.bleeds() != drained.bleeds()).then(|| perceived(ChangeKind::Bleeds(drain.bleeds())));
    let condition = (condition(plan, body) != condition(plan, was))
        .then(|| perceived(ChangeKind::Condition(condition(plan, body))));
    health
        .into_iter()
        .chain(states)
        .chain(strike)
        .chain(bleeds)
        .chain(condition)
}

#[cfg(test)]
mod tests;
