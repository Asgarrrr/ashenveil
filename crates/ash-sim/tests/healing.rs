//! Acceptance of spec 0004, slice S1, in the simulation: waiting heals
//! (H1 to H6, H11), and the turn of a character carries its healing numbers
//! (H7, H10).
//!
//! The old room of the fixed map, with x to the east and y to the south;
//! the first character of every world starts at (1, 1), the start tile.
//! The doors at (8, 4) and (4, 5) lead to the rest of the 30 by 20 map
//! (`crates/ash-sim/tests/fixed_map.rs`):
//!
//! ```text
//!   012345678
//! 0 #########
//! 1 #.......#
//! 2 #....#..#
//! 3 #.....#.#
//! 4 #........
//! 5 ####.####
//! ```

use ash_core::entity::{EntityId, Speed};
use ash_core::tile::{Direction, TilePosition};
use ash_core::time::Time;
use ash_sim::action::Action;
use ash_sim::combat::Condition;
use ash_sim::controller::Controller;
use ash_sim::perception::{
    ChangeKind, Disposition, Outcome, PerceivedChange, PerceivedHealth, Turn,
};
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

#[path = "draw/seed.rs"]
mod seed;
#[path = "draw/strike.rs"]
mod strike;

use seed::seed_where;
use strike::strikes;

/// Where the second character stands, east of the start tile.
const EAST_OF_START: TilePosition = TilePosition { x: 2, y: 1, z: 0 };

/// A world of two characters at speed 1: the first on the start tile, the
/// second east of it. A wait costs 50, a move and an attack 100 (R6, A5).
struct Pair {
    world: World,
    first: EntityId,
    second: EntityId,
}

impl Pair {
    /// The pair on the first seed whose first four strikes of the second
    /// hit (A6).
    fn new() -> Self {
        let second = Self::on(0).second;
        Self::on(seed_where(|seed| {
            (0..4).all(|index| strikes(seed, second, index))
        }))
    }

    fn on(seed: u64) -> Self {
        let mut world = Setup::new(seed, Speed::new(1));
        let first = world.awaited();
        let second = world.create_entity(
            Species::Character.parameters(),
            EAST_OF_START,
            Controller::Player,
        );
        Self {
            world: world.start(),
            first,
            second,
        }
    }

    /// The second takes `second` on each of its turns until the world awaits
    /// the first, which then takes `first`. Returns the time of the first's
    /// action and the changes it made, the next turn of the second excluded.
    fn play(&mut self, second: Action, first: Action) -> (Time, Vec<PerceivedChange>) {
        while self.world.awaited() == self.second {
            assert_eq!(self.world.submit(second), Ok(()), "{second:?}");
        }
        let (time, seen) = (self.world.clock(), self.world.perceived_changes().len());
        assert_eq!(self.world.submit(first), Ok(()), "{first:?}");
        (time, self.world.perceived_changes()[seen..].to_vec())
    }

    /// The world awaits the second: it strikes west, toward the first, and
    /// hits, as the next draw of the seed does. The first is due before the
    /// second again, and waits. Returns that wait, as `play` does.
    fn strike_then_wait(&mut self) -> (Time, Vec<PerceivedChange>) {
        assert_eq!(self.world.awaited(), self.second);
        let strike = Action::Attack(Direction::West);
        assert_eq!(self.world.submit(strike), Ok(()));
        assert_eq!(hit_points(&self.world, self.first), (7, 10));
        self.play(Action::Wait, Action::Wait)
    }

    /// The turn of the first, once the second has waited up to it.
    fn turn_of_first(&mut self) -> Turn {
        while self.world.awaited() == self.second {
            assert_eq!(self.world.submit(Action::Wait), Ok(()));
        }
        self.world
            .turn(self.first)
            .expect("the world awaits the first")
    }
}

/// The hit points `character` perceives of itself (A9).
fn hit_points(world: &World, character: EntityId) -> (u32, u32) {
    let snapshot = world.snapshot(character);
    let health = snapshot
        .entities
        .iter()
        .find(|perceived| perceived.entity == character)
        .map(|perceived| perceived.health);
    match health {
        Some(PerceivedHealth::HitPoints { current, max }) => (current, max),
        other => panic!("{character:?} perceives {other:?} of itself"),
    }
}

/// The healing numbers of a turn: the healing time, the waiting time and
/// the time to full hit points (H7, H10).
fn healing(turn: &Turn) -> (u64, u64, u64) {
    (
        turn.healing_time,
        turn.waiting_time,
        turn.time_to_full_hit_points,
    )
}

fn waited(time: Time, entity: EntityId) -> PerceivedChange {
    PerceivedChange {
        time,
        entity,
        kind: ChangeKind::Act(Outcome::Waited),
    }
}

fn regained(time: Time, entity: EntityId, current: u32) -> PerceivedChange {
    PerceivedChange {
        time,
        entity,
        kind: ChangeKind::HitPoints { current, max: 10 },
    }
}

/// Each wait of the first after the `done` waits since the hit: the wait
/// alone up to the 19th, then the wait and its new hit points on the 20th
/// (H4, H6). Of 1000 time units of healing time, each wait gives 50 (H2,
/// H3).
fn assert_regains_on_the_20th_wait(pair: &mut Pair, done: usize) {
    let first = pair.first;
    for wait in done + 1..20 {
        let (time, changes) = pair.play(Action::Wait, Action::Wait);
        assert_eq!(changes, [waited(time, first)], "wait {wait}");
        assert_eq!(hit_points(&pair.world, first), (7, 10), "wait {wait}");
    }
    let (time, changes) = pair.play(Action::Wait, Action::Wait);
    assert_eq!(changes, [waited(time, first), regained(time, first, 8)]);
    assert_eq!(hit_points(&pair.world, first), (8, 10));
}

#[test]
fn a_struck_character_regains_one_hit_point_on_its_20th_wait() {
    let mut pair = Pair::new();
    let (first, second) = (pair.first, pair.second);
    // The first waits at full hit points, then the second strikes it.
    pair.play(Action::Wait, Action::Wait);
    let (time, changes) = pair.strike_then_wait();
    assert_eq!(
        (time, changes),
        (Time::new(50), vec![waited(Time::new(50), first)])
    );

    assert_regains_on_the_20th_wait(&mut pair, 1);

    // The 20th wait after the hit is at 50 + 19 * 50: the change of hit
    // points follows it, at its time. The first perceives it last.
    let at = Time::new(1000);
    let own: Vec<_> = pair.world.perceived_changes_of(first).collect();
    assert_eq!(
        own[own.len() - 2..],
        [waited(at, first), regained(at, first, 8)]
    );
    // R18: the second perceives the waits of the first and no hit points.
    // 8 of 10 is as wounded as 7 of 10, so no condition changes (A10).
    let seen: Vec<_> = pair.world.perceived_changes_of(second).collect();
    assert_eq!(seen.last(), Some(&waited(at, first)));
    let health: Vec<_> = seen
        .iter()
        .filter(|change| {
            matches!(
                change.kind,
                ChangeKind::HitPoints { .. } | ChangeKind::Condition(_)
            )
        })
        .copied()
        .collect();
    assert_eq!(
        health,
        [PerceivedChange {
            time: Time::ZERO,
            entity: first,
            kind: ChangeKind::Condition(Condition::Wounded),
        }]
    );
}

#[test]
fn a_move_adds_no_waiting_time_and_the_waiting_time_adds_up_across_it() {
    let mut pair = Pair::new();
    let first = pair.first;
    pair.play(Action::Wait, Action::Wait);
    pair.strike_then_wait();
    // The 1st wait after the hit is done: 18 more make 19.
    for _ in 0..18 {
        pair.play(Action::Wait, Action::Wait);
    }
    assert_eq!(healing(&pair.turn_of_first()), (1000, 950, 2050));

    // H1: the move heals nothing and adds no waiting time.
    let (time, changes) = pair.play(Action::Wait, Action::Move(Direction::South));
    assert_eq!(
        changes,
        [PerceivedChange {
            time,
            entity: first,
            kind: ChangeKind::Act(Outcome::Stepped(Direction::South)),
        }]
    );
    assert_eq!(hit_points(&pair.world, first), (7, 10));
    assert_eq!(healing(&pair.turn_of_first()), (1000, 950, 2050));

    // H4: the next wait brings the waiting time to 1000.
    let (time, changes) = pair.play(Action::Wait, Action::Wait);
    assert_eq!(changes, [waited(time, first), regained(time, first, 8)]);
    assert_eq!(healing(&pair.turn_of_first()), (1000, 0, 2000));
}

#[test]
fn waiting_at_full_hit_points_adds_no_waiting_time() {
    let mut pair = Pair::new();
    // H5: five waits at 10 of 10, each a wait and nothing more.
    for wait in 0..5 {
        assert_eq!(healing(&pair.turn_of_first()), (1000, 0, 0), "wait {wait}");
        let (time, changes) = pair.play(Action::Wait, Action::Wait);
        assert_eq!(changes, [waited(time, pair.first)], "wait {wait}");
    }
    let (time, changes) = pair.strike_then_wait();
    assert_eq!(changes, [waited(time, pair.first)]);

    // The wait after the hit is the 1st to count.
    assert_eq!(healing(&pair.turn_of_first()), (1000, 50, 2950));
    for wait in 2..20 {
        let (time, changes) = pair.play(Action::Wait, Action::Wait);
        assert_eq!(changes, [waited(time, pair.first)], "wait {wait}");
    }
    let (time, changes) = pair.play(Action::Wait, Action::Wait);
    assert_eq!(
        changes,
        [waited(time, pair.first), regained(time, pair.first, 8)]
    );
}

#[test]
fn a_hit_between_waits_keeps_the_waiting_time() {
    let mut pair = Pair::new();
    let first = pair.first;
    pair.play(Action::Wait, Action::Wait);
    pair.strike_then_wait();
    for _ in 2..=10 {
        pair.play(Action::Wait, Action::Wait);
    }

    // H4: the 2nd hit, after 10 waits, leaves their 500 time units.
    assert_eq!(pair.world.awaited(), pair.second);
    assert_eq!(pair.world.submit(Action::Attack(Direction::West)), Ok(()));
    assert_eq!(hit_points(&pair.world, first), (4, 10));
    assert_eq!(healing(&pair.turn_of_first()), (1000, 500, 5500));

    // So the hit point comes on the 20th wait counted from the 1st, and 5
    // of 10 is no longer badly wounded (A10, H6).
    for wait in 11..20 {
        let (time, changes) = pair.play(Action::Wait, Action::Wait);
        assert_eq!(changes, [waited(time, first)], "wait {wait}");
    }
    let (time, changes) = pair.play(Action::Wait, Action::Wait);
    assert_eq!(
        changes,
        [
            waited(time, first),
            regained(time, first, 5),
            PerceivedChange {
                time,
                entity: first,
                kind: ChangeKind::Condition(Condition::Wounded),
            },
        ]
    );
}

#[test]
fn a_stranger_arrives_with_the_healing_numbers_of_a_new_character() {
    let mut pair = Pair::new();
    pair.play(Action::Wait, Action::Wait);
    // The four hits of the seed kill the first, at 10 of 10 (A6, A8).
    for _ in 0..4 {
        while pair.world.awaited() != pair.second {
            pair.play(Action::Wait, Action::Wait);
        }
        assert_eq!(pair.world.submit(Action::Attack(Direction::West)), Ok(()));
    }
    // Without the death, the waits below would never end.
    assert!(!pair.world.is_embodied(pair.first), "the first survives");
    // D19: the second waits through the ellipsis.
    while pair.world.stranger_of(pair.first).is_none() {
        assert_eq!(pair.world.submit(Action::Wait), Ok(()));
    }
    let stranger = pair
        .world
        .stranger_of(pair.first)
        .expect("a stranger follows the first");
    while pair.world.awaited() != stranger {
        assert_eq!(pair.world.submit(Action::Wait), Ok(()));
    }

    // H2, D6: a character's healing time, and no waiting time yet.
    let turn = pair.world.turn(stranger).expect("its turn");
    assert_eq!(healing(&turn), (1000, 0, 0));
}

/// Turns of the character after which a creature that has not healed fails.
const MOST_TURNS: usize = 500;

/// The character on the start tile, and a neutral creature at speed 2 east
/// of it: a wait costs it 25 (R6).
fn creature_world(seed: u64) -> (World, EntityId, EntityId) {
    let mut world = Setup::new(seed, Speed::new(1));
    let character = world.awaited();
    let creature = world.create_entity(
        Species::NeutralCreature.parameters(),
        EAST_OF_START,
        Controller::Simulation,
    );
    (world.start(), character, creature)
}

/// The waits of `creature` among `changes`, in order.
fn waits_of(creature: EntityId, changes: &[PerceivedChange]) -> Vec<PerceivedChange> {
    changes
        .iter()
        .filter(|change| **change == waited(change.time, creature))
        .copied()
        .collect()
}

/// The steps of the character away from the creature: from the start tile
/// through the door at (4, 5), to (4, 7). Spec 0005, S6: a creature warns
/// a threat in its band, at 4 moves or fewer, and a warn heals nothing
/// (C25, C29). From (4, 6) on, the wall of row 5 hides the character from
/// the creature: it waits, then roams (C30, C31).
const AWAY: [Direction; 8] = [
    Direction::South,
    Direction::South,
    Direction::SouthEast,
    Direction::East,
    Direction::East,
    Direction::South,
    Direction::South,
    Direction::South,
];

/// The character strikes the creature, then steps `AWAY`, then waits
/// until the creature has waited `waits` times, or for `MOST_TURNS` turns.
fn strike_and_step_away(world: &mut World, creature: EntityId, waits: usize) {
    assert_eq!(world.submit(Action::Attack(Direction::East)), Ok(()));
    for direction in AWAY {
        assert_eq!(world.submit(Action::Move(direction)), Ok(()));
    }
    for _ in 0..MOST_TURNS {
        if waits_of(creature, world.perceived_changes()).len() >= waits {
            return;
        }
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
}

/// The first seed whose first strike of the character hits (A6), and whose
/// run keeps the character alive up to the 12th wait of the creature, now
/// hostile (A13).
fn creature_seed() -> u64 {
    let (_, character, creature) = creature_world(0);
    seed_where(|seed| {
        if !strikes(seed, character, 0) {
            return false;
        }
        let (mut world, ..) = creature_world(seed);
        strike_and_step_away(&mut world, creature, 12);
        world.is_embodied(character)
    })
}

#[test]
fn a_wounded_creature_regains_its_hit_points_on_its_12th_wait() {
    let (mut world, character, creature) = creature_world(creature_seed());

    // The character hits the creature once, then steps away.
    assert_eq!(world.submit(Action::Attack(Direction::East)), Ok(()));
    let condition = |time, condition| PerceivedChange {
        time,
        entity: creature,
        kind: ChangeKind::Condition(condition),
    };
    assert_eq!(
        world.perceived_changes()[..3],
        [
            PerceivedChange {
                time: Time::ZERO,
                entity: character,
                kind: ChangeKind::Act(Outcome::Hit(creature)),
            },
            condition(Time::ZERO, Condition::Wounded),
            PerceivedChange {
                time: Time::ZERO,
                entity: creature,
                kind: ChangeKind::Disposition {
                    toward: character,
                    disposition: Disposition::Hostile,
                },
            },
        ]
    );
    for direction in AWAY {
        let seen = world.perceived_changes().len();
        assert_eq!(world.submit(Action::Move(direction)), Ok(()));
        assert_eq!(
            world.perceived_changes()[seen].kind,
            ChangeKind::Act(Outcome::Stepped(direction))
        );
    }

    // H4, H11: 3 of 6 hit points, at 100 time units of healing time each,
    // are 12 waits of 25. The character waits until the creature has waited
    // 12 times.
    let mut turns = 0;
    while waits_of(creature, world.perceived_changes()).len() < 12 {
        assert!(turns < MOST_TURNS, "no 12 waits in {MOST_TURNS} turns");
        turns += 1;
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
    let twelfth = waits_of(creature, world.perceived_changes())[11];

    // A10, H6: the character perceives the creature wounded at the hit, then
    // unhurt right after its 12th wait, and in no condition between.
    let perceived: Vec<_> = world.perceived_changes_of(character).collect();
    let conditions: Vec<_> = perceived
        .iter()
        .filter(|change| {
            change.entity == creature && matches!(change.kind, ChangeKind::Condition(_))
        })
        .copied()
        .collect();
    assert_eq!(
        conditions,
        [
            condition(Time::ZERO, Condition::Wounded),
            condition(twelfth.time, Condition::Unhurt),
        ]
    );
    let at = perceived
        .iter()
        .position(|change| *change == twelfth)
        .expect("the character perceives the 12th wait");
    assert_eq!(
        perceived[at + 1],
        condition(twelfth.time, Condition::Unhurt)
    );
    let shown = world
        .snapshot(character)
        .entities
        .iter()
        .find(|perceived| perceived.entity == creature)
        .map(|perceived| perceived.health);
    assert_eq!(shown, Some(PerceivedHealth::Condition(Condition::Unhurt)));
}

#[test]
fn the_run_replays_identically() {
    // Two characters, struck, healed across a move.
    let mut pair = Pair::new();
    pair.play(Action::Wait, Action::Wait);
    pair.strike_then_wait();
    pair.play(Action::Wait, Action::Move(Direction::South));
    assert_regains_on_the_20th_wait(&mut pair, 1);
    let mut replay = Pair::new().world;
    for &action in pair.world.command_log() {
        assert_eq!(replay.submit(action), Ok(()), "{action:?}");
    }
    assert_eq!(replay.perceived_changes(), pair.world.perceived_changes());
    assert_eq!(replay, pair.world);

    // A creature healed by its own choices, drawn from the seed.
    let seed = creature_seed();
    let (mut world, _, _) = creature_world(seed);
    assert_eq!(world.submit(Action::Attack(Direction::East)), Ok(()));
    for _ in 0..2 {
        assert_eq!(world.submit(Action::Move(Direction::South)), Ok(()));
    }
    for _ in 0..MOST_TURNS / 10 {
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
    let (mut replay, _, _) = creature_world(seed);
    for &action in world.command_log() {
        assert_eq!(replay.submit(action), Ok(()), "{action:?}");
    }
    assert_eq!(replay.perceived_changes(), world.perceived_changes());
    assert_eq!(replay, world);
}
