use ash_core::tile::{Direction, TilePosition};

use super::*;
use crate::controller::Choice;
use crate::controller::Controller;
use crate::drive::Drive;
use crate::intention::{Answer, Intention};
use crate::species::Species;
use crate::world::World;

/// ADR 0007, clause 3, spec 0005 S4: a refused choice writes nothing, its
/// intention included. A being hostile by nature at its turn chooses a
/// move into the wall west of it, with an intention toward the character.
#[test]
fn a_refused_choice_writes_no_intention() {
    let mut world = World::new(0, Speed::new(1));
    let character = world.awaited();
    // Under a player's controller, the world awaits it at its turn.
    let creature = world.create_entity(
        Species::BeingHostileByNature.parameters(),
        TilePosition { x: 1, y: 2, z: 0 },
        Controller::Player,
    );
    world.submit(Action::Wait).expect("a wait is never refused");
    assert_eq!(world.awaited(), creature);
    let perception = Perception::of(world.store(), creature);
    let choice = Choice {
        action: Action::Move(Direction::West),
        intention: Some(Intention {
            drive: Drive::AnswerAThreat,
            target: character,
            began: world.clock(),
            answer: Answer::Attack,
            target_species: Species::Character,
        }),
        ignored: Vec::new(),
    };

    let resolved = resolve(
        world.store(),
        &perception,
        creature,
        choice,
        &mut Draws::of_unit_test(0, creature),
    );

    assert!(
        matches!(resolved, Err(Refused)),
        "the rules resolve a move into a wall"
    );
}

/// The whole biped body every cost of these tests is paid by.
fn whole() -> (BodyPlan, Body) {
    (BodyPlan::Biped, Body::whole(BodyPlan::Biped, 20))
}

/// B27: the extra base cost prices the part an aim names, so an action that
/// names none takes none and a caller that passes one crashes.
#[test]
#[should_panic(expected = "invariant violated")]
fn an_extra_base_cost_on_an_action_that_names_no_part_crashes() {
    let (plan, body) = whole();
    let _ = Action::Wait.cost(plan, body, Speed::new(1), ActionCost::new(250));
}

/// B27: and the other way, which would charge a named blow the price of a
/// drawn one. Every part of a plan weighs at least 1, so an aim with no
/// extra is a caller that forgot the weight, never a free aim.
#[test]
#[should_panic(expected = "invariant violated")]
fn an_aim_with_no_extra_base_cost_crashes() {
    let aim = Action::Attack {
        direction: Direction::North,
        aim: Some(Part::Torso),
    };
    let (plan, body) = whole();
    let _ = aim.cost(plan, body, Speed::new(1), ActionCost::new(0));
}

/// B15: a body that strikes nothing prices no attack, and the rules offer it
/// none. A caller that prices one anyway crashes: both arms of a biped carry
/// strike, a share each, so a body with both out of use strikes nothing.
#[test]
#[should_panic(expected = "invariant violated")]
fn the_attack_of_a_body_that_strikes_nothing_prices_nothing() {
    let plan = BodyPlan::Biped;
    let mut disarmed = Body::whole(plan, 20);
    // B8, B9: an arm of a biped holds 4 points and a hit takes 3.
    for part in [Part::RightArm, Part::RightArm, Part::LeftArm, Part::LeftArm] {
        disarmed = disarmed.hit(plan, part);
    }

    let _ =
        Action::attack(Direction::North).cost(plan, disarmed, Speed::new(1), ActionCost::new(0));
}

#[test]
#[should_panic(expected = "invariant violated")]
fn an_entity_out_of_its_turn_crashes() {
    let mut world = World::new(0, Speed::new(1));
    let other = world.create_entity(
        Species::Character.parameters(),
        TilePosition { x: 3, y: 1, z: 0 },
        Controller::Player,
    );
    let perception = Perception::of(world.store(), other);
    let _ = resolve(
        world.store(),
        &perception,
        other,
        Choice {
            action: Action::Wait,
            intention: None,
            ignored: Vec::new(),
        },
        &mut Draws::of_unit_test(0, other),
    );
}
