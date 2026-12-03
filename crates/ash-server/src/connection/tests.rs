use ash_core::entity::Speed;
use ash_core::tile::{Direction, TilePosition};
use ash_protocol::message::{ChangeKind, PerceivedHealth, ResumeToken};
use ash_sim::action::Action as SimAction;
use ash_sim::controller::Controller;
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
