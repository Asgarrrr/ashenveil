//! What characters learn of the world (R15 to R18).

use alloc::vec::Vec;

use ash_core::entity::EntityId;
use ash_core::tile::{Direction, Terrain, TilePosition};
use ash_core::time::Time;

use crate::action::Offer;
use crate::body::bleeding::Drain;
use crate::body::blood::Blood;
use crate::body::function::{self, Carried};
use crate::body::mark::BloodMark;
use crate::body::plan::{BodyPlan, PARTS, Part};
use crate::body::{self, Body, PartState};
use crate::combat::{self, Condition};
use crate::death::Died;
use crate::intention;
use crate::map::Map;
use crate::sense::{self, ContactKind};
use crate::species::Species;
use crate::world::Store;

/// One change to `entity`, stamped with the time it happened (R17, A11).
/// Never an entity's speed, cost or next turn, and the numbers of a body
/// only for the character it belongs to (R18, B33).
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
    /// A hit or a wait left the entity in another condition (B35, H6). That
    /// hit, or that wait and the point it gave, are the changes before, at
    /// the same time. Only another character perceives it (B34).
    Condition(Condition),
    /// A hit or a wait left this part of the entity in another state (B9,
    /// B36). Only another character perceives it: the character it belongs
    /// to reads its numbers instead (B33, B34).
    PartState { part: Part, state: PartState },
    /// A hit left the entity bleeding, or the last of its wounds stopped
    /// (B20, B34, B36). Only another character perceives it: the character it
    /// belongs to reads its bleeding in numbers instead (B33).
    Bleeds(bool),
    /// A hit left the entity striking nothing, or a wait gave it back a
    /// carrier of strike (B15, B45): the sign `SensedHealth::can_strike`
    /// shows, sent when it changes so no reader keeps a stale one. Only
    /// another character perceives it, like the bleeding (B34).
    Strikes(bool),
    /// A hit or a wait left the character with this body (B33, H6): the
    /// change after it, at the same time, before any change of a part state
    /// or of the condition (B36). Only that character perceives it (R18).
    Health(OwnHealth),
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
    /// The step of the entity, which bleeds, left this blood mark on the tile
    /// it left: the change right after that step, at the same time (B24). The
    /// mark itself names no one: a snapshot shows it with no entity.
    BloodMark(BloodMark),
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
    /// An attack hit this entity on this part (A6, B7, B36).
    Hit { target: EntityId, part: Part },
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
/// four: the body numbers of another entity (R18, B33), its own condition,
/// its own part states, its own bleeding and whether it strikes, which its
/// numbers already give (B34), and a disposition toward another character
/// (C5).
pub(crate) fn perceives(character: EntityId, change: &PerceivedChange) -> bool {
    match change.kind {
        ChangeKind::Health(_) => change.entity == character,
        ChangeKind::Condition(_)
        | ChangeKind::PartState { .. }
        | ChangeKind::Bleeds(_)
        | ChangeKind::Strikes(_) => change.entity != character,
        ChangeKind::Disposition { toward, .. } => toward == character,
        ChangeKind::Act(_)
        | ChangeKind::Death
        | ChangeKind::Arrival(_)
        | ChangeKind::BloodMark(_) => true,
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

    /// B1, B34: the body plan of `entity`, which the viewer senses. The plan
    /// comes with the species, so what each part carries is perceived. It
    /// never changes, so an entity sensed only by a past strike or bump
    /// gives the plan it had then.
    pub(crate) fn body_plan(&self, entity: EntityId) -> BodyPlan {
        self.store.body_plan(self.sensed(entity).entity)
    }

    /// What the viewer perceives of the body of `entity` (B34, B35, R16):
    /// the state of each part, what each part carries, whether it bleeds and
    /// the condition. Never a number (R18).
    ///
    /// For an entity sensed only by a past strike or bump, it reads the body
    /// that entity holds now, not one the contact gave. A creature perceives
    /// the signs of what it senses (B34, rule 15), so a creature rule may
    /// read it for an entity it senses where it stands, as `occupant` gives
    /// one. A creature rule must not read it for an entity sensed only by a
    /// past contact: the creature would act on the true state of an entity
    /// out of its senses (pillar 2, C19).
    pub(crate) fn sensed_health(&self, entity: EntityId) -> SensedHealth {
        let sensed = self.sensed(entity).entity;
        sensed_health(
            self.store.body_plan(sensed),
            self.store.body(sensed),
            body::drain_of(self.store, sensed, self.time()).bleeds(),
        )
    }
}

/// B33: what a character perceives of its own body: the points and the
/// maximum of each part of its plan, its blood, and what its wounds drain.
/// Only that character perceives it (R18).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnHealth {
    pub body: PerceivedBody<PartPoints>,
    pub blood: Blood,
    /// B33: its bleeding per 100 time units, and the blood its wounds will
    /// still drain at its present value of retain.
    pub drain: Drain,
}

/// B34, B35: what every other character perceives of a body: the state of
/// each part of its plan, what each part carries, whether it bleeds, and its
/// condition. Never a number (R18).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SensedHealth {
    pub body: PerceivedBody<PartSigns>,
    /// B34: whether it bleeds, a sign and no number.
    pub bleeds: bool,
    pub condition: Condition,
    /// B45, H9, Open readings: whether it can strike. B34 gives what each
    /// part carries but no combine, so a reader cannot derive it from the
    /// states of the parts: the rule stays here, where it exists once. It is
    /// a sign and no number (R18).
    pub can_strike: bool,
}

/// B33: the points of one part of a character's own body, and its maximum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartPoints {
    pub current: u32,
    pub max: u32,
}

/// B34: the signs one part of another body shows: its state and the
/// functions it carries. The plan comes with the species, so the carriers
/// travel with the body and no reader holds a table of the plans.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartSigns {
    pub state: PartState,
    pub carries: Carried,
}

/// Reading 12: what a character perceives of one body: its plan, and one
/// slot for each part of the union of the plans, addressed by `Part` and
/// empty for a part the plan does not hold. A fixed size, so
/// `PerceivedChange` and `PerceivedEntity` keep `Copy`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PerceivedBody<T: Copy> {
    plan: BodyPlan,
    slots: [Option<T>; PARTS],
}

impl<T: Copy> PerceivedBody<T> {
    /// The body of `plan` whose each part holds what `perceived` gives it.
    fn of_plan(plan: BodyPlan, perceived: impl Fn(Part) -> T) -> Self {
        let mut slots = [None; PARTS];
        for planned in plan.parts() {
            slots[planned.part().slot()] = Some(perceived(planned.part()));
        }
        Self { plan, slots }
    }

    /// B1: the plan this body follows.
    pub fn plan(&self) -> BodyPlan {
        self.plan
    }

    /// What is perceived of `part`; `None` for a part its plan does not
    /// hold.
    pub fn part(&self, part: Part) -> Option<T> {
        self.slots[part.slot()]
    }

    /// Each part of its plan, in plan order, with what is perceived of it.
    /// Plan order is a rule, not a layout: B39 breaks a healing tie by it.
    pub fn parts(&self) -> impl Iterator<Item = (Part, T)> + '_ {
        self.plan.parts().iter().filter_map(|planned| {
            self.part(planned.part())
                .map(|perceived| (planned.part(), perceived))
        })
    }
}

/// B33: the numbers of `body` under `plan`, for its own controller alone
/// (R18). It takes the body, not an entity: a rule shows the body its
/// effects leave, which the store does not hold yet (F4).
pub(crate) fn own_health(plan: BodyPlan, body: Body, drain: Drain) -> OwnHealth {
    OwnHealth {
        body: PerceivedBody::of_plan(plan, |part| PartPoints {
            current: body.points(plan, part),
            max: match plan.planned(part) {
                Some(planned) => planned.maximum(),
                None => ash_core::invariant!("{plan:?} holds no {part:?}"),
            },
        }),
        blood: body.blood(),
        drain,
    }
}

/// B34, B35, B45: the signs `body` shows to every other character under
/// `plan`, bleeding or not.
pub(crate) fn sensed_health(plan: BodyPlan, body: Body, bleeds: bool) -> SensedHealth {
    SensedHealth {
        can_strike: function::strikes(plan, body),
        body: PerceivedBody::of_plan(plan, |part| PartSigns {
            state: body.state(plan, part),
            carries: match plan.planned(part) {
                Some(planned) => planned.carries(),
                None => ash_core::invariant!("{plan:?} holds no {part:?}"),
            },
        }),
        bleeds,
        condition: combat::condition(plan, body),
    }
}

/// What a character perceives of the body of an entity: its own in numbers
/// (B33), any other entity's as signs (B34, B35, R18).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PerceivedHealth {
    /// The body of the character itself, in numbers.
    Own(OwnHealth),
    /// The signs of another entity's body.
    Sensed(SensedHealth),
}

/// An entity a character perceives: where it stands, the numbers or the
/// signs of its body and, for a creature, its disposition.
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
    /// Every blood mark, row by row from the north, each row from the west
    /// (B24).
    pub blood_marks: Vec<BloodMark>,
}

/// The turn of the awaited character, for its own controller alone (R9,
/// R18, H7): its offers and its healing numbers, in time units.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turn {
    pub offers: Vec<Offer>,
    /// H2, B38: the waiting that gives the character one point.
    pub healing_time: u64,
    /// H4: the waiting since its last point regained.
    pub waiting_time: u64,
    /// B41, H10: the waiting that brings it to a whole body.
    pub time_to_a_whole_body: u64,
}

#[cfg(test)]
mod tests;
