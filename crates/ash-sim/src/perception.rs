//! What characters learn of the world (R15 to R18).

use alloc::vec::Vec;

use ash_core::entity::EntityId;
use ash_core::tile::{Direction, Terrain, TilePosition};
use ash_core::time::Time;

use crate::action::Offer;
use crate::combat::Condition;
use crate::death::Died;
use crate::intention;
use crate::map::Map;
use crate::sense::{self, ContactKind};
use crate::species::Species;
use crate::world::Store;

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
    /// A warn told this entity that it stands too close (C29).
    Warned(EntityId),
}

/// C5: what a character perceives of a creature's intention toward it: a
/// kind, never a number (R18). Derived from the intention, never stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disposition {
    /// A character's move into the creature is an attack on it (A1).
    Hostile,
    /// A character's move into the creature is a bump (A2).
    Neutral,
    /// The creature intends to warn the character (C5, C25). A move into it
    /// is a bump (A2).
    Warning,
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
        ChangeKind::Act(_) | ChangeKind::Death | ChangeKind::Arrival(_) => true,
    }
}

/// What an entity, its viewer, perceives of the world: the only view a
/// refusal reads (R10, F4). It shows no entity's speed, cost or next turn
/// (R18). The viewer perceives the whole map and the time (C16), and every
/// entity it senses (C14): its tile and its species (C15), the disposition
/// of a creature toward the viewer (A4, C5) and its condition (A10). The
/// tile is where the entity stands, or, for an entity sensed only by a past
/// strike or bump, the tile it struck or bumped from (spec 0005, S7,
/// amendment 3). A character senses every entity (C17, R16). A read of an
/// entity the viewer does not sense crashes through `invariant!`.
pub(crate) struct Perception<'w> {
    store: &'w Store,
    viewer: EntityId,
    /// Every entity the viewer senses, itself included, in creation order.
    sensed: Vec<Sensed>,
}

/// One entity a viewer senses, and the tile its senses give.
struct Sensed {
    entity: EntityId,
    tile: TilePosition,
    /// Spec 0005, S7, amendment 3: only a strike or a bump gives it, on the
    /// tile it struck or bumped from. It may stand elsewhere now, so no
    /// attack is offered on that tile on its account.
    by_a_past_contact: bool,
}

impl<'w> Perception<'w> {
    /// What `viewer` perceives of `store`, through its senses (ADR 0008,
    /// clause 3, C14). Each other entity is sensed once, here: a turn draws
    /// at most one line of sight to it. Sight or an adjacent tile gives the
    /// tile where an entity stands. Else a strike or a bump since the last
    /// turn of the viewer gives the tile it came from (spec 0005, S7,
    /// amendment 3). An entity no longer embodied gives nothing (C15).
    pub(crate) fn of(store: &'w Store, viewer: EntityId) -> Self {
        let (from, sight) = (store.position(viewer), store.sight(viewer));
        let contacts = store.contacts(viewer);
        let sensed = store
            .entities()
            .filter_map(|entity| {
                let to = store.position(entity);
                if entity == viewer || sense::senses_across(store.map(), sight, from, to) {
                    return Some(Sensed {
                        entity,
                        tile: to,
                        by_a_past_contact: false,
                    });
                }
                sense::contact_tile(contacts, entity).map(|tile| Sensed {
                    entity,
                    tile,
                    by_a_past_contact: true,
                })
            })
            .collect();
        Self {
            store,
            viewer,
            sensed,
        }
    }

    /// The entity that perceives (C5).
    pub(crate) fn viewer(&self) -> EntityId {
        self.viewer
    }

    /// The time of the turn being played (R1).
    pub(crate) fn time(&self) -> Time {
        self.store.clock()
    }

    /// Every entity the viewer senses, itself included, in creation order
    /// (C14, R16).
    pub(crate) fn entities(&self) -> impl Iterator<Item = EntityId> + '_ {
        self.sensed.iter().map(|sensed| sensed.entity)
    }

    /// Whether the viewer senses `entity` (C14). A dead entity is not
    /// embodied, and no sense gives it (C15).
    pub(crate) fn perceives(&self, entity: EntityId) -> bool {
        self.entities().any(|sensed| sensed == entity)
    }

    /// `entity` and its tile, which the viewer must sense: no choice reads
    /// the true state of an entity it does not sense (spec 0005, S5).
    fn sensed(&self, entity: EntityId) -> &Sensed {
        match self.sensed.iter().find(|sensed| sensed.entity == entity) {
            Some(sensed) => sensed,
            None => ash_core::invariant!("{:?} does not sense {entity:?}", self.viewer),
        }
    }

    /// The map, every tile of it (R16).
    pub(crate) fn map(&self) -> &'w Map {
        self.store.map()
    }

    /// The tile of `entity`, which the viewer senses (C15, R16): where it
    /// stands, or, for an entity sensed only by a past strike or bump, the
    /// tile it struck or bumped from, as it stood then. Such an entity may
    /// stand elsewhere now (spec 0005, S7, amendment 3).
    pub(crate) fn position(&self, entity: EntityId) -> TilePosition {
        self.sensed(entity).tile
    }

    /// The entity the viewer senses standing at `position`, if any (C14,
    /// R16). An entity sensed only by a past strike or bump is held on the
    /// tile it came from, not standing there (spec 0005, S7, amendment 3).
    pub(crate) fn occupant(&self, position: TilePosition) -> Option<EntityId> {
        self.sensed
            .iter()
            .find(|sensed| sensed.tile == position && !sensed.by_a_past_contact)
            .map(|sensed| sensed.entity)
    }

    /// C14, C33: whether `entity` struck or bumped the viewer since the
    /// last turn of the viewer, and which. A strike outweighs a bump.
    pub(crate) fn contact(&self, entity: EntityId) -> Option<ContactKind> {
        sense::contact_kind(self.store.contacts(self.viewer), self.sensed(entity).entity)
    }

    /// The species of `entity`, which the viewer senses (C15, R16).
    pub(crate) fn species(&self, entity: EntityId) -> Species {
        self.store.species(self.sensed(entity).entity)
    }

    /// The disposition of `entity` toward the viewer when it is a creature
    /// (A4, C5): warning or hostile when its intention targets the viewer,
    /// neutral otherwise. `None` for a character: it forms no intention
    /// (C37).
    ///
    /// For an entity sensed only by a past strike or bump, it reads the
    /// intention that entity holds now, not one the contact gave. No rule
    /// reads it for a creature today, and a creature rule must not: the
    /// creature would act on the true state of an entity out of its senses
    /// (pillar 2, C19).
    pub(crate) fn disposition(&self, entity: EntityId) -> Option<Disposition> {
        if self.species(entity) == Species::Character {
            return None;
        }
        let intention = self.store.own_state(entity).intention();
        Some(intention::disposition_toward(intention, self.viewer))
    }

    /// The condition of `entity` (A10, R16): a kind, never its hit points
    /// (R18).
    ///
    /// For an entity sensed only by a past strike or bump, it reads the
    /// condition that entity is in now, not one the contact gave. No rule
    /// reads it for a creature today, and a creature rule must not: the
    /// creature would act on the true state of an entity out of its senses
    /// (pillar 2, C19).
    pub(crate) fn condition(&self, entity: EntityId) -> Condition {
        self.store.health(self.sensed(entity).entity).condition()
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

#[cfg(test)]
mod tests;
