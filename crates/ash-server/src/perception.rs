//! What the controller of a character learns, as protocol messages: the
//! perception `ash_sim::perception` computes (R15 to R18), translated.

use ash_core::entity::EntityId;
use ash_core::time::Time;
use ash_protocol::message::{
    ChangeKind, Condition, Died, Disposition, Offer, Outcome, PerceivedChange, PerceivedCorpse,
    PerceivedEntity, PerceivedHealth, ServerMessage, Snapshot,
};
use ash_sim::combat::Condition as SimCondition;
use ash_sim::controller::Disposition as SimDisposition;
use ash_sim::death::Died as SimDied;
use ash_sim::perception::{
    self, ChangeKind as SimKind, Outcome as SimOutcome, PerceivedChange as SimChange,
    PerceivedHealth as SimHealth, Turn,
};
use ash_sim::world::World;

use crate::action;

/// R16: what `character` perceives, as a protocol message. Hit points for
/// `character` alone (A9): every other entity shows a condition (A10). Every
/// corpse shows what died, and the dead entity when `character` recognizes
/// it (D4).
pub fn snapshot(world: &World, character: EntityId) -> ServerMessage {
    let snapshot = perception::snapshot(world, character);
    ServerMessage::Snapshot(Snapshot {
        time: snapshot.time,
        width: snapshot.width,
        terrain: snapshot.terrain,
        entities: snapshot
            .entities
            .into_iter()
            .map(|perceived| PerceivedEntity {
                entity: perceived.entity,
                position: perceived.position,
                disposition: perceived.disposition.map(disposition_to_wire),
                health: health_to_wire(perceived.health),
            })
            .collect(),
        corpses: snapshot
            .corpses
            .into_iter()
            .map(|corpse| PerceivedCorpse {
                position: corpse.position,
                died: died_to_wire(corpse.died),
                entity: corpse.entity,
            })
            .collect(),
    })
}

/// R9, H7, H10: the turn of `character`, with its healing numbers, for its
/// controller only (R18).
pub fn awaited(world: &World, character: EntityId) -> Option<ServerMessage> {
    perception::turn(world, character).map(|turn| turn_to_wire(world.clock(), character, turn))
}

fn turn_to_wire(time: Time, character: EntityId, turn: Turn) -> ServerMessage {
    ServerMessage::Awaited {
        time,
        entity: character,
        offers: turn
            .offers
            .into_iter()
            .map(|offer| Offer {
                action: action::to_wire(offer.action),
                cost: offer.cost,
            })
            .collect(),
        healing_time: turn.healing_time,
        waiting_time: turn.waiting_time,
        time_to_full_hit_points: turn.time_to_full_hit_points,
    }
}

/// D6: the character the controller of `first` drives now: `first`, or the
/// last stranger that followed it.
pub fn driven(world: &World, first: EntityId) -> EntityId {
    let mut character = first;
    while let Some(stranger) = world.stranger_of(character) {
        character = stranger;
    }
    character
}

/// R17, D11: the changes the controller of `first` perceived after the
/// first `seen`: those of each character it drove, in turn, in the order
/// they happened.
pub fn changes_since(
    world: &World,
    first: EntityId,
    seen: usize,
) -> impl Iterator<Item = ServerMessage> + '_ {
    std::iter::successors(Some(first), |&character| world.stranger_of(character))
        .flat_map(|character| world.perceived_changes_of(character))
        .skip(seen)
        .map(|change| ServerMessage::Perceived(change_to_wire(change)))
}

fn change_to_wire(change: SimChange) -> PerceivedChange {
    PerceivedChange {
        time: change.time,
        entity: change.entity,
        kind: match change.kind {
            SimKind::Act(outcome) => ChangeKind::Act(outcome_to_wire(outcome)),
            SimKind::Death => ChangeKind::Death,
            SimKind::Condition(condition) => ChangeKind::Condition(condition_to_wire(condition)),
            SimKind::Disposition { disposition, .. } => {
                ChangeKind::Disposition(disposition_to_wire(disposition))
            }
            SimKind::Arrival(position) => ChangeKind::Arrival(position),
            SimKind::HitPoints { current, max } => ChangeKind::HitPoints { current, max },
        },
    }
}

fn outcome_to_wire(outcome: SimOutcome) -> Outcome {
    match outcome {
        SimOutcome::Stepped(direction) => Outcome::Stepped(direction),
        SimOutcome::Waited => Outcome::Waited,
        SimOutcome::Bumped(target) => Outcome::Bumped(target),
        SimOutcome::Hit(target) => Outcome::Hit(target),
        SimOutcome::Missed(target) => Outcome::Missed(target),
    }
}

fn health_to_wire(health: SimHealth) -> PerceivedHealth {
    match health {
        SimHealth::HitPoints { current, max } => PerceivedHealth::HitPoints { current, max },
        SimHealth::Condition(condition) => PerceivedHealth::Condition(condition_to_wire(condition)),
    }
}

fn condition_to_wire(condition: SimCondition) -> Condition {
    match condition {
        SimCondition::Unhurt => Condition::Unhurt,
        SimCondition::Wounded => Condition::Wounded,
        SimCondition::BadlyWounded => Condition::BadlyWounded,
        SimCondition::Dying => Condition::Dying,
    }
}

fn died_to_wire(died: SimDied) -> Died {
    match died {
        SimDied::Character => Died::Character,
        SimDied::Creature => Died::Creature,
    }
}

fn disposition_to_wire(disposition: SimDisposition) -> Disposition {
    match disposition {
        SimDisposition::Hostile => Disposition::Hostile,
        SimDisposition::Neutral => Disposition::Neutral,
    }
}

#[cfg(test)]
pub mod tests {
    use ash_core::entity::Speed;
    use ash_core::tile::{Direction, TilePosition};
    use ash_sim::action::Action;
    use ash_sim::controller::Controller;
    use ash_sim::species::Species;

    use super::*;

    /// Turns after which a fight that has not landed its next hit fails.
    const STRIKE_TURNS: usize = 2_000;

    /// A world whose character has acted, so it awaits a second entity that
    /// another player connection controls. Returns both entities.
    pub fn world_awaiting_another_player() -> (World, EntityId, EntityId) {
        let mut world = World::new(0, Speed::new(1));
        let character = world.awaited();
        let other = world.create_entity(
            Species::Character.parameters().with_speed(Speed::new(2)),
            TilePosition { x: 3, y: 1, z: 0 },
            Controller::Player,
        );
        assert_eq!(world.submit(Action::Wait), Ok(()));
        assert_eq!(world.awaited(), other);
        (world, character, other)
    }

    #[test]
    fn the_turn_of_another_entity_never_reaches_this_controller() {
        let (world, character, other) = world_awaiting_another_player();
        assert_eq!(awaited(&world, character), None);
        assert!(matches!(
            awaited(&world, other),
            Some(ServerMessage::Awaited { entity, .. }) if entity == other
        ));
    }

    /// H7: a turn goes out with the healing numbers it carries. Every
    /// character of a world has a healing time of 1000 (H2), so this turn
    /// is built by hand, with the numbers of a creature.
    #[test]
    fn a_turn_goes_out_with_its_own_healing_numbers() {
        let turn = Turn {
            offers: Vec::new(),
            healing_time: 100,
            waiting_time: 25,
            time_to_full_hit_points: 275,
        };
        assert_eq!(
            turn_to_wire(Time::new(75), EntityId::new(1), turn),
            ServerMessage::Awaited {
                time: Time::new(75),
                entity: EntityId::new(1),
                offers: Vec::new(),
                healing_time: 100,
                waiting_time: 25,
                time_to_full_hit_points: 275,
            }
        );
    }

    /// No WebSocket test shows a client every condition of another entity: a
    /// creature dies before it is badly wounded (A7), and a client's own
    /// struck character shows its hit points instead (A9). Here the striker
    /// perceives every condition of the struck character.
    #[test]
    fn a_struck_character_gets_its_hit_points_and_shows_each_condition_to_another() {
        let mut world = World::new(0, Speed::new(1));
        let attacker = world.awaited();
        let east = TilePosition { x: 2, y: 1, z: 0 };
        let target = world.create_entity(
            Species::Character.parameters().with_speed(Speed::new(2)),
            east,
            Controller::Player,
        );
        let health = |world: &World, viewer: EntityId| match snapshot(world, viewer) {
            ServerMessage::Snapshot(snapshot) => snapshot
                .entities
                .iter()
                .find(|perceived| perceived.entity == target)
                .map(|perceived| perceived.health),
            _ => None,
        };

        // A6, A7, A10: 10 hit points, less 3 at each hit.
        let hits = [
            (7, Condition::Wounded),
            (4, Condition::BadlyWounded),
            (1, Condition::Dying),
        ];
        for (left, condition) in hits {
            // The attacker strikes until a hit, which changes the condition.
            let mut turns = 0;
            let changed = loop {
                assert!(
                    turns < STRIKE_TURNS,
                    "no hit leaves {left} hit points in {STRIKE_TURNS} turns"
                );
                turns += 1;
                if world.awaited() == target {
                    assert_eq!(world.submit(Action::Wait), Ok(()));
                    continue;
                }
                let (time, seen) = (world.clock(), changes_since(&world, attacker, 0).count());
                assert_eq!(world.submit(Action::Attack(Direction::East)), Ok(()));
                if let [_, ServerMessage::Perceived(change)] =
                    changes_since(&world, attacker, seen).collect::<Vec<_>>()[..]
                {
                    break (time, change);
                }
            };
            assert_eq!(
                changed.1,
                PerceivedChange {
                    time: changed.0,
                    entity: target,
                    kind: ChangeKind::Condition(condition),
                }
            );
            assert_eq!(
                health(&world, target),
                Some(PerceivedHealth::HitPoints {
                    current: left,
                    max: 10,
                })
            );
            assert_eq!(
                health(&world, attacker),
                Some(PerceivedHealth::Condition(condition))
            );
        }
    }

    /// D10: the arrival reaches the wire on the tile of the stranger, x then
    /// y. On the test entry the stranger always arrives on (1, 1), where no
    /// swap shows. Here the first character, on the start tile, strikes the
    /// victim east of it until it dies, then waits through the ellipsis
    /// (D19), and the stranger takes (2, 1).
    #[test]
    fn the_wire_arrival_names_the_tile_of_the_stranger() {
        let mut world = World::new(0, Speed::new(1));
        let striker = world.awaited();
        let east = TilePosition { x: 2, y: 1, z: 0 };
        let victim = world.create_entity(Species::Character.parameters(), east, Controller::Player);

        let mut turns = 0;
        while world.stranger_of(victim).is_none() {
            assert!(turns < STRIKE_TURNS, "no death in {STRIKE_TURNS} turns");
            turns += 1;
            let action = if world.awaited() == striker && world.is_embodied(victim) {
                Action::Attack(Direction::East)
            } else {
                Action::Wait
            };
            assert_eq!(world.submit(action), Ok(()), "{action:?}");
        }

        let stranger = world.stranger_of(victim).expect("the loop ended on it");
        assert_eq!(world.position(stranger), east);
        let time = world.clock();
        assert_eq!(
            changes_since(&world, striker, 0).last(),
            Some(ServerMessage::Perceived(PerceivedChange {
                time,
                entity: stranger,
                kind: ChangeKind::Arrival(east),
            }))
        );
    }

    /// D2: the corpses reach the wire in the order of the deaths. The two
    /// victims are characters, so they never move nor strike back: a striker
    /// north of the one at (7, 4), then one west of the one at (5, 3),
    /// strikes until it dies. No creature acts, whatever the seed.
    #[test]
    fn the_wire_snapshot_keeps_the_corpses_in_the_order_of_the_deaths() {
        let mut world = World::new(0, Speed::new(1));
        let viewer = world.awaited();
        let at = |x, y| TilePosition { x, y, z: 0 };
        // Created first, the second victim has the lower id.
        world.create_entity(
            Species::Character.parameters(),
            at(5, 3),
            Controller::Player,
        );
        let second_striker = world.create_entity(
            Species::Character.parameters(),
            at(4, 3),
            Controller::Player,
        );
        let first_striker = world.create_entity(
            Species::Character.parameters(),
            at(7, 3),
            Controller::Player,
        );
        world.create_entity(
            Species::Character.parameters(),
            at(7, 4),
            Controller::Player,
        );

        let mut died = 0;
        for _ in 0..STRIKE_TURNS {
            died = perception::snapshot(&world, viewer).corpses.len();
            if died == 2 {
                break;
            }
            let action = match (died, world.awaited()) {
                (0, awaited) if awaited == first_striker => Action::Attack(Direction::South),
                (1, awaited) if awaited == second_striker => Action::Attack(Direction::East),
                _ => Action::Wait,
            };
            assert_eq!(world.submit(action), Ok(()), "{action:?}");
        }
        assert_eq!(died, 2, "no two deaths in {STRIKE_TURNS} turns");

        let ServerMessage::Snapshot(wire) = snapshot(&world, viewer) else {
            panic!("a snapshot message")
        };
        let expected: Vec<PerceivedCorpse> = perception::snapshot(&world, viewer)
            .corpses
            .into_iter()
            .map(|corpse| PerceivedCorpse {
                position: corpse.position,
                died: died_to_wire(corpse.died),
                entity: corpse.entity,
            })
            .collect();
        assert_eq!(wire.corpses, expected);
    }
}
