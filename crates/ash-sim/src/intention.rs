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
use crate::map::Map;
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
    let viewer = perception.viewer();
    // C23: a distance counts the moves from the creature's own tile.
    let mut moves = Moves::new(perception.map(), perception.position(viewer));
    let kept = own_state.intention().filter(|intention| {
        perception.perceives(intention.target)
            && within(
                perception,
                offers,
                &mut moves,
                intention.target,
                critical.exit,
            )
    });
    let intention = match kept {
        Some(intention) => intention,
        None => {
            let mut threats: Vec<(EntityId, Option<u32>)> = Vec::new();
            for entity in perception.entities() {
                if entity != viewer
                    && own_state.regard(perception.species(entity)) == Regard::Threat
                    && within(perception, offers, &mut moves, entity, critical.enter)
                {
                    threats.push((entity, moves.to(perception.position(entity))));
                }
            }
            let nearest = threats.iter().filter_map(|&(_, distance)| distance).min();
            let nearest = threats
                .iter()
                .filter(|&&(_, distance)| distance == nearest)
                .map(|&(threat, _)| threat);
            Intention {
                drive: Drive::AnswerAThreat,
                target: drive::pick_evenly(draws, Purpose::Target, nearest)?,
                began: perception.time(),
            }
        }
    };
    let action = match attack_on(perception, offers, intention.target) {
        Some(attack) => attack,
        None => step(perception, draws, offers, intention.target),
    };
    Some(Choice {
        action,
        intention: Some(intention),
    })
}

/// C25: whether `entity` stands in the critical zone of the viewer at
/// `value`. A target the viewer can attack is in it, whatever the count of
/// moves.
fn within(
    perception: &Perception<'_>,
    offers: &[Offer],
    moves: &mut Moves<'_>,
    entity: EntityId,
    value: u32,
) -> bool {
    attack_on(perception, offers, entity).is_some()
        || moves.reach_within(perception.position(entity), value)
}

/// C23: the counts of moves from one tile. The walk over the whole map
/// waits for the first count it cannot rule out: most turns need none.
struct Moves<'m> {
    map: &'m Map,
    from: TilePosition,
    reached: Option<Vec<(TilePosition, u32)>>,
}

impl<'m> Moves<'m> {
    fn new(map: &'m Map, from: TilePosition) -> Self {
        Self {
            map,
            from,
            reached: None,
        }
    }

    /// The count of moves to `tile`. `None` when no move reaches it.
    fn to(&mut self, tile: TilePosition) -> Option<u32> {
        let (map, from) = (self.map, self.from);
        let reached = self.reached.get_or_insert_with(|| map.moves_from(from));
        moves_to(reached, tile)
    }

    /// Whether `value` moves or fewer reach `tile`. A move changes each
    /// coordinate by one at most, so the larger difference of the two is a
    /// floor on the count: past `value`, no walk is needed.
    fn reach_within(&mut self, tile: TilePosition, value: u32) -> bool {
        let floor = self
            .from
            .x
            .abs_diff(tile.x)
            .max(self.from.y.abs_diff(tile.y));
        floor <= value && self.to(tile).is_some_and(|moves| moves <= value)
    }
}

/// The count of moves to `tile` in `reached`, the result of
/// `Map::moves_from`. `None` when no move reaches it.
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

/// C23, C25: one offered move along a shortest path to `target`, entities
/// ignored. A draw for the purpose step picks among several. Moves are
/// symmetric (R11), so the moves counted from the target's tile are those
/// to it. `step` runs only when no attack on `target` is offered, so the
/// target is in the critical zone by its count of moves: that count is
/// known and at least 1. The first move of a shortest path is always
/// offered, a bump included. So a turn with no step crashes through
/// `invariant!`.
fn step(
    perception: &Perception<'_>,
    draws: &mut Draws,
    offers: &[Offer],
    target: EntityId,
) -> Action {
    let toward = perception.map().moves_from(perception.position(target));
    let from = perception.position(perception.viewer());
    let closer = moves_to(&toward, from).and_then(|moves| moves.checked_sub(1));
    let steps = offers.iter().map(|offer| offer.action).filter(|&action| {
        matches!(action, Action::Move(direction)
            if closer.is_some() && moves_to(&toward, from.step(direction)) == closer)
    });
    match drive::pick_evenly(draws, Purpose::Step, steps) {
        Some(step) => step,
        None => ash_core::invariant!("{:?} has no step toward {target:?}", perception.viewer()),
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
