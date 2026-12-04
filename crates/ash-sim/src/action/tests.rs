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

/// ADR 0007, clause 3, spec 0005 S7, amendment 14: a refused choice writes
/// no ignored entity. A being hostile by nature at its turn chooses a move
/// into the wall west of it, and to ignore the character. A rule that wrote
/// the set before it judged the action would return it.
#[test]
fn a_refused_choice_writes_no_ignored_entity() {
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
        intention: None,
        ignored: alloc::vec![character],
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
