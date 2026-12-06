//! Intention: what a creature is set on from turn to turn (C4), and the
//! rule of the band and the critical zone that forms it, keeps it and ends
//! it (C24 to C28, C30 to C32), with the give-up and the ignored entities
//! (C33).

use core::cmp::Reverse;

use alloc::vec::Vec;

use ash_core::draw::Purpose;
use ash_core::entity::EntityId;
use ash_core::tile::TilePosition;
use ash_core::time::Time;

use crate::action::{Action, Offer};
use crate::belief::Belief;
use crate::drive::{self, Drive};
use crate::effect::Effect;
use crate::own_state::OwnState;
use crate::perception::{ChangeKind, Disposition, PerceivedChange, Perception};
use crate::regard::Regard;
use crate::sense::{self, ContactKind};
use crate::species::Species;
use crate::world::{Draws, Store};

/// C4: what a creature is set on from turn to turn. Only its choice writes
/// it, at its own turn (C39, ADR 0007, clause 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Intention {
    pub(crate) drive: Drive,
    pub(crate) target: EntityId,
    /// The time of the turn it formed. Spec 0005, S7 reads it.
    pub(crate) began: Time,
    /// C4: whether it is to warn its target or to attack it.
    pub(crate) answer: Answer,
    /// C15, C31: the species of the target, from the sense that formed the
    /// intention. The end by forgetting reads it, so a creature forgets a
    /// target out of its senses too.
    pub(crate) target_species: Species,
}

/// C4, C25: how an intention answers a threat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Answer {
    /// Stay in place and warn the target: its zone is the band.
    Warn,
    /// Pursue the target and strike it: its zone is the critical zone.
    Attack,
}

/// C5: the disposition that `character` perceives of a creature that holds
/// `intention`: warning or hostile when it targets `character`, as its
/// answer says, neutral otherwise.
pub(crate) fn disposition_toward(intention: Option<Intention>, character: EntityId) -> Disposition {
    match intention {
        Some(Intention { target, answer, .. }) if target == character => match answer {
            Answer::Warn => Disposition::Warning,
            Answer::Attack => Disposition::Hostile,
        },
        _ => Disposition::Neutral,
    }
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

    /// The exit value: a target beyond it leaves the zone (C24).
    pub(crate) fn exit(self) -> u32 {
        self.exit
    }
}

/// C18 to C20, C25 to C28, C30 to C33: the turn of the drive that answers
/// a threat, with the action and the intention it chooses. A held
/// intention ends when its target died within the senses of the creature;
/// else when the creature no longer regards the species of its target as a
/// threat (C13, C31); else, for an intention to attack, when its pursuit is
/// fruitless; else when a more urgent threat takes its target (C28); else
/// as `pursued` or `warned` says. At a fruitless pursuit the creature adds
/// its target to `ignored`, unless an end of the ignoring holds at this
/// turn (C33). The creature then chooses again, by the enter values. A
/// sensed threat at the enter value of the alert distance or less, and not
/// in `ignored`, sets an intention toward the most urgent (C27), among
/// equals picked by a draw for the purpose target: to attack it in the
/// critical zone, to warn it in the band. `None` with no intention: the
/// drive is not active. An entity with no alert distance or no critical
/// distance never forms one (C37).
pub(crate) fn answer_a_threat(
    perception: &Perception<'_>,
    own_state: &OwnState<'_>,
    ignored: &mut Vec<EntityId>,
    draws: &mut Draws,
    offers: &[Offer],
) -> Option<(Action, Intention)> {
    let (Some(alert), Some(critical)) = (own_state.alert_distance(), own_state.critical_distance())
    else {
        return None;
    };
    let viewer = perception.viewer();
    let kept = own_state.intention().and_then(|intention| {
        let (Some(belief), Some(patience)) = (own_state.belief(), own_state.patience()) else {
            ash_core::invariant!("{viewer:?} holds an intention with no belief or no patience")
        };
        if belief.target_died {
            return None;
        }
        // Spec 0005, S8, amendments 6 and 7: the species the intention
        // holds, not the senses, so a target out of the senses is forgotten
        // too. A forgotten target is no fruitless pursuit: it is not ignored.
        if own_state.regard(intention.target_species, perception.time()) != Regard::Threat {
            return None;
        }
        // Spec 0005, S7, amendment 10: a target the creature could strike at
        // this turn does not save a fruitless pursuit, so the check comes
        // before the pursuit and its draws.
        if intention.answer == Answer::Attack && fruitless(own_state, intention, perception.time())
        {
            // C33: an end of the ignoring can hold at this turn.
            // `still_ignored` ran before this rule, so check it here: else a
            // target that struck the creature, or left its senses, would miss
            // the new choice (C32).
            if ignoring_holds(perception, &mut None, intention.target, alert.exit) {
                ignored.push(intention.target);
            }
            return None;
        }
        // C28, C31, ADR 0006, clause 4: a take ends the intention before any
        // draw of its pursuit, and after the give-up (spec 0007, reading 1).
        if taken(
            perception,
            own_state,
            ignored,
            intention,
            alert.enter,
            critical.enter,
        ) {
            return None;
        }
        let action = match intention.answer {
            // C18: a sensed target renews the belief at this turn, so only a
            // target out of the senses can be lost. It is pursued in the
            // critical zone at its exit value.
            Answer::Attack if perception.perceives(intention.target) => act_on(
                perception,
                own_state,
                draws,
                offers,
                intention.target,
                critical.exit,
            ),
            Answer::Attack => pursued(perception, draws, offers, belief, patience, critical.exit),
            Answer::Warn => warned(
                perception,
                own_state,
                offers,
                intention,
                belief,
                patience,
                critical.enter,
            ),
        }?;
        Some((action, intention))
    });
    if kept.is_some() {
        return kept;
    }
    let (target, moves) = most_urgent_threat(
        perception,
        own_state,
        ignored,
        draws,
        alert.enter,
        critical.enter,
    )?;
    let (action, answer) = if moves <= critical.enter {
        let Some(action) = act_on(perception, own_state, draws, offers, target, critical.enter)
        else {
            ash_core::invariant!("{viewer:?} chose {target:?} outside its critical zone")
        };
        (action, Answer::Attack)
    } else {
        let Some(action) = warn_at(offers, target) else {
            ash_core::invariant!("{viewer:?} has no warn offered at {target:?} in its band")
        };
        (action, Answer::Warn)
    };
    Some((
        action,
        Intention {
            drive: Drive::AnswerAThreat,
            target,
            began: perception.time(),
            answer,
            target_species: perception.species(target),
        },
    ))
}

/// C33, spec 0005, S7, amendments 8 and 9: whether the pursuit of
/// `intention` is fruitless at `now`: more than the give-up time has passed
/// since the later of the time it began and the last attack of the
/// creature, whatever its target. Never for an entity with no give-up time
/// (C34, C37).
fn fruitless(own_state: &OwnState<'_>, intention: Intention, now: Time) -> bool {
    let Some(give_up_time) = own_state.give_up_time() else {
        return false;
    };
    let since = own_state
        .last_attack()
        .map_or(intention.began, |last_attack| {
            last_attack.max(intention.began)
        });
    now.units()
        .checked_sub(since.units())
        .is_some_and(|passed| passed > give_up_time)
}

/// C33, spec 0005, S7, amendment 12: the entities the viewer still ignores
/// at its turn, before the rule of the intention, in the order it began to
/// ignore them. The ignoring of an entity ends when the viewer does not
/// sense it at the exit value of its alert distance or less, or when it
/// struck the viewer since its last turn; a bump does not count. An entity
/// that died is no longer sensed, so its ignoring ends at the next turn.
pub(crate) fn still_ignored(
    perception: &Perception<'_>,
    own_state: &OwnState<'_>,
) -> Vec<EntityId> {
    let ignored = own_state.ignored();
    let Some(alert) = own_state.alert_distance() else {
        // Only the give-up writes an ignored entity, and only an entity with
        // an alert distance pursues (C37).
        return ignored.to_vec();
    };
    let mut near = None;
    ignored
        .iter()
        .copied()
        .filter(|&entity| ignoring_holds(perception, &mut near, entity, alert.exit))
        .collect()
}

/// C33: whether no end of the ignoring of `entity` holds at this turn of
/// the viewer: it senses `entity` at `exit` moves or fewer, the exit value
/// of its alert distance, and `entity` did not strike it since its last
/// turn; a bump does not count. `near` as `moves_within` keeps it.
fn ignoring_holds(
    perception: &Perception<'_>,
    near: &mut Option<Vec<(TilePosition, u32)>>,
    entity: EntityId,
    exit: u32,
) -> bool {
    perception.perceives(entity)
        && perception.contact(entity) != Some(ContactKind::Strike)
        && moves_within(
            perception,
            near,
            perception.position(perception.viewer()),
            perception.position(entity),
            exit,
        )
        .is_some()
}

/// C18 to C20, C23, C31: the act of the viewer on its held intention to
/// attack a target out of its senses, with its `belief` of a target that did
/// not die within its senses, or `None` when the intention ends. It ends when
/// its belief is older than its `patience`: a target that died or left out
/// of its senses is lost that way. The viewer takes one step to the believed
/// tile while that tile stands in the critical zone at `exit`; on that tile
/// it searches, as the roam chooses. A pursuit never reads the true position
/// of a target the viewer does not sense.
fn pursued(
    perception: &Perception<'_>,
    draws: &mut Draws,
    offers: &[Offer],
    belief: Belief,
    patience: u64,
    exit: u32,
) -> Option<Action> {
    let viewer = perception.viewer();
    if belief.is_older_than(patience, perception.time()) {
        return None;
    }
    if perception.position(viewer) == belief.tile {
        return Some(drive::roam(draws, offers));
    }
    step_toward(perception, draws, offers, belief.tile, exit)
}

/// C25, C30, C31: the act of the viewer on its held `intention` to warn,
/// with its `belief` of a target that did not die within its senses, or
/// `None` when the intention ends. It ends when the target enters the
/// critical zone at `enter`, and when no warn at the target is offered: the
/// target left beyond the exit value of the alert distance. A forgotten
/// harm ends the intention before this rule. Out of its senses, the target
/// leaves no offer: the viewer waits in place until its belief is older
/// than its `patience`.
fn warned(
    perception: &Perception<'_>,
    own_state: &OwnState<'_>,
    offers: &[Offer],
    intention: Intention,
    belief: Belief,
    patience: u64,
    enter: u32,
) -> Option<Action> {
    let target = intention.target;
    if !perception.perceives(target) {
        return (!belief.is_older_than(patience, perception.time())).then_some(Action::Wait);
    }
    let critical = threats_within(perception, own_state, enter)
        .iter()
        .any(|&(threat, _)| threat == target);
    if critical {
        return None;
    }
    warn_at(offers, target)
}

/// The offered warn at `target`, when there is one (C30).
fn warn_at(offers: &[Offer], target: EntityId) -> Option<Action> {
    offers
        .iter()
        .map(|offer| offer.action)
        .find(|&action| action == Action::Warn(target))
}

/// C27, C28: whether another candidate is more urgent than the target of
/// the held `intention`, so it takes the target. A candidate is a sensed
/// threat at `alert` moves or fewer, not in `ignored`; its zone is critical
/// at `critical` moves or fewer. The distance alone never takes the target,
/// and nothing is drawn.
fn taken(
    perception: &Perception<'_>,
    own_state: &OwnState<'_>,
    ignored: &[EntityId],
    intention: Intention,
    alert: u32,
    critical: u32,
) -> bool {
    let target = intention.target;
    // C24, C28, spec 0007, readings 2 and 3: the target holds the zone of its
    // answer while C25 keeps it, by the exit values, sensed or not. A target
    // out of the senses struck nothing since the last turn: a strike would
    // give it to the senses (spec 0005, S7, amendment 3).
    let held = (
        intention.answer == Answer::Attack,
        perception.perceives(target) && struck(perception, target),
    );
    // C27: the zone first, then the strike, so the larger pair is the more
    // urgent.
    threats_within(perception, own_state, alert)
        .into_iter()
        .filter(|&(threat, _)| threat != target && !ignored.contains(&threat))
        .any(|(threat, moves)| (moves <= critical, struck(perception, threat)) > held)
}

/// C25, C27, C33: the most urgent sensed threat at `alert` moves or fewer,
/// with its count of moves. It ranks the candidates by the zone, critical
/// at `critical` moves or fewer, then by a strike since the last turn of
/// the viewer, then by the nearest; among equals a draw for the purpose
/// target picks (C42). An entity in `ignored` is no candidate. `None` with
/// no threat that near.
fn most_urgent_threat(
    perception: &Perception<'_>,
    own_state: &OwnState<'_>,
    ignored: &[EntityId],
    draws: &mut Draws,
    alert: u32,
    critical: u32,
) -> Option<(EntityId, u32)> {
    // Spec 0005, S7, amendment 13: `threats_within` also serves the offer of
    // a warn, which reads no ignored entity, so only this search drops them.
    let mut threats = threats_within(perception, own_state, alert);
    threats.retain(|(threat, _)| !ignored.contains(threat));
    // C27: the zone, then the strike, then the nearest, so the largest key
    // is the most urgent.
    let rank = |&(threat, moves): &(EntityId, u32)| {
        (
            moves <= critical,
            struck(perception, threat),
            Reverse(moves),
        )
    };
    let most = threats.iter().map(rank).max();
    let most_urgent = threats
        .iter()
        .filter(|&threat| Some(rank(threat)) == most)
        .copied();
    drive::pick_evenly(draws, Purpose::Target, most_urgent)
}

/// C27: whether `entity`, which the viewer senses, struck it since its last
/// turn. A bump is no strike.
fn struck(perception: &Perception<'_>, entity: EntityId) -> bool {
    perception.contact(entity) == Some(ContactKind::Strike)
}

/// C23, C25, C30: every entity the viewer senses and whose species it
/// regards as a threat, at `most` moves or fewer, with its count of moves,
/// in creation order.
pub(crate) fn threats_within(
    perception: &Perception<'_>,
    own_state: &OwnState<'_>,
    most: u32,
) -> Vec<(EntityId, u32)> {
    let viewer = perception.viewer();
    let from = perception.position(viewer);
    let mut near = None;
    let mut threats = Vec::new();
    for entity in perception.entities() {
        if entity == viewer
            || own_state.regard(perception.species(entity), perception.time()) != Regard::Threat
        {
            continue;
        }
        let tile = perception.position(entity);
        if let Some(moves) = moves_within(perception, &mut near, from, tile, most) {
            threats.push((entity, moves));
        }
    }
    threats
}

/// C23: the count of moves from `from`, the viewer's own tile, to `tile`,
/// when it is `most` or fewer. `near` keeps the walk of the map from
/// `from`, which stops at `most` moves, across the calls of one turn. The
/// walk waits for the first tile that `floor` does not rule out: most turns
/// need none.
fn moves_within(
    perception: &Perception<'_>,
    near: &mut Option<Vec<(TilePosition, u32)>>,
    from: TilePosition,
    tile: TilePosition,
    most: u32,
) -> Option<u32> {
    (floor(from, tile) <= most)
        .then(|| near.get_or_insert_with(|| perception.map().moves_within(from, most)))
        .and_then(|near| moves_to(near, tile))
}

/// A floor on the count of moves from `from` to `to`: a move changes each
/// coordinate by one at most, so the larger difference of the two.
fn floor(from: TilePosition, to: TilePosition) -> u32 {
    from.x.abs_diff(to.x).max(from.y.abs_diff(to.y))
}

/// The count of moves to `tile` in `reached`, the result of a walk of the
/// map. `None` when the walk does not reach it.
fn moves_to(reached: &[(TilePosition, u32)], tile: TilePosition) -> Option<u32> {
    reached
        .iter()
        .find(|&&(reached, _)| reached == tile)
        .map(|&(_, moves)| moves)
}

/// A3, B43: the offered attack on `target`, when the viewer is offered one.
/// A viewer with an aim names a part of `target` that carries it and is not
/// out of use, as `BodyPlan::aimed` picks it from what the viewer perceives
/// of that body (B34). It attacks plainly with no aim, with no such part, or
/// with no offer of an aimed attack: a viewer with no see holds none (B31).
fn attack_on(
    perception: &Perception<'_>,
    own_state: &OwnState<'_>,
    draws: &mut Draws,
    offers: &[Offer],
    target: EntityId,
) -> Option<Action> {
    let from = perception.position(perception.viewer());
    let plain = offers.iter().map(|offer| offer.action).find(|&action| {
        matches!(action, Action::Attack { direction, aim: None }
            if perception.occupant(from.step(direction)) == Some(target))
    })?;
    let Action::Attack { direction, .. } = plain else {
        ash_core::invariant!("{plain:?} is no attack")
    };
    let aimable = |action: Action| matches!(action, Action::Attack { direction: toward, aim: Some(_) } if toward == direction);
    let Some(aim) = own_state.aim() else {
        return Some(plain);
    };
    if !offers.iter().any(|offer| aimable(offer.action)) {
        return Some(plain);
    }
    let signs = perception.sensed_health(target).body;
    let plan = signs.plan();
    let state = |part| match signs.part(part) {
        Some(signs) => signs.state,
        None => ash_core::invariant!("{plan:?} holds no {part:?}"),
    };
    let Some(part) = plan.aimed(aim, state, draws) else {
        return Some(plain);
    };
    let aimed = Action::Attack {
        direction,
        aim: Some(part),
    };
    if !offers.iter().any(|offer| offer.action == aimed) {
        ash_core::invariant!("{aimed:?} names a part of {target:?} that is not offered")
    }
    Some(aimed)
}

/// C23, C25: the act of the viewer on `target`, which it senses, while it
/// stands in the critical zone at `value`: the offered attack on it, the
/// offered warn at it when it is adjacent and the viewer strikes nothing
/// (B45), or `step_toward` its tile. `None` when `target` stands outside the
/// zone: nothing is drawn. A target the viewer can attack is adjacent, one
/// move away (A3). An intention to attack forms only toward a target at 1
/// move or more within the enter value of the critical distance, so `value`
/// is at least 1 and the attack needs no walk.
fn act_on(
    perception: &Perception<'_>,
    own_state: &OwnState<'_>,
    draws: &mut Draws,
    offers: &[Offer],
    target: EntityId,
    value: u32,
) -> Option<Action> {
    if let Some(attack) = attack_on(perception, own_state, draws, offers, target) {
        return Some(attack);
    }
    // B45, C25, C30: a creature that strikes nothing holds no attack. Beside
    // its target it warns in place of it, and the intention stays a pursuit,
    // which its give-up time ends (C33). A warn beyond the exit value of its
    // alert distance is no offer, so the intention ends instead. A viewer
    // that strikes steps on: its target may stand on the tile its belief
    // names and nowhere near it (C18).
    let beside = sense::is_adjacent(
        perception.map(),
        perception.position(perception.viewer()),
        perception.position(target),
    );
    if !own_state.strikes() && beside {
        return warn_at(offers, target);
    }
    step_toward(
        perception,
        draws,
        offers,
        perception.position(target),
        value,
    )
}

/// C23, C25: one offered move of the viewer along a shortest path to
/// `tile`, entities ignored, while `tile` stands at `value` moves or fewer.
/// A draw for the purpose step picks among several moves. `None` when
/// `tile` stands farther: nothing is drawn.
///
/// Moves are symmetric (R11), so the moves counted from `tile` are those to
/// it. One walk, which stops at `value` moves, gives the count of the
/// viewer and of every tile next to it that is one move nearer: a turn of
/// pursuit walks the tiles within `value` moves of `tile`, not the map. The
/// viewer never stands on `tile`, and the first move of a shortest path is
/// always offered, a bump included. So a turn in the zone with no step
/// crashes through `invariant!`.
fn step_toward(
    perception: &Perception<'_>,
    draws: &mut Draws,
    offers: &[Offer],
    tile: TilePosition,
    value: u32,
) -> Option<Action> {
    let viewer = perception.viewer();
    let from = perception.position(viewer);
    let toward = perception.map().moves_within(tile, value);
    let closer = moves_to(&toward, from)?.checked_sub(1);
    let steps = offers.iter().map(|offer| offer.action).filter(|&action| {
        matches!(action, Action::Move(direction)
            if closer.is_some() && moves_to(&toward, from.step(direction)) == closer)
    });
    match drive::pick_evenly(draws, Purpose::Step, steps) {
        Some(step) => Some(step),
        None => ash_core::invariant!("{viewer:?} has no step toward {tile:?}"),
    }
}

/// C33, ADR 0007, clause 3: the write of the entities that `entity`
/// ignores after its turn, the whole set `chosen`, first among the effects
/// of its choice. Nothing when the set does not change.
pub(crate) fn ignoring_written(
    store: &Store,
    entity: EntityId,
    chosen: Vec<EntityId>,
) -> Option<Effect> {
    (store.own_state(entity).ignored() != chosen.as_slice()).then_some(Effect::Ignore {
        entity,
        ignored: chosen,
    })
}

/// C5, C6, ADR 0007, clause 3: the write of the intention `chosen` by
/// `entity` at its turn, right after the ignored entities, then the changes
/// of disposition it causes, in order: toward the character it
/// targeted, then toward the one it targets now. A character whose
/// disposition stays the same perceives no change: the same target with a
/// new answer changes once. Nothing when the intention does not change. A
/// target that is no character, or no longer embodied, perceives no change.
pub(crate) fn written(store: &Store, entity: EntityId, chosen: Option<Intention>) -> Vec<Effect> {
    let held = store.own_state(entity).intention();
    if held == chosen {
        return Vec::new();
    }
    let mut effects = alloc::vec![Effect::Intend {
        entity,
        intention: chosen,
    }];
    let target = |intention: Option<Intention>| intention.map(|intention| intention.target);
    let (before, after) = (target(held), target(chosen));
    let after = after.filter(|&after| Some(after) != before);
    for toward in [before, after].into_iter().flatten() {
        let disposition = disposition_toward(chosen, toward);
        if disposition != disposition_toward(held, toward)
            && store.is_embodied(toward)
            && store.species(toward) == Species::Character
        {
            effects.push(Effect::Perceive(PerceivedChange {
                time: store.clock(),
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
