use ash_core::entity::Speed;
use ash_core::tile::{Direction, TilePosition};
use ash_protocol::message::{ChangeKind, PerceivedHealth, ResumeToken};
use ash_sim::action::Action as SimAction;
use ash_sim::controller::Controller;
use ash_sim::perception::ChangeKind as SimKind;
use ash_sim::species::Species;
use ash_sim::world::Setup;

use super::*;
use crate::perception::tests::world_awaiting_another_player;

#[test]
fn a_command_while_the_world_awaits_another_entity_is_refused() {
    let (mut world, character, _) = world_awaiting_another_player();
    // The claims hold on every seed: the character is the first entity.
    let hosted = Registry::default().world(ResumeToken(1));
    assert_eq!(hosted.character, character);
    let before = world.clone();

    let replies = step(&mut world, &hosted, character, Action::Wait);

    assert_eq!(replies, [ServerMessage::Refused]);
    assert_eq!(world, before);
}

/// B33, R18: the snapshot is for the character of the connection, also
/// when the world awaits another one. No hosted world does yet.
#[test]
fn the_greeting_gives_the_numbers_of_a_body_to_its_character_while_the_world_awaits_another() {
    let (world, character, _) = world_awaiting_another_player();
    let received = world.perceived_changes().len();

    let changes = perception::changes_since(&world, character, received);
    let greeting = report(&world, character, changes, None);

    let [ServerMessage::Snapshot(snapshot)] = &greeting[..] else {
        panic!("expected a snapshot alone, got {greeting:?}");
    };
    let given: Vec<EntityId> = snapshot
        .entities
        .iter()
        .filter(|perceived| matches!(perceived.health, PerceivedHealth::Own(_)))
        .map(|perceived| perceived.entity)
        .collect();
    assert_eq!(given, [character]);
}

/// D17: during an ellipsis, while the world awaits another character, a
/// greeting sends the changes of its controller alone, through the
/// death: no snapshot and no turn. No hosted world reaches it: there,
/// the whole ellipsis runs inside one command.
#[test]
fn a_greeting_during_an_ellipsis_sends_the_changes_alone() {
    let mut world = Setup::new(0, Speed::new(1));
    let character = world.awaited();
    let east = TilePosition { x: 2, y: 1, z: 0 };
    let striker = world.create_entity(Species::Character.parameters(), east, Controller::Player);
    let mut world = world.start();
    for _ in 0..100 {
        if !world.is_embodied(character) {
            break;
        }
        let action = if world.awaited() == striker {
            SimAction::Attack {
                direction: Direction::West,
                aim: None,
            }
        } else {
            SimAction::Wait
        };
        assert_eq!(world.submit(action), Ok(()), "{action:?}");
    }
    assert!(!world.is_embodied(character), "the character lives");
    assert_eq!(world.awaited(), striker);

    let greeting = report(
        &world,
        character,
        perception::changes_since(&world, character, 0),
        None,
    );

    let changes: Vec<ServerMessage> = perception::changes_since(&world, character, 0).collect();
    assert_eq!(greeting, changes);
    assert!(
        matches!(greeting.last(), Some(ServerMessage::Perceived(change))
            if change.entity == character && change.kind == ChangeKind::Death),
        "{greeting:?}"
    );
}

/// Issue #63, death rule 6: the server drives the second character of the
/// test entry, then each stranger that follows it, by the same rule. So
/// every reply ends with the turn of the character the client drives. The
/// client attacks east when it can, or waits. B13, B20: the two characters
/// wound each other until both die, of a hit or of their blood, and a
/// stranger follows each (D9), so the run covers the deaths, the ellipses
/// and the arrivals.
#[test]
fn every_reply_of_the_test_entry_ends_with_the_turn_of_the_driven_character() {
    const MOST_COMMANDS: usize = 1_000;
    let token = ResumeToken(0);
    let hosted = Registry::with_struck_character(token).world(token);
    let second = hosted
        .striker
        .expect("the test entry has a second character");
    let Ok(mut world) = hosted.run(|controlled| controlled.world.clone()) else {
        panic!("the world of the test entry is in quarantine");
    };
    let acted = |world: &World, entity: EntityId| {
        world
            .perceived_changes()
            .iter()
            .any(|change| change.entity == entity && matches!(change.kind, SimKind::Act(_)))
    };
    let followed =
        |world: &World, character: EntityId| perception::driven(world, character) != character;
    let attack = SimAction::Attack {
        direction: Direction::East,
        aim: None,
    };
    let mut commands = 0;
    while !(followed(&world, second) && followed(&world, hosted.character)) {
        assert!(
            commands < MOST_COMMANDS,
            "no stranger followed both characters in {MOST_COMMANDS} commands"
        );
        commands += 1;
        let offered = world.offers().iter().any(|offer| offer.action == attack);
        let action = if offered {
            Action::Attack {
                direction: Direction::East,
                aim: None,
            }
        } else {
            Action::Wait
        };
        let driven = perception::driven(&world, hosted.character);

        let replies = step(&mut world, &hosted, driven, action);

        let driven = perception::driven(&world, hosted.character);
        assert!(
            matches!(replies.last(), Some(ServerMessage::Awaited { entity, .. }) if *entity == driven),
            "{replies:?}"
        );
    }
    // D6: the server drove the stranger that followed the second character,
    // so it took its turns inside the commands of the client.
    let stranger = perception::driven(&world, second);
    assert!(acted(&world, stranger), "{stranger:?} never acted");
}

/// R17, D11, issue #61: each reply carries the changes that a recount of
/// every change of the controller finds past those it held before the
/// command. In the skeleton world the character takes each of its offers
/// in turn; in the struck world it waits while the server drives the
/// striker inside each command, through deaths, ellipses and arrivals.
#[test]
fn each_reply_carries_the_changes_a_recount_finds() {
    const COMMANDS: usize = 150;
    let token = ResumeToken(1);
    for (registry, waits) in [
        (Registry::default(), false),
        (Registry::with_struck_character(token), true),
    ] {
        let hosted = registry.world(token);
        let first = hosted.character;
        let checked = hosted.run(|controlled| {
            let world = &mut controlled.world;
            for command in 0..COMMANDS {
                let driven = perception::driven(world, first);
                let offers = world.offers();
                let taken = if waits {
                    Action::Wait
                } else {
                    action::to_wire(offers[command % offers.len()].action)
                };
                let held = perception::changes_since(world, first, 0).count();

                let replies = step(world, &hosted, driven, taken);

                let recounted: Vec<_> = perception::changes_since(world, first, held).collect();
                assert_ne!(replies, [ServerMessage::Refused], "command {command}");
                assert_eq!(replies[..recounted.len()], recounted, "command {command}");
                assert!(
                    !matches!(
                        replies.get(recounted.len()),
                        Some(ServerMessage::Perceived(_))
                    ),
                    "command {command}: {replies:?}"
                );
            }
            std::iter::successors(Some(first), |&character| world.stranger_of(character)).count()
        });
        let Ok(driven) = checked else {
            panic!("the world went into quarantine");
        };
        // D6: the struck world runs through several deaths and arrivals.
        assert!(!waits || driven >= 3, "{driven} characters driven");
    }
}
