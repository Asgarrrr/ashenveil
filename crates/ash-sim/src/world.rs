//! One simulated world: its clock, entities, schedule and history.

use alloc::vec::Vec;

use ash_core::draw::Purpose;
use ash_core::entity::{EntityId, EntityIds, Speed};
use ash_core::tile::{Terrain, TilePosition};
use ash_core::time::Time;

use crate::action::{self, Action, Offer, Refused};
use crate::body::blood::Remainder;
use crate::body::{self, Body};
use crate::controller::{self, Choice, Controller};
use crate::death;
use crate::effect::{Effect, Effects};
use crate::healing;
use crate::map::{CHARACTER_START, HOSTILE_START, Map, NEUTRAL_START};
use crate::perception::{
    self, ChangeKind, PerceivedChange, PerceivedCorpse, PerceivedEntity, PerceivedHealth,
    Perception, Snapshot, Turn,
};
use crate::scheduler::{Entry, Scheduler};
use crate::sense;
use crate::species::{Parameters, Species};

mod draws;
pub(crate) use draws::Draws;
mod store;
pub(crate) use store::Store;
use store::{Entity, Lookup, Stranger};

/// R17: how many changes one world held at one moment, as that world
/// issued it (`World::change_count`). The changes after it are those that
/// happened since. Never a count of the changes one character perceives,
/// such as the count of `Hello`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChangeCount(usize);

/// The seed of a world (ADR 0006). Private to the world and its children:
/// no rule names it or reads its value.
///
/// Its equality stays: two worlds of different seeds differ, and a replay
/// equals its world only from the same seed. No `Hash`, `Ord` or `Display`:
/// each would hand the value to code that holds a world.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Seed(u64);

/// No value: code that holds `&World` can print it, and every derived
/// `Debug` that holds a world prints this (ADR 0006, clause 5).
impl core::fmt::Debug for Seed {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("Seed").finish_non_exhaustive()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct World {
    /// ADR 0008, clause 1: its saved state, without its seed.
    store: Store,
    /// F6, ADR 0006: every draw of this world derives from it. No rule and
    /// no controller reads it: they receive a handle (`draws_of`). Outside
    /// the store (ADR 0008, clause 2).
    seed: Seed,
    perceived_changes: Vec<PerceivedChange>,
    command_log: Vec<Action>,
}

/// A world before its first command: the only time an entity can be
/// created from outside the rules. During play, only the rules create an
/// entity (D6). So a world's setup and its command log are its whole replay
/// input, and a creation during play does not compile (issue #40).
///
/// It exposes no `World`: a `&mut World` reached from it would let a
/// command run before a creation. Its only write is `create_entity`.
///
/// ```
/// use ash_core::entity::Speed;
/// use ash_core::tile::TilePosition;
/// use ash_sim::action::Action;
/// use ash_sim::controller::Controller;
/// use ash_sim::species::Species;
/// use ash_sim::world::Setup;
///
/// let mut setup = Setup::new(0, Speed::new(1));
/// let tile = TilePosition { x: 3, y: 1, z: 0 };
/// let neutral = Species::NeutralCreature.parameters();
/// setup.create_entity(neutral, tile, Controller::Simulation);
/// let mut world = setup.start();
/// assert_eq!(world.submit(Action::Wait), Ok(()));
/// ```
///
/// Each block below is the one above plus one line, which must not
/// compile: stable rustdoc cannot pin an error code, so the compiling twin
/// shows that the added line is the only error.
///
/// A creation after a command:
///
/// ```compile_fail
/// use ash_core::entity::Speed;
/// use ash_core::tile::TilePosition;
/// use ash_sim::action::Action;
/// use ash_sim::controller::Controller;
/// use ash_sim::species::Species;
/// use ash_sim::world::Setup;
///
/// let mut setup = Setup::new(0, Speed::new(1));
/// let tile = TilePosition { x: 3, y: 1, z: 0 };
/// let neutral = Species::NeutralCreature.parameters();
/// setup.create_entity(neutral, tile, Controller::Simulation);
/// let mut world = setup.start();
/// assert_eq!(world.submit(Action::Wait), Ok(()));
/// world.create_entity(neutral, tile, Controller::Simulation);
/// ```
///
/// A command before the end of the setup:
///
/// ```compile_fail
/// use ash_core::entity::Speed;
/// use ash_core::tile::TilePosition;
/// use ash_sim::action::Action;
/// use ash_sim::controller::Controller;
/// use ash_sim::species::Species;
/// use ash_sim::world::Setup;
///
/// let mut setup = Setup::new(0, Speed::new(1));
/// let tile = TilePosition { x: 3, y: 1, z: 0 };
/// let neutral = Species::NeutralCreature.parameters();
/// assert_eq!(setup.submit(Action::Wait), Ok(()));
/// setup.create_entity(neutral, tile, Controller::Simulation);
/// let mut world = setup.start();
/// assert_eq!(world.submit(Action::Wait), Ok(()));
/// ```
#[derive(Debug)]
pub struct Setup {
    world: World,
}

impl Setup {
    /// The fixed map holding one character, due at time zero. A player
    /// connection controls it, so the world awaits it at once (R2).
    pub fn new(seed: u64, character_speed: Speed) -> Self {
        let mut setup = Self {
            world: World {
                store: Store {
                    map: Map::skeleton(),
                    ids: EntityIds::default(),
                    entities: Vec::new(),
                    scheduler: Scheduler::default(),
                    draw_counts: Vec::new(),
                    corpses: Vec::new(),
                    blood_marks: Vec::new(),
                    strangers: Vec::new(),
                },
                seed: Seed(seed),
                perceived_changes: Vec::new(),
                command_log: Vec::new(),
            },
        };
        let character = Species::Character.parameters().with_speed(character_speed);
        setup.create_entity(character, CHARACTER_START, Controller::Player);
        setup
    }

    /// Creates an entity at `position` with its own copy of `parameters`
    /// and a whole body, due at time zero: after every entity created
    /// before it (C2, R8). A position off the floor, or already occupied,
    /// crashes through `invariant!`.
    pub fn create_entity(
        &mut self,
        parameters: Parameters,
        position: TilePosition,
        controller: Controller,
    ) -> EntityId {
        self.world.create_entity(parameters, position, controller)
    }

    /// The character the world will await first (R8).
    pub fn awaited(&self) -> EntityId {
        self.world.awaited()
    }

    /// Where `entity`, which is embodied, stands.
    pub fn position(&self, entity: EntityId) -> TilePosition {
        self.world.position(entity)
    }

    /// The world, ready for its first turn.
    pub fn start(self) -> World {
        self.world
    }
}

impl World {
    /// The world of `Setup::new`, with no other entity.
    pub fn new(seed: u64, character_speed: Speed) -> Self {
        Setup::new(seed, character_speed).start()
    }

    /// The world of the skeleton, from `seed`: the character, then the
    /// being hostile by nature and the neutral creature, with the parameters
    /// of their species (C34), under the simulation (C1). A replay of a
    /// world's accepted commands starts from it too.
    pub fn skeleton(seed: u64) -> Self {
        let mut setup = Setup::new(seed, Speed::new(1));
        for (species, start) in [
            (Species::BeingHostileByNature, HOSTILE_START),
            (Species::NeutralCreature, NEUTRAL_START),
        ] {
            setup.create_entity(species.parameters(), start, Controller::Simulation);
        }
        setup.start()
    }

    /// `Setup::create_entity`. A unit test may also create an entity during
    /// play: it is due now, at the time of the turn being played, after
    /// every entity due then (R8). No rule holds a `&mut World`, so no rule
    /// can call it.
    pub(crate) fn create_entity(
        &mut self,
        parameters: Parameters,
        position: TilePosition,
        controller: Controller,
    ) -> EntityId {
        if self.store().map().terrain(position) != Terrain::Floor
            || self.store().occupant(position).is_some()
        {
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
        match self.store().occupant(position) {
            Some(id) => id,
            None => ash_core::invariant!("no entity was created on {position:?}"),
        }
    }

    /// ADR 0008, clause 1: the saved state of this world, without its seed.
    pub(crate) fn store(&self) -> &Store {
        &self.store
    }

    /// The time of the turn being played (R1).
    pub fn clock(&self) -> Time {
        self.store().clock()
    }

    /// The character whose controller the world waits for. Time stops until
    /// it acts (R2).
    pub fn awaited(&self) -> EntityId {
        self.store().awaited()
    }

    /// The offers of the awaited character (R9). A move the rules would
    /// refuse is not offered (R14).
    pub fn offers(&self) -> Vec<Offer> {
        self.offers_of(self.awaited())
    }

    /// The offers of `entity`, which is embodied: the actions the rules
    /// allow it, with their costs (R9, R14). Test evidence for a creature,
    /// whose offers no controller of a character receives (C30).
    pub fn offers_of(&self, entity: EntityId) -> Vec<Offer> {
        self.offers_to(&Perception::of(self.store(), entity))
    }

    /// The offers of the viewer of `perception` (R9, R14).
    fn offers_to(&self, perception: &Perception<'_>) -> Vec<Offer> {
        let entity = perception.viewer();
        action::offered(self.store(), perception, entity)
            .into_iter()
            .map(|action| Offer {
                action,
                cost: action::becomes(self.store(), perception, entity, action).1,
            })
            .collect()
    }

    /// R16: the whole map, every entity it senses, every corpse and every
    /// blood mark as `character` perceives them, stamped with the clock. A character
    /// senses every entity (C17). The numbers of its body for `character`
    /// alone (B33); a position, a disposition and the signs of a body for
    /// the others: no speed, cost, next turn or number (R18, B34).
    pub fn snapshot(&self, character: EntityId) -> Snapshot {
        // Read first: a `character` that is not embodied crashes here (F3),
        // instead of leaving a snapshot with no body.
        let own = perception::own_health(
            self.store().body_plan(character),
            self.store().body(character),
            body::drain_of(self.store(), character, self.clock()),
        );
        let perception = Perception::of(self.store(), character);
        Snapshot {
            time: self.clock(),
            width: self.store().terrain_width(),
            terrain: self.store().terrain().to_vec(),
            entities: perception
                .entities()
                .map(|entity| PerceivedEntity {
                    entity,
                    position: perception.position(entity),
                    disposition: perception.disposition(entity),
                    health: if entity == character {
                        PerceivedHealth::Own(own)
                    } else {
                        PerceivedHealth::Sensed(perception.sensed_health(entity))
                    },
                })
                .collect(),
            corpses: self.perceived_corpses(character),
            blood_marks: self.store().blood_marks().to_vec(),
        }
    }

    /// D4, R16: every corpse, in the order of the deaths, as `character`
    /// perceives it. It recognizes the corpse of an entity it perceived
    /// alive: one that died after its creation or its arrival. A stranger
    /// recognizes the corpses of the deaths after its arrival alone (D11),
    /// from the rank recorded then. A character that no death created
    /// recognizes every corpse. Read from saved state, never from the
    /// perceived changes (F6).
    fn perceived_corpses(&self, character: EntityId) -> Vec<PerceivedCorpse> {
        let first_recognized = self.store().first_recognized_corpse(character);
        self.store()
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

    /// R9, H7, H10: the turn of `character`. `None` when the world awaits
    /// another entity: its costs and its healing numbers go only to its own
    /// controller (R18).
    pub fn turn(&self, character: EntityId) -> Option<Turn> {
        (self.awaited() == character).then(|| Turn {
            offers: self.offers(),
            healing_time: self.store().healing_time(character).get(),
            waiting_time: self.store().waiting_time(character),
            time_to_a_whole_body: healing::time_to_a_whole_body(self.store(), character),
        })
    }

    /// Where `entity`, which is embodied, stands. Under whole-map perception
    /// (R16), every character perceives it.
    pub fn position(&self, entity: EntityId) -> TilePosition {
        self.store().position(entity)
    }

    /// D6, F3: the stranger that follows `entity`, a dead character. `None`
    /// for an entity that lives, and for a dead creature. An id this world
    /// never issued crashes through `invariant!`.
    pub fn stranger_of(&self, entity: EntityId) -> Option<EntityId> {
        self.store().stranger_of(entity)
    }

    /// F3: whether `entity` is embodied in this world. An id this world
    /// never issued crashes through `invariant!`.
    pub fn is_embodied(&self, entity: EntityId) -> bool {
        self.store().is_embodied(entity)
    }

    /// The awaited character takes `action`, then time runs to the next
    /// character that awaits a player connection. A refused move or attack
    /// changes nothing (R10, R11, A3).
    pub fn submit(&mut self, action: Action) -> Result<(), Refused> {
        let actor = self.awaited();
        // C37: a player's choice forms no intention and ignores no entity.
        let choice = Choice {
            action,
            intention: None,
            ignored: Vec::new(),
        };
        self.take_turn(actor, |world, draws| {
            let perception = Perception::of(world.store(), actor);
            action::resolve(world.store(), &perception, actor, choice, draws)
        })?;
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
        self.perceived_changes_of_after(character, ChangeCount(0))
    }

    /// R17: the count of the changes this world holds now.
    pub fn change_count(&self) -> ChangeCount {
        ChangeCount(self.perceived_changes.len())
    }

    /// D5, D11: the changes `character` perceives among those of its world
    /// after `earlier`, in order: the end of `perceived_changes_of`. It
    /// reads those later changes alone, so a controller that holds the
    /// changes up to `earlier` never walks them again. A count past every
    /// change of this world, or an id it never issued, crashes through
    /// `invariant!` at the call.
    pub fn perceived_changes_of_after(
        &self,
        character: EntityId,
        earlier: ChangeCount,
    ) -> impl Iterator<Item = PerceivedChange> + '_ {
        if !self.store.ids.has_issued(character) {
            ash_core::invariant!("this world never issued {character:?}");
        }
        let Some(later) = self.perceived_changes.get(earlier.0..) else {
            ash_core::invariant!("this world holds fewer than {} changes", earlier.0)
        };
        let arrived = |change: &PerceivedChange| {
            change.entity == character && matches!(change.kind, ChangeKind::Arrival(_))
        };
        let died = |change: &PerceivedChange| {
            change.entity == character && change.kind == ChangeKind::Death
        };
        // Only a stranger has an arrival (D10). One among the earlier
        // changes leaves every later change after it.
        let since = later.iter().position(arrived).unwrap_or(0);
        let from_arrival = &later[since..];
        let lived = match from_arrival.iter().position(died) {
            Some(death) => &from_arrival[..=death],
            // D1: the death that took `character` out of the world is a
            // change of the same effects, so it is among the earlier ones.
            // `death::effects` alone removes an entity.
            None if !self.is_embodied(character) => &[],
            None => from_arrival,
        };
        lived
            .iter()
            .filter(move |change| perception::perceives(character, change))
            .copied()
    }

    /// C14: whether the straight line between `from` and `to`, two tiles of
    /// the map, crosses no wall, at any reach. The same in both directions.
    /// Test evidence of the sight of a creature.
    pub fn in_sight(&self, from: TilePosition, to: TilePosition) -> bool {
        sense::in_sight(self.store().map(), from, to)
    }

    /// The count of draws `subject` consumed for `purpose`, its next index:
    /// test and replay evidence (ADR 0006, clause 3).
    pub fn draw_count(&self, subject: EntityId, purpose: Purpose) -> u64 {
        self.store().draw_count(subject, purpose)
    }

    /// The draw handle of `subject`, from its saved counts (ADR 0006,
    /// clause 5). Private: a second handle of a subject, held outside the
    /// world, would let its holder read a draw before it consumes it.
    fn draws_of(&self, subject: EntityId) -> Draws {
        Draws::new(self.seed.0, subject, |purpose| {
            self.draw_count(subject, purpose)
        })
    }

    /// The accepted commands of player connections, in order: replaying them
    /// on the world of the same `Setup` gives the same state. The creatures
    /// need no log: their draws derive from the seed.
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
            .store
            .entities
            .iter()
            .any(|entity| entity.controller == Controller::Player);
        if !character_embodied && !self.store.scheduler.has_pending_arrival() {
            ash_core::invariant!("no character is embodied and no arrival is pending");
        }
        loop {
            let effects = match self.store().head().1 {
                Entry::Arrival { dead } => Effects {
                    in_order: death::arrival(self.store(), dead),
                    draws: None,
                },
                // B23, ADR 0006: the event of a body comes before the turns
                // and the arrivals of its time, and draws nothing.
                Entry::Body(entity) => match self.lookup(entity) {
                    Lookup::NotEmbodied => {
                        ash_core::invariant!("the body of the dead {entity:?} holds an event")
                    }
                    Lookup::Embodied(_) => Effects {
                        in_order: body::event(self.store(), entity),
                        draws: None,
                    },
                },
                Entry::Turn(entity) => match self.lookup(entity) {
                    Lookup::NotEmbodied => Effects {
                        in_order: alloc::vec![Effect::Unschedule],
                        draws: None,
                    },
                    Lookup::Embodied(row) => {
                        let controller = self.store.entities[row].controller;
                        if controller == Controller::Player {
                            return;
                        }
                        // One handle for the turn: the choice and the
                        // resolution draw from the same counts.
                        let turn = self.take_turn(entity, |world, draws| {
                            let perception = Perception::of(world.store(), entity);
                            let choice = controller::choose(
                                &perception,
                                &world.store().own_state(entity),
                                draws,
                                &world.offers_to(&perception),
                            );
                            action::resolve(world.store(), &perception, entity, choice, draws)
                        });
                        if turn.is_err() {
                            ash_core::invariant!(
                                "the {controller:?} of {entity:?} chose a refused action"
                            );
                        }
                        continue;
                    }
                },
            };
            self.apply(effects);
        }
    }

    /// The turn of `entity`: `rule` resolves it with the draw handle of
    /// `entity`, and `apply` writes the effects it returns. A refusal writes
    /// nothing (ADR 0001, point 4).
    ///
    /// The world keeps the handle and lends it: a rule that held it could
    /// draw, drop it, and leave its keys to be drawn again (ADR 0006,
    /// clauses 4 and 5, issue #98).
    fn take_turn(
        &mut self,
        entity: EntityId,
        rule: impl FnOnce(&Self, &mut Draws) -> Result<Vec<Effect>, Refused>,
    ) -> Result<(), Refused> {
        let mut draws = self.draws_of(entity);
        let Ok(in_order) = rule(self, &mut draws) else {
            // ADR 0006, clause 6: a refusal consumes no index, so nothing
            // installs the draws of a rule that refused after drawing.
            if draws.consumed().any(|(_, consumed)| !consumed.is_empty()) {
                ash_core::invariant!("{entity:?} drew for a refused choice");
            }
            return Err(Refused);
        };
        self.apply(Effects {
            in_order,
            draws: Some(draws),
        });
        Ok(())
    }

    /// F4: the only write path. Writes each effect in order, then installs
    /// the counts of the draws (ADR 0006, clause 3).
    fn apply(&mut self, effects: Effects) {
        for effect in effects.in_order {
            match effect {
                Effect::Place { entity, position } => self.entity_mut(entity).position = position,
                Effect::Perceive(change) => self.perceived_changes.push(change),
                Effect::EndTurn { due } => {
                    let Some((_, Entry::Turn(entity))) = self.store.scheduler.pop() else {
                        ash_core::invariant!("no turn is being played")
                    };
                    self.store.scheduler.schedule(Entry::Turn(entity), due);
                }
                Effect::Unschedule => {
                    if self.store.scheduler.pop().is_none() {
                        ash_core::invariant!("no entity is scheduled");
                    }
                }
                Effect::ScheduleArrival { dead, due } => {
                    self.store.scheduler.schedule(Entry::Arrival { dead }, due);
                }
                Effect::Damage {
                    entity,
                    body,
                    remainder,
                }
                | Effect::Bleed {
                    entity,
                    body,
                    remainder,
                } => {
                    let changed = self.entity_mut(entity);
                    changed.body = body;
                    changed.remainder = remainder;
                }
                Effect::Wait {
                    entity,
                    body,
                    remainder,
                    waiting_time,
                } => {
                    let waiting = self.entity_mut(entity);
                    waiting.body = body;
                    waiting.remainder = remainder;
                    waiting.waiting_time = waiting_time;
                }
                Effect::Wound { entity, wound } => self.entity_mut(entity).wounds.push(wound),
                // B20, reading 7: a wound that stopped leaves the store.
                Effect::StopWounds { entity, at } => self
                    .entity_mut(entity)
                    .wounds
                    .retain(|wound| wound.bleeds_at(at)),
                Effect::ScheduleBody { entity, due } => {
                    self.store.scheduler.reschedule_body(entity, due);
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
                Effect::Believe { entity, belief } => self.entity_mut(entity).belief = belief,
                Effect::Ignore { entity, ignored } => self.entity_mut(entity).ignored = ignored,
                Effect::LastAttack { entity, time } => {
                    self.entity_mut(entity).last_attack = Some(time);
                }
                Effect::Contact { entity, contact } => {
                    self.entity_mut(entity).contacts.push(contact);
                }
                Effect::EndContacts { entity } => self.entity_mut(entity).contacts.clear(),
                Effect::Remove { entity } => {
                    let row = self.store.row(entity);
                    self.store.entities.remove(row);
                }
                Effect::LeaveCorpse(corpse) => {
                    let Ok(rank) = u64::try_from(self.store.corpses.len()) else {
                        ash_core::invariant!("the deaths of this world outnumber a rank")
                    };
                    self.store.corpses.push((rank, corpse));
                }
                // B24: at most one mark per tile, kept in the order of its key.
                Effect::LeaveBloodMark(mark) => {
                    let marks = &mut self.store.blood_marks;
                    match marks.binary_search_by_key(&mark.key(), |held| held.key()) {
                        Ok(_) => {
                            ash_core::invariant!("{:?} already holds a blood mark", mark.position)
                        }
                        Err(row) => marks.insert(row, mark),
                    }
                }
                Effect::Create {
                    parameters,
                    position,
                    controller,
                } => {
                    let id = self.store.ids.issue();
                    // The first entity has no turn to join: the world begins
                    // at time zero.
                    let now = self
                        .store
                        .scheduler
                        .head()
                        .map_or(Time::ZERO, |(due, _)| due);
                    self.embody(
                        Entity {
                            id,
                            position,
                            controller,
                            parameters,
                            body: Body::whole(parameters.body_plan, parameters.blood),
                            wounds: Vec::new(),
                            remainder: Remainder::none_at(now),
                            waiting_time: 0,
                            memories: Vec::new(),
                            intention: None,
                            belief: None,
                            last_attack: None,
                            ignored: Vec::new(),
                            contacts: Vec::new(),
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
                    let id = self.store.ids.issue();
                    self.embody(
                        Entity {
                            id,
                            position,
                            controller: Controller::Player,
                            parameters,
                            body: Body::whole(parameters.body_plan, parameters.blood),
                            wounds: Vec::new(),
                            remainder: Remainder::none_at(time),
                            waiting_time: 0,
                            memories: Vec::new(),
                            intention: None,
                            belief: None,
                            last_attack: None,
                            ignored: Vec::new(),
                            contacts: Vec::new(),
                        },
                        time,
                    );
                    // D11: the corpses of the later deaths take the ranks
                    // from the count of the corpses now.
                    let Ok(first_recognized_corpse) = u64::try_from(self.store.corpses.len())
                    else {
                        ash_core::invariant!("the deaths of this world outnumber a rank")
                    };
                    self.store.strangers.push(Stranger {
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
        for (purpose, consumed) in draws.consumed() {
            if consumed.is_empty() {
                continue;
            }
            let saved = self
                .store
                .draw_counts
                .iter_mut()
                .find(|(drawer, drawn, _)| *drawer == subject && *drawn == purpose)
                .map(|(.., count)| count);
            #[cfg(debug_assertions)]
            if consumed.start != saved.as_deref().copied().unwrap_or(0) {
                ash_core::invariant!(
                    "{subject:?} consumes {consumed:?} for {purpose:?} off its saved count"
                );
            }
            match saved {
                Some(count) => *count = consumed.end,
                None => self
                    .store
                    .draw_counts
                    .push((subject, purpose, consumed.end)),
            }
        }
    }

    /// Embodies `entity`, due at `due`, after every entry already due then
    /// (R8, D9).
    fn embody(&mut self, entity: Entity, due: Time) {
        self.store.scheduler.schedule(Entry::Turn(entity.id), due);
        self.store.entities.push(entity);
    }

    /// F3: the total lookup. An id this world never issued crashes through
    /// `invariant!`.
    fn lookup(&self, entity: EntityId) -> Lookup {
        self.store().lookup(entity)
    }

    fn entity_mut(&mut self, entity: EntityId) -> &mut Entity {
        let row = self.store.row(entity);
        &mut self.store.entities[row]
    }
}

#[cfg(test)]
mod tests;
