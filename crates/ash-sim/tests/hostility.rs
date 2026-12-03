//! Acceptance of spec 0002, slice S2: a move into a hostile creature is an
//! attack.
//!
//! The old room of the fixed map, with x to the east and y to the south;
//! the character starts at (1, 1). The doors at (8, 4) and (4, 5) lead to
//! the rest of the 30 by 20 map (`crates/ash-sim/tests/fixed_map.rs`):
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
use ash_core::time::{ActionCost, Time};
use ash_sim::action::{Action, Refused};
use ash_sim::controller::Controller;
use ash_sim::perception::{self, ChangeKind, Disposition, Outcome, PerceivedChange};
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

#[path = "draw/seed.rs"]
mod seed;

use seed::seed_where;

/// Any seed: the claims of the tests that use it hold on every seed.
const SEED: u64 = 32;

/// The speed of the character of `run`, whose moves cost 50: the 100 of R5
/// and A5, divided by this speed (R6). At speed 1, few seeds show a hit and
/// a miss: the hostile creature often kills the character first (A13).
const RUN_SPEED: u64 = 2;

/// Character turns after which a run that has not shown what it looks for
/// fails.
const RUN_TURNS: usize = 2_000;

fn at(x: u32, y: u32) -> TilePosition {
    TilePosition { x, y, z: 0 }
}

struct Cast {
    character: EntityId,
    hostile: EntityId,
    neutral: EntityId,
}

/// The character of speed `speed`, created first, then the being hostile
/// by nature and the neutral creature, with the parameters of their species
/// (C34), under the simulation (C1).
fn world_with_creatures(
    seed: u64,
    speed: Speed,
    hostile: TilePosition,
    neutral: TilePosition,
) -> (World, Cast) {
    let (setup, cast) = setup_with_creatures(seed, speed, hostile, neutral);
    (setup.start(), cast)
}

/// The setup of `world_with_creatures`, before its first turn.
fn setup_with_creatures(
    seed: u64,
    speed: Speed,
    hostile: TilePosition,
    neutral: TilePosition,
) -> (Setup, Cast) {
    let mut setup = Setup::new(seed, speed);
    let cast = Cast {
        character: setup.awaited(),
        hostile: setup.create_entity(
            Species::BeingHostileByNature.parameters(),
            hostile,
            Controller::Simulation,
        ),
        neutral: setup.create_entity(
            Species::NeutralCreature.parameters(),
            neutral,
            Controller::Simulation,
        ),
    };
    (setup, cast)
}

/// One act: when, who, and what it did.
type Act = (Time, EntityId, Outcome);

/// The act that perceived change `index` of `world` is.
fn act_at(world: &World, index: usize) -> Act {
    let change = world.perceived_changes()[index];
    match change.kind {
        ChangeKind::Act(outcome) => (change.time, change.entity, outcome),
        ChangeKind::Death
        | ChangeKind::Condition(_)
        | ChangeKind::Disposition { .. }
        | ChangeKind::Arrival(_)
        | ChangeKind::HitPoints { .. } => {
            panic!("change {index} is {change:?}")
        }
    }
}

/// What `entity` did, in order: the outcome of each of its acts.
fn outcomes_of(world: &World, entity: EntityId) -> Vec<Outcome> {
    world
        .perceived_changes()
        .iter()
        .filter(|change| change.entity == entity)
        .filter_map(|change| match change.kind {
            ChangeKind::Act(outcome) => Some(outcome),
            ChangeKind::Death
            | ChangeKind::Condition(_)
            | ChangeKind::Disposition { .. }
            | ChangeKind::Arrival(_)
            | ChangeKind::HitPoints { .. } => None,
        })
        .collect()
}

/// A11: an attack is perceived as a hit or a miss.
fn is_attack(outcome: Outcome) -> bool {
    matches!(outcome, Outcome::Hit(_) | Outcome::Missed(_))
}

/// A11: an attack on `target` is perceived as a hit or a miss of it.
fn is_attack_on(outcome: Outcome, target: EntityId) -> bool {
    outcome == Outcome::Hit(target) || outcome == Outcome::Missed(target)
}

/// What `creature` does on its first turn, which the roam draws: the
/// character waits, so the creature acts.
fn first_outcome_of(mut world: World, creature: EntityId) -> Outcome {
    world.submit(Action::Wait).expect("a wait is never refused");
    outcomes_of(&world, creature)[0]
}

/// Every awaited character waits until `creature` has acted once. In its
/// critical zone it then holds an intention toward its nearest character
/// (C25, C27): A1 reads that intention, as the disposition toward the
/// character (C5).
fn after_the_first_turn_of(world: &mut World, creature: EntityId) {
    for _ in 0..RUN_TURNS {
        if !outcomes_of(world, creature).is_empty() {
            return;
        }
        world.submit(Action::Wait).expect("a wait is never refused");
    }
    panic!("{creature:?} does not act within {RUN_TURNS} turns");
}

/// The disposition of `creature` that `viewer` perceives (A4).
fn disposition(world: &World, viewer: EntityId, creature: EntityId) -> Option<Disposition> {
    perception::snapshot(world, viewer)
        .entities
        .iter()
        .find(|perceived| perceived.entity == creature)
        .and_then(|perceived| perceived.disposition)
}

/// The cost the awaited character is offered `action` for (R9).
fn offered_cost(world: &World, action: Action) -> Option<ActionCost> {
    world
        .offers()
        .into_iter()
        .find(|offer| offer.action == action)
        .map(|offer| offer.cost)
}

/// Where the awaited character perceives `entity`; `None` once it died and
/// left the world (A8).
fn standing(world: &World, entity: EntityId) -> Option<TilePosition> {
    perception::snapshot(world, world.awaited())
        .entities
        .iter()
        .find(|perceived| perceived.entity == entity)
        .map(|perceived| perceived.position)
}

/// The direction of the tile next to `from` that `target` stands on; `None`
/// too once `target` died.
fn direction_to(world: &World, from: EntityId, target: EntityId) -> Option<Direction> {
    let target = standing(world, target)?;
    Direction::ALL
        .into_iter()
        .find(|&direction| world.position(from).step(direction) == target)
}

/// The offered move that brings the awaited character closest to `target`:
/// the move onto its tile once adjacent. A wait when no move is offered.
fn move_toward(world: &World, target: EntityId) -> Action {
    let from = world.position(world.awaited());
    let target = world.position(target);
    let distance = |position: TilePosition| {
        position
            .x
            .abs_diff(target.x)
            .max(position.y.abs_diff(target.y))
    };
    world
        .offers()
        .into_iter()
        .filter_map(|offer| match offer.action {
            Action::Move(direction) => Some(direction),
            Action::Wait | Action::Attack(_) => None,
        })
        .min_by_key(|&direction| distance(from.step(direction)))
        .map_or(Action::Wait, Action::Move)
}

/// The character of `run` takes `action`, a move or an attack. The change
/// it makes is the one the rules give for what stands on the tile ahead,
/// and it costs 50 (`RUN_SPEED`): a move into the hostile creature is an
/// attack on it (A1), a move into the neutral creature is a bump (A2), an
/// attack strikes either (A3). `None` when the character died meanwhile.
fn act(world: &mut World, cast: &Cast, action: Action) -> Option<Outcome> {
    let (Action::Move(direction) | Action::Attack(direction)) = action else {
        panic!("{action:?} has no tile ahead");
    };
    let ahead = [cast.hostile, cast.neutral]
        .into_iter()
        .find(|&creature| direction_to(world, cast.character, creature) == Some(direction));
    let clock = world.clock();
    let seen = world.perceived_changes().len();

    assert_eq!(world.submit(action), Ok(()), "{action:?}");

    let (time, actor, outcome) = act_at(world, seen);
    assert_eq!((time, actor), (clock, cast.character));
    let expected = match (action, ahead) {
        (Action::Move(_), Some(creature)) if creature == cast.neutral => {
            outcome == Outcome::Bumped(creature)
        }
        (_, Some(creature)) => is_attack_on(outcome, creature),
        (_, None) => outcome == Outcome::Stepped(direction),
    };
    assert!(expected, "{action:?} toward {ahead:?} gave {outcome:?}");
    if !world.is_embodied(cast.character) {
        return None;
    }
    assert_eq!(
        (world.awaited(), world.clock().units() - clock.units()),
        (cast.character, 50),
        "after {action:?}"
    );
    Some(outcome)
}

/// The character moves into the hostile creature until it has hit and
/// missed, moves into the neutral creature until it bumps, then attacks the
/// neutral creature on purpose.
///
/// The hostile creature dies at its second hit (A6 to A8). A seed whose
/// second hit comes before its first miss cannot show a miss: the run is
/// `None` on it, as on a seed where the creatures kill the character. On
/// the way to the neutral creature, a move may still strike the hostile
/// one, and kill it.
fn run(seed: u64) -> Option<(World, Cast)> {
    let (mut world, cast) = world_with_creatures(seed, Speed::new(RUN_SPEED), at(7, 4), at(1, 4));

    let mut strikes = Vec::new();
    let hit_and_missed = |strikes: &[Outcome]| {
        strikes.contains(&Outcome::Hit(cast.hostile))
            && strikes.contains(&Outcome::Missed(cast.hostile))
    };
    for _ in 0..RUN_TURNS {
        if hit_and_missed(&strikes) {
            break;
        }
        if !world.is_embodied(cast.character) || standing(&world, cast.hostile).is_none() {
            return None;
        }
        let action = move_toward(&world, cast.hostile);
        if action == Action::Wait {
            world.submit(action).expect("a wait is never refused");
            continue;
        }
        let outcome = act(&mut world, &cast, action)?;
        strikes.extend(is_attack(outcome).then_some(outcome));
    }
    if !hit_and_missed(&strikes) {
        return None;
    }

    let mut bumped = false;
    for _ in 0..RUN_TURNS {
        if bumped {
            break;
        }
        if !world.is_embodied(cast.character) {
            return None;
        }
        let action = move_toward(&world, cast.neutral);
        if action == Action::Wait {
            world.submit(action).expect("a wait is never refused");
            continue;
        }
        bumped = act(&mut world, &cast, action)? == Outcome::Bumped(cast.neutral);
    }
    if !bumped {
        return None;
    }

    for _ in 0..RUN_TURNS {
        if !world.is_embodied(cast.character) {
            return None;
        }
        let action = match direction_to(&world, cast.character, cast.neutral) {
            Some(direction) => Action::Attack(direction),
            None => move_toward(&world, cast.neutral),
        };
        if action == Action::Wait {
            world.submit(action).expect("a wait is never refused");
            continue;
        }
        act(&mut world, &cast, action)?;
        if matches!(action, Action::Attack(_)) {
            return Some((world, cast));
        }
    }
    None
}

#[test]
fn a_character_perceives_the_disposition_of_each_creature() {
    // The being hostile by nature stands 2 moves from the character and
    // beyond the room's south door from the other: it targets the character
    // at its first turn (C27).
    let (mut setup, cast) = setup_with_creatures(SEED, Speed::new(1), at(3, 1), at(7, 4));
    let other = setup.create_entity(
        Species::Character.parameters(),
        at(1, 7),
        Controller::Player,
    );
    let mut world = setup.start();
    after_the_first_turn_of(&mut world, cast.hostile);

    // A4: a kind for each creature. A character has no disposition.
    let dispositions: Vec<_> = perception::snapshot(&world, cast.character)
        .entities
        .iter()
        .map(|perceived| (perceived.entity, perceived.disposition))
        .collect();
    assert_eq!(
        dispositions,
        [
            (cast.character, None),
            (cast.hostile, Some(Disposition::Hostile)),
            (cast.neutral, Some(Disposition::Neutral)),
            (other, None),
        ]
    );
}

#[test]
fn a_move_into_the_hostile_creature_is_the_attack_on_it() {
    let into_creature = Direction::East;
    let mut outcomes = Vec::new();
    for seed in 0..32 {
        // The hostile creature stands east of the character, which acts
        // first (R8). Before the creature's first turn it holds no
        // intention: the character perceives it neutral, and a move into it
        // is a bump (A2, C5).
        let (mut moved, cast) = world_with_creatures(seed, Speed::new(1), at(2, 1), at(7, 4));
        let mut bumped = moved.clone();
        assert_eq!(bumped.submit(Action::Move(into_creature)), Ok(()));
        assert_eq!(
            act_at(&bumped, 0),
            (Time::ZERO, cast.character, Outcome::Bumped(cast.hostile)),
            "seed {seed}"
        );
        // The character waits; the creature targets it and strikes. The
        // character's next turn comes at 50 (R5).
        after_the_first_turn_of(&mut moved, cast.hostile);
        assert_eq!(
            disposition(&moved, cast.character, cast.hostile),
            Some(Disposition::Hostile)
        );
        assert_eq!(
            (moved.awaited(), moved.clock()),
            (cast.character, Time::new(50))
        );
        let mut attacked = moved.clone();
        // R9, R14: the move is offered, at the cost of the attack it is
        // (A5).
        let cost = offered_cost(&moved, Action::Attack(into_creature));
        assert_eq!(cost, Some(ActionCost::new(100)));
        assert_eq!(offered_cost(&moved, Action::Move(into_creature)), cost);

        let seen = moved.perceived_changes().len();
        assert_eq!(moved.submit(Action::Move(into_creature)), Ok(()));
        assert_eq!(attacked.submit(Action::Attack(into_creature)), Ok(()));

        // A1: a hit or a miss of the creature, perceived at once (R7). The
        // mover stays in place and pays the attack: its next turn comes at
        // 150, after the creature's turn at 100.
        let (time, actor, outcome) = act_at(&moved, seen);
        assert_eq!((time, actor), (Time::new(50), cast.character));
        assert!(
            is_attack_on(outcome, cast.hostile),
            "seed {seed}: {outcome:?}"
        );
        assert_eq!(moved.position(cast.character), at(1, 1));
        assert_eq!(
            (moved.awaited(), moved.clock()),
            (cast.character, Time::new(150)),
            "seed {seed}"
        );
        // The command log keeps what the controller submitted.
        assert_eq!(
            moved.command_log(),
            [Action::Wait, Action::Move(into_creature)]
        );

        // The world after the move is the world after the attack, its draw
        // counts included: the runs that follow are the same.
        for _ in 0..3 {
            assert_eq!(moved.perceived_changes(), attacked.perceived_changes());
            moved.submit(Action::Wait).expect("a wait is never refused");
            attacked
                .submit(Action::Wait)
                .expect("a wait is never refused");
        }
        assert_eq!(
            moved.perceived_changes(),
            attacked.perceived_changes(),
            "seed {seed}"
        );
        outcomes.push(outcome);
    }
    // A6: some moves hit, some miss.
    assert!(
        outcomes
            .iter()
            .any(|outcome| matches!(outcome, Outcome::Hit(_)))
            && outcomes
                .iter()
                .any(|outcome| matches!(outcome, Outcome::Missed(_))),
        "{outcomes:?}"
    );
}

#[test]
fn a_diagonal_move_into_the_hostile_creature_is_the_attack_on_it() {
    // A1 names no direction. (2, 1) and (1, 2) are floor: the move from
    // (1, 1) to (2, 2) passes no wall corner (R11).
    let (mut world, cast) = world_with_creatures(SEED, Speed::new(1), at(2, 2), at(7, 4));
    after_the_first_turn_of(&mut world, cast.hostile);
    let seen = world.perceived_changes().len();

    assert_eq!(world.submit(Action::Move(Direction::SouthEast)), Ok(()));

    let (_, actor, outcome) = act_at(&world, seen);
    assert_eq!(actor, cast.character);
    assert!(is_attack_on(outcome, cast.hostile), "{outcome:?}");
}

#[test]
fn a_move_into_the_hostile_creature_costs_the_attack_divided_by_speed() {
    let mut world = Setup::new(SEED, Speed::new(2));
    let character = world.awaited();
    let hostile = world.create_entity(
        Species::BeingHostileByNature.parameters(),
        at(2, 1),
        Controller::Simulation,
    );
    let mut world = world.start();
    after_the_first_turn_of(&mut world, hostile);
    let (seen, clock) = (world.perceived_changes().len(), world.clock());

    assert_eq!(world.submit(Action::Move(Direction::East)), Ok(()));

    let (_, _, outcome) = act_at(&world, seen);
    assert!(is_attack_on(outcome, hostile), "{outcome:?}");
    // A5, R6: the attack's 100, divided by the character's speed of 2.
    assert_eq!(world.awaited(), character);
    assert_eq!(world.clock().units() - clock.units(), 50);
}

#[test]
fn the_move_of_any_character_into_the_hostile_creature_is_the_attack_on_it() {
    // A1: the mover is a character by its species, not by its id. The
    // creature targets the second character, its nearest (C27), at its first
    // turn; the first character waits until the second is awaited.
    let mut world = Setup::new(SEED, Speed::new(1));
    let second = world.create_entity(
        Species::Character.parameters(),
        at(4, 4),
        Controller::Player,
    );
    let hostile = world.create_entity(
        Species::BeingHostileByNature.parameters(),
        at(5, 4),
        Controller::Simulation,
    );
    let mut world = world.start();
    after_the_first_turn_of(&mut world, hostile);
    world.submit(Action::Wait).expect("a wait is never refused");
    assert_eq!(world.awaited(), second);
    assert_eq!(
        disposition(&world, second, hostile),
        Some(Disposition::Hostile)
    );

    assert_eq!(world.submit(Action::Move(Direction::East)), Ok(()));

    let outcome = *outcomes_of(&world, second)
        .last()
        .expect("the second character acted");
    assert!(is_attack_on(outcome, hostile), "{outcome:?}");
}

#[test]
fn a_move_into_another_character_is_a_bump() {
    // A2: a character has no disposition, so it is never perceived as
    // hostile.
    let mut world = Setup::new(SEED, Speed::new(1));
    let character = world.awaited();
    let other = world.create_entity(
        Species::Character.parameters(),
        at(2, 1),
        Controller::Player,
    );
    let mut world = world.start();

    assert_eq!(world.submit(Action::Move(Direction::East)), Ok(()));

    assert_eq!(
        world.perceived_changes(),
        [PerceivedChange {
            time: Time::ZERO,
            entity: character,
            kind: ChangeKind::Act(Outcome::Bumped(other)),
        }]
    );
}

#[test]
fn the_move_of_a_creature_into_the_hostile_creature_is_a_bump() {
    // R13, A1: a creature's move into another entity is a bump, never an
    // attack. The mover stands north of the hostile creature and acts
    // before it (R8).
    let mut bumps = 0;
    for seed in 0..32 {
        let mut world = Setup::new(seed, Speed::new(1));
        let mover = world.create_entity(
            Species::NeutralCreature.parameters(),
            at(7, 2),
            Controller::Simulation,
        );
        let hostile = world.create_entity(
            Species::BeingHostileByNature.parameters(),
            at(7, 3),
            Controller::Simulation,
        );

        let outcome = first_outcome_of(world.start(), mover);

        assert!(!is_attack(outcome), "seed {seed}: {outcome:?}");
        bumps += usize::from(outcome == Outcome::Bumped(hostile));
    }
    assert!(bumps > 0, "no seed moves the creature into the hostile one");
}

#[test]
fn a_diagonal_move_past_a_wall_corner_into_the_hostile_creature_is_refused() {
    // (5, 2) and (6, 3) are walls: R11 refuses the move from (5, 3) to
    // (6, 2), whatever stands there. A refused move is not an action (R10),
    // so it is not an attack either.
    let mut world = Setup::new(SEED, Speed::new(1));
    let mover = world.create_entity(
        Species::Character.parameters(),
        at(5, 3),
        Controller::Player,
    );
    world.create_entity(
        Species::BeingHostileByNature.parameters(),
        at(6, 2),
        Controller::Simulation,
    );
    let mut world = world.start();
    // The mover's turn comes before the first turn of the creature (R8).
    world.submit(Action::Wait).expect("a wait is never refused");
    assert_eq!(world.awaited(), mover);
    let before = world.clone();
    let past_the_corner = Action::Move(Direction::NorthEast);
    assert_eq!(offered_cost(&world, past_the_corner), None);

    assert_eq!(world.submit(past_the_corner), Err(Refused));

    assert_eq!(world, before);
}

#[test]
fn the_run_replays_identically() {
    // The first seed that serves `run`: a predicate on the run.
    let seed = seed_where(|seed| run(seed).is_some());
    let (first, _) = run(seed).expect("the seed serves the run");
    // The character struck the hostile creature by moves alone: the log
    // keeps the moves it submitted, and holds one attack, the last command.
    let attacks: Vec<usize> = first
        .command_log()
        .iter()
        .enumerate()
        .filter(|(_, action)| matches!(action, Action::Attack(_)))
        .map(|(index, _)| index)
        .collect();
    assert_eq!(attacks, [first.command_log().len() - 1]);

    let (mut replay, _) = world_with_creatures(seed, Speed::new(RUN_SPEED), at(7, 4), at(1, 4));
    for &action in first.command_log() {
        assert_eq!(replay.submit(action), Ok(()), "{action:?}");
    }
    assert_eq!(replay.perceived_changes(), first.perceived_changes());
    assert_eq!(replay, first);
}
