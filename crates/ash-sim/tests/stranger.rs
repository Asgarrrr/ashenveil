//! Acceptance of spec 0003, slice S4, in the simulation: the stranger
//! arrives, and it knows nothing of the past (D10, D11, D4).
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
use ash_sim::body::plan::{BodyPlan, Part};
use ash_sim::combat::Condition;
use ash_sim::controller::Controller;
use ash_sim::death::Died;
use ash_sim::perception::{ChangeKind, Outcome, PerceivedChange, PerceivedCorpse};
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

#[path = "perception/deaths.rs"]
mod deaths;
#[path = "draw/location.rs"]
mod location;
#[path = "draw/seed.rs"]
mod seed;
#[path = "world/stranger_after.rs"]
mod stranger_after;
#[path = "draw/strike.rs"]
mod strike;
#[path = "world/tile.rs"]
mod tile;

use deaths::deaths;
use location::lands_on;
use seed::seed_where;
use stranger_after::stranger_after;
use strike::strikes;
use tile::at;

/// Turns after which a fight that has not ended fails. An ellipsis of
/// 10 000 time units takes a few thousand turns of the cast, whose killers
/// wait for 5 at a time.
const MOST_TURNS: usize = 10_000;

/// R6: the speed of the characters that kill a creature, at which a base
/// cost of 100 is paid in 10 time units.
const KILLER_SPEED: u64 = 10;

/// `changes` without the changes of a body. Which of those a character
/// perceives (A9, R18, B33, B34) is pinned on whole lists in `own_body` and
/// in `a_stranger_perceives_its_own_numbers_and_never_its_own_condition`:
/// both sides of a comparison drop them, so only its bounds count here.
fn without_health(changes: &[PerceivedChange]) -> Vec<PerceivedChange> {
    changes
        .iter()
        .filter(|change| {
            !matches!(
                change.kind,
                ChangeKind::Health(_)
                    | ChangeKind::PartState { .. }
                    | ChangeKind::Bleeds(_)
                    | ChangeKind::Condition(_)
            )
        })
        .copied()
        .collect()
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

/// D18, D19: every character waits, turn after turn, until the stranger of
/// the dead character `dead` arrives, 10 000 after the death.
fn through_the_ellipsis(world: &mut World, dead: EntityId) {
    play(
        world,
        |_| Action::Wait,
        |world| world.stranger_of(dead).is_some(),
    );
}

/// `striker` attacks toward `direction` on each of its turns, and every
/// other character waits, until `target` dies.
fn strike_to_death(world: &mut World, striker: EntityId, direction: Direction, target: EntityId) {
    play(
        world,
        |world| {
            if world.awaited() == striker {
                Action::attack(direction)
            } else {
                Action::Wait
            }
        },
        |world| deaths(world).contains(&target),
    );
}

#[test]
fn the_arrival_follows_the_death_and_begins_the_changes_of_the_stranger() {
    // The first character holds the start tile and strikes the victim east
    // of it. The victim's tile is then the nearest free one (D8): the
    // arrival names a tile other than the start tile.
    let mut world = Setup::new(0, Speed::new(1));
    let striker = world.awaited();
    let victim = world.create_entity(
        Species::Character.parameters(),
        at(2, 1),
        Controller::Player,
    );
    let mut world = world.start();

    strike_to_death(&mut world, striker, Direction::East, victim);
    through_the_ellipsis(&mut world, victim);

    // D10: the lethal hit, the death, the waits of the striker through the
    // ellipsis, then the arrival, 10 000 after the death.
    let stranger = stranger_after(&world, victim);
    let all = world.perceived_changes().to_vec();
    let death = all
        .iter()
        .position(|change| change.kind == ChangeKind::Death)
        .expect("the victim died");
    let time = all[death].time.units();
    let change = |time: u64, entity, kind| PerceivedChange {
        time: Time::new(time),
        entity,
        kind,
    };
    let through_the_ellipsis = (time + 100..time + 10_000)
        .step_by(50)
        .map(|at| change(at, striker, ChangeKind::Act(Outcome::Waited)));
    let arrival = change(time + 10_000, stranger, ChangeKind::Arrival(at(2, 1)));
    // B36: the lethal hit names the part its location draw landed on, which
    // this target does not pin.
    let lethal = all[death - 1];
    assert!(
        (lethal.time, lethal.entity) == (all[death].time, striker)
            && matches!(lethal.kind, ChangeKind::Act(Outcome::Hit { target, .. }) if target == victim),
        "{lethal:?}"
    );
    assert_eq!(
        all[death..],
        [change(time, victim, ChangeKind::Death)]
            .into_iter()
            .chain(through_the_ellipsis)
            .chain([arrival])
            .collect::<Vec<_>>()
    );
    assert_eq!(world.position(stranger), at(2, 1));

    // D11: the stranger perceives its arrival first. D5: the victim
    // perceived the changes of the world from its creation, its death last.
    // The striker perceives them all.
    assert_eq!(
        world.perceived_changes_of(stranger).collect::<Vec<_>>(),
        [arrival]
    );
    assert_eq!(
        without_health(&world.perceived_changes_of(victim).collect::<Vec<_>>()),
        without_health(&all[..=death])
    );
    assert_eq!(
        without_health(&world.perceived_changes_of(striker).collect::<Vec<_>>()),
        without_health(&all)
    );

    // Time goes on: the stranger and the striker perceive what follows, the
    // dead character nothing more. R6, R8, D9: the striker, due at the
    // arrival, waits for 50 before the stranger, then both again.
    let stranger_acted_twice = |world: &World| {
        world.perceived_changes()[all.len()..]
            .iter()
            .filter(|change| change.entity == stranger)
            .count()
            == 2
    };
    play(&mut world, |_| Action::Wait, stranger_acted_twice);
    let waited = |units, entity| PerceivedChange {
        time: Time::new(time + 10_000 + units),
        entity,
        kind: ChangeKind::Act(Outcome::Waited),
    };
    let later = [
        waited(0, striker),
        waited(0, stranger),
        waited(50, striker),
        waited(50, stranger),
    ];
    assert_eq!(world.perceived_changes()[all.len()..], later);
    assert_eq!(
        world.perceived_changes_of(stranger).collect::<Vec<_>>(),
        [&[arrival][..], &later].concat()
    );
    assert_eq!(
        without_health(&world.perceived_changes_of(victim).collect::<Vec<_>>()),
        without_health(&all[..=death])
    );
    assert_eq!(
        without_health(&world.perceived_changes_of(striker).collect::<Vec<_>>()),
        without_health(world.perceived_changes())
    );
}

/// D10: the arrival names the tile the stranger takes (D8), not the tile
/// where the dead character left its corpse.
#[test]
fn the_arrival_names_the_tile_of_the_stranger_not_of_the_death() {
    // The first character holds the start tile. The victim dies far from
    // it, south of the striker: the stranger takes (2, 1), the first free
    // tile one move from the start tile.
    let mut world = Setup::new(0, Speed::new(1));
    let victim = world.create_entity(
        Species::Character.parameters(),
        at(4, 4),
        Controller::Player,
    );
    let striker = world.create_entity(
        Species::Character.parameters(),
        at(4, 3),
        Controller::Player,
    );
    let mut world = world.start();

    strike_to_death(&mut world, striker, Direction::South, victim);
    let death = *world
        .perceived_changes()
        .last()
        .expect("the death of the victim");
    assert_eq!((death.entity, death.kind), (victim, ChangeKind::Death));
    through_the_ellipsis(&mut world, victim);

    let stranger = stranger_after(&world, victim);
    assert_eq!(world.position(stranger), at(2, 1));
    assert_eq!(
        world.perceived_changes().last(),
        Some(&PerceivedChange {
            time: Time::new(death.time.units() + 10_000),
            entity: stranger,
            kind: ChangeKind::Arrival(at(2, 1)),
        })
    );
}

/// D5, D11: in a chain of deaths, each stranger perceives from its own
/// arrival, and a stranger that died perceives through its own death.
#[test]
fn each_stranger_of_a_chain_perceives_from_its_own_arrival_to_its_own_death() {
    // The first character holds the start tile and strikes east: the
    // victim, then each stranger, arrives on (2, 1) and dies there.
    let mut world = Setup::new(0, Speed::new(1));
    let striker = world.awaited();
    let victim = world.create_entity(
        Species::Character.parameters(),
        at(2, 1),
        Controller::Player,
    );
    let mut world = world.start();
    strike_to_death(&mut world, striker, Direction::East, victim);
    through_the_ellipsis(&mut world, victim);
    let first = stranger_after(&world, victim);
    strike_to_death(&mut world, striker, Direction::East, first);
    through_the_ellipsis(&mut world, first);
    let second = stranger_after(&world, first);
    assert_eq!(deaths(&world), [victim, first]);

    // Time goes on until the changes since the second arrival outnumber
    // those before it: a list that ran past the death of the first stranger
    // then holds later changes, where a short world would end it.
    let reached = world.perceived_changes().len();
    play(
        &mut world,
        |_| Action::Wait,
        |world| world.perceived_changes().len() >= 2 * reached,
    );

    let all = world.perceived_changes().to_vec();
    let index_of = |entity, kind: fn(&ChangeKind) -> bool| {
        all.iter()
            .position(|change| change.entity == entity && kind(&change.kind))
            .expect("the change happened")
    };
    let arrival = |kind: &ChangeKind| matches!(kind, ChangeKind::Arrival(_));
    let death = |kind: &ChangeKind| *kind == ChangeKind::Death;
    let victim_died = index_of(victim, death);
    let first_arrived = index_of(first, arrival);
    let first_died = index_of(first, death);
    let second_arrived = index_of(second, arrival);
    // D10, D18: each arrival comes 10 000 after the death it follows.
    let after_the_ellipsis = |died: usize| all[died].time.units() + 10_000;
    assert_eq!(
        [
            all[first_arrived].time.units(),
            all[second_arrived].time.units()
        ],
        [
            after_the_ellipsis(victim_died),
            after_the_ellipsis(first_died)
        ]
    );
    assert!(victim_died < first_arrived && first_arrived < first_died);

    assert_eq!(
        without_health(&world.perceived_changes_of(victim).collect::<Vec<_>>()),
        without_health(&all[..=victim_died])
    );
    assert_eq!(
        without_health(&world.perceived_changes_of(first).collect::<Vec<_>>()),
        without_health(&all[first_arrived..=first_died])
    );
    assert_eq!(
        without_health(&world.perceived_changes_of(second).collect::<Vec<_>>()),
        without_health(&all[second_arrived..])
    );
    assert_eq!(
        without_health(&world.perceived_changes_of(striker).collect::<Vec<_>>()),
        without_health(&all)
    );
}

/// D5, D11, issue #61: after the count of the changes of its world before
/// any command, a character of a chain of deaths perceives the end of its
/// own changes: those of its lifetime past that count, none for a death
/// before it. It reads the later changes alone: the upper bound of the
/// iterator, the changes it still reads, never exceeds them.
#[test]
fn the_changes_of_a_character_after_a_count_end_its_own_and_read_only_the_later_ones() {
    let start = || {
        let mut world = Setup::new(0, Speed::new(1));
        let victim = world.create_entity(
            Species::Character.parameters(),
            at(2, 1),
            Controller::Player,
        );
        (world.start(), victim)
    };
    let (mut world, victim) = start();
    let striker = world.awaited();
    strike_to_death(&mut world, striker, Direction::East, victim);
    through_the_ellipsis(&mut world, victim);
    let first = stranger_after(&world, victim);
    strike_to_death(&mut world, striker, Direction::East, first);
    through_the_ellipsis(&mut world, first);
    let second = stranger_after(&world, first);
    let reached = world.perceived_changes().len();
    play(
        &mut world,
        |_| Action::Wait,
        |world| world.perceived_changes().len() > reached + 20,
    );
    // The count before each command, and the changes it counts: the world
    // replayed command by command.
    let (mut replay, _) = start();
    let mut counts = vec![(replay.change_count(), 0)];
    for &action in world.command_log() {
        assert_eq!(replay.submit(action), Ok(()), "{action:?}");
        counts.push((replay.change_count(), replay.perceived_changes().len()));
    }
    assert_eq!(replay, world);

    let all = world.perceived_changes().to_vec();
    let index_of = |entity, kind: fn(&ChangeKind) -> bool| {
        all.iter()
            .position(|change| change.entity == entity && kind(&change.kind))
            .expect("the change happened")
    };
    let arrival = |kind: &ChangeKind| matches!(kind, ChangeKind::Arrival(_));
    let death = |kind: &ChangeKind| *kind == ChangeKind::Death;
    // The first and the last change of each lifetime (D5, D11).
    let lifetimes = [
        (striker, 0, all.len() - 1),
        (victim, 0, index_of(victim, death)),
        (first, index_of(first, arrival), index_of(first, death)),
        (second, index_of(second, arrival), all.len() - 1),
    ];
    for (character, arrived, died) in lifetimes {
        let whole: Vec<_> = world.perceived_changes_of(character).collect();
        for &(count, earlier) in &counts {
            let changes = world.perceived_changes_of_after(character, count);
            assert!(
                changes.size_hint().1 <= Some(all.len() - earlier),
                "{character:?} after {earlier}: {:?}",
                changes.size_hint()
            );
            let after: Vec<_> = changes.collect();
            assert!(whole.ends_with(&after), "{character:?} after {earlier}");
            let lived = if earlier > died {
                &[][..]
            } else {
                &all[earlier.max(arrived)..=died]
            };
            assert_eq!(
                without_health(&after),
                without_health(lived),
                "{character:?} after {earlier}"
            );
        }
    }
}

/// A9, A10, A11, B33, B34: a stranger is a character like any other. It
/// perceives a hit it survives, then the numbers of its own body, and never
/// its own condition; its striker perceives the condition, and no number.
#[test]
fn a_stranger_perceives_its_own_numbers_and_never_its_own_condition() {
    let pair = |seed| {
        let mut world = Setup::new(seed, Speed::new(1));
        let victim = world.create_entity(
            Species::Character.parameters(),
            at(2, 1),
            Controller::Player,
        );
        (world.start(), victim)
    };
    // A6, B13, B37: the first three strikes hit the torso of the victim and
    // the third kills it, at 200. The fourth, on the stranger, misses and
    // the fifth hits its torso.
    let striker = pair(0).0.awaited();
    let seed = seed_where(|seed| {
        (0..3).all(|index| strikes(seed, striker, index))
            && !strikes(seed, striker, 3)
            && strikes(seed, striker, 4)
            && (0..4).all(|index| lands_on(seed, striker, index, BodyPlan::Biped) == Part::Torso)
    });
    let (mut world, victim) = pair(seed);
    strike_to_death(&mut world, striker, Direction::East, victim);
    through_the_ellipsis(&mut world, victim);
    let stranger = stranger_after(&world, victim);

    let hit_on_stranger = |world: &World| {
        world.perceived_changes().iter().any(|change| {
            matches!(change.kind, ChangeKind::Act(Outcome::Hit { target, .. }) if target == stranger)
        })
    };
    play(
        &mut world,
        |world| {
            if world.awaited() == striker {
                Action::attack(Direction::East)
            } else {
                Action::Wait
            }
        },
        hit_on_stranger,
    );

    // The victim died at 200, and its stranger arrived at 10 200 (D18). The
    // striker, due then, missed it at once (D9), then hit it at 10 300, for
    // it struck for 100 (R6). The stranger waited between.
    let change = |time, entity, kind| PerceivedChange {
        time: Time::new(time),
        entity,
        kind,
    };
    let arrival = change(10_200, stranger, ChangeKind::Arrival(at(2, 1)));
    let waited = |time| change(time, stranger, ChangeKind::Act(Outcome::Waited));
    let missed = change(10_200, striker, ChangeKind::Act(Outcome::Missed(stranger)));
    let hit = change(
        10_300,
        striker,
        ChangeKind::Act(Outcome::Hit {
            target: stranger,
            part: Part::Torso,
        }),
    );
    // B33: no test builds the numbers of a body; the perception alone fills
    // them, so the list of the stranger drops the change that carries them
    // and the torso is read beside it.
    let seen: Vec<PerceivedChange> = world.perceived_changes_of(stranger).collect();
    assert_eq!(
        without_health(&seen),
        [arrival, missed, waited(10_200), waited(10_250), hit]
    );
    assert_eq!(
        seen.iter()
            .filter_map(|change| match change.kind {
                ChangeKind::Health(own) => Some((
                    change.time.units(),
                    own.body.part(Part::Torso).expect("a biped has a torso")
                )),
                _ => None,
            })
            .map(|(time, points)| (time, points.current, points.max))
            .collect::<Vec<_>>(),
        [(10_300, 5, 8)]
    );
    // The striker perceived the victim's whole fight before: only what
    // follows the arrival is the stranger's. B9: twice 5 is more than 8, so
    // the torso stays unhurt and no state of a part is perceived.
    let seen = world.perceived_changes_of(striker).collect::<Vec<_>>();
    let arrived = seen
        .iter()
        .position(|seen| *seen == arrival)
        .expect("the striker perceived the arrival");
    assert_eq!(
        seen[arrived..],
        [
            arrival,
            missed,
            waited(10_200),
            waited(10_250),
            hit,
            // B20, B34: the hit opened a wound, a sign the striker perceives
            // before the condition.
            change(10_300, stranger, ChangeKind::Bleeds(true)),
            change(10_300, stranger, ChangeKind::Condition(Condition::Wounded)),
        ]
    );
}

/// The cast of a world where two creatures die around the death of a
/// character. Each creature is walled in by characters, walls and R11, so
/// it can only wait. The victim, on the start tile, stands west of its
/// striker. The early killer stands west of the first creature, a
/// character east of it. The late killer stands north of the second
/// creature, in the narrow passage, and a character south of it.
struct Cast {
    world: World,
    victim: EntityId,
    striker: EntityId,
    early_killer: EntityId,
    late_killer: EntityId,
    first: EntityId,
    second: EntityId,
}

fn cast(seed: u64) -> Cast {
    let mut world = Setup::new(seed, Speed::new(1));
    let character = |world: &mut Setup, x, y| {
        world.create_entity(
            Species::Character.parameters(),
            at(x, y),
            Controller::Player,
        )
    };
    // B38, H3, R6: a creature regains a point for each 20 of waiting and a
    // wait costs 50, so a killer that strikes for 100 would heal its target
    // faster than it empties a part. The killers of the creatures strike ten
    // times faster.
    let killer = |world: &mut Setup, x, y| {
        world.create_entity(
            Species::Character
                .parameters()
                .with_speed(Speed::new(KILLER_SPEED)),
            at(x, y),
            Controller::Player,
        )
    };
    let creature = |world: &mut Setup, x, y| {
        world.create_entity(
            Species::NeutralCreature.parameters(),
            at(x, y),
            Controller::Simulation,
        )
    };
    let victim = world.awaited();
    let striker = character(&mut world, 2, 1);
    let early_killer = killer(&mut world, 4, 1);
    let first = creature(&mut world, 5, 1);
    character(&mut world, 6, 1);
    let late_killer = killer(&mut world, 7, 2);
    let second = creature(&mut world, 7, 3);
    character(&mut world, 7, 4);
    Cast {
        world: world.start(),
        victim,
        striker,
        early_killer,
        late_killer,
        first,
        second,
    }
}

fn corpse(position: TilePosition, died: Died, entity: Option<EntityId>) -> PerceivedCorpse {
    PerceivedCorpse {
        position,
        died,
        entity,
    }
}

#[test]
fn a_stranger_recognizes_the_corpses_of_the_deaths_after_its_arrival_alone() {
    let Cast {
        mut world,
        victim,
        striker,
        early_killer,
        late_killer,
        first,
        second,
    } = cast(0);

    // The first creature dies, then the victim, then the second creature:
    // one death before the arrival of the stranger, one after it.
    strike_to_death(&mut world, early_killer, Direction::East, first);
    strike_to_death(&mut world, striker, Direction::West, victim);
    through_the_ellipsis(&mut world, victim);
    let stranger = stranger_after(&world, victim);
    strike_to_death(&mut world, late_killer, Direction::South, second);
    assert_eq!(deaths(&world), [first, victim, second]);

    // D4, D11: the stranger perceived alive only the second creature. Every
    // corpse shows what died: the victim's says a character.
    let first_corpse = |entity| corpse(at(5, 1), Died::Creature, entity);
    let victim_corpse = |entity| corpse(at(1, 1), Died::Character, entity);
    let second_corpse = |entity| corpse(at(7, 3), Died::Creature, entity);
    assert_eq!(
        world.snapshot(stranger).corpses,
        [
            first_corpse(None),
            victim_corpse(None),
            second_corpse(Some(second))
        ]
    );
    // A character that no death created recognizes every corpse.
    let every_corpse_named = [
        first_corpse(Some(first)),
        victim_corpse(Some(victim)),
        second_corpse(Some(second)),
    ];
    for viewer in [striker, early_killer, late_killer] {
        assert_eq!(
            world.snapshot(viewer).corpses,
            every_corpse_named,
            "seen by {viewer:?}"
        );
    }

    // D13, D11: the stranger dies in turn. Its own stranger arrived after
    // every one of these deaths, so it recognizes none of them.
    strike_to_death(&mut world, striker, Direction::West, stranger);
    through_the_ellipsis(&mut world, stranger);
    let second_stranger = stranger_after(&world, stranger);
    let stranger_corpse = |entity| corpse(at(1, 1), Died::Character, entity);
    assert_eq!(
        world.snapshot(second_stranger).corpses,
        [
            first_corpse(None),
            victim_corpse(None),
            second_corpse(None),
            stranger_corpse(None),
        ]
    );
    assert_eq!(
        world.snapshot(striker).corpses,
        [
            first_corpse(Some(first)),
            victim_corpse(Some(victim)),
            second_corpse(Some(second)),
            stranger_corpse(Some(stranger)),
        ]
    );
}

#[test]
fn a_stranger_recognizes_every_corpse_of_the_deaths_after_its_arrival() {
    let Cast {
        mut world,
        victim,
        striker,
        early_killer,
        late_killer,
        first,
        second,
    } = cast(0);

    // The victim dies first: both creatures die after the arrival of the
    // stranger. With one later death alone, a stranger that recognized only
    // the first corpse after its arrival would show the same snapshot.
    strike_to_death(&mut world, striker, Direction::West, victim);
    through_the_ellipsis(&mut world, victim);
    let stranger = stranger_after(&world, victim);
    strike_to_death(&mut world, early_killer, Direction::East, first);
    strike_to_death(&mut world, late_killer, Direction::South, second);
    assert_eq!(deaths(&world), [victim, first, second]);

    assert_eq!(
        world.snapshot(stranger).corpses,
        [
            corpse(at(1, 1), Died::Character, None),
            corpse(at(5, 1), Died::Creature, Some(first)),
            corpse(at(7, 3), Died::Creature, Some(second)),
        ]
    );
}
