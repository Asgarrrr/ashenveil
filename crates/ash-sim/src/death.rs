//! What a death changes (D1, D2): the entity leaves the world and leaves a
//! corpse on its tile, and every character perceives the death. A dead
//! character opens an ellipsis, at whose end its stranger arrives (D6, D7,
//! D17).

use alloc::vec::Vec;

use ash_core::entity::EntityId;
use ash_core::tile::TilePosition;
use ash_core::time::Time;

use crate::belief;
use crate::effect::Effect;
use crate::map;
use crate::perception::{ChangeKind, PerceivedChange};
use crate::species::{Parameters, Species};
use crate::world::Store;

/// What a death leaves on the tile where the entity died (D2). Not an
/// entity: it has no id of its own, no scheduler entry and no controller.
/// It never acts and never blocks (D3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Corpse {
    /// The entity that died. Its id stays issued and is never embodied again
    /// (F2).
    pub(crate) entity: EntityId,
    pub(crate) position: TilePosition,
    pub(crate) died: Died,
    /// D1, B22: what killed the entity. The store keeps it; no character
    /// perceives it. A corpse shows what died, not how, and what a corpse
    /// tells is the traces design's question.
    pub(crate) cause: Cause,
}

/// What died: a character or a creature (D4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Died {
    Character,
    Creature,
}

/// D1, B22: what killed an entity. A hit that leaves the value of live
/// nothing, or blood that reached zero. No other cause exists (D, out of
/// scope).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cause {
    Hit,
    Blood,
}

/// D1, D2: the effects of the death of `entity`, which is embodied, at `at`,
/// in order: it leaves the world, its corpse lies on its tile, and every
/// character perceives its death at the time of the lethal hit or of the
/// last blood point it lost (A11, B22). A dead character then opens an
/// ellipsis: its stranger's arrival is pending to its end (D9, D17). A dead
/// entity is no longer embodied, so it holds no wound and no blood, and its
/// body keeps no event (B23).
///
/// It takes `at` rather than reading the clock: a death by blood happens at
/// the time of the event of its body, which comes before the turns of that
/// time (B23), and every change and the arrival it schedules read it (D9).
/// It takes `cause` for the same reason: the rule that kills knows whether
/// a hit or the blood did it, and the death itself cannot tell.
pub(crate) fn effects(store: &Store, entity: EntityId, at: Time, cause: Cause) -> Vec<Effect> {
    let died = match store.species(entity) {
        Species::Character => Died::Character,
        Species::BeingHostileByNature | Species::NeutralCreature => Died::Creature,
    };
    let mut effects = alloc::vec![
        Effect::ScheduleBody { entity, due: None },
        Effect::Remove { entity },
        Effect::LeaveCorpse(Corpse {
            entity,
            position: store.position(entity),
            died,
            cause,
        }),
        Effect::Perceive(PerceivedChange {
            time: at,
            entity,
            kind: ChangeKind::Death,
        }),
    ];
    effects.extend(belief::died(store, entity));
    if died == Died::Character {
        let Some(due) = at.units().checked_add(ellipsis()) else {
            ash_core::invariant!("the ellipsis after {entity:?} ends past the last time")
        };
        effects.push(Effect::ScheduleArrival {
            dead: entity,
            due: Time::new(due),
        });
    }
    effects
}

/// D18, B42: the time units of the ellipsis. The arriving character,
/// waiting, would heal a whole body from nothing: its maximum of blood plus
/// the maxima of every part of its plan, times its healing time. Today the
/// stranger's: 50 times 200. The sum is computed and dropped here, so no
/// total of points exists (B8). Never the numbers of the dead character.
fn ellipsis() -> u64 {
    let stranger = stranger();
    let points =
        stranger
            .body_plan
            .parts()
            .iter()
            .fold(u64::from(stranger.blood), |sum, planned| {
                match sum.checked_add(u64::from(planned.maximum())) {
                    Some(sum) => sum,
                    None => ash_core::invariant!("the maxima of a whole body outnumber a count"),
                }
            });
    let Some(ellipsis) = points.checked_mul(stranger.healing_time.get()) else {
        ash_core::invariant!("the ellipsis outlasts a time")
    };
    ellipsis
}

/// D6, C2: a stranger has the parameters of the species of the characters:
/// their body plan, blood, healing time and speed.
fn stranger() -> Parameters {
    Species::Character.parameters()
}

/// D7 to D10: the arrival of the stranger of `dead`, which comes now, at
/// the end of the ellipsis. The arrival leaves the scheduler, and the
/// stranger is created on the tile D8 gives on the world as it is now, due
/// now, after every entity still due now.
pub(crate) fn arrival(store: &Store, dead: EntityId) -> Vec<Effect> {
    let parameters = stranger();
    alloc::vec![
        Effect::Unschedule,
        Effect::CreateStranger {
            dead,
            time: store.clock(),
            parameters,
            position: arrival_tile(store, dead),
        },
    ]
}

/// D8: where the stranger of `dead` arrives. The tile where the world's
/// first character started, or, when an entity holds it, the free floor
/// tile the fewest moves away, the moves ignoring every entity. Among
/// equals, the first in row order: from the north, each row from the west.
fn arrival_tile(store: &Store, dead: EntityId) -> TilePosition {
    let free = |tile| store.occupant(tile).is_none();
    let nearest = store
        .map()
        .moves_from(map::CHARACTER_START)
        .into_iter()
        .filter(|&(tile, _)| free(tile))
        .min_by_key(|&(tile, moves)| (moves, tile.y, tile.x));
    match nearest {
        Some((tile, _)) => tile,
        None => ash_core::invariant!("no free floor tile is left for the stranger of {dead:?}"),
    }
}

#[cfg(test)]
mod tests;
