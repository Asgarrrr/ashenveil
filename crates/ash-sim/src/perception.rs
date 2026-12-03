//! What characters learn of the world (R15 to R18).

use alloc::vec::Vec;

use ash_core::entity::EntityId;
use ash_core::tile::{Direction, Terrain, TilePosition};
use ash_core::time::Time;

use crate::action::Offer;
use crate::body::{Body, Part};
use crate::combat::{Condition, Health};
use crate::death::Died;
use crate::healing;
use crate::map::Map;
use crate::species::Species;
use crate::world::World;

/// One change to `entity`, stamped with the time it happened (R17, A11).
/// Never an entity's speed, cost or next turn, and hit points only for the
/// character they belong to (R18, A9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PerceivedChange {
    pub time: Time,
    pub entity: EntityId,
    pub kind: ChangeKind,
}

/// What a perceived change says of its entity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeKind {
    /// What the entity did.
    Act(Outcome),
    /// The entity died and left the world (A8). Its lethal hit is the change
    /// before, at the same time.
    Death,
    /// A hit or a wait left the entity in another condition (A10, H6). That
    /// hit, or that wait and the hit points it gave, are the changes before,
    /// at the same time.
    Condition(Condition),
    /// A hit or a wait left the character with these hit points (A9, H6):
    /// the change after it, at the same time, before any change of condition
    /// (A11). Only that character perceives it (R18).
    HitPoints { current: u32, max: u32 },
    /// PROTOTYPE 0010: a hit wounded this part of the entity. Every
    /// character perceives it.
    Wound(Part),
    /// The choice of the creature at its turn left it in this disposition
    /// toward the character `toward` (C5, C6): the change right before the
    /// act of that turn, at the same time. Only `toward` perceives it.
    Disposition {
        toward: EntityId,
        disposition: Disposition,
    },
    /// The stranger arrived on this tile, at the time of the death it
    /// follows: the change after that death (D7, D10). It is the first
    /// change the stranger perceives (D11).
    Arrival(TilePosition),
}

/// What an action did (A11), naming its target where it has one. Never the
/// odds of a hit (A12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// A move reached the neighboring tile in this direction.
    Stepped(Direction),
    /// A wait let time pass.
    Waited,
    /// A move ran into this entity (R13): the mover stayed in place.
    Bumped(EntityId),
    /// An attack hit this entity (A6).
    Hit(EntityId),
    /// An attack missed this entity (A6).
    Missed(EntityId),
}

/// C5: what a character perceives of a creature's intention toward it: a
/// kind, never a number (R18). Derived from the intention, never stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disposition {
    /// A character's move into the creature is an attack on it (A1).
    Hostile,
    /// A character's move into the creature is a bump (A2).
    Neutral,
}

/// Whether `character` perceives `change`, a change of its lifetime (D5,
/// D11). Under whole-map perception (R16), it perceives every kind but
/// three: the hit points of another entity (R18), its own condition (A9)
/// and a disposition toward another character (C5).
pub(crate) fn perceives(character: EntityId, change: &PerceivedChange) -> bool {
    match change.kind {
        ChangeKind::HitPoints { .. } => change.entity == character,
        ChangeKind::Condition(_) => change.entity != character,
        ChangeKind::Disposition { toward, .. } => toward == character,
        ChangeKind::Act(_) | ChangeKind::Death | ChangeKind::Arrival(_) | ChangeKind::Wound(_) => {
            true
        }
    }
}

/// What an entity, its viewer, perceives of the world: the only view a
/// refusal reads (R10, F4). It shows no entity's speed, cost or next turn
/// (R18). Under whole-map perception (R16), every entity perceives the
/// whole map, the time, every entity, where it stands and its species
/// (C15), the disposition of every creature toward the viewer (A4, C5) and
/// the condition of every entity (A10).
pub(crate) struct Perception<'w> {
    world: &'w World,
    viewer: EntityId,
}

impl<'w> Perception<'w> {
    /// R16: `viewer` perceives the whole of `world`.
    pub(crate) fn whole_map(world: &'w World, viewer: EntityId) -> Self {
        Self { world, viewer }
    }

    /// The entity that perceives (C5).
    pub(crate) fn viewer(&self) -> EntityId {
        self.viewer
    }

    /// The time of the turn being played (R1).
    pub(crate) fn time(&self) -> Time {
        self.world.clock()
    }

    /// Every embodied entity, in creation order (R16).
    pub(crate) fn entities(&self) -> impl Iterator<Item = EntityId> + 'w {
        self.world.entities()
    }

    /// Whether the viewer perceives `entity`: under whole-map perception
    /// (R16), whether it is embodied. A dead entity is not (C31).
    pub(crate) fn perceives(&self, entity: EntityId) -> bool {
        self.world.is_embodied(entity)
    }

    /// The map, every tile of it (R16).
    pub(crate) fn map(&self) -> &'w Map {
        self.world.map()
    }

    /// Where `entity` stands (R16).
    pub(crate) fn position(&self, entity: EntityId) -> TilePosition {
        self.world.position(entity)
    }

    /// The entity standing at `position`, if any (R16).
    pub(crate) fn occupant(&self, position: TilePosition) -> Option<EntityId> {
        self.world.occupant(position)
    }

    /// The species of `entity` (C15, R16).
    pub(crate) fn species(&self, entity: EntityId) -> Species {
        self.world.species(entity)
    }

    /// The disposition of `entity` toward the viewer when it is a creature
    /// (A4, C5): hostile when its intention targets the viewer, neutral
    /// otherwise. `None` for a character: it forms no intention (C37).
    pub(crate) fn disposition(&self, entity: EntityId) -> Option<Disposition> {
        if self.species(entity) == Species::Character {
            return None;
        }
        let intention = self.world.own_state(entity).intention();
        Some(
            if intention.is_some_and(|intention| intention.target == self.viewer) {
                Disposition::Hostile
            } else {
                Disposition::Neutral
            },
        )
    }

    /// The condition of `entity` (A10, R16): a kind, never its hit points
    /// (R18).
    pub(crate) fn condition(&self, entity: EntityId) -> Condition {
        self.world.health(entity).condition()
    }
}

/// What a character perceives of the hit points of an entity: its own as
/// numbers (A9), those of any other entity as a condition (A10, R18).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PerceivedHealth {
    /// The hit points of the character itself.
    HitPoints { current: u32, max: u32 },
    /// The condition of another entity.
    Condition(Condition),
}

/// An entity a character perceives: where it stands, its hit points or its
/// condition and, for a creature, its disposition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PerceivedEntity {
    pub entity: EntityId,
    pub position: TilePosition,
    /// A4: a kind, never a number (R18). `None` for a character: it has no
    /// disposition.
    pub disposition: Option<Disposition>,
    pub health: PerceivedHealth,
    /// PROTOTYPE 0010: its wounds. A snapshot must carry every fact that a
    /// perceived change announces, for a controller that connects later.
    pub body: Body,
}

/// A corpse a character perceives (D4): where it lies, what died, and the
/// entity that died when the character recognizes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PerceivedCorpse {
    pub position: TilePosition,
    pub died: Died,
    /// `None` when the character does not recognize the corpse.
    pub entity: Option<EntityId>,
}

/// Everything one character perceives at `time` (R16).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub time: Time,
    /// The number of tiles in each row of `terrain`.
    pub width: u32,
    /// Level 0, row by row from the north, each row from the west.
    pub terrain: Vec<Terrain>,
    /// Every entity, in creation order.
    pub entities: Vec<PerceivedEntity>,
    /// Every corpse, in the order of the deaths (D2, D4).
    pub corpses: Vec<PerceivedCorpse>,
}

/// R16: the whole map, every entity and every corpse as `character`
/// perceives them, stamped with the clock. Hit points for `character` alone
/// (A9); a position, a disposition and a condition for the others: no
/// speed, cost, next turn or hit points (R18).
pub fn snapshot(world: &World, character: EntityId) -> Snapshot {
    // Read first: a `character` that is not embodied crashes here (F3),
    // instead of leaving a snapshot with no hit points.
    let Health { current, max } = world.health(character);
    let perception = Perception::whole_map(world, character);
    Snapshot {
        time: world.clock(),
        width: world.terrain_width(),
        terrain: world.terrain().to_vec(),
        entities: world
            .entities()
            .map(|entity| PerceivedEntity {
                entity,
                position: perception.position(entity),
                disposition: perception.disposition(entity),
                health: if entity == character {
                    PerceivedHealth::HitPoints { current, max }
                } else {
                    PerceivedHealth::Condition(perception.condition(entity))
                },
                body: world.body(entity),
            })
            .collect(),
        corpses: perceived_corpses(world, character),
    }
}

/// D4, R16: every corpse, in the order of the deaths, as `character`
/// perceives it. It recognizes the corpse of an entity it perceived alive:
/// one that died after its creation or its arrival. A stranger recognizes
/// the corpses of the deaths after its arrival alone (D11), from the rank
/// recorded then. A character that no death created recognizes every
/// corpse. Read from saved state, never from the perceived changes (F6).
fn perceived_corpses(world: &World, character: EntityId) -> Vec<PerceivedCorpse> {
    let first_recognized = world.first_recognized_corpse(character);
    world
        .corpses()
        .into_iter()
        .zip(0_u64..)
        .map(|(corpse, rank)| PerceivedCorpse {
            position: corpse.position,
            died: corpse.died,
            entity: first_recognized
                .is_none_or(|first| rank >= first)
                .then_some(corpse.entity),
        })
        .collect()
}

/// The turn of the awaited character, for its own controller alone (R9,
/// R18, H7): its offers and its healing numbers, in time units.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turn {
    pub offers: Vec<Offer>,
    /// H2: the waiting that gives the character one hit point.
    pub healing_time: u64,
    /// H4: the waiting since its last hit point regained.
    pub waiting_time: u64,
    /// H10: the waiting that brings it to its maximum hit points.
    pub time_to_full_hit_points: u64,
}

/// R9, H7, H10: the turn of `character`. `None` when the world awaits
/// another entity: its costs and its healing numbers go only to its own
/// controller (R18).
pub fn turn(world: &World, character: EntityId) -> Option<Turn> {
    (world.awaited() == character).then(|| Turn {
        offers: world.offers(),
        healing_time: world.healing_time(character).get(),
        waiting_time: world.waiting_time(character),
        time_to_full_hit_points: healing::time_to_full_hit_points(world, character),
    })
}

#[cfg(test)]
mod tests;
