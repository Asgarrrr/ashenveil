//! Intention: what a creature is set on from turn to turn (C4), and the
//! rule of the critical zone that forms it, keeps it and ends it (C24 to
//! C28, C31, C32).

use alloc::vec::Vec;

use ash_core::draw::{Draws, Purpose};
use ash_core::entity::EntityId;
use ash_core::tile::TilePosition;
use ash_core::time::Time;

use crate::action::{Action, Offer};
use crate::controller::Choice;
use crate::drive::{self, Drive};
use crate::effect::Effect;
use crate::own_state::OwnState;
use crate::perception::{ChangeKind, Disposition, PerceivedChange, Perception};
use crate::regard::Regard;
use crate::species::Species;
use crate::world::World;

/// C4: what a creature is set on from turn to turn. Only its choice writes
/// it, at its own turn (C39, ADR 0007, clause 3). Spec 0005, S4: every
/// intention answers a threat and is to attack; S6 adds the warn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Intention {
    pub(crate) drive: Drive,
    pub(crate) target: EntityId,
    /// The time of the turn it formed. Spec 0005, S7 reads it.
    pub(crate) began: Time,
}

/// C24: a distance in moves, with an enter value and an exit value at
/// least as large.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Distance {
    enter: u32,
    exit: u32,
}

impl Distance {
    /// The distance from `enter` to `exit`. An exit value below the enter
    /// value crashes through `invariant!`.
    pub(crate) fn new(enter: u32, exit: u32) -> Self {
        if exit < enter {
            ash_core::invariant!("the exit value {exit} is below the enter value {enter}");
        }
        Self { enter, exit }
    }
}

/// C25 to C28, C31, C32: the turn of the drive that answers a threat. The
/// intention ends when its target died or passed the exit value of the
/// critical distance; the creature then chooses again, by the enter value.
/// A sensed threat at the enter value or less sets an intention to attack
/// the nearest; among equals a draw for the purpose target picks. With its
/// intention, the creature attacks its target when it can, or takes one
/// step along a shortest path to it. `None` with no intention: the drive is
/// not active. An entity with no critical distance never forms one (C37).
pub(crate) fn answer_a_threat(
    perception: &Perception<'_>,
    own_state: &OwnState<'_>,
    draws: &mut Draws,
    offers: &[Offer],
) -> Option<Choice> {
    let critical = own_state.critical_distance()?;
    let kept = own_state
        .intention()
        .filter(|intention| perception.perceives(intention.target))
        .and_then(|intention| {
            let action = act_on(perception, draws, offers, intention.target, critical.exit)?;
            Some(Choice {
                action,
                intention: Some(intention),
            })
        });
    if kept.is_some() {
        return kept;
    }
    let target = nearest_threat(perception, own_state, draws, offers, critical.enter)?;
    let Some(action) = act_on(perception, draws, offers, target, critical.enter) else {
        ash_core::invariant!(
            "{:?} chose {target:?} outside its critical zone",
            perception.viewer()
        )
    };
    Some(Choice {
        action,
        intention: Some(Intention {
            drive: Drive::AnswerAThreat,
            target,
            began: perception.time(),
        }),
    })
}

/// C25, C27: the sensed threat nearest to the viewer in its critical zone
/// at `enter`; among equals a draw for the purpose target picks. A threat
/// the viewer can attack is in the zone, whatever the count of moves.
/// `None` with no threat in the zone.
fn nearest_threat(
    perception: &Perception<'_>,
    own_state: &OwnState<'_>,
    draws: &mut Draws,
    offers: &[Offer],
    enter: u32,
) -> Option<EntityId> {
    let viewer = perception.viewer();
    // C23: a distance counts the moves from the creature's own tile. A move
    // changes each coordinate by one at most, so the larger difference of
    // the two is a floor on the count. The walk stops at `enter` moves, and
    // waits for the first threat that floor does not rule out: most turns
    // need none.
    let from = perception.position(viewer);
    let floor = |tile: TilePosition| from.x.abs_diff(tile.x).max(from.y.abs_diff(tile.y));
    let mut near = None;
    let mut threats: Vec<(EntityId, Option<u32>)> = Vec::new();
    // Prototype P2: a threat is within `enter` moves, hence within `enter`
    // of the larger coordinate difference, or adjacent for an attack.
    for entity in perception.entities_near(from, enter.max(1)) {
        if entity == viewer || own_state.regard(perception.species(entity)) != Regard::Threat {
            continue;
        }
        let tile = perception.position(entity);
        let moves = (floor(tile) <= enter)
            .then(|| near.get_or_insert_with(|| perception.map().moves_within(from, enter)))
            .and_then(|near| moves_to(near, tile));
        if moves.is_some() || attack_on(perception, offers, entity).is_some() {
            threats.push((entity, moves));
        }
    }
    let mut nearest = threats.iter().filter_map(|&(_, moves)| moves).min();
    // A threat with no count is in the zone by an attack alone, past
    // `enter` moves: any threat with a count is nearer. Only several such
    // threats, with none nearer, need the counts of the whole map.
    if nearest.is_none() && threats.len() > 1 {
        let all = perception.map().moves_from(from);
        for (threat, moves) in &mut threats {
            *moves = moves_to(&all, perception.position(*threat));
        }
        nearest = threats.iter().filter_map(|&(_, moves)| moves).min();
    }
    let nearest = threats
        .iter()
        .filter(|&&(_, moves)| moves == nearest)
        .map(|&(threat, _)| threat);
    drive::pick_evenly(draws, Purpose::Target, nearest)
}

/// The count of moves to `tile` in `reached`, the result of a walk of the
/// map. `None` when the walk does not reach it.
fn moves_to(reached: &[(TilePosition, u32)], tile: TilePosition) -> Option<u32> {
    reached
        .iter()
        .find(|&&(reached, _)| reached == tile)
        .map(|&(_, moves)| moves)
}

/// The offered attack on `target`, when there is one (A3).
fn attack_on(perception: &Perception<'_>, offers: &[Offer], target: EntityId) -> Option<Action> {
    let from = perception.position(perception.viewer());
    offers.iter().map(|offer| offer.action).find(|&action| {
        matches!(action, Action::Attack(direction)
            if perception.occupant(from.step(direction)) == Some(target))
    })
}

/// C23, C25: the act of the viewer on `target` while it stands in the
/// critical zone at `value`: the offered attack on it, or one offered move
/// along a shortest path to it, entities ignored. A draw for the purpose
/// step picks among several moves. `None` when `target` stands outside the
/// zone: nothing is drawn. A target the viewer can attack is in the zone,
/// whatever the count of moves.
///
/// Moves are symmetric (R11), so the moves counted from the target's tile
/// are those to it. One walk, which stops at `value` moves, gives the count
/// of the viewer and of every tile next to it that is one move nearer: a
/// turn of pursuit walks the tiles within `value` moves of the target, not
/// the map. With no attack offered the count of the viewer is at least 1,
/// and the first move of a shortest path is always offered, a bump
/// included. So a turn in the zone with no step crashes through
/// `invariant!`.
fn act_on(
    perception: &Perception<'_>,
    draws: &mut Draws,
    offers: &[Offer],
    target: EntityId,
    value: u32,
) -> Option<Action> {
    if let Some(attack) = attack_on(perception, offers, target) {
        return Some(attack);
    }
    let viewer = perception.viewer();
    let from = perception.position(viewer);
    let toward = perception
        .map()
        .moves_within(perception.position(target), value);
    let closer = moves_to(&toward, from)?.checked_sub(1);
    let steps = offers.iter().map(|offer| offer.action).filter(|&action| {
        matches!(action, Action::Move(direction)
            if closer.is_some() && moves_to(&toward, from.step(direction)) == closer)
    });
    match drive::pick_evenly(draws, Purpose::Step, steps) {
        Some(step) => Some(step),
        None => ash_core::invariant!("{viewer:?} has no step toward {target:?}"),
    }
}

/// C5, C6, ADR 0007, clause 3: the write of the intention `chosen` by
/// `entity` at its turn, first among the effects of its choice, then the
/// changes of disposition it causes, in order: neutral toward the
/// character it no longer targets, hostile toward the one it targets now.
/// Nothing when the intention does not change. A target that is no
/// character, or no longer embodied, perceives no change.
pub(crate) fn written(world: &World, entity: EntityId, chosen: Option<Intention>) -> Vec<Effect> {
    let held = world.own_state(entity).intention();
    if held == chosen {
        return Vec::new();
    }
    let mut effects = alloc::vec![Effect::Intend {
        entity,
        intention: chosen,
    }];
    let target = |intention: Option<Intention>| intention.map(|intention| intention.target);
    let (before, after) = (target(held), target(chosen));
    if before == after {
        return effects;
    }
    let changes = [
        (before, Disposition::Neutral),
        (after, Disposition::Hostile),
    ];
    for (toward, disposition) in changes {
        let Some(toward) = toward else { continue };
        if world.is_embodied(toward) && world.species(toward) == Species::Character {
            effects.push(Effect::Perceive(PerceivedChange {
                time: world.clock(),
                entity,
                kind: ChangeKind::Disposition {
                    toward,
                    disposition,
                },
            }));
        }
    }
    effects
}

#[cfg(test)]
mod tests;
