use ash_core::entity::Speed;
use ash_core::tile::{Direction, TilePosition};
use ash_protocol::message::{ChangeKind, PerceivedHealth, ResumeToken};
use ash_sim::action::Action as SimAction;
use ash_sim::controller::Controller;
use ash_sim::perception::{ChangeKind as SimKind, Outcome as SimOutcome};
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

/// A9, R18: the snapshot is for the character of the connection, also
/// when the world awaits another one. No hosted world does yet.
#[test]
fn the_greeting_gives_hit_points_to_its_character_while_the_world_awaits_another() {
    let (world, character, _) = world_awaiting_another_player();
    let received = world.perceived_changes().len();

    let greeting = report(&world, character, received, None);

    let [ServerMessage::Snapshot(snapshot)] = &greeting[..] else {
        panic!("expected a snapshot alone, got {greeting:?}");
    };
    let given: Vec<EntityId> = snapshot
        .entities
        .iter()
        .filter(|perceived| matches!(perceived.health, PerceivedHealth::HitPoints { .. }))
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
            SimAction::Attack(Direction::West)
        } else {
            SimAction::Wait
        };
        assert_eq!(world.submit(action), Ok(()), "{action:?}");
    }
    assert!(!world.is_embodied(character), "the character lives");
    assert_eq!(world.awaited(), striker);

    let greeting = report(&world, character, 0, None);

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
/// client attacks east when it can, or waits. On token 0, seed 0, the
/// second character and its first stranger die within `MOST_COMMANDS`; if
/// a change of the draws breaks that, take another token: the claim stands.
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
    let struck = |world: &World, striker: EntityId| {
        world.perceived_changes().iter().any(|change| {
            change.entity == striker
                && matches!(
                    change.kind,
                    SimKind::Act(SimOutcome::Hit(_) | SimOutcome::Missed(_))
                )
        })
    };
    let strangers = |world: &World| -> Vec<EntityId> {
        std::iter::successors(world.stranger_of(second), |&stranger| {
            world.stranger_of(stranger)
        })
        .collect()
    };
    let attack = SimAction::Attack(Direction::East);
    let mut commands = 0;
    while !strangers(&world)
        .get(1)
        .is_some_and(|&stranger| struck(&world, stranger))
    {
        assert!(
            commands < MOST_COMMANDS,
            "no second stranger of {second:?} struck in {MOST_COMMANDS} commands"
        );
        commands += 1;
        let offered = world.offers().iter().any(|offer| offer.action == attack);
        let action = if offered {
            Action::Attack(Direction::East)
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
    for stranger in strangers(&world) {
        assert!(struck(&world, stranger), "{stranger:?} never struck");
    }
}
