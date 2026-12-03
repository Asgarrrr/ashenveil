//! One simulated world: its clock, entities, schedule and history.

use alloc::vec::Vec;
use core::num::NonZeroU64;

use ash_core::draw::Purpose;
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

mod draws;
pub(crate) use draws::Draws;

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

/// No value: a rule holds `&World` and can print it, and every derived
/// `Debug` that holds a world prints this (ADR 0006, clause 5).
impl core::fmt::Debug for Seed {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("Seed").finish_non_exhaustive()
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
    seed: Seed,
    /// F6, ADR 0006, clause 3: the count of draws each subject consumed for
    /// each purpose, its next index. A purpose a subject never drew for has
    /// no entry: its count is zero.
    draw_counts: Vec<(EntityId, Purpose, u64)>,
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
                map: Map::skeleton(),
                ids: EntityIds::default(),
                entities: Vec::new(),
                scheduler: Scheduler::default(),
                seed: Seed(seed),
                draw_counts: Vec::new(),
                corpses: Vec::new(),
                strangers: Vec::new(),
                perceived_changes: Vec::new(),
                command_log: Vec::new(),
            },
        };
        let character = Species::Character.parameters().with_speed(character_speed);
        setup.create_entity(character, CHARACTER_START, Controller::Player);
        setup
    }

    /// Creates an entity at `position` with its own copy of `parameters`
    /// and all its hit points, due at time zero: after every entity created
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
        let perception = Perception::whole_map(self, entity);
        action::offered(&perception, entity)
            .map(|action| Offer {
                action,
                cost: action::becomes(self, &perception, entity, action).1,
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
        // C37: a player's choice forms no intention.
        let choice = Choice {
            action,
            intention: None,
        };
        self.take_turn(actor, |world, draws| {
            let perception = Perception::whole_map(world, actor);
            action::resolve(world, &perception, actor, choice, draws)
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
        if !self.ids.has_issued(character) {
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
            .iter()
            .find(|&&(drawer, drawn, _)| drawer == subject && drawn == purpose)
            .map_or(0, |&(.., count)| count)
    }

    /// The draw handle of `subject`, from its saved counts (ADR 0006,
    /// clause 5). Private: a rule holds the world, and a second handle of
    /// its own subject would let it read a draw before it consumes it.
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
                        // One handle for the turn: the choice and the
                        // resolution draw from the same counts.
                        let turn = self.take_turn(entity, |world, draws| {
                            let perception = Perception::whole_map(world, entity);
                            let choice = controller::choose(
                                &perception,
                                &world.own_state(entity),
                                draws,
                                &world.offers_of(entity),
                            );
                            action::resolve(world, &perception, entity, choice, draws)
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
                    self.entities.remove(row);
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
        for (purpose, consumed) in draws.consumed() {
            if consumed.is_empty() {
                continue;
            }
            let saved = self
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
                None => self.draw_counts.push((subject, purpose, consumed.end)),
            }
        }
    }

    /// Embodies `entity`, due at `due`, after every entry already due then
    /// (R8, D9).
    fn embody(&mut self, entity: Entity, due: Time) {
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
    pub(crate) fn occupant(&self, position: TilePosition) -> Option<EntityId> {
        self.entities
            .iter()
            .find(|entity| entity.position == position)
            .map(|entity| entity.id)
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
        let embodied = |candidate: &Entity| candidate.id == entity;
        match self.entities.iter().position(embodied) {
            Some(row) => Lookup::Embodied(row),
            None if self.ids.has_issued(entity) => Lookup::NotEmbodied,
            None => ash_core::invariant!("this world never issued {entity:?}"),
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
