//! What a death changes (D1, D2): the entity leaves the world and leaves a
//! corpse on its tile, and every character perceives the death. A dead
//! character opens an ellipsis, at whose end its stranger arrives (D6, D7,
//! D17).

use alloc::vec::Vec;
use core::num::NonZeroU64;

use ash_core::entity::{EntityId, Speed};
use ash_core::tile::TilePosition;
use ash_core::time::Time;

use crate::combat::Health;
use crate::controller::Controller;
use crate::effect::Effect;
use crate::healing;
use crate::perception::{ChangeKind, PerceivedChange};
use crate::world::{self, World};

/// D6, R6: the speed of a character, which a stranger has.
const CHARACTER_SPEED: u64 = 1;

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
}

/// What died: a character or a creature (D4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Died {
    Character,
    Creature,
}

/// D1, D2: the effects of the death of `entity`, which is embodied, in
/// order: it leaves the world, its corpse lies on its tile, and every
/// character perceives its death at the time of the lethal hit (A11). A
/// dead character then opens an ellipsis: its stranger's arrival is
/// pending to its end (D9, D17).
pub(crate) fn effects(world: &World, entity: EntityId) -> Vec<Effect> {
    let died = match world.controller(entity) {
        Controller::Player => Died::Character,
        Controller::Wander | Controller::Aggression => Died::Creature,
    };
    let mut effects = alloc::vec![
        Effect::Remove { entity },
        Effect::LeaveCorpse(Corpse {
            entity,
            position: world.position(entity),
            died,
        }),
        Effect::Perceive(PerceivedChange {
            time: world.clock(),
            entity,
            kind: ChangeKind::Death,
        }),
    ];
    if died == Died::Character {
        let Some(due) = world.clock().units().checked_add(ellipsis()) else {
            ash_core::invariant!("the ellipsis after {entity:?} ends past the last time")
        };
        effects.push(Effect::ScheduleArrival {
            dead: entity,
            due: Time::new(due),
        });
    }
    effects
}

/// D18: the time units of the ellipsis. The arriving character, waiting,
/// would regain all its hit points from zero: its maximum hit points times
/// its healing time. Today the stranger's: 10 times 1000. Never the
/// numbers of the dead character.
pub(crate) fn ellipsis() -> u64 {
    let full = u64::from(stranger_health().max).checked_mul(stranger_healing_time().get());
    let Some(ellipsis) = full else {
        ash_core::invariant!("the ellipsis outlasts a time")
    };
    ellipsis
}

/// D6, A7: a stranger has all the hit points of a character.
fn stranger_health() -> Health {
    Health::full(Controller::Player)
}

/// D6, H2: a stranger has the healing time of a character.
fn stranger_healing_time() -> NonZeroU64 {
    healing::default_healing_time(Controller::Player)
}

/// D7 to D10: the arrival of the stranger of `dead`, which comes now, at
/// the end of the ellipsis. The arrival leaves the scheduler, and the
/// stranger is created on the tile D8 gives on the world as it is now, due
/// now, after every entity still due now.
pub(crate) fn arrival(world: &World, dead: EntityId) -> Vec<Effect> {
    alloc::vec![
        Effect::Unschedule,
        Effect::CreateStranger {
            dead,
            time: world.clock(),
            speed: Speed::new(CHARACTER_SPEED),
            position: arrival_tile(world, dead),
            health: stranger_health(),
            healing_time: stranger_healing_time(),
        },
    ]
}

/// D8: where the stranger of `dead` arrives. The tile where the world's
/// first character started, or, when an entity holds it, the free floor
/// tile the fewest moves away, the moves ignoring every entity. Among
/// equals, the first in row order: from the north, each row from the west.
fn arrival_tile(world: &World, dead: EntityId) -> TilePosition {
    let free = |tile| world.occupant(tile).is_none();
    let nearest = world
        .map()
        .moves_from(world::CHARACTER_START)
        .into_iter()
        .filter(|&(tile, _)| free(tile))
        .min_by_key(|&(tile, moves)| (moves, tile.y, tile.x));
    match nearest {
        Some((tile, _)) => tile,
        None => ash_core::invariant!("no free floor tile is left for the stranger of {dead:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D8: a creature holds its tile as a character does.
    #[test]
    fn the_stranger_arrives_on_no_tile_a_creature_holds() {
        let tile = |x, y| TilePosition { x, y, z: 0 };
        // The first character holds the start tile. Of the tiles one move
        // from it, the creature holds the first in row order.
        let mut world = World::new(0, Speed::new(1));
        world.create_entity(Speed::new(2), tile(2, 1), Controller::Wander);
        let victim = world.create_entity(Speed::new(1), tile(4, 4), Controller::Player);

        let arrivals: Vec<TilePosition> = arrival(&world, victim)
            .into_iter()
            .filter_map(|effect| match effect {
                Effect::CreateStranger { position, .. } => Some(position),
                _ => None,
            })
            .collect();
        assert_eq!(arrivals, [tile(1, 2)]);
    }
}
