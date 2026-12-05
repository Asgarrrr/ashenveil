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
use ash_sim::body::PartState;
use ash_sim::body::plan::{BodyPlan, Part};
use ash_sim::combat::Condition;
use ash_sim::controller::Controller;
use ash_sim::perception::{
    ChangeKind, Disposition, Outcome, PerceivedChange, PerceivedHealth, Turn,
};
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

#[path = "draw/location.rs"]
mod location;
#[path = "draw/seed.rs"]
mod seed;
#[path = "draw/strike.rs"]
mod strike;

use location::lands_on;
use seed::seed_where;
use strike::strikes;

/// Where the second character stands, east of the start tile.
const EAST_OF_START: TilePosition = TilePosition { x: 2, y: 1, z: 0 };

/// B13, B37: the hits on one torso that kill a biped.
const HITS: u64 = 3;

/// B6: the maximum of points of the torso of a biped, which every strike of
/// a `Pair` lands on.
const TORSO: u32 = 8;

/// H2, B38: the waiting that gives a character one point, four waits of 50
/// at speed 1 (R6, C34).
const CHARACTER_HEALING: u64 = 200;

/// A world of two characters at speed 1: the first on the start tile, the
/// second east of it. A wait costs 50, a move and an attack 100 (R6, A5).
struct Pair {
    world: World,
    first: EntityId,
    second: EntityId,
}

impl Pair {
    /// The pair on the first seed whose first three strikes of the second
    /// hit the torso of the first (A6, B25). B13, B37: the torso of a biped
    /// holds 8 points, so the third of them kills it.
    fn new() -> Self {
        let second = Self::on(0).second;
        Self::on(seed_where(|seed| {
            (0..HITS).all(|index| {
                strikes(seed, second, index)
                    && lands_on(seed, second, index, BodyPlan::Biped) == Part::Torso
            })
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
        assert_eq!(torso_of(&self.world, self.first), (5, TORSO));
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

/// B33: the points of the torso of `character` and its maximum, as the
/// character alone perceives them (A9, R18).
fn torso_of(world: &World, character: EntityId) -> (u32, u32) {
    let snapshot = world.snapshot(character);
    let health = snapshot
        .entities
        .iter()
        .find(|perceived| perceived.entity == character)
        .map(|perceived| perceived.health);
    match health {
        Some(PerceivedHealth::Own(own)) => {
            let points = own.body.part(Part::Torso).expect("a biped has a torso");
            (points.current, points.max)
        }
        other => panic!("{character:?} perceives {other:?} of itself"),
    }
}

/// B34, B35: the condition `viewer` perceives of `entity`, another entity.
fn condition_of(world: &World, viewer: EntityId, entity: EntityId) -> Condition {
    let snapshot = world.snapshot(viewer);
    let health = snapshot
        .entities
        .iter()
        .find(|perceived| perceived.entity == entity)
        .map(|perceived| perceived.health);
    match health {
        Some(PerceivedHealth::Sensed(sensed)) => sensed.condition,
        other => panic!("{viewer:?} perceives {other:?} of {entity:?}"),
    }
}

/// The healing numbers of a turn: the healing time, the waiting time and
/// the time to a whole body (H7, H10, B41).
fn healing(turn: &Turn) -> (u64, u64, u64) {
    (
        turn.healing_time,
        turn.waiting_time,
        turn.time_to_a_whole_body,
    )
}

fn waited(time: Time, entity: EntityId) -> PerceivedChange {
    PerceivedChange {
        time,
        entity,
        kind: ChangeKind::Act(Outcome::Waited),
    }
}

/// B33: whether `change` carries the numbers of the body of `entity` at
/// `time`. No test builds them: the perception alone fills them, for the
/// character they belong to (R18), so a test reads the points beside the
/// list it expects.
fn is_the_numbers_of(change: PerceivedChange, time: Time, entity: EntityId) -> bool {
    (change.time, change.entity) == (time, entity) && matches!(change.kind, ChangeKind::Health(_))
}

/// Each wait of the first after the `done` waits since the hit: the wait
/// alone up to the 3rd, then the wait and the numbers of its body on the
/// 4th (H4, H6, B39). Of 200 time units of healing time, each wait gives 50
/// (H2, H3). The blood is at its maximum, so the point goes to the torso,
/// the only part that misses any (B39).
fn assert_regains_on_the_4th_wait(pair: &mut Pair, done: usize) {
    let first = pair.first;
    for wait in done + 1..4 {
        let (time, changes) = pair.play(Action::Wait, Action::Wait);
        assert_eq!(changes, [waited(time, first)], "wait {wait}");
        assert_eq!(torso_of(&pair.world, first), (5, TORSO), "wait {wait}");
    }
    let (time, changes) = pair.play(Action::Wait, Action::Wait);
    assert_eq!(changes.len(), 2, "{changes:?}");
    assert_eq!(changes[0], waited(time, first));
    assert!(is_the_numbers_of(changes[1], time, first), "{changes:?}");
    assert_eq!(torso_of(&pair.world, first), (6, TORSO));
}

#[test]
fn a_struck_character_regains_one_point_on_its_4th_wait() {
    let mut pair = Pair::new();
    let (first, second) = (pair.first, pair.second);
    // The first waits with a whole body, then the second strikes it.
    pair.play(Action::Wait, Action::Wait);
    let (time, changes) = pair.strike_then_wait();
    assert_eq!(
        (time, changes),
        (Time::new(50), vec![waited(Time::new(50), first)])
    );

    assert_regains_on_the_4th_wait(&mut pair, 1);

    // The 4th wait after the hit is at 50 + 3 * 50: the numbers of the body
    // follow it, at its time. The first perceives them last.
    let at = Time::new(200);
    let own: Vec<_> = pair.world.perceived_changes_of(first).collect();
    assert_eq!(own[own.len() - 2], waited(at, first));
    assert!(
        is_the_numbers_of(own[own.len() - 1], at, first),
        "{:?}",
        own.last()
    );
    // R18, B34: the second perceives the waits of the first and no number.
    // 6 of 8 is as unhurt as 5 of 8 and the body is still short of a point,
    // so neither the state of the part nor the condition changes (B9, B35).
    let seen: Vec<_> = pair.world.perceived_changes_of(second).collect();
    assert_eq!(seen.last(), Some(&waited(at, first)));
    let health: Vec<_> = seen
        .iter()
        .filter(|change| {
            matches!(
                change.kind,
                ChangeKind::Health(_) | ChangeKind::PartState { .. } | ChangeKind::Condition(_)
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
    // The 1st wait after the hit is done: 2 more make 3. B41: the body
    // misses the 3 points of its torso, each 200 of waiting away.
    for _ in 0..2 {
        pair.play(Action::Wait, Action::Wait);
    }
    assert_eq!(
        healing(&pair.turn_of_first()),
        (CHARACTER_HEALING, 150, 450)
    );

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
    assert_eq!(torso_of(&pair.world, first), (5, TORSO));
    assert_eq!(
        healing(&pair.turn_of_first()),
        (CHARACTER_HEALING, 150, 450)
    );

    // H4: the next wait brings the waiting time to 200.
    let (time, changes) = pair.play(Action::Wait, Action::Wait);
    assert_eq!(changes.len(), 2, "{changes:?}");
    assert_eq!(changes[0], waited(time, first));
    assert!(is_the_numbers_of(changes[1], time, first), "{changes:?}");
    assert_eq!(healing(&pair.turn_of_first()), (CHARACTER_HEALING, 0, 400));
}

#[test]
fn waiting_with_a_whole_body_adds_no_waiting_time() {
    let mut pair = Pair::new();
    // H5, B40: five waits with a whole body, each a wait and nothing more.
    for wait in 0..5 {
        assert_eq!(
            healing(&pair.turn_of_first()),
            (CHARACTER_HEALING, 0, 0),
            "wait {wait}"
        );
        let (time, changes) = pair.play(Action::Wait, Action::Wait);
        assert_eq!(changes, [waited(time, pair.first)], "wait {wait}");
    }
    let (time, changes) = pair.strike_then_wait();
    assert_eq!(changes, [waited(time, pair.first)]);

    // The wait after the hit is the 1st to count.
    assert_eq!(healing(&pair.turn_of_first()), (CHARACTER_HEALING, 50, 550));
    for wait in 2..4 {
        let (time, changes) = pair.play(Action::Wait, Action::Wait);
        assert_eq!(changes, [waited(time, pair.first)], "wait {wait}");
    }
    let (time, changes) = pair.play(Action::Wait, Action::Wait);
    assert_eq!(changes.len(), 2, "{changes:?}");
    assert_eq!(changes[0], waited(time, pair.first));
    assert!(
        is_the_numbers_of(changes[1], time, pair.first),
        "{changes:?}"
    );
}

#[test]
fn a_hit_between_waits_keeps_the_waiting_time() {
    let mut pair = Pair::new();
    let first = pair.first;
    pair.play(Action::Wait, Action::Wait);
    pair.strike_then_wait();
    for _ in 2..=3 {
        pair.play(Action::Wait, Action::Wait);
    }

    // H4: the 2nd hit, after 3 waits, leaves their 150 time units. B9, B41:
    // the torso holds 2 of 8, so the part turns hurt and the body misses 6
    // points.
    assert_eq!(pair.world.awaited(), pair.second);
    assert_eq!(pair.world.submit(Action::Attack(Direction::West)), Ok(()));
    assert_eq!(torso_of(&pair.world, first), (2, TORSO));
    assert_eq!(
        healing(&pair.turn_of_first()),
        (CHARACTER_HEALING, 150, 1_050)
    );

    // So the point comes on the 4th wait counted from the 1st. B9: 3 of 8
    // is as hurt as 2 of 8, so no state of a part changes with it.
    let (time, changes) = pair.play(Action::Wait, Action::Wait);
    assert_eq!(changes.len(), 2, "{changes:?}");
    assert_eq!(changes[0], waited(time, first));
    assert!(is_the_numbers_of(changes[1], time, first), "{changes:?}");
    assert_eq!(torso_of(&pair.world, first), (3, TORSO));
}

#[test]
fn a_stranger_arrives_with_the_healing_numbers_of_a_new_character() {
    let mut pair = Pair::new();
    pair.play(Action::Wait, Action::Wait);
    // The three hits of the seed empty the torso of the first and kill it
    // (A6, A8, B13, B37).
    for _ in 0..HITS {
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

    // H2, D6, B38: a character's healing time, no waiting time yet and a
    // whole body.
    let turn = pair.world.turn(stranger).expect("its turn");
    assert_eq!(healing(&turn), (CHARACTER_HEALING, 0, 0));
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

/// B38, H3: the waits of a creature at speed 2 that bring back the 3 points
/// a hit took from its torso. Its healing time is 20 and a wait costs it 25,
/// so each of the first waits gives one point and keeps the remainder.
const CREATURE_WAITS: usize = 3;

/// The first seed whose first strike of the character hits the torso of the
/// creature (A6, B25), and whose run keeps the character alive up to the
/// last wait of the creature, now hostile (A13).
fn creature_seed() -> u64 {
    let (_, character, creature) = creature_world(0);
    seed_where(|seed| {
        if !strikes(seed, character, 0)
            || lands_on(seed, character, 0, BodyPlan::Quadruped) != Part::Torso
        {
            return false;
        }
        let (mut world, ..) = creature_world(seed);
        strike_and_step_away(&mut world, creature, CREATURE_WAITS);
        world.is_embodied(character)
    })
}

#[test]
fn a_wounded_creature_becomes_whole_again_on_its_3rd_wait() {
    let (mut world, character, creature) = creature_world(creature_seed());

    // The character hits the creature once, then steps away.
    assert_eq!(world.submit(Action::Attack(Direction::East)), Ok(()));
    let condition = |time, condition| PerceivedChange {
        time,
        entity: creature,
        kind: ChangeKind::Condition(condition),
    };
    // B9, B36: the torso of a quadruped holds 6 points, so the hit leaves it
    // hurt, and that state comes before the condition.
    assert_eq!(
        world.perceived_changes()[..4],
        [
            PerceivedChange {
                time: Time::ZERO,
                entity: character,
                kind: ChangeKind::Act(Outcome::Hit {
                    target: creature,
                    part: Part::Torso
                }),
            },
            PerceivedChange {
                time: Time::ZERO,
                entity: creature,
                kind: ChangeKind::PartState {
                    part: Part::Torso,
                    state: PartState::Hurt,
                },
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

    // H4, H11, B38: the 3 points the hit took from the torso, at 20 time
    // units of healing time each, come back over 3 waits of 25: each of the
    // first two gives one point and keeps the remainder, and the third
    // brings the body to whole. The character waits until then.
    let mut turns = 0;
    while waits_of(creature, world.perceived_changes()).len() < CREATURE_WAITS {
        assert!(
            turns < MOST_TURNS,
            "no {CREATURE_WAITS} waits in {MOST_TURNS} turns"
        );
        turns += 1;
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
    let last = waits_of(creature, world.perceived_changes())[CREATURE_WAITS - 1];

    // A10, H6, B35: the character perceives the creature wounded at the hit,
    // then unhurt right after its last wait, and in no condition between.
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
            condition(last.time, Condition::Unhurt),
        ]
    );
    let at = perceived
        .iter()
        .position(|change| *change == last)
        .expect("the character perceives the last wait");
    // B9: the torso turned unhurt at the first point, 4 of 6, so nothing but
    // the condition follows the last wait.
    assert_eq!(perceived[at + 1], condition(last.time, Condition::Unhurt));
    assert_eq!(condition_of(&world, character, creature), Condition::Unhurt);
}

#[test]
fn the_run_replays_identically() {
    // Two characters, struck, healed across a move.
    let mut pair = Pair::new();
    pair.play(Action::Wait, Action::Wait);
    pair.strike_then_wait();
    pair.play(Action::Wait, Action::Move(Direction::South));
    assert_regains_on_the_4th_wait(&mut pair, 1);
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
