//! One simulated world: its clock, entities, schedule and history.

use alloc::vec::Vec;
use core::num::NonZeroU64;

use ash_core::draw::{Draws, Purpose};
use ash_core::entity::{EntityId, EntityIds, Speed};
use ash_core::tile::{Terrain, TilePosition};
use ash_core::time::Time;

use crate::action::{self, Action, Offer, Refused};
use crate::combat::Health;
use crate::controller::{self, Controller};
use crate::death::{self, Corpse};
use crate::effect::{Effect, Effects};
use crate::map::Map;
use crate::own_state::OwnState;
use crate::perception::{ChangeKind, PerceivedChange, Perception};
use crate::regard::MemoryOfAHarm;
use crate::scheduler::{Entry, Scheduler};
use crate::species::{Parameters, Species};

/// Where the character stands when the world begins: a floor tile of the
/// fixed map. The first character of every world starts there (D8).
pub(crate) const CHARACTER_START: TilePosition = TilePosition { x: 1, y: 1, z: 0 };

/// Where the being hostile by nature stands when the world begins: a floor
/// tile of the fixed map, at the far end of the hall, 26 moves from the
/// character (C38).
const HOSTILE_START: TilePosition = TilePosition { x: 27, y: 2, z: 0 };

/// Where the neutral creature stands when the world begins: a floor tile of
/// the fixed map, in the corridor (C38).
const NEUTRAL_START: TilePosition = TilePosition { x: 20, y: 9, z: 0 };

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

impl World {
    /// The fixed map holding one character, due at time zero. A player
    /// connection controls it, so the world awaits it at once (R2).
    pub fn new(seed: u64, character_speed: Speed) -> Self {
        let mut world = Self {
            map: Map::skeleton(),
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
                health: Health::full(parameters.hit_points),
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
        let effects = action::resolve(self, &perception, actor, action, self.draws_of(actor))?;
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
    /// (R16), it perceives every change in between but two kinds: the hit
    /// points of another entity (R18) and its own condition (A9).
    /// A character that no death created perceives from the first change of
    /// its world. An id this world never issued crashes through
    /// `invariant!` at the call, not at the first item.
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
        let perceives = move |change: &&PerceivedChange| match change.kind {
            ChangeKind::HitPoints { .. } => change.entity == character,
            ChangeKind::Condition(_) => change.entity != character,
            ChangeKind::Act(_)
            | ChangeKind::Death
            | ChangeKind::Disposition { .. }
            | ChangeKind::Arrival(_) => true,
        };
        lived.iter().filter(perceives).copied()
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
                        let action = controller::choose(
                            &perception,
                            &self.own_state(entity),
                            &mut draws,
                            &self.offers_of(entity),
                        );
                        let Ok(effects) = action::resolve(self, &perception, entity, action, draws)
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
                    health,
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
                            health,
                            waiting_time: 0,
                            memories: Vec::new(),
                        },
                        now,
                    );
                }
                Effect::CreateStranger {
                    dead,
                    time,
                    parameters,
                    position,
                    health,
                } => {
                    let id = self.ids.issue();
                    self.embody(
                        Entity {
                            id,
                            position,
                            controller: Controller::Player,
                            parameters,
                            health,
                            waiting_time: 0,
                            memories: Vec::new(),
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
        OwnState::new(&entity.parameters, &entity.memories)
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
mod tests {
    use ash_core::tile::Direction;

    use ash_core::draw;

    use super::*;
    use crate::combat::Condition;
    use crate::controller::Disposition;
    use crate::healing;
    use crate::perception::Outcome;
    use crate::regard::Regard;

    /// The parameters of `species`, at speed `speed`, with a healing time
    /// of `healing_time` (C2).
    fn authored(species: Species, speed: u64, healing_time: u64) -> Parameters {
        Parameters {
            healing_time: NonZeroU64::new(healing_time).expect("a healing time"),
            ..species.parameters().with_speed(Speed::new(speed))
        }
    }

    /// The seeds `reseed` tries. A predicate that none of them accepts fails
    /// the test by name instead of hanging it.
    const SEARCHED: u64 = 10_000;

    /// A6: whether the first draw of `seed` for the attacks of `attacker`
    /// hits: mapped to one of 100 values, it leaves less than 70.
    fn first_strike_hits(seed: u64, attacker: EntityId) -> bool {
        let percent = NonZeroU64::new(100).expect("100 is not zero");
        draw::below(draw::draw(seed, Purpose::Attack, attacker, 0), percent) < 70
    }

    /// Gives `world` the first seed that `wanted` accepts. The world has not
    /// drawn yet, so the world created from that seed would be the same.
    fn reseed(world: &mut World, wanted: impl Fn(u64) -> bool) {
        assert!(
            world.draw_counts.is_empty(),
            "the world drew before its seed"
        );
        world.seed = (0..SEARCHED)
            .find(|&seed| wanted(seed))
            .unwrap_or_else(|| panic!("no seed below {SEARCHED} serves the test"));
    }

    /// ADR 0006, clause 4: a handle installed after the counts it read moved
    /// would consume their keys again. A test build crashes.
    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "invariant violated")]
    fn a_handle_that_draws_a_consumed_key_crashes() {
        let mut world = World::new(0, Speed::new(1));
        let subject = world.awaited();
        let (mut first, mut stale) = (world.draws_of(subject), world.draws_of(subject));
        first.next(Purpose::Attack);
        stale.next(Purpose::Attack);
        world.install(first);
        world.install(stale);
    }

    /// ADR 0006, clause 3: a count is the number of draws consumed. A handle
    /// whose range starts above the saved count skips keys that no draw
    /// consumed. A test build crashes.
    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "invariant violated")]
    fn a_handle_that_skips_keys_crashes() {
        let mut world = World::new(0, Speed::new(1));
        let subject = world.awaited();
        let mut ahead = Draws::new(world.seed, subject, |_| 1);
        ahead.next(Purpose::Attack);
        world.install(ahead);
    }

    /// ADR 0006, clauses 3 and 5: `apply` installs the count the handle
    /// consumed, however many draws of one purpose it took, and the next
    /// handle draws on from there.
    #[test]
    fn apply_installs_every_index_a_handle_consumed_for_one_purpose() {
        let mut world = World::new(0, Speed::new(1));
        let subject = world.awaited();
        for installed in [2, 4] {
            let mut draws = world.draws_of(subject);
            draws.next(Purpose::Attack);
            draws.next(Purpose::Attack);
            world.apply(Effects {
                in_order: Vec::new(),
                draws: Some(draws),
            });
            assert_eq!(
                Purpose::ALL.map(|purpose| world.draw_count(subject, purpose)),
                [installed, 0, 0]
            );
        }
    }

    #[test]
    #[should_panic(expected = "invariant violated")]
    fn an_entity_created_on_another_crashes() {
        let mut world = World::new(0, Speed::new(1));
        let creature = Species::NeutralCreature.parameters();
        world.create_entity(creature, CHARACTER_START, Controller::Simulation);
    }

    #[test]
    #[should_panic(expected = "invariant violated")]
    fn an_entity_created_on_a_wall_crashes() {
        let mut world = World::new(0, Speed::new(1));
        let wall = TilePosition { x: 0, y: 0, z: 0 };
        let creature = Species::NeutralCreature.parameters();
        world.create_entity(creature, wall, Controller::Simulation);
    }

    #[test]
    fn a_removed_entity_is_issued_but_not_embodied_and_stays_scheduled() {
        let mut world = World::new(0, Speed::new(1));
        let character = world.awaited();
        let [removed, second, third] = [2, 4, 6].map(|x| {
            world.create_entity(
                Species::BeingHostileByNature.parameters(),
                TilePosition { x, y: 1, z: 0 },
                Controller::Simulation,
            )
        });
        let scheduled = world.scheduler.clone();

        world.apply(Effects {
            in_order: alloc::vec![Effect::Remove { entity: removed }],
            draws: None,
        });

        // F3: the two cases of a total lookup.
        assert!(matches!(world.lookup(removed), Lookup::NotEmbodied));
        assert!(matches!(world.lookup(character), Lookup::Embodied(_)));
        // The others stay in creation order.
        let embodied: Vec<EntityId> = world.entities().collect();
        assert_eq!(embodied, [character, second, third]);
        // The entry outlives the embodiment: `advance` drops it later.
        assert_eq!(world.scheduler, scheduled);
    }

    #[test]
    fn a_passed_dead_entry_acts_nothing_and_leaves_one_entry_per_embodied_entity() {
        let mut world = World::new(0, Speed::new(1));
        let character = world.awaited();
        let [dead, wounded] = [2, 4].map(|x| {
            world.create_entity(
                Species::BeingHostileByNature.parameters(),
                TilePosition { x, y: 1, z: 0 },
                Controller::Simulation,
            )
        });
        // One creature left the world, as at its death (A8). A hit wounded
        // the other, which lives (A6).
        world.apply(Effects {
            in_order: alloc::vec![
                Effect::Remove { entity: dead },
                Effect::Damage {
                    entity: wounded,
                    health: Health { current: 3, max: 6 },
                },
            ],
            draws: None,
        });

        // The entries of both creatures are due before the next turn of the
        // character.
        assert_eq!(world.submit(Action::Wait), Ok(()));

        let acted = |entity| {
            world
                .perceived_changes
                .iter()
                .any(|change| change.entity == entity && matches!(change.kind, ChangeKind::Act(_)))
        };
        assert!(acted(wounded));
        assert!(!acted(dead));
        // From the next to act: the awaited character, then the creature.
        let mut rest = world.scheduler.clone();
        let scheduled: Vec<Entry> = core::iter::from_fn(|| rest.pop())
            .map(|(_, entry)| entry)
            .collect();
        assert_eq!(scheduled, [character, wounded].map(Entry::Turn));
    }

    /// A11: a hit is followed by a change of condition only when it crosses
    /// a threshold of A10. Of 20 hit points, half is 10 and a quarter is 5;
    /// a hit removes 3 (A6). The struck character perceives its hit points
    /// first (A9).
    #[test]
    fn a_hit_changes_the_condition_only_when_it_crosses_a_threshold() {
        let hits = [
            (20, Some(Condition::Wounded)),
            (17, None),
            // To exactly half, then below it.
            (13, None),
            (12, Some(Condition::BadlyWounded)),
            (9, None),
            // To exactly a quarter, then below it.
            (8, None),
            (7, Some(Condition::Dying)),
            (4, None),
        ];
        let east = TilePosition { x: 2, y: 1, z: 0 };
        for (current, crossed) in hits {
            // The target is a character, so the world stops at its turn.
            let mut world = World::new(0, Speed::new(1));
            let attacker = world.awaited();
            reseed(&mut world, |seed| first_strike_hits(seed, attacker));
            world.apply(Effects {
                in_order: alloc::vec![Effect::Create {
                    parameters: Species::Character.parameters(),
                    position: east,
                    controller: Controller::Player,
                    health: Health { current, max: 20 },
                }],
                draws: None,
            });
            let target = world.occupant(east).expect("the target stands east");

            assert_eq!(world.submit(Action::Attack(Direction::East)), Ok(()));

            let mut expected = alloc::vec![
                PerceivedChange {
                    time: Time::ZERO,
                    entity: attacker,
                    kind: ChangeKind::Act(Outcome::Hit(target)),
                },
                PerceivedChange {
                    time: Time::ZERO,
                    entity: target,
                    kind: ChangeKind::HitPoints {
                        current: current - 3,
                        max: 20,
                    },
                },
            ];
            expected.extend(crossed.map(|condition| PerceivedChange {
                time: Time::ZERO,
                entity: target,
                kind: ChangeKind::Condition(condition),
            }));
            assert_eq!(world.perceived_changes, expected, "{current} of 20");
        }
    }

    /// A9, A11: a hit that leaves a character in the same condition adds its
    /// hit points, which it alone perceives, and no change of condition. Of
    /// 20 hit points, 17 and 14 are both below full and not below half.
    #[test]
    fn a_hit_that_keeps_the_condition_of_a_character_adds_its_hit_points_alone() {
        // The target is a character, so the world stops at its turn.
        let mut world = World::new(0, Speed::new(1));
        let attacker = world.awaited();
        reseed(&mut world, |seed| first_strike_hits(seed, attacker));
        let east = TilePosition { x: 2, y: 1, z: 0 };
        world.apply(Effects {
            in_order: alloc::vec![Effect::Create {
                parameters: Species::Character.parameters(),
                position: east,
                controller: Controller::Player,
                health: Health {
                    current: 17,
                    max: 20,
                },
            }],
            draws: None,
        });
        let target = world.occupant(east).expect("the target stands east");

        assert_eq!(world.submit(Action::Attack(Direction::East)), Ok(()));

        let hit = PerceivedChange {
            time: Time::ZERO,
            entity: attacker,
            kind: ChangeKind::Act(Outcome::Hit(target)),
        };
        let hit_points = PerceivedChange {
            time: Time::ZERO,
            entity: target,
            kind: ChangeKind::HitPoints {
                current: 14,
                max: 20,
            },
        };
        assert_eq!(world.perceived_changes, [hit, hit_points]);
        assert_eq!(
            world.perceived_changes_of(target).collect::<Vec<_>>(),
            [hit, hit_points]
        );
        assert_eq!(
            world.perceived_changes_of(attacker).collect::<Vec<_>>(),
            [hit]
        );
    }

    /// A10, A11: a hit that crosses two thresholds at once changes the
    /// condition to the one the hit points left show, not to the next worse
    /// one. Of 4 hit points, a hit leaves 1 (A6): below half, and not below
    /// a quarter.
    #[test]
    fn a_hit_across_two_thresholds_changes_the_condition_to_the_one_reached() {
        // The target is a character, so the world stops at its turn.
        let mut world = World::new(0, Speed::new(1));
        let attacker = world.awaited();
        reseed(&mut world, |seed| first_strike_hits(seed, attacker));
        let east = TilePosition { x: 2, y: 1, z: 0 };
        world.apply(Effects {
            in_order: alloc::vec![Effect::Create {
                parameters: Species::Character.parameters(),
                position: east,
                controller: Controller::Player,
                health: Health { current: 4, max: 4 },
            }],
            draws: None,
        });
        let target = world.occupant(east).expect("the target stands east");

        assert_eq!(world.submit(Action::Attack(Direction::East)), Ok(()));

        assert_eq!(
            world.perceived_changes,
            [
                PerceivedChange {
                    time: Time::ZERO,
                    entity: attacker,
                    kind: ChangeKind::Act(Outcome::Hit(target)),
                },
                PerceivedChange {
                    time: Time::ZERO,
                    entity: target,
                    kind: ChangeKind::HitPoints { current: 1, max: 4 },
                },
                PerceivedChange {
                    time: Time::ZERO,
                    entity: target,
                    kind: ChangeKind::Condition(Condition::BadlyWounded),
                },
            ]
        );
    }

    /// A11: a creature that dies of the attack does not change disposition.
    /// No play reaches this case: the first attack on a neutral creature
    /// provokes it, and one hit cannot kill a creature at full hit points.
    #[test]
    fn a_neutral_creature_that_the_hit_kills_changes_no_disposition() {
        // A hit removes 3 hit points (A6).
        let mut world = World::new(0, Speed::new(1));
        let attacker = world.awaited();
        reseed(&mut world, |seed| first_strike_hits(seed, attacker));
        let east = TilePosition { x: 2, y: 1, z: 0 };
        world.apply(Effects {
            in_order: alloc::vec![Effect::Create {
                parameters: Species::NeutralCreature.parameters(),
                position: east,
                controller: Controller::Simulation,
                health: Health { current: 3, max: 6 },
            }],
            draws: None,
        });
        let target = world.occupant(east).expect("the target stands east");

        assert_eq!(world.submit(Action::Attack(Direction::East)), Ok(()));

        // The hit, then the death: the attacker alone is left, and awaited.
        assert_eq!(
            world.perceived_changes,
            [
                PerceivedChange {
                    time: Time::ZERO,
                    entity: attacker,
                    kind: ChangeKind::Act(Outcome::Hit(target)),
                },
                PerceivedChange {
                    time: Time::ZERO,
                    entity: target,
                    kind: ChangeKind::Death,
                },
            ]
        );
        // D6: a dead creature has no stranger.
        let embodied: Vec<EntityId> = world.entities().collect();
        assert_eq!(embodied, [attacker]);
        assert_eq!(world.awaited(), attacker);
    }

    /// F4: `apply` writes the health a damage carries, as carried, and
    /// decides nothing. The rule returns the change of condition.
    #[test]
    fn a_damage_writes_the_health_it_carries_and_perceives_nothing() {
        let mut world = World::new(0, Speed::new(1));
        let creature = world.create_entity(
            Species::BeingHostileByNature.parameters(),
            TilePosition { x: 2, y: 1, z: 0 },
            Controller::Simulation,
        );
        // Not what a hit leaves of 6 hit points (A6), and below every
        // threshold (A10).
        let health = Health { current: 1, max: 6 };

        world.apply(Effects {
            in_order: alloc::vec![Effect::Damage {
                entity: creature,
                health,
            }],
            draws: None,
        });

        assert_eq!(world.health(creature), health);
        assert_eq!(world.perceived_changes, []);
    }

    #[test]
    #[should_panic(expected = "invariant violated")]
    fn a_lookup_of_an_id_the_world_never_issued_crashes() {
        // The world issued one id, the character's: the next one is the
        // nearest id it never issued.
        let world = World::new(0, Speed::new(1));
        let _ = world.lookup(EntityId::new(1));
    }

    /// F3: `stranger_of` answers for an id the world issued, never with a
    /// bare absence for another.
    #[test]
    #[should_panic(expected = "this world never issued")]
    fn the_stranger_of_an_id_the_world_never_issued_crashes_as_never_issued() {
        let world = World::new(0, Speed::new(1));
        let _ = world.stranger_of(EntityId::new(1));
    }

    /// F3: the changes of an id the world never issued crash, never come
    /// back as those of a character created with its world.
    #[test]
    #[should_panic(expected = "this world never issued")]
    fn the_changes_of_an_id_the_world_never_issued_crash_as_never_issued() {
        let world = World::new(0, Speed::new(1));
        let _ = world.perceived_changes_of(EntityId::new(1));
    }

    /// F3: a write names which of the two failures it met.
    #[test]
    #[should_panic(expected = "this world never issued")]
    fn a_damage_to_an_id_the_world_never_issued_crashes_as_never_issued() {
        let mut world = World::new(0, Speed::new(1));
        world.apply(Effects {
            in_order: alloc::vec![Effect::Damage {
                entity: EntityId::new(1),
                health: Health { current: 3, max: 6 },
            }],
            draws: None,
        });
    }

    #[test]
    #[should_panic(expected = "this world never issued")]
    fn a_removal_of_an_id_the_world_never_issued_crashes_as_never_issued() {
        let mut world = World::new(0, Speed::new(1));
        world.apply(Effects {
            in_order: alloc::vec![Effect::Remove {
                entity: EntityId::new(1),
            }],
            draws: None,
        });
    }

    #[test]
    fn a_neutral_creature_next_to_an_entity_is_offered_the_attack() {
        // R3: the offers do not depend on the controller. The roam sets the
        // attack aside itself (C22).
        let mut world = World::new(0, Speed::new(1));
        let east = TilePosition { x: 2, y: 1, z: 0 };
        let creature = world.create_entity(
            Species::NeutralCreature.parameters(),
            east,
            Controller::Simulation,
        );
        let attacks: Vec<Action> = world
            .offers_of(creature)
            .into_iter()
            .map(|offer| offer.action)
            .filter(|action| matches!(action, Action::Attack(_)))
            .collect();
        assert_eq!(attacks, [Action::Attack(Direction::West)]);
    }

    /// The move of `mover` toward `direction` into `target`, resolved on the
    /// turn of `mover` at time zero: a bump that draws nothing and costs 50,
    /// 100 divided by the speed of 2 of the mover (R6).
    fn assert_bump(mut world: World, mover: EntityId, direction: Direction, target: EntityId) {
        // The character's turn ends, so the mover's comes at zero.
        world.apply(Effects {
            in_order: alloc::vec![Effect::EndTurn {
                due: Time::new(100),
            }],
            draws: None,
        });
        assert_eq!(world.head(), (Time::ZERO, Entry::Turn(mover)));
        let controller = world.species(mover);

        let perception = Perception::whole_map(&world, mover);
        let Ok(effects) = action::resolve(
            &world,
            &perception,
            mover,
            Action::Move(direction),
            world.draws_of(mover),
        ) else {
            panic!("{controller:?}: the rules refuse the move");
        };

        let Some(draws) = &effects.draws else {
            panic!("{controller:?}: the effects of the move carry no handle");
        };
        assert_eq!(draws.subject(), mover, "{controller:?}");
        // A move draws nothing: each range is empty and starts at the saved
        // count, as on a handle the world just gave.
        assert!(
            draws.consumed().eq(world.draws_of(mover).consumed()),
            "{controller:?}: a move consumed {draws:?}"
        );
        let mut changes = Vec::new();
        let mut ends = Vec::new();
        for effect in effects.in_order {
            match effect {
                Effect::Perceive(change) => changes.push(change),
                Effect::EndTurn { due } => ends.push(due),
                _ => panic!("{controller:?}: an effect besides the bump"),
            }
        }
        assert_eq!(
            changes,
            [PerceivedChange {
                time: Time::ZERO,
                entity: mover,
                kind: ChangeKind::Act(Outcome::Bumped(target)),
            }],
            "{controller:?}"
        );
        assert_eq!(ends, [Time::new(50)], "{controller:?}");
    }

    /// A13: whatever its disposition, a creature's move into a character is
    /// a bump (R13), never the attack of A1. A neutral creature can draw
    /// that move; a hostile one never does: it attacks instead.
    #[test]
    fn the_move_of_a_creature_into_a_character_is_a_bump_whatever_its_disposition() {
        for species in [Species::NeutralCreature, Species::BeingHostileByNature] {
            let mut world = World::new(0, Speed::new(1));
            let character = world.awaited();
            let east = TilePosition { x: 2, y: 1, z: 0 };
            let creature = world.create_entity(species.parameters(), east, Controller::Simulation);
            assert_bump(world, creature, Direction::West, character);
        }
    }

    /// R13, A1: a creature's move into another entity is a bump, even into
    /// a hostile creature, whatever its own disposition.
    #[test]
    fn the_move_of_a_creature_into_a_hostile_creature_is_a_bump_whatever_its_disposition() {
        for species in [Species::NeutralCreature, Species::BeingHostileByNature] {
            let mut world = World::new(0, Speed::new(1));
            let at = |x| TilePosition { x, y: 1, z: 0 };
            let simulation = Controller::Simulation;
            let mover = world.create_entity(species.parameters(), at(3), simulation);
            let hostile = Species::BeingHostileByNature.parameters();
            let target = world.create_entity(hostile, at(4), simulation);
            assert_bump(world, mover, Direction::East, target);
        }
    }

    /// A new entity at `position`, with `parameters` and `health`, as a
    /// creation writes it.
    fn create(
        world: &mut World,
        parameters: Parameters,
        position: TilePosition,
        controller: Controller,
        health: Health,
    ) -> EntityId {
        world.apply(Effects {
            in_order: alloc::vec![Effect::Create {
                parameters,
                position,
                controller,
                health,
            }],
            draws: None,
        });
        world.occupant(position).expect("the entity stands there")
    }

    /// The character `character` waits on its next turn, every other
    /// character waiting up to it. Returns the changes of its wait, and
    /// asserts it drew nothing.
    fn wait_of(world: &mut World, character: EntityId) -> Vec<PerceivedChange> {
        while world.awaited() != character {
            assert_eq!(world.submit(Action::Wait), Ok(()));
        }
        let (seen, counts) = (world.perceived_changes.len(), world.draw_counts.clone());
        assert_eq!(world.submit(Action::Wait), Ok(()));
        assert_eq!(world.draw_counts, counts, "the wait drew");
        world.perceived_changes[seen..].to_vec()
    }

    /// `entity` waits once, at its speed, its controller aside: the effects
    /// of the wait alone, applied (H3 to H5).
    fn heal_by_waiting(world: &mut World, entity: EntityId) {
        let cost = Action::Wait.cost(world.speed(entity));
        let effects = healing::waited(world, entity, cost);
        world.apply(Effects {
            in_order: effects,
            draws: None,
        });
    }

    /// H2: the healing time a creation names stays through a change of
    /// disposition, which writes the memory of a harm alone, and the waiting
    /// time adds up across it (H4). The creature waits at speed 2, 25 each
    /// (R6), so 40 waits make 1000. A guard: no code writes the parameters
    /// after the creation, so a harm changes no parameter, the healing time
    /// included (C39).
    #[test]
    fn a_creature_keeps_its_healing_numbers_through_a_change_of_disposition() {
        let mut world = World::new(0, Speed::new(1));
        let character = world.awaited();
        let east = TilePosition { x: 2, y: 1, z: 0 };
        let wounded = Health { current: 5, max: 6 };
        let neutral = authored(Species::NeutralCreature, 2, 1000);
        let creature = create(&mut world, neutral, east, Controller::Simulation, wounded);
        for _ in 0..20 {
            heal_by_waiting(&mut world, creature);
        }
        world.apply(Effects {
            in_order: alloc::vec![Effect::Remember {
                entity: creature,
                memory: MemoryOfAHarm {
                    species: Species::Character,
                    time: world.clock(),
                },
            }],
            draws: None,
        });
        assert_eq!(
            Perception::whole_map(&world, character).disposition(creature),
            Some(Disposition::Hostile)
        );
        assert_eq!(world.healing_time(creature).get(), 1000);
        assert_eq!(world.waiting_time(creature), 500);

        for count in 21..40 {
            heal_by_waiting(&mut world, creature);
            assert_eq!(world.health(creature), wounded, "wait {count}");
        }
        heal_by_waiting(&mut world, creature);
        assert_eq!(world.health(creature), Health { current: 6, max: 6 });
        assert_eq!(world.waiting_time(creature), 0);
    }

    /// C10, C11, C6: past zero, at 50, the character strikes the neutral
    /// creature east of it. The creature remembers the harm by the species
    /// of the characters at 50, and the change of disposition is stamped
    /// 50, hit or miss.
    #[test]
    fn a_harm_past_zero_is_remembered_and_perceived_at_the_time_of_the_strike() {
        let mut world = World::new(0, Speed::new(1));
        let character = world.awaited();
        assert_eq!(world.submit(Action::Wait), Ok(()));
        let strike = world.clock();
        assert_eq!(strike, Time::new(50));
        let creature = world.create_entity(
            Species::NeutralCreature.parameters(),
            TilePosition { x: 2, y: 1, z: 0 },
            Controller::Simulation,
        );

        assert_eq!(world.submit(Action::Attack(Direction::East)), Ok(()));

        assert_eq!(
            world
                .own_state(creature)
                .memory_of_a_harm(Species::Character),
            Some(MemoryOfAHarm {
                species: Species::Character,
                time: strike,
            })
        );
        let dispositions: Vec<PerceivedChange> = world
            .perceived_changes
            .iter()
            .filter(|change| matches!(change.kind, ChangeKind::Disposition { .. }))
            .copied()
            .collect();
        assert_eq!(
            dispositions,
            [PerceivedChange {
                time: strike,
                entity: creature,
                kind: ChangeKind::Disposition {
                    toward: character,
                    disposition: Disposition::Hostile,
                },
            }]
        );
    }

    /// The memory of a harm by the species of the characters at `time`.
    fn harm_by_a_character(time: u64) -> MemoryOfAHarm {
        MemoryOfAHarm {
            species: Species::Character,
            time: Time::new(time),
        }
    }

    /// `entity` remembers `memory`, as an attack it receives writes it.
    fn remember(world: &mut World, entity: EntityId, memory: MemoryOfAHarm) {
        world.apply(Effects {
            in_order: alloc::vec![Effect::Remember { entity, memory }],
            draws: None,
        });
    }

    /// C11: an entity holds at most one memory of a harm per species, and a
    /// new harm by that species sets the time again.
    #[test]
    fn a_second_harm_by_one_species_leaves_one_memory_with_the_later_time() {
        let mut world = World::new(0, Speed::new(1));
        let creature = world.create_entity(
            Species::NeutralCreature.parameters(),
            TilePosition { x: 2, y: 1, z: 0 },
            Controller::Simulation,
        );

        for time in [10, 20] {
            remember(&mut world, creature, harm_by_a_character(time));
        }

        assert_eq!(world.entity(creature).memories, [harm_by_a_character(20)]);
    }

    /// F6: the memories of a harm are saved world state. Two worlds that
    /// differ by one memory alone differ.
    #[test]
    fn two_worlds_that_differ_by_one_memory_of_a_harm_differ() {
        let world = |remembers: bool| {
            let mut world = World::new(0, Speed::new(1));
            let creature = world.create_entity(
                Species::NeutralCreature.parameters(),
                TilePosition { x: 2, y: 1, z: 0 },
                Controller::Simulation,
            );
            if remembers {
                remember(&mut world, creature, harm_by_a_character(0));
            }
            world
        };
        assert_ne!(world(true), world(false));
    }

    /// F6, C2: the parameters of an entity are saved world state. Two
    /// worlds that differ by one authored regard alone differ.
    #[test]
    fn two_worlds_that_differ_by_one_authored_regard_differ() {
        let world = |regard: Regard| {
            let mut world = World::new(0, Speed::new(1));
            let parameters = Species::NeutralCreature
                .parameters()
                .with_regard(Species::NeutralCreature, regard);
            world.create_entity(
                parameters,
                TilePosition { x: 2, y: 1, z: 0 },
                Controller::Simulation,
            );
            world
        };
        assert_ne!(world(Regard::Threat), world(Regard::Indifferent));
    }

    /// H2: a creature created hostile has the healing time of a creature,
    /// as a neutral one has.
    #[test]
    fn a_creature_created_hostile_has_a_healing_time_of_100() {
        let mut world = World::new(0, Speed::new(1));
        let east = TilePosition { x: 2, y: 1, z: 0 };
        let creature = world.create_entity(
            Species::BeingHostileByNature.parameters(),
            east,
            Controller::Simulation,
        );
        assert_eq!(world.healing_time(creature).get(), 100);
    }

    /// H2, H4: a neutral creature, created with the healing time of a
    /// creature and struck to 5 of 6, regains its hit point on its 4th wait
    /// of 25, which keeps no remainder.
    #[test]
    fn a_struck_creature_regains_a_hit_point_on_its_4th_wait() {
        let mut world = World::new(0, Speed::new(1));
        let east = TilePosition { x: 2, y: 1, z: 0 };
        let creature = world.create_entity(
            Species::NeutralCreature.parameters(),
            east,
            Controller::Simulation,
        );
        let wounded = Health { current: 5, max: 6 };
        world.apply(Effects {
            in_order: alloc::vec![Effect::Damage {
                entity: creature,
                health: wounded,
            }],
            draws: None,
        });
        for count in 1..4 {
            heal_by_waiting(&mut world, creature);
            assert_eq!(world.health(creature), wounded, "wait {count}");
        }
        heal_by_waiting(&mut world, creature);
        assert_eq!(world.health(creature), Health { current: 6, max: 6 });
        assert_eq!(world.waiting_time(creature), 0);
    }

    /// H2, H7, H10: the turn of a character carries the healing time of its
    /// creation, 100 here, and its time to full hit points counts with it.
    #[test]
    fn the_turn_of_a_character_carries_the_healing_time_of_its_creation() {
        let mut world = World::new(0, Speed::new(1));
        let east = TilePosition { x: 2, y: 1, z: 0 };
        let health = Health {
            current: 7,
            max: 10,
        };
        let character = create(
            &mut world,
            authored(Species::Character, 1, 100),
            east,
            Controller::Player,
            health,
        );
        while world.awaited() != character {
            assert_eq!(world.submit(Action::Wait), Ok(()));
        }
        let turn = crate::perception::turn(&world, character).expect("its turn");
        assert_eq!(
            (
                turn.healing_time,
                turn.waiting_time,
                turn.time_to_full_hit_points
            ),
            (100, 0, 300)
        );
    }

    /// H2, H4: a character created with a healing time of 100 regains its
    /// hit point on its 2nd wait of 50, which keeps no remainder. It is then
    /// unhurt to the others (A10).
    #[test]
    fn a_character_created_with_a_healing_time_of_100_regains_a_hit_point_on_its_2nd_wait() {
        let mut world = World::new(0, Speed::new(1));
        let east = TilePosition { x: 2, y: 1, z: 0 };
        let health = Health {
            current: 9,
            max: 10,
        };
        let character = create(
            &mut world,
            authored(Species::Character, 1, 100),
            east,
            Controller::Player,
            health,
        );
        let change = |time, kind| PerceivedChange {
            time: Time::new(time),
            entity: character,
            kind,
        };
        let waited = ChangeKind::Act(Outcome::Waited);

        assert_eq!(wait_of(&mut world, character), [change(0, waited)]);
        assert_eq!(world.waiting_time(character), 50);
        assert_eq!(
            wait_of(&mut world, character),
            [
                change(50, waited),
                change(
                    50,
                    ChangeKind::HitPoints {
                        current: 10,
                        max: 10
                    }
                ),
                change(50, ChangeKind::Condition(Condition::Unhurt)),
            ]
        );
        assert_eq!(world.waiting_time(character), 0);
        // H5: at the maximum, the waiting time does not move.
        assert_eq!(wait_of(&mut world, character), [change(100, waited)]);
        assert_eq!(world.waiting_time(character), 0);
    }

    /// H4: a wait that reaches a healing time of 20 twice gives two hit
    /// points, perceived as one change. 9 of 10 is as wounded as 7 (A10).
    #[test]
    fn a_wait_that_reaches_the_healing_time_twice_gives_two_hit_points_as_one_change() {
        let mut world = World::new(0, Speed::new(1));
        let east = TilePosition { x: 2, y: 1, z: 0 };
        let health = Health {
            current: 7,
            max: 10,
        };
        let character = create(
            &mut world,
            authored(Species::Character, 1, 20),
            east,
            Controller::Player,
            health,
        );

        assert_eq!(
            wait_of(&mut world, character),
            [
                PerceivedChange {
                    time: Time::ZERO,
                    entity: character,
                    kind: ChangeKind::Act(Outcome::Waited),
                },
                PerceivedChange {
                    time: Time::ZERO,
                    entity: character,
                    kind: ChangeKind::HitPoints {
                        current: 9,
                        max: 10
                    },
                },
            ]
        );
        assert_eq!(world.waiting_time(character), 10);
    }

    /// H4, H5: a wait of 50 reaches a healing time of 20 twice, but only one
    /// hit point is lacking. Each reach takes its healing time all the same:
    /// the waiting time keeps 10, never the 30 a later hit would turn into
    /// two hit points at once.
    #[test]
    fn a_wait_that_reaches_the_maximum_keeps_less_than_the_healing_time() {
        let mut world = World::new(0, Speed::new(1));
        let east = TilePosition { x: 2, y: 1, z: 0 };
        let health = Health {
            current: 9,
            max: 10,
        };
        let character = create(
            &mut world,
            authored(Species::Character, 1, 20),
            east,
            Controller::Player,
            health,
        );

        let change = |kind| PerceivedChange {
            time: Time::ZERO,
            entity: character,
            kind,
        };
        assert_eq!(
            wait_of(&mut world, character),
            [
                change(ChangeKind::Act(Outcome::Waited)),
                change(ChangeKind::HitPoints {
                    current: 10,
                    max: 10
                }),
                change(ChangeKind::Condition(Condition::Unhurt)),
            ]
        );
        assert_eq!(world.waiting_time(character), 10);
        // H10: at the maximum, whatever the waiting time keeps.
        assert_eq!(healing::time_to_full_hit_points(&world, character), 0);
    }

    /// The character `victim` at 1 hit point of 10, east of the awaited
    /// character, which strikes it: its first strike hits (A6).
    fn strike_to_death_at_zero(world: &mut World, victim: EntityId) {
        let attacker = world.awaited();
        reseed(world, |seed| first_strike_hits(seed, attacker));
        assert_eq!(world.submit(Action::Attack(Direction::East)), Ok(()));
        assert!(!world.is_embodied(victim));
    }

    /// Every awaited character waits until `done`.
    fn wait_until(world: &mut World, done: impl Fn(&World) -> bool) {
        for _ in 0..1000 {
            if done(world) {
                return;
            }
            assert_eq!(world.submit(Action::Wait), Ok(()));
        }
        panic!("not done after 1000 waits");
    }

    /// D9: `early` became due at 10 000 before the death at zero, the striker
    /// after it. The arrival comes after the first and before the second,
    /// and the stranger after both. No action costs 10 000: the end of the
    /// turn of `early` is written here.
    #[test]
    fn an_entity_due_at_the_arrival_before_the_death_comes_before_the_arrival() {
        let mut world = World::new(0, Speed::new(1));
        let early = world.awaited();
        let character = Species::Character.parameters();
        let striker = create(
            &mut world,
            character,
            TilePosition { x: 2, y: 1, z: 0 },
            Controller::Player,
            Health::full(character.hit_points),
        );
        let dying = Health {
            current: 1,
            max: 10,
        };
        let victim = create(
            &mut world,
            character,
            TilePosition { x: 3, y: 1, z: 0 },
            Controller::Player,
            dying,
        );
        world.apply(Effects {
            in_order: alloc::vec![Effect::EndTurn {
                due: Time::new(10_000),
            }],
            draws: None,
        });
        assert_eq!(world.awaited(), striker);
        strike_to_death_at_zero(&mut world, victim);

        let arrived_and_awaited = |world: &World| {
            world
                .stranger_of(victim)
                .is_some_and(|stranger| world.awaited() == stranger)
        };
        wait_until(&mut world, arrived_and_awaited);

        let stranger = world.awaited();
        let at_the_arrival: Vec<PerceivedChange> = world
            .perceived_changes
            .iter()
            .filter(|change| change.time == Time::new(10_000))
            .copied()
            .collect();
        let change = |entity, kind| PerceivedChange {
            time: Time::new(10_000),
            entity,
            kind,
        };
        let waited = ChangeKind::Act(Outcome::Waited);
        assert_eq!(
            at_the_arrival,
            [
                change(early, waited),
                change(
                    stranger,
                    ChangeKind::Arrival(TilePosition { x: 1, y: 2, z: 0 })
                ),
                change(striker, waited),
            ]
        );
    }

    /// D18: the ellipsis reads the numbers of the arriving stranger, 10 hit
    /// points and a healing time of 1000, never those of the dead
    /// character: 20 hit points and a healing time of 100.
    #[test]
    fn the_ellipsis_lasts_10_000_whatever_the_numbers_of_the_dead_character() {
        let mut world = World::new(0, Speed::new(1));
        let east = TilePosition { x: 2, y: 1, z: 0 };
        let dying = Health {
            current: 1,
            max: 20,
        };
        let victim = create(
            &mut world,
            authored(Species::Character, 1, 100),
            east,
            Controller::Player,
            dying,
        );
        strike_to_death_at_zero(&mut world, victim);

        wait_until(&mut world, |world| world.stranger_of(victim).is_some());

        let stranger = world.stranger_of(victim).expect("the stranger arrived");
        assert_eq!(
            world.perceived_changes_of(stranger).collect::<Vec<_>>(),
            [PerceivedChange {
                time: Time::new(10_000),
                entity: stranger,
                kind: ChangeKind::Arrival(east),
            }]
        );
    }

    /// With no character embodied and no arrival pending, no entry would
    /// ever stop the clock. The check comes before any entry runs: it fires
    /// here before the dropped entry of the character empties the
    /// scheduler.
    #[test]
    #[should_panic(expected = "no character is embodied and no arrival is pending")]
    fn time_with_no_character_and_no_arrival_pending_crashes() {
        let mut world = World::new(0, Speed::new(1));
        let character = world.awaited();
        world.apply(Effects {
            in_order: alloc::vec![Effect::Remove { entity: character }],
            draws: None,
        });
        world.advance();
    }

    /// D7: with no character embodied, a pending arrival keeps the clock
    /// running: the stranger arrives when it is due, and the world awaits
    /// it.
    #[test]
    fn with_no_character_embodied_a_pending_arrival_brings_the_stranger() {
        let mut world = World::new(0, Speed::new(1));
        let character = world.awaited();
        world.apply(Effects {
            in_order: alloc::vec![
                Effect::Remove { entity: character },
                Effect::ScheduleArrival {
                    dead: character,
                    due: Time::new(10_000),
                },
            ],
            draws: None,
        });

        world.advance();

        let stranger = world.stranger_of(character);
        assert!(stranger.is_some(), "no stranger arrived");
        assert_eq!(world.awaited(), stranger.expect("asserted above"));
        assert_eq!(world.clock(), Time::new(10_000));
    }

    /// R8: an entity created after time zero is due now, at the time of
    /// the turn being played, after the entity whose turn it is.
    #[test]
    fn an_entity_created_after_a_wait_is_due_at_the_clock_after_the_awaited_character() {
        let mut world = World::new(0, Speed::new(1));
        let character = world.awaited();
        assert_eq!(world.submit(Action::Wait), Ok(()));
        assert_eq!(world.clock(), Time::new(50));

        let creature = world.create_entity(
            Species::NeutralCreature.parameters(),
            TilePosition { x: 3, y: 1, z: 0 },
            Controller::Simulation,
        );

        assert_eq!(world.clock(), Time::new(50));
        assert_eq!(world.awaited(), character);
        // R14: from (3, 1), the creature may wait, or move east, south-east,
        // south, south-west or west. Its first draw picks the second of the
        // six: a move east, which costs 50 (R6).
        reseed(&mut world, |seed| {
            draw::draw(seed, Purpose::Roam, creature, 0) % 6 == 1
        });
        // The creature takes its turn at 50, right after the character's
        // wait then.
        assert_eq!(world.submit(Action::Wait), Ok(()));
        let act = |time, entity, outcome| PerceivedChange {
            time: Time::new(time),
            entity,
            kind: ChangeKind::Act(outcome),
        };
        assert_eq!(
            world.perceived_changes(),
            [
                act(0, character, Outcome::Waited),
                act(50, character, Outcome::Waited),
                act(50, creature, Outcome::Stepped(Direction::East)),
            ]
        );
        assert_eq!(world.clock(), Time::new(100));
        assert_eq!(world.awaited(), character);
    }
}
