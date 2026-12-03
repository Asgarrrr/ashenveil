//! One simulated world: its clock, entities, schedule and history.

use alloc::vec::Vec;
use core::num::NonZeroU64;

use ash_core::draw::{Draws, Purpose};
use ash_core::entity::{EntityId, EntityIds, Speed};
use ash_core::tile::{Terrain, TilePosition};
use ash_core::time::Time;

use crate::action::{self, Action, Offer, Refused};
use crate::combat::Health;
use crate::controller::{self, Choice, Controller};
use crate::death::{self, Corpse};
use crate::effect::{Effect, Effects};
use crate::intention::Intention;
use crate::map::{CHARACTER_START, HOSTILE_START, Map, NEUTRAL_START};
use crate::own_state::OwnState;
use crate::perception::{self, ChangeKind, PerceivedChange, Perception};
use crate::regard::MemoryOfAHarm;
use crate::scheduler::{Entry, Scheduler};
use crate::species::{Parameters, Species};

#[derive(Clone, Debug, PartialEq, Eq)]
struct Entity {
    id: EntityId,
    position: TilePosition,
    controller: Controller,
    /// C2, F6: its own copy of the parameters of its species, set at the
    /// creation and never changed after it, its healing time included (H2).
    parameters: Parameters,
    health: Health,
    /// H3, H4: the time units waited since the last hit point regained.
    waiting_time: u64,
    /// C11, F6: at most one memory of a harm per species, written by the
    /// attacks it receives (C39).
    memories: Vec<MemoryOfAHarm>,
    /// C4, F6: what it is set on, written by its choice alone (C39).
    intention: Option<Intention>,
}

/// D6, F6: the stranger of a dead character, as the world records it at
/// the arrival.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stranger {
    dead: EntityId,
    id: EntityId,
    /// D4, D11: the rank of the first corpse the stranger recognizes: the
    /// count of the corpses at its arrival. It perceived alive only the
    /// entities of the later deaths.
    first_recognized_corpse: u64,
}

/// F3: what a total lookup finds under an id the world issued. Never a bare
/// absence.
enum Lookup {
    /// The entity is embodied in this world: its row in `entities`.
    Embodied(usize),
    /// The world issued the id, and no entity is embodied under it: the
    /// entity died (A8).
    NotEmbodied,
}

/// No id or row is `NONE`: `EntityIds` never issues `u32::MAX`.
const NONE: u32 = u32::MAX;

/// Throwaway prototype of `docs/plans/0009-performance-analysis.md`: a
/// mechanism derived from `entities` (ADR 0001, point 5), never read by a
/// rule. The row of each embodied entity by id, and the entity on each tile.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Index {
    rows: Vec<u32>,
    occupants: Vec<u32>,
}

impl Index {
    fn on(map: &Map) -> Self {
        Self {
            rows: Vec::new(),
            occupants: alloc::vec![NONE; map.tiles().len()],
        }
    }
}

/// The position of `id` in a table by id.
fn slot(id: EntityId) -> usize {
    match usize::try_from(id.get()) {
        Ok(slot) => slot,
        Err(_) => ash_core::invariant!("{id:?} has no slot"),
    }
}

/// The position of `purpose` in a row of draw counts.
fn rank(purpose: Purpose) -> usize {
    match Purpose::ALL.iter().position(|&listed| listed == purpose) {
        Some(rank) => rank,
        None => ash_core::invariant!("{purpose:?} is missing from `Purpose::ALL`"),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct World {
    map: Map,
    /// F2: every id this world issued, to the living and to the dead.
    ids: EntityIds,
    /// The embodied entities, in creation order.
    entities: Vec<Entity>,
    /// Its next entry is the turn being played: the clock and the awaited
    /// entity derive from it.
    scheduler: Scheduler,
    /// F6, ADR 0006: every draw of this world derives from it. No rule and
    /// no controller reads it: they receive a handle (`draws_of`).
    seed: u64,
    /// F6, ADR 0006, clause 3: the count of draws each subject consumed for
    /// each purpose, its next index, by id, then by rank in `Purpose::ALL`.
    /// A subject past the end never drew: its counts are zero.
    draw_counts: Vec<[u64; Purpose::ALL.len()]>,
    index: Index,
    /// F6, D12: every corpse, each under its rank among the deaths of this
    /// world. The rank is the explicit key of their order (ADR 0001, point
    /// 5). It is the count of the earlier corpses: an effect that removes a
    /// corpse needs a saved counter of deaths first.
    corpses: Vec<(u64, Corpse)>,
    /// F6, D6: the stranger of each dead character, in the order of the
    /// arrivals.
    strangers: Vec<Stranger>,
    perceived_changes: Vec<PerceivedChange>,
    command_log: Vec<Action>,
}

impl World {
    /// The fixed map holding one character, due at time zero. A player
    /// connection controls it, so the world awaits it at once (R2).
    pub fn new(seed: u64, character_speed: Speed) -> Self {
        let map = Map::skeleton();
        let mut world = Self {
            index: Index::on(&map),
            map,
            ids: EntityIds::default(),
            entities: Vec::new(),
            scheduler: Scheduler::default(),
            seed,
            draw_counts: Vec::new(),
            corpses: Vec::new(),
            strangers: Vec::new(),
            perceived_changes: Vec::new(),
            command_log: Vec::new(),
        };
        let character = Species::Character.parameters().with_speed(character_speed);
        world.create_entity(character, CHARACTER_START, Controller::Player);
        world
    }

    /// The world of the skeleton, from `seed`: the character, then the
    /// being hostile by nature and the neutral creature, with the parameters
    /// of their species (C34), under the simulation (C1). A replay of a
    /// world's accepted commands starts from it too.
    pub fn skeleton(seed: u64) -> Self {
        let mut world = Self::new(seed, Speed::new(1));
        for (species, start) in [
            (Species::BeingHostileByNature, HOSTILE_START),
            (Species::NeutralCreature, NEUTRAL_START),
        ] {
            world.create_entity(species.parameters(), start, Controller::Simulation);
        }
        world
    }

    /// Creates an entity at `position` with its own copy of `parameters`
    /// and all its hit points, due now: after every entity created before
    /// it (C2, R8). A position off the floor, or already occupied, crashes
    /// through `invariant!`.
    pub fn create_entity(
        &mut self,
        parameters: Parameters,
        position: TilePosition,
        controller: Controller,
    ) -> EntityId {
        if self.map.terrain(position) != Terrain::Floor || self.occupant(position).is_some() {
            ash_core::invariant!("no entity can be created on {position:?}");
        }
        self.apply(Effects {
            in_order: alloc::vec![Effect::Create {
                parameters,
                position,
                controller,
            }],
            draws: None,
        });
        // F2: `apply` issued the id of the entity it created here.
        match self.occupant(position) {
            Some(id) => id,
            None => ash_core::invariant!("no entity was created on {position:?}"),
        }
    }

    /// Throwaway measurement entry of `docs/plans/0009-performance-analysis.md`,
    /// never merged: `World::new` on a measured map of `width` by `height`
    /// tiles (`Map::measured`), the character on (1, 1).
    #[doc(hidden)]
    pub fn measured(seed: u64, character_speed: Speed, width: u32, height: u32, room: u32) -> Self {
        let map = Map::measured(width, height, room);
        let mut world = Self {
            index: Index::on(&map),
            map,
            ids: EntityIds::default(),
            entities: Vec::new(),
            scheduler: Scheduler::default(),
            seed,
            draw_counts: Vec::new(),
            corpses: Vec::new(),
            strangers: Vec::new(),
            perceived_changes: Vec::new(),
            command_log: Vec::new(),
        };
        let character = Species::Character.parameters().with_speed(character_speed);
        world.create_entity(character, CHARACTER_START, Controller::Player);
        world
    }

    /// Throwaway measurement entry: `create_entity`, with the first turn of
    /// the entity at `due` instead of now.
    #[doc(hidden)]
    pub fn create_entity_due(
        &mut self,
        parameters: Parameters,
        position: TilePosition,
        controller: Controller,
        due: Time,
    ) -> EntityId {
        if self.map.terrain(position) != Terrain::Floor || self.occupant(position).is_some() {
            ash_core::invariant!("no entity can be created on {position:?}");
        }
        let id = self.ids.issue();
        self.embody(
            Entity {
                id,
                position,
                controller,
                parameters,
                health: Health::full(parameters.hit_points),
                waiting_time: 0,
                memories: Vec::new(),
                intention: None,
            },
            due,
        );
        id
    }

    /// Throwaway measurement entry: whether `position` is a floor tile.
    #[doc(hidden)]
    pub fn is_floor(&self, position: TilePosition) -> bool {
        self.map.terrain(position) == Terrain::Floor
    }

    /// Throwaway measurement entry: the lengths of the tables of the world.
    #[doc(hidden)]
    pub fn measured_lengths(&self) -> [(&'static str, usize); 8] {
        [
            ("tiles", self.map.tiles().len()),
            ("entities", self.entities.len()),
            ("scheduler entries", self.scheduler.len()),
            ("draw counts", self.draw_counts.len()),
            ("corpses", self.corpses.len()),
            ("strangers", self.strangers.len()),
            ("perceived changes", self.perceived_changes.len()),
            ("command log", self.command_log.len()),
        ]
    }

    /// Throwaway measurement entry: the size in bytes of each row type.
    #[doc(hidden)]
    pub fn measured_sizes() -> [(&'static str, usize); 13] {
        use core::mem::size_of;
        [
            ("Entity", size_of::<Entity>()),
            ("Parameters", size_of::<Parameters>()),
            ("Intention", size_of::<Intention>()),
            ("MemoryOfAHarm", size_of::<MemoryOfAHarm>()),
            ("Terrain", size_of::<Terrain>()),
            ("scheduler entry (Time, Entry)", size_of::<(Time, Entry)>()),
            (
                "draw count (EntityId, Purpose, u64)",
                size_of::<(EntityId, Purpose, u64)>(),
            ),
            ("ranked corpse (u64, Corpse)", size_of::<(u64, Corpse)>()),
            ("Stranger", size_of::<Stranger>()),
            ("PerceivedChange", size_of::<PerceivedChange>()),
            ("Action", size_of::<Action>()),
            ("Effect", size_of::<Effect>()),
            ("Draws", size_of::<Draws>()),
        ]
    }

    /// The time of the turn being played (R1).
    pub fn clock(&self) -> Time {
        self.head().0
    }

    /// The character whose controller the world waits for. Time stops until
    /// it acts (R2).
    pub fn awaited(&self) -> EntityId {
        match self.head().1 {
            Entry::Turn(character) => character,
            Entry::Arrival { dead } => {
                ash_core::invariant!("the arrival after {dead:?} is awaited")
            }
        }
    }

    /// The offers of the awaited character (R9). A move the rules would
    /// refuse is not offered (R14).
    pub fn offers(&self) -> Vec<Offer> {
        self.offers_of(self.awaited())
    }

    /// The offers of `entity`: the actions the rules allow it, with their
    /// costs (R9, R14).
    fn offers_of(&self, entity: EntityId) -> Vec<Offer> {
        let speed = self.speed(entity);
        action::offered(&Perception::whole_map(self, entity), entity)
            .map(|action| Offer {
                action,
                cost: action.cost(speed),
            })
            .collect()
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

    /// Where `entity`, which is embodied, stands. Under whole-map perception
    /// (R16), every character perceives it.
    pub fn position(&self, entity: EntityId) -> TilePosition {
        self.entity(entity).position
    }

    /// D6, F3: the stranger that follows `entity`, a dead character. `None`
    /// for an entity that lives, and for a dead creature. An id this world
    /// never issued crashes through `invariant!`.
    pub fn stranger_of(&self, entity: EntityId) -> Option<EntityId> {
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
    pub fn is_embodied(&self, entity: EntityId) -> bool {
        matches!(self.lookup(entity), Lookup::Embodied(_))
    }

    /// The awaited character takes `action`, then time runs to the next
    /// character that awaits a player connection. A refused move or attack
    /// changes nothing (R10, R11, A3).
    pub fn submit(&mut self, action: Action) -> Result<(), Refused> {
        let actor = self.awaited();
        let perception = Perception::whole_map(self, actor);
        // C37: a player's choice forms no intention.
        let choice = Choice {
            action,
            intention: None,
        };
        let effects = action::resolve(self, &perception, actor, choice, self.draws_of(actor))?;
        self.apply(effects);
        // Controller input, not world state (F6): replay evidence only.
        self.command_log.push(action);
        self.advance();
        Ok(())
    }

    /// Every change of the world, in the order it happened (R17): test and
    /// replay evidence. A controller receives only the changes of the
    /// characters it drove (`perceived_changes_of`).
    pub fn perceived_changes(&self) -> &[PerceivedChange] {
        &self.perceived_changes
    }

    /// D5, D11: the changes `character` perceives, in order, from its
    /// creation or its arrival to its own death. Under whole-map perception
    /// (R16), it perceives every change in between but three kinds: the hit
    /// points of another entity (R18), its own condition (A9) and a
    /// disposition toward another character (C5). A character that no
    /// death created perceives from the first change of its world. An id
    /// this world never issued crashes through `invariant!` at the call,
    /// not at the first item.
    pub fn perceived_changes_of(
        &self,
        character: EntityId,
    ) -> impl Iterator<Item = PerceivedChange> + '_ {
        if !self.ids.has_issued(character) {
            ash_core::invariant!("this world never issued {character:?}");
        }
        let arrived = |change: &PerceivedChange| {
            change.entity == character && matches!(change.kind, ChangeKind::Arrival(_))
        };
        let died = |change: &PerceivedChange| {
            change.entity == character && change.kind == ChangeKind::Death
        };
        // Only a stranger has an arrival (D10).
        let since = self.perceived_changes.iter().position(arrived).unwrap_or(0);
        let from_arrival = &self.perceived_changes[since..];
        let lived = match from_arrival.iter().position(died) {
            Some(death) => &from_arrival[..=death],
            None => from_arrival,
        };
        lived
            .iter()
            .filter(move |change| perception::perceives(character, change))
            .copied()
    }

    /// D4, D11: the rank of the first corpse `character` recognizes, as
    /// recorded at its arrival. `None` for a character that no death
    /// created: it recognizes every corpse.
    pub(crate) fn first_recognized_corpse(&self, character: EntityId) -> Option<u64> {
        self.strangers
            .iter()
            .find(|stranger| stranger.id == character)
            .map(|stranger| stranger.first_recognized_corpse)
    }

    /// The count of draws `subject` consumed for `purpose`, its next index:
    /// test and replay evidence (ADR 0006, clause 3).
    pub fn draw_count(&self, subject: EntityId, purpose: Purpose) -> u64 {
        self.draw_counts
            .get(slot(subject))
            .map_or(0, |counts| counts[rank(purpose)])
    }

    /// The draw handle of `subject`, from its saved counts (ADR 0006,
    /// clause 5).
    pub(crate) fn draws_of(&self, subject: EntityId) -> Draws {
        Draws::new(self.seed, subject, |purpose| {
            self.draw_count(subject, purpose)
        })
    }

    /// The accepted commands of player connections, in order: replaying them
    /// on a world with the same seed and entities gives the same state. The
    /// creatures need no log: their draws derive from the seed.
    pub fn command_log(&self) -> &[Action] {
        &self.command_log
    }

    /// Runs the clock entry by entry. A creature acts at once, as its
    /// controller chooses; the clock stops at the first entity a player
    /// connection controls (R2). The entry of an entity that died is
    /// dropped: nothing acts and nothing draws (F3). An arrival creates its
    /// stranger and draws nothing (D9). With no character embodied and no
    /// arrival pending, no entry would stop the clock: that crashes. Checked
    /// once: the death of a character schedules its arrival in the same
    /// effects, so no entry the loop runs can break it.
    fn advance(&mut self) {
        let character_embodied = self
            .entities
            .iter()
            .any(|entity| entity.controller == Controller::Player);
        if !character_embodied && !self.scheduler.has_pending_arrival() {
            ash_core::invariant!("no character is embodied and no arrival is pending");
        }
        loop {
            let effects = match self.head().1 {
                Entry::Arrival { dead } => Effects {
                    in_order: death::arrival(self, dead),
                    draws: None,
                },
                Entry::Turn(entity) => match self.lookup(entity) {
                    Lookup::NotEmbodied => Effects {
                        in_order: alloc::vec![Effect::Unschedule],
                        draws: None,
                    },
                    Lookup::Embodied(row) => {
                        let controller = self.entities[row].controller;
                        if controller == Controller::Player {
                            return;
                        }
                        let perception = Perception::whole_map(self, entity);
                        // One handle for the turn: the choice and the
                        // resolution draw from the same counts.
                        let mut draws = self.draws_of(entity);
                        let choice = controller::choose(
                            &perception,
                            &self.own_state(entity),
                            &mut draws,
                            &self.offers_of(entity),
                        );
                        let Ok(effects) = action::resolve(self, &perception, entity, choice, draws)
                        else {
                            ash_core::invariant!(
                                "the {controller:?} of {entity:?} chose a refused action"
                            )
                        };
                        effects
                    }
                },
            };
            self.apply(effects);
        }
    }

    /// F4: the only write path. Writes each effect in order, then installs
    /// the counts of the draws (ADR 0006, clause 3).
    fn apply(&mut self, effects: Effects) {
        for effect in effects.in_order {
            match effect {
                Effect::Place { entity, position } => {
                    let row = self.row(entity);
                    let from = self.entities[row].position;
                    self.index.occupants[self.map.index(from)] = NONE;
                    self.index.occupants[self.map.index(position)] = entity.get();
                    self.entities[row].position = position;
                }
                Effect::Perceive(change) => self.perceived_changes.push(change),
                Effect::EndTurn { due } => {
                    let Some((_, Entry::Turn(entity))) = self.scheduler.pop() else {
                        ash_core::invariant!("no turn is being played")
                    };
                    self.scheduler.schedule(Entry::Turn(entity), due);
                }
                Effect::Unschedule => {
                    if self.scheduler.pop().is_none() {
                        ash_core::invariant!("no entity is scheduled");
                    }
                }
                Effect::ScheduleArrival { dead, due } => {
                    self.scheduler.schedule(Entry::Arrival { dead }, due);
                }
                Effect::Damage { entity, health } => self.entity_mut(entity).health = health,
                Effect::Wait {
                    entity,
                    health,
                    waiting_time,
                } => {
                    let waiting = self.entity_mut(entity);
                    waiting.health = health;
                    waiting.waiting_time = waiting_time;
                }
                // C11: a new harm by a species sets the time again.
                Effect::Remember { entity, memory } => {
                    let memories = &mut self.entity_mut(entity).memories;
                    memories.retain(|held| held.species != memory.species);
                    memories.push(memory);
                }
                Effect::Intend { entity, intention } => {
                    self.entity_mut(entity).intention = intention;
                }
                Effect::Remove { entity } => {
                    let row = self.row(entity);
                    let removed = self.entities.remove(row);
                    self.index.occupants[self.map.index(removed.position)] = NONE;
                    self.index.rows[slot(entity)] = NONE;
                    for later in &self.entities[row..] {
                        let moved = &mut self.index.rows[slot(later.id)];
                        *moved = match moved.checked_sub(1) {
                            Some(row) => row,
                            None => ash_core::invariant!("{:?} has no row to move to", later.id),
                        };
                    }
                }
                Effect::LeaveCorpse(corpse) => {
                    let Ok(rank) = u64::try_from(self.corpses.len()) else {
                        ash_core::invariant!("the deaths of this world outnumber a rank")
                    };
                    self.corpses.push((rank, corpse));
                }
                Effect::Create {
                    parameters,
                    position,
                    controller,
                } => {
                    let id = self.ids.issue();
                    // The first entity has no turn to join: the world begins
                    // at time zero.
                    let now = self.scheduler.head().map_or(Time::ZERO, |(due, _)| due);
                    self.embody(
                        Entity {
                            id,
                            position,
                            controller,
                            parameters,
                            health: Health::full(parameters.hit_points),
                            waiting_time: 0,
                            memories: Vec::new(),
                            intention: None,
                        },
                        now,
                    );
                }
                Effect::CreateStranger {
                    dead,
                    time,
                    parameters,
                    position,
                } => {
                    let id = self.ids.issue();
                    self.embody(
                        Entity {
                            id,
                            position,
                            controller: Controller::Player,
                            parameters,
                            health: Health::full(parameters.hit_points),
                            waiting_time: 0,
                            memories: Vec::new(),
                            intention: None,
                        },
                        time,
                    );
                    // D11: the corpses of the later deaths take the ranks
                    // from the count of the corpses now.
                    let Ok(first_recognized_corpse) = u64::try_from(self.corpses.len()) else {
                        ash_core::invariant!("the deaths of this world outnumber a rank")
                    };
                    self.strangers.push(Stranger {
                        dead,
                        id,
                        first_recognized_corpse,
                    });
                    // The arrival names the id issued here: no rule can.
                    self.perceived_changes.push(PerceivedChange {
                        time,
                        entity: id,
                        kind: ChangeKind::Arrival(position),
                    });
                }
            }
        }
        if let Some(draws) = effects.draws {
            self.install(draws);
        }
    }

    /// ADR 0006, clauses 3 and 4: writes the counts that `draws` consumed. A
    /// test build crashes when a consumed range does not start at the saved
    /// count: below it, the range takes a key consumed before; above it, the
    /// range skips keys that no handle consumed.
    fn install(&mut self, draws: Draws) {
        let subject = draws.subject();
        let slot = slot(subject);
        for (purpose, consumed) in draws.consumed() {
            if consumed.is_empty() {
                continue;
            }
            if self.draw_counts.len() <= slot {
                self.draw_counts
                    .resize(slot.saturating_add(1), [0; Purpose::ALL.len()]);
            }
            let saved = &mut self.draw_counts[slot][rank(purpose)];
            #[cfg(debug_assertions)]
            if consumed.start != *saved {
                ash_core::invariant!(
                    "{subject:?} consumes {consumed:?} for {purpose:?} off its saved count"
                );
            }
            *saved = consumed.end;
        }
    }

    /// Embodies `entity`, due at `due`, after every entry already due then
    /// (R8, D9).
    fn embody(&mut self, entity: Entity, due: Time) {
        let slot = slot(entity.id);
        if self.index.rows.len() <= slot {
            self.index.rows.resize(slot.saturating_add(1), NONE);
        }
        let Ok(row) = u32::try_from(self.entities.len()) else {
            ash_core::invariant!("the entities outnumber a row")
        };
        self.index.rows[slot] = row;
        self.index.occupants[self.map.index(entity.position)] = entity.id.get();
        self.scheduler.schedule(Entry::Turn(entity.id), due);
        self.entities.push(entity);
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
    /// Throwaway prototype P2 of `docs/plans/0009-performance-analysis.md`:
    /// every embodied entity whose larger coordinate difference to `center`
    /// is `radius` or less, in creation order, as `entities` gives them.
    pub(crate) fn entities_near(&self, center: TilePosition, radius: u32) -> Vec<EntityId> {
        let low = |value: u32| value.saturating_sub(radius);
        let high = |value: u32| value.saturating_add(radius);
        let mut near: Vec<(u32, EntityId)> = Vec::new();
        for y in low(center.y)..=high(center.y) {
            for x in low(center.x)..=high(center.x) {
                let tile = TilePosition { x, y, z: center.z };
                if let Some(entity) = self.occupant(tile) {
                    near.push((self.index.rows[slot(entity)], entity));
                }
            }
        }
        near.sort_unstable_by_key(|&(row, _)| row);
        near.into_iter().map(|(_, entity)| entity).collect()
    }

    pub(crate) fn occupant(&self, position: TilePosition) -> Option<EntityId> {
        let occupant = self.index.occupants[self.map.checked_index(position)?];
        (occupant != NONE).then(|| EntityId::new(occupant))
    }

    pub(crate) fn speed(&self, entity: EntityId) -> Speed {
        self.entity(entity).parameters.speed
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
        OwnState::new(&entity.parameters, &entity.memories, entity.intention)
    }

    /// The hit points of `entity` (A7). Only its own controller may learn
    /// them (R18).
    pub(crate) fn health(&self, entity: EntityId) -> Health {
        self.entity(entity).health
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
    fn lookup(&self, entity: EntityId) -> Lookup {
        if !self.ids.has_issued(entity) {
            ash_core::invariant!("this world never issued {entity:?}");
        }
        match self.index.rows.get(slot(entity)).copied() {
            Some(row) if row != NONE => match usize::try_from(row) {
                Ok(row) => Lookup::Embodied(row),
                Err(_) => ash_core::invariant!("the row of {entity:?} is out of range"),
            },
            _ => Lookup::NotEmbodied,
        }
    }

    /// The row of `entity`, which is embodied: a rule names only entities it
    /// perceives or the one whose turn it is.
    fn row(&self, entity: EntityId) -> usize {
        match self.lookup(entity) {
            Lookup::Embodied(row) => row,
            Lookup::NotEmbodied => ash_core::invariant!("{entity:?} is not embodied"),
        }
    }

    fn entity(&self, entity: EntityId) -> &Entity {
        &self.entities[self.row(entity)]
    }

    fn entity_mut(&mut self, entity: EntityId) -> &mut Entity {
        let row = self.row(entity);
        &mut self.entities[row]
    }
}

#[cfg(test)]
mod tests;
