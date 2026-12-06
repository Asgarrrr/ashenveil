//! The store of a world: its saved state, without its seed, and the fields
//! derivable from it (ADR 0008, clause 1). A rule reads it; only `apply`
//! writes it.

use alloc::vec::Vec;
use core::num::NonZeroU64;

use ash_core::draw::Purpose;
use ash_core::entity::{EntityId, EntityIds, Speed};
use ash_core::tile::{Terrain, TilePosition};
use ash_core::time::Time;

use crate::belief::Belief;
use crate::body::Body;
use crate::body::blood::Remainder;
use crate::body::function::{self, Function};
use crate::body::mark::BloodMark;
use crate::body::plan::BodyPlan;
use crate::body::wound::Wound;
use crate::controller::Controller;
use crate::death::Corpse;
use crate::intention::Intention;
use crate::map::Map;
use crate::own_state::OwnState;
use crate::regard::MemoryOfAHarm;
use crate::scheduler::{Entry, Scheduler};
use crate::sense::{Contact, Sight};
use crate::species::{Parameters, Species};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Entity {
    pub(super) id: EntityId,
    pub(super) position: TilePosition,
    pub(super) controller: Controller,
    /// C2, F6: its own copy of the parameters of its species, set at the
    /// creation and never changed after it, its healing time included (H2).
    pub(super) parameters: Parameters,
    /// B2, B19: the current points of each part of its plan, and its blood.
    pub(super) body: Body,
    /// B11, B20, F6: the wounds its hits opened, in the order they opened. A
    /// wound that stopped is dropped (reading 7). Written by the rules of the
    /// body alone (C39).
    pub(super) wounds: Vec<Wound>,
    /// B21, F6: what its bleeding drained short of a whole blood point, and
    /// the time up to which that loss is counted. Written by the rules of
    /// the body alone (C39).
    pub(super) remainder: Remainder,
    /// H3, H4: the time units waited since the last point regained.
    pub(super) waiting_time: u64,
    /// C11, F6: at most one memory of a harm per species, written by the
    /// attacks it receives (C39).
    pub(super) memories: Vec<MemoryOfAHarm>,
    /// C4, F6: what it is set on, written by its choice alone (C39).
    pub(super) intention: Option<Intention>,
    /// C18, F6: where it holds the target of its intention to be, written
    /// by the rules alone (C39).
    pub(super) belief: Option<Belief>,
    /// C33, C39, F6: the time of the last attack it made, hit or miss,
    /// written by the rule of the attack alone.
    pub(super) last_attack: Option<Time>,
    /// C33, C39, F6: the entities it ignores, written by its choice alone.
    pub(super) ignored: Vec<EntityId>,
    /// C14, C40, F6: the strikes and the bumps it received since its last
    /// turn, in order. Perception, not own state: the own state does not
    /// expose them.
    pub(super) contacts: Vec<Contact>,
}

/// D6, F6: the stranger of a dead character, as the world records it at
/// the arrival.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Stranger {
    pub(super) dead: EntityId,
    pub(super) id: EntityId,
    /// D4, D11: the rank of the first corpse the stranger recognizes: the
    /// count of the corpses at its arrival. It perceived alive only the
    /// entities of the later deaths.
    pub(super) first_recognized_corpse: u64,
}

/// F3: what a total lookup finds under an id the world issued. Never a bare
/// absence.
pub(super) enum Lookup {
    /// The entity is embodied in this world: its row in `entities`.
    Embodied(usize),
    /// The world issued the id, and no entity is embodied under it: the
    /// entity died (A8).
    NotEmbodied,
}

/// ADR 0008, clause 1: every saved field of a world but its seed, and
/// every field derivable from them. Its fields are visible to the world and
/// its children: `apply` writes them, and the world and its tests may read
/// them directly. Every other reader goes through the queries below.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Store {
    pub(super) map: Map,
    /// F2: every id this world issued, to the living and to the dead.
    pub(super) ids: EntityIds,
    /// The embodied entities, in creation order.
    pub(super) entities: Vec<Entity>,
    /// Its next entry is the turn being played: the clock and the awaited
    /// entity derive from it.
    pub(super) scheduler: Scheduler,
    /// F6, ADR 0006, clause 3: the count of draws each subject consumed for
    /// each purpose, its next index. A purpose a subject never drew for has
    /// no entry: its count is zero.
    pub(super) draw_counts: Vec<(EntityId, Purpose, u64)>,
    /// F6, D12: every corpse, each under its rank among the deaths of this
    /// world. The rank is the explicit key of their order (ADR 0001, point
    /// 5). It is the count of the earlier corpses: an effect that removes a
    /// corpse needs a saved counter of deaths first.
    pub(super) corpses: Vec<(u64, Corpse)>,
    /// F6, B24: every blood mark, a set keyed by its tile and held in the
    /// order of that key (ADR 0001, point 5), so the order the marks were
    /// left in is no layout a reader sees.
    pub(super) blood_marks: Vec<BloodMark>,
    /// F6, D6: the stranger of each dead character, in the order of the
    /// arrivals.
    pub(super) strangers: Vec<Stranger>,
}

impl Store {
    /// The time of the turn being played (R1).
    pub(crate) fn clock(&self) -> Time {
        self.head().0
    }

    /// The character whose controller the world waits for. Time stops until
    /// it acts (R2).
    pub(crate) fn awaited(&self) -> EntityId {
        match self.head().1 {
            Entry::Turn(character) => character,
            Entry::Arrival { dead } => {
                ash_core::invariant!("the arrival after {dead:?} is awaited")
            }
            Entry::Body(entity) => {
                ash_core::invariant!("the event of the body of {entity:?} is awaited")
            }
        }
    }

    /// The map, which every character perceives whole (R16).
    pub(crate) fn map(&self) -> &Map {
        &self.map
    }

    /// The number of tiles in each row of the terrain.
    pub(crate) fn terrain_width(&self) -> u32 {
        self.map.width()
    }

    /// Every tile of level 0, row by row from the north, each row from the
    /// west. Under whole-map perception (R16), every character perceives it.
    pub(crate) fn terrain(&self) -> &[Terrain] {
        self.map.tiles()
    }

    /// Every embodied entity, in creation order. Under whole-map perception
    /// (R16), every character perceives each of them.
    pub(crate) fn entities(&self) -> impl Iterator<Item = EntityId> + '_ {
        self.entities.iter().map(|entity| entity.id)
    }

    /// Every corpse, in the order of the deaths (D2). Under whole-map
    /// perception (R16), every character perceives each of them (D4).
    pub(crate) fn corpses(&self) -> Vec<Corpse> {
        let mut ranked = self.corpses.clone();
        ranked.sort_unstable_by_key(|&(rank, _)| rank);
        ranked.into_iter().map(|(_, corpse)| corpse).collect()
    }

    /// B24: every blood mark, row by row from the north, each row from the
    /// west. Under whole-map perception (R16), every character perceives
    /// each of them, as it perceives every corpse (D4).
    pub(crate) fn blood_marks(&self) -> &[BloodMark] {
        &self.blood_marks
    }

    /// Where `entity`, which is embodied, stands. Under whole-map perception
    /// (R16), every character perceives it.
    pub(crate) fn position(&self, entity: EntityId) -> TilePosition {
        self.entity(entity).position
    }

    /// D6, F3: the stranger that follows `entity`, a dead character. `None`
    /// for an entity that lives, and for a dead creature. An id this world
    /// never issued crashes through `invariant!`.
    pub(super) fn stranger_of(&self, entity: EntityId) -> Option<EntityId> {
        if !self.ids.has_issued(entity) {
            ash_core::invariant!("this world never issued {entity:?}");
        }
        self.strangers
            .iter()
            .find(|stranger| stranger.dead == entity)
            .map(|stranger| stranger.id)
    }

    /// F3: whether `entity` is embodied in this world. An id this world
    /// never issued crashes through `invariant!`.
    pub(crate) fn is_embodied(&self, entity: EntityId) -> bool {
        matches!(self.lookup(entity), Lookup::Embodied(_))
    }

    /// D4, D11: the rank of the first corpse `character` recognizes, as
    /// recorded at its arrival. `None` for a character that no death
    /// created: it recognizes every corpse.
    pub(super) fn first_recognized_corpse(&self, character: EntityId) -> Option<u64> {
        self.strangers
            .iter()
            .find(|stranger| stranger.id == character)
            .map(|stranger| stranger.first_recognized_corpse)
    }

    /// The count of draws `subject` consumed for `purpose`, its next index:
    /// test and replay evidence (ADR 0006, clause 3).
    pub(super) fn draw_count(&self, subject: EntityId, purpose: Purpose) -> u64 {
        self.draw_counts
            .iter()
            .find(|&&(drawer, drawn, _)| drawer == subject && drawn == purpose)
            .map_or(0, |&(.., count)| count)
    }

    /// The scheduler's next entry, with its due time: the turn being
    /// played, or an arrival that comes now.
    pub(crate) fn head(&self) -> (Time, Entry) {
        match self.scheduler.head() {
            Some(head) => head,
            None => ash_core::invariant!("no entity is scheduled"),
        }
    }

    /// The entity standing at `position`, if any.
    pub(crate) fn occupant(&self, position: TilePosition) -> Option<EntityId> {
        self.entities
            .iter()
            .find(|entity| entity.position == position)
            .map(|entity| entity.id)
    }

    pub(crate) fn speed(&self, entity: EntityId) -> Speed {
        self.entity(entity).parameters.speed
    }

    /// What the sight of `entity` reaches (C14, C17): the reach of its
    /// species multiplied by its value of see, rounded down (B16). Derived
    /// from a parameter and a body, never saved (ADR 0001, point 6).
    pub(crate) fn sight(&self, entity: EntityId) -> Sight {
        let entity = self.entity(entity);
        entity.parameters.sight.multiplied_by(function::value(
            entity.parameters.body_plan,
            entity.body,
            Function::See,
        ))
    }

    /// The species of `entity` (C2).
    pub(crate) fn species(&self, entity: EntityId) -> Species {
        self.entity(entity).parameters.species
    }

    /// The own state of `entity`, the third input of its controller (ADR
    /// 0007). A controller reads only the own state of its entity; the
    /// whole-map perception reads that of another entity to derive its
    /// disposition (C5).
    pub(crate) fn own_state(&self, entity: EntityId) -> OwnState<'_> {
        let entity = self.entity(entity);
        OwnState::new(
            &entity.parameters,
            &entity.memories,
            entity.intention,
            entity.belief,
            entity.last_attack,
            &entity.ignored,
            // B15, B45: derived from its body, never saved (ADR 0001,
            // point 6).
            function::strikes(entity.parameters.body_plan, entity.body),
        )
    }

    /// C14: the strikes and the bumps that `entity` received since its last
    /// turn, in order. Its senses and its perception read them (C40).
    pub(crate) fn contacts(&self, entity: EntityId) -> &[Contact] {
        &self.entity(entity).contacts
    }

    /// The body of `entity` (B2, B19): the points of each part of its plan
    /// and its blood. Only its own controller may learn the numbers (B33,
    /// R18); every other character reads the signs of B34.
    pub(crate) fn body(&self, entity: EntityId) -> Body {
        self.entity(entity).body
    }

    /// B11, B20: the wounds of `entity` that bleed, in the order they
    /// opened. Only its own controller may learn their numbers (B33, R18);
    /// every other character reads whether it bleeds (B34).
    pub(crate) fn wounds(&self, entity: EntityId) -> &[Wound] {
        &self.entity(entity).wounds
    }

    /// B21: what the bleeding of `entity` drained short of a whole blood
    /// point, and the time up to which that loss is counted. No character
    /// perceives it (B33).
    pub(crate) fn remainder(&self, entity: EntityId) -> Remainder {
        self.entity(entity).remainder
    }

    /// The body plan of `entity` (B1). Its species gives it, and no rule
    /// changes it (C2).
    pub(crate) fn body_plan(&self, entity: EntityId) -> BodyPlan {
        self.entity(entity).parameters.body_plan
    }

    /// The healing time of `entity` (H2). Only its own controller may learn
    /// it (H7).
    pub(crate) fn healing_time(&self, entity: EntityId) -> NonZeroU64 {
        self.entity(entity).parameters.healing_time
    }

    /// The waiting time of `entity` (H4). Only its own controller may learn
    /// it (H7).
    pub(crate) fn waiting_time(&self, entity: EntityId) -> u64 {
        self.entity(entity).waiting_time
    }

    /// F3: the total lookup. An id this world never issued crashes through
    /// `invariant!`.
    pub(super) fn lookup(&self, entity: EntityId) -> Lookup {
        let embodied = |candidate: &Entity| candidate.id == entity;
        match self.entities.iter().position(embodied) {
            Some(row) => Lookup::Embodied(row),
            None if self.ids.has_issued(entity) => Lookup::NotEmbodied,
            None => ash_core::invariant!("this world never issued {entity:?}"),
        }
    }

    /// The row of `entity`, which is embodied: a rule names only entities it
    /// perceives or the one whose turn it is.
    pub(super) fn row(&self, entity: EntityId) -> usize {
        match self.lookup(entity) {
            Lookup::Embodied(row) => row,
            Lookup::NotEmbodied => ash_core::invariant!("{entity:?} is not embodied"),
        }
    }

    /// The entry of `entity`, which is embodied. `pub(super)` only because
    /// one test of the world reads it.
    pub(super) fn entity(&self, entity: EntityId) -> &Entity {
        &self.entities[self.row(entity)]
    }
}
