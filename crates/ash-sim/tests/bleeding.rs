//! Acceptance of spec 0008, slice S3: the blood falls (B11, B18, B20 to
//! B23, B33, B34, B36, D5, D9).
//!
//! The old room of the fixed map, with x to the east and y to the south;
//! the first character of every world starts at (1, 1). The doors at (8, 4)
//! and (4, 5) lead to the rest of the 30 by 20 map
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
//!
//! Every entity that is not striking bumps into the entity west of it
//! instead of waiting: a wait adds up healing time and gives a point back,
//! which the blood takes first (H4, B39), and these runs need the blood to
//! fall alone. A bump adds no waiting time and moves nothing (R13, A2).

use ash_core::entity::{EntityId, Speed};
use ash_core::tile::{Direction, TilePosition};
use ash_core::time::Time;
use ash_sim::action::Action;
use ash_sim::body::plan::{BodyPlan, Part};
use ash_sim::combat::Condition;
use ash_sim::controller::Controller;
use ash_sim::perception::{ChangeKind, Outcome, OwnHealth, PerceivedHealth};
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

#[path = "perception/change.rs"]
mod change;
#[path = "draw/location.rs"]
mod location;
#[path = "perception/perceived.rs"]
mod perceived;
#[path = "perception/perceived_by.rs"]
mod perceived_by;
#[path = "draw/seed.rs"]
mod seed;
#[path = "draw/strike.rs"]
mod strike;
#[path = "world/tile.rs"]
mod tile;

use location::lands_on;
use perceived::perceived;
use perceived_by::perceived_by;
use seed::seed_where;
use strike::strikes;
use tile::at;

/// The tile every world of this target starts its first character on.
const START: TilePosition = TilePosition { x: 1, y: 1, z: 0 };

/// The tile east of the start tile, where the target of every duel stands.
const TARGET_TILE: TilePosition = TilePosition { x: 2, y: 1, z: 0 };

/// R6: the speed of an attacker that strikes ten times faster than its
/// target moves, so several wounds open before the first blood point leaves.
const STRIKER_SPEED: u64 = 10;

/// Turns after which a run that has not reached its time fails.
const MOST_TURNS: usize = 20_000;

/// Two entities side by side, both under a player's controller so that
/// neither acts on its own: the attacker on the start tile of every world,
/// and a target of `species` east of it. The test drives every turn.
fn duel(
    seed: u64,
    attacker_speed: u64,
    species: Species,
    target_speed: u64,
) -> (World, EntityId, EntityId) {
    let mut setup = Setup::new(seed, Speed::new(attacker_speed));
    let attacker = setup.awaited();
    let target = setup.create_entity(
        species.parameters().with_speed(Speed::new(target_speed)),
        TARGET_TILE,
        Controller::Player,
    );
    (setup.start(), attacker, target)
}

/// The attacker of every duel. Ids do not depend on the seed, so a predicate
/// on the draws of the attacker reads it before its world exists.
fn attacker_of_a_duel() -> EntityId {
    let (_, attacker, _) = duel(0, 1, Species::Character, 1);
    attacker
}

/// What `entity` does while a run advances: an entity with the start tile or
/// a wall west of it waits, every other entity bumps into the entity west of
/// it. Only an unhurt entity ever waits here, and a whole body adds up no
/// waiting time (H5, B40).
fn idle(world: &World, entity: EntityId) -> Action {
    if world.position(entity).x > START.x {
        Action::Move(Direction::West)
    } else {
        Action::Wait
    }
}

/// `striker` attacks toward `direction` at its next turn, every other entity
/// idling until then. The time of the blow.
#[track_caller]
fn strike_as(world: &mut World, striker: EntityId, direction: Direction, seed: u64) -> Time {
    for _ in 0..MOST_TURNS {
        let awaited = world.awaited();
        if awaited == striker {
            let time = world.clock();
            assert_eq!(
                world.submit(Action::Attack(direction)),
                Ok(()),
                "seed {seed}"
            );
            return time;
        }
        let action = idle(world, awaited);
        assert_eq!(world.submit(action), Ok(()), "seed {seed}: {action:?}");
    }
    panic!("seed {seed}: {MOST_TURNS} turns bring no turn of {striker:?}")
}

/// Every entity idles until the clock reaches `until`.
#[track_caller]
fn idle_until(world: &mut World, until: u64, seed: u64) {
    for _ in 0..MOST_TURNS {
        if world.clock().units() >= until {
            return;
        }
        let awaited = world.awaited();
        let action = idle(world, awaited);
        assert_eq!(world.submit(action), Ok(()), "seed {seed}: {action:?}");
    }
    panic!(
        "seed {seed}: {MOST_TURNS} turns leave the clock at {:?}, short of {until}",
        world.clock()
    );
}

/// B33: the numbers of the body of `entity`, which only its own controller
/// receives (R18). Test evidence, as the offers of a creature are.
fn own(world: &World, entity: EntityId) -> OwnHealth {
    match perceived(world, entity, entity).health {
        PerceivedHealth::Own(own) => own,
        PerceivedHealth::Sensed(_) => panic!("{entity:?} reads no numbers of its own"),
    }
}

/// B20, B33: the bleeding of `entity` per 100 time units, and the blood its
/// wounds will still drain.
fn drain_of(world: &World, entity: EntityId) -> (u64, u32) {
    let own = own(world, entity);
    (own.drain.bleeding().per_hundred(), own.drain.still())
}

/// B33: the numbers `entity` perceived of its own body, in order: the time,
/// its blood, its bleeding per 100 time units and the blood its wounds will
/// still drain.
fn numbers_of(world: &World, entity: EntityId) -> Vec<(u64, u32, u64, u32)> {
    perceived_by(world, entity)
        .into_iter()
        .filter_map(|change| match change.kind {
            ChangeKind::Health(own) if change.entity == entity => Some((
                change.time.units(),
                own.blood.current,
                own.drain.bleeding().per_hundred(),
                own.drain.still(),
            )),
            _ => None,
        })
        .collect()
}

/// B34: what `viewer` perceived of the body of `entity`, in order: the time
/// and the sign. A number of it stays in the list, so a test that expects
/// none asserts R18 instead of defining it away.
fn signs_of(world: &World, viewer: EntityId, entity: EntityId) -> Vec<(u64, ChangeKind)> {
    perceived_by(world, viewer)
        .into_iter()
        .filter(|change| {
            change.entity == entity
                && matches!(
                    change.kind,
                    ChangeKind::Condition(_)
                        | ChangeKind::PartState { .. }
                        | ChangeKind::Bleeds(_)
                        | ChangeKind::Health(_)
                )
        })
        .map(|change| (change.time.units(), change.kind))
        .collect()
}

/// B34, B35: the condition `viewer` perceived of `entity`, in order, each
/// with its time.
fn conditions_of(world: &World, viewer: EntityId, entity: EntityId) -> Vec<(u64, Condition)> {
    signs_of(world, viewer, entity)
        .into_iter()
        .filter_map(|(time, kind)| match kind {
            ChangeKind::Condition(condition) => Some((time, condition)),
            _ => None,
        })
        .collect()
}

/// The time of the death of `entity`, which every character perceives (D1).
fn died_at(world: &World, viewer: EntityId, entity: EntityId) -> Option<u64> {
    perceived_by(world, viewer).into_iter().find_map(|change| {
        (change.entity == entity && change.kind == ChangeKind::Death).then(|| change.time.units())
    })
}

/// The time of each act of `entity` that `viewer` perceived (A11).
fn act_times(world: &World, viewer: EntityId, entity: EntityId) -> Vec<u64> {
    perceived_by(world, viewer)
        .into_iter()
        .filter(|change| change.entity == entity && matches!(change.kind, ChangeKind::Act(_)))
        .map(|change| change.time.units())
        .collect()
}

/// B20, B21: one wound drains 1 blood per 100 time units, so a point leaves
/// at 100, at 200 and at 300, where the wound also stops. B23: the stop
/// comes before the loss of that time, so the numbers of 300 show no
/// bleeding left. B33: the character perceives each point it loses.
#[test]
fn one_wound_drains_three_blood() {
    let striker = attacker_of_a_duel();
    let seed = seed_where(|seed| {
        strikes(seed, striker, 0) && lands_on(seed, striker, 0, BodyPlan::Biped) == Part::Torso
    });
    let (mut world, attacker, target) = duel(seed, STRIKER_SPEED, Species::Character, 1);

    assert_eq!(
        strike_as(&mut world, attacker, Direction::East, seed),
        Time::ZERO
    );
    idle_until(&mut world, 400, seed);

    // B6, B9, B18: the torso of a biped holds 8 points, so one hit leaves it
    // at 5 of 8, which is unhurt: retain is whole and the bleeding is 1.
    // B33: the wound will still drain 3 blood at the hit, 2 after the first
    // point and 1 after the second.
    assert_eq!(
        numbers_of(&world, target),
        [
            (0, 20, 1, 3),
            (100, 19, 1, 2),
            (200, 18, 1, 1),
            (300, 17, 0, 0),
        ]
    );
    // B20: the blood holds once the wound has stopped.
    assert_eq!(own(&world, target).blood.current, 17);
    assert_eq!(drain_of(&world, target), (0, 0));

    // B34, B36: the other character perceives that the body bleeds, its new
    // condition, then that it stops. Never a number (R18).
    assert_eq!(
        signs_of(&world, attacker, target),
        [
            (0, ChangeKind::Bleeds(true)),
            (0, ChangeKind::Condition(Condition::Wounded)),
            (300, ChangeKind::Bleeds(false)),
        ]
    );
}

/// B18, B20: the torso carries retain, so a hurt torso doubles the bleeding:
/// the single wound of a quadruped hit there drains 6 blood, one point every
/// 50 time units.
#[test]
fn a_hurt_torso_doubles_the_bleeding() {
    let striker = attacker_of_a_duel();
    let seed = seed_where(|seed| {
        strikes(seed, striker, 0) && lands_on(seed, striker, 0, BodyPlan::Quadruped) == Part::Torso
    });
    let (mut world, attacker, target) = duel(seed, STRIKER_SPEED, Species::NeutralCreature, 1);

    assert_eq!(
        strike_as(&mut world, attacker, Direction::East, seed),
        Time::ZERO
    );
    // B6, B9: the torso of a quadruped holds 6 points, so one hit leaves it
    // at 3 of 6, which is hurt.
    assert_eq!(drain_of(&world, target), (2, 6));
    let mut fell = Vec::new();
    let mut blood = own(&world, target).blood.current;
    for _ in 0..MOST_TURNS {
        if world.clock().units() >= 400 {
            break;
        }
        let awaited = world.awaited();
        let action = idle(&world, awaited);
        assert_eq!(world.submit(action), Ok(()), "seed {seed}: {action:?}");
        let now = own(&world, target).blood.current;
        if now != blood {
            // B23: the event of a body comes before the turns of its time,
            // and the attacker holds a turn at every multiple of 5, so the
            // clock names the exact time the blood fell.
            fell.push((world.clock().units(), now));
            blood = now;
        }
    }

    // B19, B20: a creature holds 16 blood, and its wound drains 6 of them.
    assert_eq!(
        fell,
        [
            (50, 15),
            (100, 14),
            (150, 13),
            (200, 12),
            (250, 11),
            (300, 10),
        ]
    );
    assert_eq!(drain_of(&world, target), (0, 0));
}

/// B18, B20: the bleeding counts one blood per 100 time units for each wound
/// that bleeds, divided by the value of retain: 3 for three wounds, 6 while
/// the torso is hurt.
#[test]
fn the_bleeding_counts_each_wound_at_the_value_of_retain() {
    let striker = attacker_of_a_duel();
    // B6, B9: two hits leave the torso of a biped at 2 of 8, which is hurt;
    // a hit anywhere else leaves it whole, so the first run keeps the torso
    // out of its locations and the second opens with two hits on it.
    let whole = seed_where(|seed| {
        (0..3).all(|hit| {
            strikes(seed, striker, hit)
                && lands_on(seed, striker, hit, BodyPlan::Biped) != Part::Torso
        })
    });
    let hurt = seed_where(|seed| {
        (0..3).all(|hit| strikes(seed, striker, hit))
            && (0..2).all(|hit| lands_on(seed, striker, hit, BodyPlan::Biped) == Part::Torso)
    });

    for (seed, bleeding) in [(whole, 3), (hurt, 6)] {
        let (mut world, attacker, target) = duel(seed, STRIKER_SPEED, Species::Character, 1);
        for _ in 0..3 {
            strike_as(&mut world, attacker, Direction::East, seed);
        }

        // The three blows land at 0, at 10 and at 20, so the three wounds
        // all still bleed: the first stops at 300. One run counts three
        // wounds at a whole retain, the other the same three at a half.
        assert_eq!(drain_of(&world, target).0, bleeding, "seed {seed}");
    }
}

/// B21: the loss is the bleeding times the time elapsed, so the blood falls
/// at the same times whatever the step size. Only the target's speed
/// changes: the blows stay at the times of the attacker's turns.
#[test]
fn the_blood_falls_at_the_same_times_at_any_step_size() {
    let striker = attacker_of_a_duel();
    let seed = seed_where(|seed| {
        (0..2).all(|hit| {
            strikes(seed, striker, hit)
                && lands_on(seed, striker, hit, BodyPlan::Biped) != Part::Torso
        })
    });
    // The attacker strikes at 1 attack per 100 time units, so its second
    // blow lands at 100, right after the point the first wound drained.
    let fall = |target_speed| {
        let (mut world, attacker, target) = duel(seed, 1, Species::Character, target_speed);
        for _ in 0..2 {
            strike_as(&mut world, attacker, Direction::East, seed);
        }
        idle_until(&mut world, 500, seed);
        numbers_of(&world, target)
            .into_iter()
            .map(|(time, blood, _, _)| (time, blood))
            .collect::<Vec<_>>()
    };

    // B20, B21: one wound until 100, two from 100 to 300, where the first
    // stops, then one until 400.
    assert_eq!(
        fall(1),
        [
            (0, 20),
            (100, 19),
            (100, 19),
            (150, 18),
            (200, 17),
            (250, 16),
            (300, 15),
            (400, 14),
        ]
    );
    assert_eq!(fall(5), fall(1));
}

/// The seed and the hits of a creature that bleeds to death: its torso hurt
/// by the first blow and two more wounds, so it bleeds 6 per 100 time units
/// with 16 blood to lose.
fn bleeds_to_death() -> u64 {
    let striker = attacker_of_a_duel();
    // B13: the head and the torso carry live, so the two blows after the
    // torso must land elsewhere, or the creature would die of a carrier.
    let elsewhere = |seed, hit| {
        !matches!(
            lands_on(seed, striker, hit, BodyPlan::Quadruped),
            Part::Torso | Part::Head
        )
    };
    seed_where(|seed| {
        (0..3).all(|hit| strikes(seed, striker, hit))
            && lands_on(seed, striker, 0, BodyPlan::Quadruped) == Part::Torso
            && (1..3).all(|hit| elsewhere(seed, hit))
    })
}

/// B22, B23: an entity dies at the exact time its blood reaches zero,
/// whatever its speed, at a time no turn of it holds.
#[test]
fn a_creature_dies_between_two_turns_when_its_blood_runs_out() {
    let seed = bleeds_to_death();
    let (mut world, attacker, target) = duel(seed, STRIKER_SPEED, Species::NeutralCreature, 1);
    for _ in 0..3 {
        strike_as(&mut world, attacker, Direction::East, seed);
    }

    idle_until(&mut world, 400, seed);

    // The blows land at 0, 10 and 20, so the bleeding is 2, then 4, then 6
    // per 100 time units: the 16th blood point leaves at 277.
    assert_eq!(died_at(&world, attacker, target), Some(277), "seed {seed}");
    assert!(!world.is_embodied(target), "seed {seed}");
    // The target bumps every 100 time units, so no turn of it holds 277.
    let acts = act_times(&world, attacker, target);
    assert!(acts.contains(&200), "seed {seed}: {acts:?}");
    assert!(
        !acts.iter().any(|&time| time >= 277),
        "seed {seed}: {acts:?}"
    );
}

/// B22, B23: an entity that dies of its blood at the time of its own turn
/// takes no turn. At speed 100 a bump costs 1 time unit, so a turn of the
/// target falls due at every time, the time of its death among them.
#[test]
fn an_entity_that_dies_of_its_blood_takes_no_turn() {
    let seed = bleeds_to_death();
    let (mut world, attacker, target) = duel(seed, STRIKER_SPEED, Species::NeutralCreature, 100);
    for _ in 0..3 {
        strike_as(&mut world, attacker, Direction::East, seed);
    }

    idle_until(&mut world, 400, seed);

    assert_eq!(died_at(&world, attacker, target), Some(277), "seed {seed}");
    let acts = act_times(&world, attacker, target);
    // It acted at every time unit up to the one before its death, and never
    // at the time of its death.
    assert!(acts.contains(&276), "seed {seed}: {acts:?}");
    assert!(!acts.contains(&277), "seed {seed}: {acts:?}");
}

/// Four entities side by side on row 1, each attacker west of the target it
/// strikes. The two attackers, and the two targets in creation order.
fn two_duels(seed: u64) -> (World, [EntityId; 2], [EntityId; 2]) {
    let mut setup = Setup::new(seed, Speed::new(1));
    let character = || Species::Character.parameters();
    // From the start tile east: the attacker created first, the target
    // created last, the attacker created second, the target created first.
    let first_attacker = setup.awaited();
    let second_attacker = setup.create_entity(character(), at(3, 1), Controller::Player);
    let first_target = setup.create_entity(character(), at(4, 1), Controller::Player);
    let second_target = setup.create_entity(character(), at(2, 1), Controller::Player);
    (
        setup.start(),
        [first_attacker, second_attacker],
        [first_target, second_target],
    )
}

/// B23, reading 8: two bodies whose events fall at one time run in the
/// creation order of their entities, whatever order their entries were
/// scheduled in. Both attackers strike at time zero, the one created first
/// at the target created last, so the entry of that target comes first.
#[test]
fn two_bodies_of_one_time_run_in_the_creation_order_of_their_entities() {
    let (_, attackers, _) = two_duels(0);
    let seed = seed_where(|seed| {
        attackers.iter().all(|&attacker| {
            // B18: a hit anywhere but the torso leaves retain whole, so both
            // bodies bleed 1 per 100 time units.
            strikes(seed, attacker, 0)
                && lands_on(seed, attacker, 0, BodyPlan::Biped) != Part::Torso
        })
    });
    let (mut world, attackers, targets) = two_duels(seed);

    // Each attacker strikes the target east of it, both at time zero, the
    // attacker created second after the other.
    for attacker in attackers {
        assert_eq!(
            strike_as(&mut world, attacker, Direction::East, seed),
            Time::ZERO,
            "{attacker:?}"
        );
    }
    idle_until(&mut world, 150, seed);

    // B23: the body of the target created first runs first at 100, though
    // the body of the other was wounded first and scheduled first. This is
    // the case a FIFO insertion would get backwards.
    let at_a_hundred: Vec<EntityId> = world
        .perceived_changes()
        .iter()
        .filter(|change| {
            change.time == Time::new(100) && matches!(change.kind, ChangeKind::Health(_))
        })
        .map(|change| change.entity)
        .collect();
    assert_eq!(at_a_hundred, targets, "seed {seed}");
}

/// The seed of a character that bleeds out at the exact time its first wound
/// stops: four blows at 0, 40, 60 and 80, the first two on its torso. The
/// bleeding is then 1 per 100 time units until 40, 4 until 60, 6 until 80
/// and 8 after, which drains its 20 blood at 300, where the first wound also
/// stops.
fn bleeds_out_at_a_stop() -> u64 {
    let striker = attacker_of_a_duel();
    // B13: the last two blows must spare the head, the other carrier of
    // live, or the character would die of a carrier.
    let elsewhere = |seed, hit| {
        !matches!(
            lands_on(seed, striker, hit, BodyPlan::Biped),
            Part::Torso | Part::Head
        )
    };
    seed_where(|seed| {
        // The attacker strikes every 20 time units: its second attack must
        // miss, so its blows land at 0, 40, 60 and 80.
        [0, 2, 3, 4]
            .iter()
            .all(|&attack| strikes(seed, striker, attack))
            && !strikes(seed, striker, 1)
            && (0..2).all(|hit| lands_on(seed, striker, hit, BodyPlan::Biped) == Part::Torso)
            && (2..4).all(|hit| elsewhere(seed, hit))
    })
}

/// B22, B23, B36, D5, D9: a character that dies by blood perceives its last
/// blood point, then its own death, and nothing after. At that one time its
/// wound stops, its blood falls and it dies, in that order: the numbers of
/// its last change show the bleeding the stop left.
#[test]
fn a_character_that_dies_by_blood_perceives_its_last_point_then_its_death() {
    let seed = bleeds_out_at_a_stop();
    let (mut world, attacker, target) = duel(seed, 5, Species::Character, 1);
    for _ in 0..5 {
        strike_as(&mut world, attacker, Direction::East, seed);
    }

    idle_until(&mut world, 300, seed);

    // B23: the wound opened at 0 stops at 300, before the loss of that time,
    // so the numbers show the three wounds left bleeding 6 per 100 time
    // units, and the 3 blood they would still drain.
    let numbers = numbers_of(&world, target);
    assert_eq!(numbers.last(), Some(&(300, 0, 6, 3)), "seed {seed}");
    // B21: the blood fell one point at a time, never rose.
    let blood: Vec<u32> = numbers.iter().map(|&(_, blood, _, _)| blood).collect();
    assert!(
        blood.windows(2).all(|pair| pair[1] <= pair[0]),
        "seed {seed}: {blood:?}"
    );
    assert_eq!(blood.last(), Some(&0), "seed {seed}");

    // B34, B35: the other character perceives the rows the falling blood
    // reaches, in their order. Of 20 blood, badly wounded reads below 10 and
    // dying below 5. The bleeding of `bleeds_out_at_a_stop` brings the blood
    // to 9 at 188 and to 4 at 250, and the last blow landed at 80: both rows
    // come from an event of the body, each stamped with the time of its
    // event, not of a turn (B23).
    assert_eq!(
        conditions_of(&world, attacker, target),
        [
            (0, Condition::Wounded),
            (188, Condition::BadlyWounded),
            (250, Condition::Dying),
        ],
        "seed {seed}"
    );

    // D5, B36: the death is the last change the dying character perceives.
    let perceived = perceived_by(&world, target);
    let last = perceived.last().copied().expect("a change");
    assert_eq!(
        (last.time, last.entity, last.kind),
        (Time::new(300), target, ChangeKind::Death),
        "seed {seed}"
    );
    assert_eq!(
        change::change(
            300,
            target,
            ChangeKind::Health(own_at_death(&perceived, target))
        ),
        perceived[perceived.len().checked_sub(2).expect("two changes")],
        "seed {seed}"
    );

    // D9: the arrival of its stranger reads the time of the death, not the
    // due time of the entry that followed: 10 000 time units of ellipsis.
    idle_until(&mut world, 10_300, seed);
    let arrival = perceived_by(&world, attacker)
        .into_iter()
        .find(|change| matches!(change.kind, ChangeKind::Arrival(_)))
        .expect("the stranger arrives");
    assert_eq!(arrival.time, Time::new(10_300), "seed {seed}");
}

/// The numbers the last change of `perceived` before the death shows, for the
/// assertion that the death follows them.
fn own_at_death(perceived: &[ash_sim::perception::PerceivedChange], entity: EntityId) -> OwnHealth {
    perceived
        .iter()
        .rev()
        .find_map(|change| match change.kind {
            ChangeKind::Health(own) if change.entity == entity => Some(own),
            _ => None,
        })
        .expect("the numbers of its last blood point")
}

/// Turns of a duel after which a fight that has not ended fails.
const DUEL_TURNS: usize = 2_000;

/// A character and a neutral creature side by side, the creature acting on
/// its own: the duel of the design's own simulation. The character strikes
/// while the creature lives and stands beside it, then waits.
fn fight(seed: u64) -> (World, EntityId, EntityId) {
    let mut setup = Setup::new(seed, Speed::new(1));
    let character = setup.awaited();
    let creature = setup.create_entity(
        Species::NeutralCreature.parameters(),
        TARGET_TILE,
        Controller::Simulation,
    );
    (setup.start(), character, creature)
}

/// The duel of `fight` played out: the character strikes while the creature
/// stands beside it, and waits otherwise (H8). Only the character awaits a
/// controller, so every turn here is its own. Stops when the character dies,
/// or when it has outlived the creature and no wound of it bleeds any more.
#[track_caller]
fn fought(world: &mut World, character: EntityId, creature: EntityId, seed: u64) {
    for _ in 0..DUEL_TURNS {
        if !world.is_embodied(character) {
            return;
        }
        let beside = world.is_embodied(creature) && world.position(creature) == TARGET_TILE;
        if !world.is_embodied(creature) && drain_of(world, character).0 == 0 {
            return;
        }
        let action = if beside {
            Action::Attack(Direction::East)
        } else {
            Action::Wait
        };
        assert_eq!(world.submit(action), Ok(()), "seed {seed}: {action:?}");
    }
    panic!("seed {seed}: {DUEL_TURNS} turns end no duel");
}

/// B5, B10, B20: repeated plain attacks kill a quadruped that only waits,
/// through its blood when no carrier of live runs out first. The target
/// asserts the death, not its cause.
#[test]
fn a_waiting_quadruped_dies_under_repeated_plain_attacks() {
    let (mut world, attacker, target) = duel(0, 1, Species::NeutralCreature, 1);

    for _ in 0..DUEL_TURNS {
        if !world.is_embodied(target) {
            break;
        }
        let action = if world.awaited() == attacker {
            Action::Attack(Direction::East)
        } else {
            Action::Wait
        };
        assert_eq!(world.submit(action), Ok(()), "{action:?}");
    }

    assert!(!world.is_embodied(target));
    assert!(died_at(&world, attacker, target).is_some());
}

/// B22, D1: a character wins a fight and bleeds out after it, with no entity
/// beside it. The design's simulation puts it at 7.5% of the duels against
/// the neutral creature, so a seed serves.
#[test]
fn a_character_wins_a_fight_and_bleeds_out_with_no_entity_adjacent() {
    let seed = seed_where(|seed| {
        let (mut world, character, creature) = fight(seed);
        fought(&mut world, character, creature, seed);
        !world.is_embodied(character) && !world.is_embodied(creature)
    });
    let (mut world, character, creature) = fight(seed);

    fought(&mut world, character, creature, seed);

    // The creature died first, so no entity stood beside the character at
    // its own death, and the last blow it took came before it.
    let died = died_at(&world, character, character).expect("the character dies");
    assert!(
        died_at(&world, character, creature).is_some_and(|creature| creature < died),
        "seed {seed}"
    );
    let struck_last = perceived_by(&world, character)
        .into_iter()
        .filter(|change| {
            matches!(
                change.kind,
                ChangeKind::Act(Outcome::Hit { target, .. }) if target == character
            )
        })
        .map(|change| change.time.units())
        .next_back();
    assert!(
        struck_last.is_some_and(|last| last < died),
        "seed {seed}: {struck_last:?} against {died}"
    );
    // B22: its blood ran out. A carrier of live out of use would leave its
    // last numbers with blood to spare.
    let last = own_at_death(&perceived_by(&world, character), character);
    assert_eq!(last.blood.current, 0, "seed {seed}");
}

/// The blood that falls replays from the seed and the command log alone
/// (ADR 0006).
#[test]
fn the_run_replays_identically() {
    let seed = bleeds_to_death();
    let (mut world, attacker, _) = duel(seed, STRIKER_SPEED, Species::NeutralCreature, 1);
    for _ in 0..3 {
        strike_as(&mut world, attacker, Direction::East, seed);
    }
    idle_until(&mut world, 400, seed);

    let (mut replay, _, _) = duel(seed, STRIKER_SPEED, Species::NeutralCreature, 1);
    for &action in world.command_log() {
        assert_eq!(replay.submit(action), Ok(()), "{action:?}");
    }

    assert_eq!(replay.perceived_changes(), world.perceived_changes());
    assert_eq!(replay, world);
}
