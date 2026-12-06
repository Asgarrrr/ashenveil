use ash_core::entity::Speed;
use ash_core::tile::{Direction, TilePosition};
use ash_sim::action::Action;
use ash_sim::controller::Controller;
use ash_sim::species::Species;
use ash_sim::world::Setup;

use super::*;

/// Turns after which a fight that has not landed its next hit fails.
const STRIKE_TURNS: usize = 2_000;

/// A world whose character has acted, so it awaits a second entity that
/// another player connection controls. Returns both entities.
pub fn world_awaiting_another_player() -> (World, EntityId, EntityId) {
    let mut world = Setup::new(0, Speed::new(1));
    let character = world.awaited();
    let other = world.create_entity(
        Species::Character.parameters().with_speed(Speed::new(2)),
        TilePosition { x: 3, y: 1, z: 0 },
        Controller::Player,
    );
    let mut world = world.start();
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
        time_to_a_whole_body: 275,
    };
    assert_eq!(
        turn_to_wire(Time::new(75), EntityId::new(1), turn),
        ServerMessage::Awaited {
            time: Time::new(75),
            entity: EntityId::new(1),
            offers: Vec::new(),
            healing_time: 100,
            waiting_time: 25,
            time_to_a_whole_body: 275,
        }
    );
}

/// Seeds after which no first hit on a torso fails. B6, B25: a torso weighs
/// 7 of the 20 weights of a biped and a strike hits at 0.7, so a seed
/// serves at about one in four.
const SEEDS: u64 = 100;

/// The attacker strikes the target east of it until a hit, waiting out the
/// turns of the target. Returns the part the hit landed on (B36), or `None`
/// when no strike hits in `STRIKE_TURNS` turns.
fn strike_until_a_hit(world: &mut World, attacker: EntityId, target: EntityId) -> Option<Part> {
    for _ in 0..STRIKE_TURNS {
        if world.awaited() == target {
            assert_eq!(world.submit(Action::Wait), Ok(()));
            continue;
        }
        let seen = changes_since(world, attacker, 0).count();
        assert_eq!(world.submit(Action::attack(Direction::East)), Ok(()));
        if let Some(ServerMessage::Perceived(PerceivedChange {
            kind: ChangeKind::Act(Outcome::Hit { part, .. }),
            ..
        })) = changes_since(world, attacker, seen).next()
        {
            return Some(part);
        }
    }
    None
}

/// No WebSocket test shows a client the numbers of its own body beside the
/// signs another character reads of the same body. Here the struck
/// character reads its numbers and the striker the signs, both from the
/// server's own snapshot.
#[test]
fn a_struck_character_reads_its_own_numbers_and_shows_its_signs_to_another() {
    for seed in 0..SEEDS {
        let mut setup = Setup::new(seed, Speed::new(1));
        let attacker = setup.awaited();
        let east = TilePosition { x: 2, y: 1, z: 0 };
        let target = setup.create_entity(
            Species::Character.parameters().with_speed(Speed::new(2)),
            east,
            Controller::Player,
        );
        let mut world = setup.start();
        if strike_until_a_hit(&mut world, attacker, target) != Some(Part::Torso) {
            continue;
        }
        let health = |viewer: EntityId| match snapshot(&world, viewer) {
            ServerMessage::Snapshot(snapshot) => snapshot
                .entities
                .iter()
                .find(|perceived| perceived.entity == target)
                .map(|perceived| perceived.health),
            _ => None,
        };

        // B6, B8, B33: the torso of a biped holds 8 points and a hit takes
        // 3. The struck character reads the points of each part of its own
        // body and its blood, which no rule of this slice lowers (B22).
        let Some(PerceivedHealth::Own(own)) = health(target) else {
            panic!("seed {seed}: the struck character reads no numbers of its own")
        };
        assert_eq!(
            own.body
                .parts()
                .map(|(part, points)| (part, points.current, points.max))
                .collect::<Vec<_>>(),
            [
                (Part::Head, 4, 4),
                (Part::Eyes, 2, 2),
                (Part::Torso, 5, 8),
                (Part::RightArm, 4, 4),
                (Part::LeftArm, 4, 4),
                (Part::RightLeg, 4, 4),
                (Part::LeftLeg, 4, 4),
            ],
            "seed {seed}"
        );
        assert_eq!((own.blood, own.blood_max), (20, 20), "seed {seed}");

        // B9, B34, B35, R18: the striker reads the state of each part and
        // the condition, never a number. Twice 5 is more than 8, so the
        // torso stays unhurt; the body is no longer whole, so it shows
        // wounded (B38).
        let Some(PerceivedHealth::Sensed(sensed)) = health(attacker) else {
            panic!("seed {seed}: the striker reads no signs of the body it struck")
        };
        assert_eq!(sensed.condition, Condition::Wounded, "seed {seed}");
        assert_eq!(
            sensed
                .body
                .parts()
                .map(|(part, signs)| (part, signs.state))
                .collect::<Vec<_>>(),
            [
                (Part::Head, PartState::Unhurt),
                (Part::Eyes, PartState::Unhurt),
                (Part::Torso, PartState::Unhurt),
                (Part::RightArm, PartState::Unhurt),
                (Part::LeftArm, PartState::Unhurt),
                (Part::RightLeg, PartState::Unhurt),
                (Part::LeftLeg, PartState::Unhurt),
            ],
            "seed {seed}"
        );
        // B34: each part names the functions it carries, so the client
        // holds no table of the plans.
        assert_eq!(
            sensed
                .body
                .part(Part::Torso)
                .map(|signs| signs.carries.functions().collect::<Vec<_>>()),
            Some(vec![Function::Live, Function::Retain]),
            "seed {seed}"
        );
        return;
    }
    panic!("no first hit on a torso in {SEEDS} seeds");
}

/// B45: the striker reads whether the body it struck can strike, both ways.
/// It acts ten times faster than its target and aims at each arm until two
/// hits take it out of use (B6, B8, B26). Both arms out of use carry no
/// strike, so the body strikes nothing.
#[test]
fn the_striker_reads_whether_the_body_it_struck_can_strike() {
    let mut setup = Setup::new(0, Speed::new(10));
    let attacker = setup.awaited();
    let east = TilePosition { x: 2, y: 1, z: 0 };
    let target = setup.create_entity(Species::Character.parameters(), east, Controller::Player);
    let mut world = setup.start();
    let can_strike = |world: &World| match snapshot(world, attacker) {
        ServerMessage::Snapshot(snapshot) => {
            snapshot
                .entities
                .iter()
                .find_map(|perceived| match perceived.health {
                    PerceivedHealth::Sensed(sensed) if perceived.entity == target => {
                        Some(sensed.can_strike)
                    }
                    PerceivedHealth::Sensed(_) | PerceivedHealth::Own(_) => None,
                })
        }
        _ => None,
    };
    assert_eq!(can_strike(&world), Some(true));

    let arms = [
        SimPart::RightArm,
        SimPart::RightArm,
        SimPart::LeftArm,
        SimPart::LeftArm,
    ];
    let mut hits = 0;
    for _ in 0..STRIKE_TURNS {
        let Some(&aim) = arms.get(hits) else {
            break;
        };
        if world.awaited() == target {
            assert_eq!(world.submit(Action::Wait), Ok(()));
            continue;
        }
        let seen = changes_since(&world, attacker, 0).count();
        let aimed = Action::Attack {
            direction: Direction::East,
            aim: Some(aim),
        };
        assert_eq!(world.submit(aimed), Ok(()));
        if let Some(ServerMessage::Perceived(PerceivedChange {
            kind: ChangeKind::Act(Outcome::Hit { .. }),
            ..
        })) = changes_since(&world, attacker, seen).next()
        {
            hits += 1;
        }
    }

    assert_eq!(hits, arms.len(), "the aimed blows hit too seldom");
    assert_eq!(can_strike(&world), Some(false));
}

/// D10: the arrival reaches the wire on the tile of the stranger, x then
/// y. On the test entry the stranger always arrives on (1, 1), where no
/// swap shows. Here the first character, on the start tile, strikes the
/// victim east of it until it dies, then waits through the ellipsis
/// (D19), and the stranger takes (2, 1).
#[test]
fn the_wire_arrival_names_the_tile_of_the_stranger() {
    let mut world = Setup::new(0, Speed::new(1));
    let striker = world.awaited();
    let east = TilePosition { x: 2, y: 1, z: 0 };
    let victim = world.create_entity(Species::Character.parameters(), east, Controller::Player);
    let mut world = world.start();

    let mut turns = 0;
    while world.stranger_of(victim).is_none() {
        assert!(turns < STRIKE_TURNS, "no death in {STRIKE_TURNS} turns");
        turns += 1;
        let action = if world.awaited() == striker && world.is_embodied(victim) {
            Action::attack(Direction::East)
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
    let mut world = Setup::new(0, Speed::new(1));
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
    let mut world = world.start();

    let mut died = 0;
    for _ in 0..STRIKE_TURNS {
        died = world.snapshot(viewer).corpses.len();
        if died == 2 {
            break;
        }
        let action = match (died, world.awaited()) {
            (0, awaited) if awaited == first_striker => Action::attack(Direction::South),
            (1, awaited) if awaited == second_striker => Action::attack(Direction::East),
            _ => Action::Wait,
        };
        assert_eq!(world.submit(action), Ok(()), "{action:?}");
    }
    assert_eq!(died, 2, "no two deaths in {STRIKE_TURNS} turns");

    let ServerMessage::Snapshot(wire) = snapshot(&world, viewer) else {
        panic!("a snapshot message")
    };
    let expected: Vec<PerceivedCorpse> = world
        .snapshot(viewer)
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

/// B24: the blood marks reach the wire in the snapshot, which a reconnected
/// client and a stranger's controller replace theirs from. The target,
/// struck on the torso, bleeds from that hit for 300 (B20), and steps east
/// off its tile at its next turn, within 100.
#[test]
fn the_wire_snapshot_holds_the_blood_marks() {
    let east = TilePosition { x: 2, y: 1, z: 0 };
    let (world, viewer) = (0..SEEDS)
        .find_map(|seed| {
            let mut setup = Setup::new(seed, Speed::new(1));
            let attacker = setup.awaited();
            let target =
                setup.create_entity(Species::Character.parameters(), east, Controller::Player);
            let mut world = setup.start();
            if strike_until_a_hit(&mut world, attacker, target) != Some(Part::Torso) {
                return None;
            }
            while world.position(target) == east {
                let action = if world.awaited() == target {
                    Action::Move(Direction::East)
                } else {
                    Action::Wait
                };
                assert_eq!(world.submit(action), Ok(()), "seed {seed}: {action:?}");
            }
            Some((world, attacker))
        })
        .expect("a seed whose first hit lands on the torso");

    let ServerMessage::Snapshot(wire) = snapshot(&world, viewer) else {
        panic!("a snapshot message")
    };
    assert_eq!(wire.blood_marks, [east]);
}
