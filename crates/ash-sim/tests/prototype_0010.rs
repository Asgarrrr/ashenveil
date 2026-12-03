//! THROWAWAY PROTOTYPE of docs/plans/0010: what the body and wound sketch
//! and a fourth species show. Not tests to keep.

use ash_core::entity::Speed;
use ash_core::tile::{Direction, TilePosition};
use ash_core::time::ActionCost;
use ash_sim::action::Action;
use ash_sim::body::Part;
use ash_sim::controller::Controller;
use ash_sim::perception::{ChangeKind, Outcome};
use ash_sim::regard::Regard;
use ash_sim::species::Species;
use ash_sim::world::World;

fn at(x: u32, y: u32) -> TilePosition {
    TilePosition { x, y, z: 0 }
}

/// The compiler asks for every `match` on the species, and misses the
/// count of the base regards: `const SPECIES: usize = 3` still compiles.
/// The first regard toward the fourth species indexes past the array.
#[test]
#[should_panic(expected = "index out of bounds")]
fn a_fourth_species_compiles_and_crashes_at_its_first_regard() {
    let mut world = World::new(1, Speed::new(1));
    let parameters = Species::BeingHostileByNature
        .parameters()
        .with_regard(Species::FourthSpecies, Regard::Threat);
    world.create_entity(parameters, at(2, 1), Controller::Simulation);
}

/// A character with a wounded leg, next to a creature it perceives hostile.
/// Found by search over seeds, as every scenario of this repository is: no
/// API states "this character has a wounded leg".
fn wounded_leg_next_to_a_hostile_creature() -> Option<(World, Direction)> {
    (0..2000).find_map(|seed| {
        let mut world = World::new(seed, Speed::new(1));
        let character = world.awaited();
        let creature = world.create_entity(
            Species::BeingHostileByNature.parameters(),
            at(2, 1),
            Controller::Simulation,
        );
        for _ in 0..3 {
            world.submit(Action::Wait).ok()?;
            if !world.is_embodied(creature) || world.awaited() != character {
                return None;
            }
            let adjacent = world.position(creature) == at(2, 1);
            if world.body(character).is_wounded(Part::Leg) && adjacent {
                return Some((world, Direction::East));
            }
        }
        None
    })
}

/// A latent defect of the code at 9120db7, shown by the wounded leg. The
/// offers price the action as submitted; the resolution prices the action
/// it becomes (A1: a move into a hostile creature is the attack). Both cost
/// 100 today, so the two prices agree by accident. With a move that costs
/// 200, the offer shows 200 and the character pays 100.
#[test]
fn the_offer_of_a_move_that_is_an_attack_shows_a_cost_the_character_does_not_pay() {
    let (mut world, toward) =
        wounded_leg_next_to_a_hostile_creature().expect("a seed wounds the leg");
    let character = world.awaited();
    let offered = world
        .offers()
        .into_iter()
        .find(|offer| offer.action == Action::Move(toward))
        .expect("the move is offered")
        .cost;
    let before = world.clock();
    let seen = world.perceived_changes().len();

    assert_eq!(world.submit(Action::Move(toward)), Ok(()));

    let attacked = world.perceived_changes()[seen..].iter().any(|change| {
        change.entity == character
            && matches!(
                change.kind,
                ChangeKind::Act(Outcome::Hit(_) | Outcome::Missed(_))
            )
    });
    assert!(attacked, "the move was the attack");
    assert_eq!(offered, ActionCost::new(200));
    // The character is awaited again 100 after, not 200: it paid the attack.
    if world.awaited() == character {
        assert_eq!(world.clock().units() - before.units(), 100);
    }
}
