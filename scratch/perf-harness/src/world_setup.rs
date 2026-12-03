//! The reference worlds of the harness: a measured map, one character in
//! its corner, and creatures whose first turns spread over `SPREAD` time
//! units, so that each command of the character runs a bounded number of
//! creature turns.

use std::collections::HashSet;

use ash_core::entity::{EntityId, Speed};
use ash_core::tile::TilePosition;
use ash_core::time::Time;
use ash_sim::action::Action;
use ash_sim::controller::Controller;
use ash_sim::perception::ChangeKind;
use ash_sim::regard::Regard;
use ash_sim::species::Species;
use ash_sim::world::World;

use crate::SplitMix;

/// The time units over which the first turns of the creatures spread: the
/// action cost of a creature of speed 1.
pub const SPREAD: u64 = 100;

/// The speed of the character: a wait costs it one time unit, so a command
/// runs the creature turns of one time unit.
pub const CHARACTER_SPEED: u64 = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scenario {
    /// Only neutral creatures, spread over the whole map: no threat, no
    /// fight. The cheapest turn the game has.
    Roam,
    /// Half beings hostile by nature that regard the neutral creature as a
    /// threat, half neutral creatures, packed in one square at a quarter of
    /// floor, far from the character: pursuits, attacks, deaths. A fight
    /// far from the player (pillar 2).
    Melee,
}

#[derive(Clone, Copy, Debug)]
pub struct Setup {
    pub width: u32,
    pub height: u32,
    pub room: u32,
    pub creatures: u32,
    pub scenario: Scenario,
    pub seed: u64,
}

pub struct Built {
    pub world: World,
    pub character: EntityId,
}

pub fn build(setup: Setup) -> Built {
    let mut world = World::measured(
        setup.seed,
        Speed::new(CHARACTER_SPEED),
        setup.width,
        setup.height,
        setup.room,
    );
    let character = world.awaited();
    let mut occupied: HashSet<(u32, u32)> = HashSet::new();
    occupied.insert((1, 1));
    let mut random = SplitMix(setup.seed ^ 0x5eed);
    // The square the creatures stand in.
    let (low_x, low_y, side_x, side_y) = match setup.scenario {
        Scenario::Roam => (1, 1, setup.width - 2, setup.height - 2),
        Scenario::Melee => {
            let side = ((f64::from(setup.creatures) * 4.0).sqrt().ceil() as u32 + 2)
                .min(setup.width - 2)
                .min(setup.height - 2);
            let low_x = (setup.width - side) / 2;
            let low_y = (setup.height - side) / 2;
            assert!(
                low_x > 12 && low_y > 12,
                "the fight stands too near the character"
            );
            (low_x, low_y, side, side)
        }
    };
    let hostile = Species::BeingHostileByNature
        .parameters()
        .with_regard(Species::NeutralCreature, Regard::Threat);
    let neutral = Species::NeutralCreature.parameters();
    let now = world.clock().units();
    let mut created = 0;
    let mut attempts = 0_u64;
    while created < setup.creatures {
        attempts += 1;
        assert!(
            attempts < 100 * u64::from(setup.creatures) + 10_000,
            "no room left"
        );
        let x = low_x + random.below(u64::from(side_x)) as u32;
        let y = low_y + random.below(u64::from(side_y)) as u32;
        let position = TilePosition { x, y, z: 0 };
        // A creature of the roam stays out of the reach of the character.
        let near_character = x < 12 && y < 12;
        if near_character || occupied.contains(&(x, y)) || !world.is_floor(position) {
            continue;
        }
        let parameters = match setup.scenario {
            Scenario::Roam => neutral,
            Scenario::Melee if created % 2 == 0 => hostile,
            Scenario::Melee => neutral,
        };
        let due = Time::new(now + 1 + random.below(SPREAD));
        world.create_entity_due(parameters, position, Controller::Simulation, due);
        occupied.insert((x, y));
        created += 1;
    }
    Built { world, character }
}

/// The character waits once. Returns the creature turns the command ran:
/// each creature turn leaves exactly one change of kind act.
pub fn wait(built: &mut Built) -> u64 {
    let before = built.world.perceived_changes().len();
    built
        .world
        .submit(Action::Wait)
        .expect("a wait is never refused");
    creature_turns(built, before)
}

pub fn creature_turns(built: &Built, since: usize) -> u64 {
    built.world.perceived_changes()[since..]
        .iter()
        .filter(|change| {
            change.entity != built.character && matches!(change.kind, ChangeKind::Act(_))
        })
        .count() as u64
}
