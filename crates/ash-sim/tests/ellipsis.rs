//! Acceptance of spec 0004, slice S2: a death opens an ellipsis (D7 to
//! D12, D17 to D19).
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
use ash_sim::death::Died;
use ash_sim::perception::{
    self, ChangeKind, Disposition, Outcome, PerceivedChange, PerceivedCorpse, PerceivedEntity,
    PerceivedHealth,
};
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

#[path = "draw/seed.rs"]
mod seed;
#[path = "draw/strike.rs"]
mod strike;

use seed::seed_where;
use strike::strikes;

/// D18: a stranger has 10 hit points and a healing time of 1000.
const ELLIPSIS: u64 = 10_000;

/// Turns after which a play that has not ended fails.
const MOST_TURNS: usize = 2_000;

/// Where the first character of every world starts (D8).
const START: TilePosition = TilePosition { x: 1, y: 1, z: 0 };

fn at(x: u32, y: u32) -> TilePosition {
    TilePosition { x, y, z: 0 }
}

fn change(time: u64, entity: EntityId, kind: ChangeKind) -> PerceivedChange {
    PerceivedChange {
        time: Time::new(time),
        entity,
        kind,
    }
}

fn act(time: u64, entity: EntityId, outcome: Outcome) -> PerceivedChange {
    change(time, entity, ChangeKind::Act(outcome))
}

/// The time of the death of `entity`.
fn death_time(world: &World, entity: EntityId) -> u64 {
    world
        .perceived_changes()
        .iter()
        .find(|change| change.entity == entity && change.kind == ChangeKind::Death)
        .map(|change| change.time.units())
        .unwrap_or_else(|| panic!("{entity:?} never died"))
}

/// The entities whose death the characters perceived, in order.
fn deaths(world: &World) -> Vec<EntityId> {
    world
        .perceived_changes()
        .iter()
        .filter(|change| change.kind == ChangeKind::Death)
        .map(|change| change.entity)
        .collect()
}

/// R17, D11: the changes the controller of `first` perceived: those of
/// each character it drove, in turn.
fn controller(world: &World, first: EntityId) -> Vec<PerceivedChange> {
    std::iter::successors(Some(first), |&character| world.stranger_of(character))
        .flat_map(|character| world.perceived_changes_of(character))
        .collect()
}

/// What `viewer` perceives of `entity`, which is in the world.
fn perceived(world: &World, viewer: EntityId, entity: EntityId) -> PerceivedEntity {
    perception::snapshot(world, viewer)
        .entities
        .into_iter()
        .find(|perceived| perceived.entity == entity)
        .unwrap_or_else(|| panic!("{viewer:?} does not perceive {entity:?}"))
}

/// Submits `choose` for the awaited entity, turn after turn, until `done`.
fn play(
    world: &mut World,
    mut choose: impl FnMut(&World) -> Action,
    done: impl Fn(&World) -> bool,
) {
    for _ in 0..MOST_TURNS {
        if done(world) {
            return;
        }
        let action = choose(world);
        assert_eq!(world.submit(action), Ok(()), "{action:?}");
    }
    panic!("not done after {MOST_TURNS} turns");
}

/// The direction from the awaited character to `target` when it stands
/// next to it.
fn direction_to(world: &World, target: TilePosition) -> Option<Direction> {
    let from = world.position(world.awaited());
    Direction::ALL
        .into_iter()
        .find(|&direction| from.step(direction) == target)
}

/// The offered move that brings the awaited character closest to `target`.
/// A wait when no move is offered, or when it stands next to `target`.
fn move_toward(world: &World, target: TilePosition) -> Action {
    let from = world.position(world.awaited());
    if direction_to(world, target).is_some() {
        return Action::Wait;
    }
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

/// The awaited character strikes `target` when it stands next to it, and
/// walks toward it otherwise.
fn hunt(world: &World, target: EntityId) -> Action {
    let target_at = world.position(target);
    direction_to(world, target_at).map_or_else(|| move_toward(world, target_at), Action::Attack)
}

/// The changes of condition of `entity` the world perceived, in order.
fn conditions_of(world: &World, entity: EntityId) -> Vec<PerceivedChange> {
    world
        .perceived_changes()
        .iter()
        .filter(|change| change.entity == entity && matches!(change.kind, ChangeKind::Condition(_)))
        .copied()
        .collect()
}

/// The creature that `viewer` perceives on `tile`.
fn creature_on(world: &World, viewer: EntityId, tile: TilePosition) -> EntityId {
    perception::snapshot(world, viewer)
        .entities
        .iter()
        .find(|perceived| perceived.position == tile)
        .map(|perceived| perceived.entity)
        .unwrap_or_else(|| panic!("{viewer:?} perceives no creature on {tile:?}"))
}

/// C38: the start tiles of the being hostile by nature and of the neutral
/// creature in the skeleton world (`fixed_map`).
const HOSTILE_START: TilePosition = TilePosition { x: 27, y: 2, z: 0 };
const NEUTRAL_START: TilePosition = TilePosition { x: 20, y: 9, z: 0 };

/// The skeleton world of `seed` after the death of its character: it walked
/// to the being hostile by nature, struck it until one strike hit, then
/// waited next to it until it died. Returns the world, the character and
/// the creature.
fn skeleton_death_on(seed: u64) -> (World, EntityId, EntityId) {
    let mut world = World::skeleton(seed);
    let character = world.awaited();
    let hostile = creature_on(&world, character, HOSTILE_START);
    play(
        &mut world,
        |world| {
            let struck = world
                .perceived_changes()
                .iter()
                .any(|change| change.kind == ChangeKind::Act(Outcome::Hit(hostile)));
            if struck {
                move_toward(world, world.position(hostile))
            } else {
                hunt(world, hostile)
            }
        },
        |world| !world.is_embodied(character),
    );
    (world, character, hostile)
}

/// The first seed of the skeleton world where the character lands a hit on
/// the hostile creature before it dies, and where a creature acts at the
/// time of the arrival: a predicate on the run.
fn skeleton_seed() -> u64 {
    seed_where(|seed| {
        let (world, character, hostile) = skeleton_death_on(seed);
        let arrival = death_time(&world, character) + ELLIPSIS;
        let changes = world.perceived_changes();
        changes.iter().any(|change| {
            (change.entity, change.kind) == (character, ChangeKind::Act(Outcome::Hit(hostile)))
        }) && changes.iter().any(|change| {
            change.time == Time::new(arrival) && matches!(change.kind, ChangeKind::Act(_))
        })
    })
}

/// The rank in the changes of the world of the one hit of `character` on
/// `hostile`.
fn the_hit(world: &World, character: EntityId, hostile: EntityId) -> usize {
    let changes = world.perceived_changes();
    let is_the_hit = |change: &PerceivedChange| {
        (change.entity, change.kind) == (character, ChangeKind::Act(Outcome::Hit(hostile)))
    };
    let hit = changes.iter().position(is_the_hit).expect("the hit");
    assert!(!changes[hit + 1..].iter().any(is_the_hit), "a second hit");
    hit
}

/// R6: the cost of the act of a creature at `speed` that had `outcome`. The
/// direction of a move or an attack changes no cost (R5, A5).
fn cost_of(outcome: Outcome, speed: Speed) -> u64 {
    let action = match outcome {
        Outcome::Waited => Action::Wait,
        Outcome::Stepped(direction) => Action::Move(direction),
        Outcome::Bumped(_) => Action::Move(Direction::North),
        Outcome::Hit(_) | Outcome::Missed(_) => Action::Attack(Direction::North),
    };
    action.cost(speed).units()
}

/// `skeleton_death_on` the first seed of `skeleton_seed`.
fn skeleton_death() -> (World, EntityId, EntityId) {
    skeleton_death_on(skeleton_seed())
}

#[test]
fn in_the_skeleton_world_the_controller_perceives_the_hit_the_death_then_the_arrival_10_000_later()
{
    let (world, character, hostile) = skeleton_death();
    let stranger = world.stranger_of(character).expect("the stranger arrived");
    let died = death_time(&world, character);
    let arrival = died + ELLIPSIS;

    // D10, D17: the lethal hit, the death, then the arrival, stamped at the
    // end of the ellipsis, and nothing from inside it. D9: the creatures due
    // then act after the arrival; then the world awaits the stranger.
    let seen = controller(&world, character);
    let lethal = seen
        .iter()
        .rposition(|change| change.kind == ChangeKind::Act(Outcome::Hit(character)))
        .expect("the lethal hit");
    let neutral = creature_on(&World::skeleton(0), character, NEUTRAL_START);
    assert_eq!(
        seen.get(lethal..lethal + 3),
        Some(
            &[
                act(died, hostile, Outcome::Hit(character)),
                change(died, character, ChangeKind::Death),
                change(arrival, stranger, ChangeKind::Arrival(START)),
            ][..]
        )
    );
    let after = &seen[lethal + 3..];
    assert!(
        after.iter().all(|change| {
            change.time == Time::new(arrival) && [hostile, neutral].contains(&change.entity)
        }),
        "{after:?}"
    );
    assert_eq!(world.awaited(), stranger);
    assert_eq!(world.clock(), Time::new(arrival));
    // D9: a creature due at the time of the arrival acts after it. The seed
    // has one.
    let changes = world.perceived_changes();
    let arrived = changes
        .iter()
        .position(|change| change.entity == stranger)
        .expect("the arrival");
    let due_then: Vec<usize> = changes
        .iter()
        .enumerate()
        .filter(|(_, change)| {
            change.time == Time::new(arrival) && matches!(change.kind, ChangeKind::Act(_))
        })
        .map(|(rank, _)| rank)
        .collect();
    assert!(!due_then.is_empty(), "no creature acts at {arrival}");
    assert!(
        due_then.iter().all(|&rank| rank > arrived),
        "{:?}",
        &changes[arrived..]
    );

    // D19: the world ran meanwhile. Only the creatures changed, each
    // acting when due through the ellipsis: from the cost of a move after
    // the death at the latest, never more than the cost of a move apart, at
    // its speed (R6).
    let inside = |entity| -> Vec<u64> {
        world
            .perceived_changes()
            .iter()
            .filter(|change| change.entity == entity)
            .map(|change| change.time.units())
            .filter(|time| (died + 1..arrival).contains(time))
            .collect()
    };
    let span = |entity| {
        let times = inside(entity);
        let longest = times
            .windows(2)
            .map(|pair| match pair[1].checked_sub(pair[0]) {
                Some(gap) => gap,
                None => panic!("the time went back: {pair:?}"),
            })
            .max();
        (times.first().copied(), times.last().copied(), longest)
    };
    // C34: the being hostile by nature acts at speed 1, the neutral
    // creature at speed 2.
    let speeds = [(hostile, Speed::new(1)), (neutral, Speed::new(2))];
    for (entity, speed) in speeds {
        let (first, _, longest) = span(entity);
        let most = Action::Move(Direction::North).cost(speed).units();
        assert!(
            first.is_some_and(|first| first <= died + most)
                && longest.is_some_and(|longest| longest <= most),
            "{entity:?}: {:?}",
            span(entity)
        );
    }
    // R6: across the whole ellipsis, from its last act at the death at the
    // latest, each act of a creature follows the one before it by the cost
    // of that one. Its last act before the arrival leaves it due at the
    // arrival or later, so it lost no turn before the arrival.
    for (entity, speed) in speeds {
        let acts: Vec<(u64, Outcome)> = world
            .perceived_changes()
            .iter()
            .filter(|change| change.entity == entity)
            .filter_map(|change| match change.kind {
                ChangeKind::Act(outcome) => Some((change.time.units(), outcome)),
                _ => None,
            })
            .collect();
        let from = acts
            .iter()
            .rposition(|&(time, _)| time <= died)
            .expect("an act before the death");
        for pair in acts[from..].windows(2) {
            let [(time, outcome), (next, _)] = [pair[0], pair[1]];
            assert_eq!(next - time, cost_of(outcome, speed), "{entity:?}: {pair:?}");
        }
        let &(last, outcome) = acts
            .iter()
            .rev()
            .find(|&&(time, _)| time < arrival)
            .expect("an act before the arrival");
        assert!(
            last + cost_of(outcome, speed) >= arrival,
            "{entity:?}: {:?}",
            (last, outcome)
        );
    }
    let others: Vec<PerceivedChange> = world
        .perceived_changes()
        .iter()
        .filter(|change| (died + 1..arrival).contains(&change.time.units()))
        .filter(|change| ![hostile, neutral].contains(&change.entity))
        .copied()
        .collect();
    assert_eq!(others, []);
}

#[test]
fn a_creature_wounded_before_the_death_heals_during_the_ellipsis() {
    let (world, character, hostile) = skeleton_death();
    let stranger = world.stranger_of(character).expect("the stranger arrived");

    // D12, A11: the hit left the creature wounded, at the time of the hit,
    // before the death. H4, H11: its waits during the ellipsis made it
    // unhurt before the arrival, at its 6th wait after the hit. The hit
    // removed 3 hit points (A6); a creature regains one for each 100 of
    // waiting (H2), and a wait costs 50 at speed 1 (R6, C34).
    let died = death_time(&world, character);
    let conditions = conditions_of(&world, hostile);
    let changes = world.perceived_changes();
    let hit = the_hit(&world, character, hostile);
    let sixth_wait = changes[hit..]
        .iter()
        .filter(|change| {
            change.entity == hostile && change.kind == ChangeKind::Act(Outcome::Waited)
        })
        .nth(5)
        .expect("6 waits of the creature after the hit");
    assert_eq!(
        conditions
            .iter()
            .map(|change| change.kind)
            .collect::<Vec<_>>(),
        [
            ChangeKind::Condition(Condition::Wounded),
            ChangeKind::Condition(Condition::Unhurt),
        ]
    );
    assert!(conditions[0].time.units() < died, "{conditions:?}");
    assert_eq!(conditions[0].time, changes[hit].time);
    assert_eq!(conditions[1].time, sixth_wait.time);
    assert!(
        (died + 1..died + ELLIPSIS).contains(&conditions[1].time.units()),
        "{conditions:?}"
    );
    // A precondition, not the claim: at the arrival it stands more than 6
    // tiles from the stranger, so beyond its critical zone (C25). Its
    // disposition toward the stranger is neutral by C5: a disposition is
    // toward one character. The end of its intention is proved in
    // `pursuit.rs::the_death_of_its_target_ends_the_intention_at_its_next_turn_where_it_chooses_again`.
    let (from, to) = (world.position(hostile), world.position(stranger));
    assert!(from.x.abs_diff(to.x).max(from.y.abs_diff(to.y)) > 6);
    let seen = perceived(&world, stranger, hostile);
    assert_eq!(
        (seen.disposition, seen.health),
        (
            Some(Disposition::Neutral),
            PerceivedHealth::Condition(Condition::Unhurt)
        )
    );
}

#[test]
fn the_skeleton_run_through_an_ellipsis_replays_identically() {
    let (world, _, _) = skeleton_death();
    let mut replay = World::skeleton(skeleton_seed());
    for &action in world.command_log() {
        assert_eq!(replay.submit(action), Ok(()), "{action:?}");
    }
    assert_eq!(replay, world);
}

/// The victim stands on the start tile and waits. The striker stands east
/// of it and strikes it. Both have speed 1, the victim is due first (R8),
/// and the four strikes hit: the victim dies at 300 (A6).
struct Duel {
    world: World,
    victim: EntityId,
    striker: EntityId,
}

/// The time of the victim's death in a duel.
const DIED: u64 = 300;

fn duel() -> Duel {
    duel_with(|_| ()).0
}

/// The duel, on a world where `extras` creates more entities after the
/// striker, before the first turn.
fn duel_with<T>(extras: impl Fn(&mut Setup) -> T) -> (Duel, T) {
    let cast = |seed| {
        let mut world = Setup::new(seed, Speed::new(1));
        let victim = world.awaited();
        let striker = world.create_entity(
            Species::Character.parameters(),
            at(2, 1),
            Controller::Player,
        );
        let extra = extras(&mut world);
        (world.start(), victim, striker, extra)
    };
    let (_, _, striker, _) = cast(0);
    let (mut world, victim, striker, extra) = cast(seed_where(|seed| {
        (0..4).all(|index| strikes(seed, striker, index))
    }));
    play(
        &mut world,
        |world| {
            if world.awaited() == striker {
                Action::Attack(Direction::West)
            } else {
                Action::Wait
            }
        },
        |world| !world.is_embodied(victim),
    );
    assert_eq!(death_time(&world, victim), DIED);
    (
        Duel {
            world,
            victim,
            striker,
        },
        extra,
    )
}

#[test]
fn with_no_entity_due_at_the_arrival_the_stranger_takes_its_first_turn_then() {
    let Duel {
        mut world,
        victim,
        striker,
    } = duel();

    // R6: the striker waits for 50 up to 9950 after the death, then moves
    // east for 100, past the arrival.
    play(
        &mut world,
        |_| Action::Wait,
        |world| world.clock() == Time::new(DIED + ELLIPSIS - 50),
    );
    assert_eq!(world.awaited(), striker);
    assert_eq!(world.submit(Action::Move(Direction::East)), Ok(()));

    let stranger = world.stranger_of(victim).expect("the stranger arrived");
    assert_eq!(world.awaited(), stranger);
    assert_eq!(world.clock(), Time::new(DIED + ELLIPSIS));
    assert_eq!(
        world.perceived_changes_of(stranger).collect::<Vec<_>>(),
        [change(
            DIED + ELLIPSIS,
            stranger,
            ChangeKind::Arrival(START)
        )]
    );
}

#[test]
fn time_stops_at_each_turn_of_the_living_character_until_its_waits_reach_the_arrival() {
    let Duel {
        mut world,
        victim,
        striker,
    } = duel();

    // D7, D19, R2: the striker struck for 100. The world awaits it at each
    // of its waits, and the stranger does not exist until the clock reaches
    // the end of the ellipsis.
    let mut turns = Vec::new();
    while world.stranger_of(victim).is_none() {
        assert_eq!(world.awaited(), striker);
        turns.push(world.clock().units());
        assert_eq!(world.submit(Action::Wait), Ok(()));
        assert!(turns.len() < MOST_TURNS, "no arrival in {MOST_TURNS} turns");
    }
    let expected: Vec<u64> = (DIED + 100..DIED + ELLIPSIS).step_by(50).collect();
    assert_eq!(turns, expected);
    assert_eq!(world.clock(), Time::new(DIED + ELLIPSIS));
}

#[test]
fn the_arrival_comes_before_the_living_character_due_then_and_the_stranger_after_it() {
    let Duel {
        mut world,
        victim,
        striker,
    } = duel();
    play(
        &mut world,
        |_| Action::Wait,
        |world| world.stranger_of(victim).is_some(),
    );
    let stranger = world.stranger_of(victim).expect("the stranger arrived");

    // D9: the striker became due at the arrival time after the death. The
    // arrival comes first, then the striker, then the stranger.
    assert_eq!(world.awaited(), striker);
    assert_eq!(world.submit(Action::Wait), Ok(()));
    assert_eq!(world.awaited(), stranger);
    let arrived = DIED + ELLIPSIS;
    let changes = world.perceived_changes();
    assert_eq!(
        changes[changes.len() - 3..],
        [
            act(arrived - 50, striker, Outcome::Waited),
            change(arrived, stranger, ChangeKind::Arrival(START)),
            act(arrived, striker, Outcome::Waited),
        ]
    );
}

#[test]
fn the_tile_of_the_arrival_is_chosen_at_the_arrival_not_at_the_death() {
    let Duel {
        mut world,
        victim,
        striker,
    } = duel();

    // D8: the victim left the start tile free at its death. The striker
    // steps onto it, so the stranger takes the nearest free tile: east of
    // it, where the striker stood.
    assert_eq!(world.awaited(), striker);
    assert_eq!(world.submit(Action::Move(Direction::West)), Ok(()));
    play(
        &mut world,
        |_| Action::Wait,
        |world| world.stranger_of(victim).is_some(),
    );
    let stranger = world.stranger_of(victim).expect("the stranger arrived");
    assert_eq!(world.position(striker), START);
    assert_eq!(world.position(stranger), at(2, 1));
    assert_eq!(
        world.perceived_changes_of(stranger).next(),
        Some(change(
            DIED + ELLIPSIS,
            stranger,
            ChangeKind::Arrival(at(2, 1))
        ))
    );
}

#[test]
fn a_stranger_recognizes_no_corpse_of_a_death_during_the_ellipsis() {
    // Two neutral creatures at speed 1, which live through the death. The
    // striker hunts the first during the ellipsis, the second after the
    // arrival.
    let neutral = Species::NeutralCreature
        .parameters()
        .with_speed(Speed::new(1));
    let (
        Duel {
            mut world,
            victim,
            striker,
        },
        [early, late],
    ) = duel_with(|world| {
        [at(7, 1), at(7, 4)].map(|tile| world.create_entity(neutral, tile, Controller::Simulation))
    });
    let hunter = |target| {
        move |world: &World| {
            if world.awaited() == striker {
                hunt(world, target)
            } else {
                Action::Wait
            }
        }
    };
    play(&mut world, hunter(early), |world| !world.is_embodied(early));
    let early_died = death_time(&world, early);
    assert!(early_died < DIED + ELLIPSIS, "{early_died}");
    play(
        &mut world,
        |_| Action::Wait,
        |world| world.stranger_of(victim).is_some(),
    );
    let stranger = world.stranger_of(victim).expect("the stranger arrived");
    play(&mut world, hunter(late), |world| !world.is_embodied(late));
    assert_eq!(deaths(&world), [victim, early, late]);

    // D4, D11: the stranger perceived alive only the late creature. The
    // striker perceived all three.
    let corpses = |viewer| {
        perception::snapshot(&world, viewer)
            .corpses
            .into_iter()
            .map(|corpse: PerceivedCorpse| (corpse.died, corpse.entity))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        corpses(stranger),
        [
            (Died::Character, None),
            (Died::Creature, None),
            (Died::Creature, Some(late)),
        ]
    );
    assert_eq!(
        corpses(striker),
        [
            (Died::Character, Some(victim)),
            (Died::Creature, Some(early)),
            (Died::Creature, Some(late)),
        ]
    );
}
