//! Acceptance of spec 0005, slice S5: a creature perceives the other
//! entities through sight and contact, and acts on its belief about its
//! target (C8, C14 to C20, C31), with amendments 1, 3 and 4 of its entry
//! "S5 — 2026-12-03".
//!
//! The fixed map, with x to the east and y to the south
//! (`crates/ash-sim/tests/fixed_map.rs`). The inner room spans x 11 to 26
//! and y 11 to 16. Its only opening is (27, 14), onto the column x 28,
//! which runs from the corridor at y 9 down to y 18. The walls at x 27,
//! rows 10 to 13 and 15 to 17, hide the column from the room.
//!
//! The character every world starts with watches from (1, 1), far from
//! every creature here, and waits.

use core::num::NonZeroU64;

use ash_core::draw::{self, Purpose};
use ash_core::entity::{EntityId, Speed};
use ash_core::tile::{Direction, Terrain, TilePosition};
use ash_sim::action::Action;
use ash_sim::controller::Controller;
use ash_sim::perception::{ChangeKind, Disposition, PerceivedChange};
use ash_sim::species::{Parameters, Species};
use ash_sim::world::{Setup, World};

#[path = "perception/attacks.rs"]
mod attacks;
#[path = "perception/change.rs"]
mod change;
#[path = "perception/outcomes.rs"]
mod outcomes;
#[path = "perception/perceived_disposition.rs"]
mod perceived_disposition;
#[path = "draw/seed.rs"]
mod seed;
#[path = "draw/strike.rs"]
mod strike;
#[path = "world/tile.rs"]
mod tile;

use attacks::attacks;
use change::change;
use outcomes::outcomes_of;
use perceived_disposition::disposition;
use seed::seed_where;
use strike::strikes;
use tile::at;

/// The seeds of a claim that holds on every seed: whatever the draws pick,
/// the claim stands.
const ANY_SEEDS: core::ops::Range<u64> = 0..16;

/// The commands a run may take before it fails its test.
const COMMANDS: usize = 400;

/// The awaited character takes the action `act` gives it, until `done`.
/// A run that `done` does not end within `COMMANDS` fails the test.
fn play(
    world: &mut World,
    mut act: impl FnMut(&World, EntityId) -> Action,
    mut done: impl FnMut(&World) -> bool,
) {
    for _ in 0..COMMANDS {
        if done(world) {
            return;
        }
        let awaited = world.awaited();
        let action = act(world, awaited);
        assert_eq!(world.submit(action), Ok(()), "{awaited:?}: {action:?}");
    }
    assert!(
        done(world),
        "the run does not end within {COMMANDS} commands"
    );
}

/// Every character waits until `creature` has acted `turns` times.
fn wait_for_turns(world: &mut World, creature: EntityId, turns: usize) {
    play(
        world,
        |_, _| Action::Wait,
        |world| outcomes_of(world, creature).len() >= turns,
    );
}

/// The time of each act of `entity`, in order.
fn act_times(world: &World, entity: EntityId) -> Vec<u64> {
    world
        .perceived_changes()
        .iter()
        .filter(|change| change.entity == entity && matches!(change.kind, ChangeKind::Act(_)))
        .map(|change| change.time.units())
        .collect()
}

/// The changes of disposition `character` perceived, in order.
fn dispositions_perceived(world: &World, character: EntityId) -> Vec<PerceivedChange> {
    world
        .perceived_changes_of(character)
        .filter(|change| matches!(change.kind, ChangeKind::Disposition { .. }))
        .collect()
}

/// The change of disposition of `creature` toward `toward`, at `time`.
fn turned(
    time: u64,
    creature: EntityId,
    toward: EntityId,
    disposition: Disposition,
) -> PerceivedChange {
    change(
        time,
        creature,
        ChangeKind::Disposition {
            toward,
            disposition,
        },
    )
}

/// The watcher, a character at speed 1 on `character`, and a creature with
/// `parameters` on `creature`, created in that order: all are due at zero,
/// in that order (R8).
fn one_character(
    seed: u64,
    character: TilePosition,
    parameters: Parameters,
    creature: TilePosition,
) -> (World, EntityId, EntityId) {
    let mut world = Setup::new(seed, Speed::new(1));
    let character = world.create_entity(
        Species::Character.parameters(),
        character,
        Controller::Player,
    );
    let creature = world.create_entity(parameters, creature, Controller::Simulation);
    (world.start(), character, creature)
}

/// The world where a character rounds the corner of the inner room. The
/// being hostile by nature stands at (22, 14), the character at (27, 14).
fn round_the_corner_world(seed: u64) -> (World, EntityId, EntityId) {
    one_character(
        seed,
        at(27, 14),
        Species::BeingHostileByNature.parameters(),
        at(22, 14),
    )
}

/// The character of `round_the_corner_world` steps east to (28, 14) at
/// zero, where the creature sees it 6 moves away. It turns north at 100,
/// out of sight of the room, walks up the column to (28, 9) at 500, then
/// west along the corridor. Both act at speed 1, the character first at
/// each time (R8). The watcher waits.
fn round_the_corner(character: EntityId) -> impl FnMut(&World, EntityId) -> Action {
    move |world, awaited| {
        if awaited != character {
            return Action::Wait;
        }
        match world.clock().units() {
            0 => Action::Move(Direction::East),
            100..=500 => Action::Move(Direction::North),
            _ => Action::Move(Direction::West),
        }
    }
}

/// The run of `round_the_corner`, until the creature has acted `turns`
/// times: its turns are at 0, 100, 200 and so on.
fn rounded(seed: u64, turns: usize) -> (World, EntityId, EntityId) {
    let (mut world, character, creature) = round_the_corner_world(seed);
    play(&mut world, round_the_corner(character), |world| {
        outcomes_of(world, creature).len() >= turns
    });
    (world, character, creature)
}

#[test]
fn the_creature_walks_to_the_tile_where_it_last_saw_the_character_not_to_where_it_stands() {
    // C18, C19: the creature last sees the character at (28, 14), at zero.
    // Its 6 steps, at its turns from 0 to 500, take it there, while the
    // character walks on, out of its sight.
    for seed in ANY_SEEDS {
        let (world, character, creature) = rounded(seed, 6);
        assert_eq!(world.position(creature), at(28, 14), "seed {seed}");
        assert_eq!(world.position(character), at(28, 9), "seed {seed}");
        assert_eq!(world.draw_count(creature, Purpose::Roam), 0, "seed {seed}");

        // At 600 the character stands at (27, 9), 6 moves away: a
        // pursuer that read its position would step north, its only step.
        // The creature takes no step toward it: it draws for a roam.
        let (world, character, creature) = rounded(seed, 7);
        assert_eq!(world.position(character), at(27, 9), "seed {seed}");
        assert_eq!(world.draw_count(creature, Purpose::Roam), 1, "seed {seed}");
    }
}

#[test]
fn on_that_tile_it_searches_keeps_its_intention_stays_hostile_and_turns_neutral_and_roams_when_its_belief_passes_600()
 {
    // C19, C20: the belief dates from zero. At 600 it is 600 old: the
    // creature searches as the roam chooses, and stays hostile. At its next
    // turn, at 650 after a wait or at 700 after a move, it is older than the
    // patience of 600: the intention ends, and the creature roams (C32).
    for seed in ANY_SEEDS {
        let (world, character, creature) = rounded(seed, 7);
        assert_eq!(
            disposition(&world, character, creature),
            Some(Disposition::Hostile),
            "seed {seed}"
        );
        assert_eq!(
            dispositions_perceived(&world, character),
            [turned(0, creature, character, Disposition::Hostile)],
            "seed {seed}"
        );

        let (world, character, creature) = rounded(seed, 8);
        let times = act_times(&world, creature);
        assert_eq!(times[6], 600, "seed {seed}");
        assert_eq!(
            dispositions_perceived(&world, character),
            [
                turned(0, creature, character, Disposition::Hostile),
                turned(times[7], creature, character, Disposition::Neutral),
            ],
            "seed {seed}"
        );
        assert_eq!(world.draw_count(creature, Purpose::Roam), 2, "seed {seed}");
    }
}

#[test]
fn a_being_hostile_by_nature_within_6_moves_and_behind_a_wall_stays_neutral() {
    // C8: the wall at x 8 stands between the creature at (9, 2) in the hall
    // and the character at (7, 2) in the old room: 6 moves through the door
    // at (8, 4). Neither the start tile of the creature nor any tile two
    // moves of a roam can reach sees the character.
    for seed in ANY_SEEDS {
        let (mut world, character, creature) = one_character(
            seed,
            at(7, 2),
            Species::BeingHostileByNature.parameters(),
            at(9, 2),
        );

        wait_for_turns(&mut world, creature, 3);

        assert_eq!(dispositions_perceived(&world, character), [], "seed {seed}");
        assert_eq!(world.draw_count(creature, Purpose::Roam), 3, "seed {seed}");
    }
}

#[test]
fn a_creature_with_a_sight_reach_of_0_senses_a_character_on_an_adjacent_tile_by_contact_and_no_character_farther_away()
 {
    // Amendment 1: the test authors the reach 0 on the creature. In the
    // open hall, a character next to it is sensed and struck; a character
    // two tiles away, in the critical zone, is not sensed.
    let blind = || {
        Species::BeingHostileByNature
            .parameters()
            .with_sight_reach(0)
    };
    for seed in ANY_SEEDS {
        let (mut world, character, creature) = one_character(seed, at(13, 6), blind(), at(12, 6));
        wait_for_turns(&mut world, creature, 1);
        assert_eq!(
            dispositions_perceived(&world, character),
            [turned(0, creature, character, Disposition::Hostile)],
            "seed {seed}"
        );
        let first = outcomes_of(&world, creature)[0];
        assert!(attacks(first, character), "seed {seed}: {first:?}");

        let (mut world, character, creature) = one_character(seed, at(14, 6), blind(), at(12, 6));
        wait_for_turns(&mut world, creature, 1);
        assert_eq!(dispositions_perceived(&world, character), [], "seed {seed}");
        assert_eq!(world.draw_count(creature, Purpose::Roam), 1, "seed {seed}");
    }
}

#[test]
fn for_every_pair_of_floor_tiles_sight_from_one_to_the_other_equals_sight_back() {
    let world = World::new(0, Speed::new(1));
    let snapshot = world.snapshot(world.awaited());
    let width = usize::try_from(snapshot.width).expect("a width");
    let floor: Vec<TilePosition> = snapshot
        .terrain
        .iter()
        .enumerate()
        .filter(|&(_, &terrain)| terrain == Terrain::Floor)
        .map(|(index, _)| {
            let coordinate = |value: usize| u32::try_from(value).expect("a coordinate");
            at(coordinate(index % width), coordinate(index / width))
        })
        .collect();
    assert_eq!(floor.len(), 406);

    let asymmetric: Vec<(TilePosition, TilePosition)> = floor
        .iter()
        .enumerate()
        .flat_map(|(rank, &from)| floor[rank + 1..].iter().map(move |&to| (from, to)))
        .filter(|&(from, to)| world.in_sight(from, to) != world.in_sight(to, from))
        .collect();
    assert_eq!(asymmetric, []);
}

#[test]
fn a_line_through_a_corner_point_is_blocked_only_between_two_walls() {
    // The reading of C14 in the Context of spec 0005. In the old room, the
    // walls at (5, 2) and (6, 3) meet at one corner point; (7, 2) is floor.
    let world = World::new(0, Speed::new(1));
    for (from, to, seen) in [
        // Along row 1, all floor.
        (at(1, 1), at(7, 1), true),
        // Through the inside of the wall at (8, 2).
        (at(7, 2), at(9, 2), false),
        // Through the corner point between the walls (5, 2) and (6, 3).
        (at(4, 4), at(7, 1), false),
        // Through the corner point between the wall (6, 3) and the floor
        // (7, 2).
        (at(6, 2), at(7, 3), true),
    ] {
        assert_eq!(world.in_sight(from, to), seen, "{from:?} to {to:?}");
        assert_eq!(world.in_sight(to, from), seen, "{to:?} to {from:?}");
    }
}

#[test]
fn the_run_replays_identically() {
    for seed in ANY_SEEDS {
        let (world, ..) = rounded(seed, 8);
        let (mut replay, ..) = round_the_corner_world(seed);
        for &action in world.command_log() {
            assert_eq!(replay.submit(action), Ok(()), "seed {seed}: {action:?}");
        }
        assert_eq!(replay, world, "seed {seed}");
    }
}

#[test]
fn a_creature_that_senses_the_death_of_its_target_holds_no_intention_after_its_next_turn() {
    // C31, amendment 3: in the hall, the creature strikes the character
    // next to it until it dies. At its next turn it holds no intention, so
    // it roams: it does not walk to the tile where it last sensed its
    // target, free now.
    for seed in ANY_SEEDS {
        let (mut world, character, creature) = one_character(
            seed,
            at(13, 6),
            Species::BeingHostileByNature.parameters(),
            at(14, 6),
        );
        play(
            &mut world,
            |_, _| Action::Wait,
            |world| !world.is_embodied(character),
        );
        let acted = outcomes_of(&world, creature).len();
        assert_eq!(world.draw_count(creature, Purpose::Roam), 0, "seed {seed}");

        wait_for_turns(&mut world, creature, acted + 1);

        assert_eq!(world.draw_count(creature, Purpose::Roam), 1, "seed {seed}");
    }
}

#[test]
fn a_creature_whose_target_dies_out_of_its_senses_keeps_its_intention_until_its_patience_also_when_it_then_senses_the_corpse()
 {
    // C20, C31, amendment 4. The creature sees its target at (28, 14) at
    // zero, 6 moves away, as in `round_the_corner`. The target steps up the
    // column to (28, 12), out of sight of the room, and a second character,
    // the killer, kills it from (28, 11) at 350, with four hits in four
    // strikes at speed 2. The creature walks on to (28, 14), where it
    // arrives at its turn at 500. At 600 it senses the killer 3 moves away,
    // and the tile of the corpse between them. Its belief is 600 old: it
    // keeps its intention, so it is neutral to the killer. At its next turn
    // the intention ends, and it targets the killer.
    let setup = |seed| {
        let mut world = Setup::new(seed, Speed::new(1));
        let character = Species::Character.parameters();
        let target = world.create_entity(character, at(27, 14), Controller::Player);
        let killer = world.create_entity(
            character.with_speed(Speed::new(2)),
            at(28, 11),
            Controller::Player,
        );
        let hostile = Species::BeingHostileByNature.parameters();
        let creature = world.create_entity(hostile, at(22, 14), Controller::Simulation);
        (world.start(), target, killer, creature)
    };
    // At its search at 600 the creature roams among the wait and the moves
    // north, south and west, in that order (R14). A move west would hide
    // the killer at 700.
    let (_, _, killer, creature) = setup(0);
    let four = NonZeroU64::new(4).expect("4 is not zero");
    let seed = seed_where(|seed| {
        (0..4).all(|index| strikes(seed, killer, index))
            && draw::below(draw::draw(seed, Purpose::Roam, creature, 0), four) != 3
    });
    let (mut world, target, killer, creature) = setup(seed);
    let act = |world: &World, awaited: EntityId| {
        if awaited == target {
            match world.clock().units() {
                0 => Action::Move(Direction::East),
                100 | 200 => Action::Move(Direction::North),
                _ => Action::Wait,
            }
        } else if awaited == killer
            && world.is_embodied(target)
            && world.position(target) == at(28, 12)
        {
            Action::Attack(Direction::South)
        } else {
            Action::Wait
        }
    };

    play(&mut world, act, |world| {
        outcomes_of(world, creature).len() >= 6
    });
    assert!(!world.is_embodied(target), "seed {seed}");
    assert_eq!(world.position(creature), at(28, 14), "seed {seed}");

    play(&mut world, act, |world| {
        outcomes_of(world, creature).len() >= 7
    });
    assert_eq!(dispositions_perceived(&world, killer), [], "seed {seed}");

    play(&mut world, act, |world| {
        outcomes_of(world, creature).len() >= 8
    });
    let times = act_times(&world, creature);
    assert_eq!(times[6], 600, "seed {seed}");
    assert_eq!(
        dispositions_perceived(&world, killer),
        [turned(times[7], creature, killer, Disposition::Hostile)],
        "seed {seed}"
    );
}
