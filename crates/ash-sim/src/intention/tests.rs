use ash_core::entity::Speed;

use super::*;
use crate::action::Action;
use crate::controller::Controller;
use crate::map::Map;
use crate::world::World;

/// C4: an intention keeps the time of the turn it formed while it lasts.
/// The being hostile by nature, created at 50, forms its intention toward
/// the character 5 moves away at its first turn, at 50, and keeps it at
/// its next turn, at 150.
#[test]
fn a_kept_intention_keeps_the_time_it_began() {
    let mut world = World::new(0, Speed::new(1));
    let at = |x| TilePosition { x, y: 6, z: 0 };
    let character =
        world.create_entity(Species::Character.parameters(), at(12), Controller::Player);
    // The watcher and the character wait at zero.
    for _ in 0..2 {
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
    let began = world.clock();
    assert_eq!(began, Time::new(50));
    let creature = world.create_entity(
        Species::BeingHostileByNature.parameters(),
        at(17),
        Controller::Simulation,
    );
    let acts = |world: &World| {
        world
            .perceived_changes()
            .iter()
            .filter(|change| change.entity == creature)
            .filter(|change| matches!(change.kind, ChangeKind::Act(_)))
            .count()
    };

    for _ in 0..8 {
        if acts(&world) == 2 {
            break;
        }
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }

    assert_eq!(acts(&world), 2);
    assert_eq!(
        world.store().own_state(creature).intention(),
        Some(Intention {
            drive: Drive::AnswerAThreat,
            target: character,
            began,
        })
    );
}

/// The world where the watcher waits at zero, then `first` acts at zero:
/// an entity of `species` authored to regard the neutral creatures as a
/// threat, under the simulation, west of a neutral creature in the hall.
fn next_to_a_neutral_creature(seed: u64, species: Species) -> (World, EntityId, EntityId) {
    let mut world = World::new(seed, Speed::new(1));
    let at = |x| TilePosition { x, y: 6, z: 0 };
    let wary = species
        .parameters()
        .with_regard(Species::NeutralCreature, Regard::Threat);
    let first = world.create_entity(wary, at(20), Controller::Simulation);
    let neutral = Species::NeutralCreature.parameters();
    let second = world.create_entity(neutral, at(21), Controller::Simulation);
    assert_eq!(world.submit(Action::Wait), Ok(()));
    (world, first, second)
}

/// C25: a creature answers a threat toward another entity, never toward
/// itself. A neutral creature that regards its own species as a threat
/// targets the other neutral creature next to it.
#[test]
fn a_creature_that_regards_its_own_species_as_a_threat_targets_another_of_it() {
    for seed in 0..16 {
        let (world, creature, other) = next_to_a_neutral_creature(seed, Species::NeutralCreature);

        assert_eq!(
            world.store().own_state(creature).intention(),
            Some(Intention {
                drive: Drive::AnswerAThreat,
                target: other,
                began: Time::ZERO,
            }),
            "seed {seed}"
        );
    }
}

/// C3, C37: a character holds no critical distance, whatever its
/// controller. Under the simulation, a character that regards the neutral
/// creatures as a threat forms no intention toward the one next to it: it
/// roams.
#[test]
fn a_character_under_the_simulation_answers_no_threat() {
    for seed in 0..16 {
        let (world, character, _) = next_to_a_neutral_creature(seed, Species::Character);

        assert_eq!(
            world.store().own_state(character).intention(),
            None,
            "seed {seed}"
        );
        assert_eq!(
            Purpose::ALL.map(|purpose| world.draw_count(character, purpose)),
            [0, 1, 0, 0],
            "seed {seed}"
        );
    }
}

/// C23, C25: a threat across a wall corner counts its moves, never 1. The
/// walls at (5, 2) and (6, 3) stand around the neutral creature at (6, 2).
/// The threat at (7, 3) stands 2 moves away and the threat at (5, 3) 6
/// moves away: no move joins either tile to its own, so neither is
/// adjacent (#37). Both stand past the enter value 1 of its critical
/// distance, so it forms no intention and draws no target.
#[test]
fn threats_across_a_wall_corner_stand_outside_a_critical_zone_of_1() {
    let at = |x, y| TilePosition { x, y, z: 0 };
    let moves = |to| {
        let walk = Map::skeleton().moves_from(at(6, 2));
        walk.into_iter().find(|&(tile, _)| tile == to)
    };
    assert_eq!(moves(at(7, 3)), Some((at(7, 3), 2)));
    assert_eq!(moves(at(5, 3)), Some((at(5, 3), 6)));

    for seed in 0..16 {
        let mut world = World::new(seed, Speed::new(1));
        let neutral = Species::NeutralCreature.parameters();
        // At speed 1 its first turn is its only one before the watcher's
        // next: a roam at speed 2 could bring it adjacent to a threat.
        let wary = neutral
            .with_regard(Species::NeutralCreature, Regard::Threat)
            .with_speed(Speed::new(1));
        let creature = world.create_entity(wary, at(6, 2), Controller::Simulation);
        world.create_entity(neutral, at(5, 3), Controller::Simulation);
        world.create_entity(neutral, at(7, 3), Controller::Simulation);
        assert_eq!(world.submit(Action::Wait), Ok(()));

        assert_eq!(
            world.store().own_state(creature).intention(),
            None,
            "seed {seed}"
        );
        // It took one turn, and roamed.
        assert_eq!(
            (
                world.draw_count(creature, Purpose::Target),
                world.draw_count(creature, Purpose::Roam)
            ),
            (0, 1),
            "seed {seed}"
        );
    }
}
