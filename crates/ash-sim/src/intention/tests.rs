use core::num::NonZeroU64;
use core::ops::Range;

use ash_core::draw;
use ash_core::entity::Speed;
use ash_core::tile::Direction;

use super::*;
use crate::action::Action;
use crate::belief::Belief;
use crate::controller::{self, Choice, Controller};
use crate::map::Map;
use crate::perception::Outcome;
use crate::regard::{Duration, MemoryOfAHarm};
use crate::species::Parameters;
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
            answer: Answer::Attack,
            target_species: Species::Character,
        })
    );
}

/// C18, C20, C31: a target the creature senses again is not lost, however
/// old its belief. The being hostile by nature at (22, 9) sees the
/// character at (28, 9), 6 moves away, at zero; the character, at speed 2,
/// waits, walks down the column x 28, out of its sight, and hides, while the
/// creature walks to (28, 9). It searches there at 600, by a wait on these
/// seeds. At its turn at 650 its belief is 650 old, and the character stands
/// in its sight again: at (28, 17), 8 moves away, past the enter value and
/// at the exit value, or at (28, 14), 5 moves away. Either way it keeps its
/// intention, begun at zero, and stays hostile, and its belief takes the
/// tile of the character and the time 650.
#[test]
fn a_creature_that_senses_its_target_again_keeps_its_intention_and_renews_its_belief_past_its_patience()
 {
    let at = |x, y| TilePosition { x, y, z: 0 };
    let south = |from: u64, to: u64| (from..=to).step_by(50);
    // Down to (28, 18), west into the corridor of row 18, back east at 575
    // and north to (28, 17) at 625.
    let far: Vec<(u64, Direction)> = south(25, 425)
        .map(|time| (time, Direction::South))
        .chain([
            (475, Direction::West),
            (575, Direction::East),
            (625, Direction::North),
        ])
        .collect();
    // Down to (28, 14), west into the opening of the inner room, back east
    // to (28, 14) at 625.
    let near: Vec<(u64, Direction)> = south(25, 225)
        .map(|time| (time, Direction::South))
        .chain([(275, Direction::West), (625, Direction::East)])
        .collect();
    // At (28, 9) the roam picks among the wait and the moves south and
    // west, in that order (R14).
    let three = NonZeroU64::new(3).expect("3 is not zero");
    for (path, seen) in [(far, at(28, 17)), (near, at(28, 14))] {
        for seed in (0..64)
            .filter(|&seed| {
                let creature = EntityId::new(2);
                draw::below(draw::draw(seed, Purpose::Roam, creature, 0), three) == 0
            })
            .take(4)
        {
            let mut world = World::new(seed, Speed::new(1));
            let fast = Species::Character.parameters().with_speed(Speed::new(2));
            let character = world.create_entity(fast, at(28, 9), Controller::Player);
            let hostile = Species::BeingHostileByNature.parameters();
            let creature = world.create_entity(hostile, at(22, 9), Controller::Simulation);
            assert_eq!(creature, EntityId::new(2));
            let acts = |world: &World| {
                world
                    .perceived_changes()
                    .iter()
                    .filter(|change| change.entity == creature)
                    .filter(|change| matches!(change.kind, ChangeKind::Act(_)))
                    .count()
            };

            let play_until = |world: &mut World, turns: usize| {
                while acts(world) < turns {
                    let time = world.clock().units();
                    let step = path.iter().find(|&&(at, _)| at == time);
                    let action = match step {
                        Some(&(_, direction)) if world.awaited() == character => {
                            Action::Move(direction)
                        }
                        _ => Action::Wait,
                    };
                    assert_eq!(world.submit(action), Ok(()), "seed {seed}: {action:?}");
                }
            };

            // The search at 600: one roam, a wait.
            play_until(&mut world, 7);
            assert_eq!(world.position(creature), at(28, 9), "seed {seed}");
            assert_eq!(world.draw_count(creature, Purpose::Roam), 1, "seed {seed}");

            play_until(&mut world, 8);
            let renewed = world
                .perceived_changes()
                .iter()
                .rfind(|change| change.entity == creature)
                .map(|change| change.time);
            assert_eq!(renewed, Some(Time::new(650)), "seed {seed}");
            assert_eq!(world.position(character), seen, "seed {seed}");
            assert_eq!(
                world.store().own_state(creature).belief(),
                Some(Belief {
                    tile: seen,
                    time: Time::new(650),
                    target_died: false,
                }),
                "seed {seed}: {seen:?}"
            );
            assert_eq!(
                world.store().own_state(creature).intention(),
                Some(Intention {
                    drive: Drive::AnswerAThreat,
                    target: character,
                    began: Time::ZERO,
                    answer: Answer::Attack,
                    target_species: Species::Character,
                }),
                "seed {seed}: {seen:?}"
            );
            let dispositions: Vec<(u64, Disposition)> = world
                .perceived_changes()
                .iter()
                .filter_map(|change| match change.kind {
                    ChangeKind::Disposition { disposition, .. } => {
                        Some((change.time.units(), disposition))
                    }
                    _ => None,
                })
                .collect();
            assert_eq!(
                dispositions,
                [(0, Disposition::Hostile)],
                "seed {seed}: {seen:?}"
            );
        }
    }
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
                answer: Answer::Attack,
                target_species: Species::NeutralCreature,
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
            [0, 1, 0, 0, 0, 0],
            "seed {seed}"
        );
    }
}

/// C23, C25: a threat across a wall corner counts its moves, never 1. The
/// walls at (5, 2) and (6, 3) stand around the neutral creature at (6, 2).
/// The threat at (7, 3) stands 2 moves away and the threat at (5, 3) 6
/// moves away: no move joins either tile to its own, so neither is
/// adjacent (#37). Both stand past the enter value 1 of its critical
/// distance, so it attacks neither. The threat at (7, 3) alone stands in its
/// band, at the enter value 3 of its alert distance or less: it warns that
/// one, and draws no target (C25, spec 0005, S6).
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
        let warned = world.create_entity(neutral, at(7, 3), Controller::Simulation);
        assert_eq!(world.submit(Action::Wait), Ok(()));

        let intention = world.store().own_state(creature).intention();
        let answer = intention.map(|intention| (intention.target, intention.answer));
        assert_eq!(answer, Some((warned, Answer::Warn)), "seed {seed}");
        // It took one turn, and warned: no draw.
        assert_eq!(
            (
                world.draw_count(creature, Purpose::Target),
                world.draw_count(creature, Purpose::Roam)
            ),
            (0, 0),
            "seed {seed}"
        );
    }
}

/// C4, C28: a kept warn keeps the time it began. The character on (7, 3)
/// stands across the wall corner of (6, 3) from the wary creature on
/// (6, 2): 2 moves away (#37), in its band and out of its critical zone.
/// The creature warns it at zero, then at 25: its intention keeps the time
/// zero.
#[test]
fn a_kept_warn_keeps_the_time_it_began() {
    let at = |x, y| TilePosition { x, y, z: 0 };
    let mut world = World::new(0, Speed::new(1));
    let character = world.create_entity(
        Species::Character.parameters(),
        at(7, 3),
        Controller::Player,
    );
    let wary = Species::NeutralCreature
        .parameters()
        .with_regard(Species::Character, Regard::Threat);
    let creature = world.create_entity(wary, at(6, 2), Controller::Simulation);
    // The watcher and the character wait at zero.
    for _ in 0..2 {
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }

    let warns = world
        .perceived_changes()
        .iter()
        .filter(|change| change.entity == creature)
        .filter(|change| change.kind == ChangeKind::Act(Outcome::Warned(character)))
        .count();
    assert!(warns >= 2, "{warns} warns");
    assert_eq!(
        world.store().own_state(creature).intention(),
        Some(Intention {
            drive: Drive::AnswerAThreat,
            target: character,
            began: Time::ZERO,
            answer: Answer::Warn,
            target_species: Species::Character,
        })
    );
}

/// C5, C6: when the target changes, the write of the intention comes first,
/// then the change toward the old target, then the change toward the new
/// one, whatever the answers. The wary creature on (6, 2) warns `old` on
/// (7, 3), 2 moves away across the wall corner of (6, 3) (#37). `new` on
/// (10, 2) stands 4 moves away or more. Its next intention is to warn `new`,
/// or to attack it.
#[test]
fn a_new_target_turns_the_old_one_neutral_then_the_new_one_warning_or_hostile() {
    let at = |x, y| TilePosition { x, y, z: 0 };
    let mut world = World::new(0, Speed::new(1));
    let character = Species::Character.parameters();
    let old = world.create_entity(character, at(7, 3), Controller::Player);
    let new = world.create_entity(character, at(10, 2), Controller::Player);
    let wary = Species::NeutralCreature
        .parameters()
        .with_regard(Species::Character, Regard::Threat);
    let creature = world.create_entity(wary, at(6, 2), Controller::Simulation);
    let warns_old = |world: &World| {
        world
            .store()
            .own_state(creature)
            .intention()
            .map(|intention| (intention.target, intention.answer))
            == Some((old, Answer::Warn))
    };
    for _ in 0..8 {
        if warns_old(&world) {
            break;
        }
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
    assert!(warns_old(&world));

    for (answer, disposition) in [
        (Answer::Warn, Disposition::Warning),
        (Answer::Attack, Disposition::Hostile),
    ] {
        let chosen = Intention {
            drive: Drive::AnswerAThreat,
            target: new,
            began: world.clock(),
            answer,
            target_species: Species::Character,
        };
        let effects = written(world.store(), creature, Some(chosen));

        assert!(
            matches!(effects.first(), Some(Effect::Intend { intention, .. })
                if *intention == Some(chosen)),
            "{answer:?}"
        );
        let changes: Vec<ChangeKind> = effects
            .iter()
            .filter_map(|effect| match effect {
                Effect::Perceive(change) => Some(change.kind),
                _ => None,
            })
            .collect();
        assert_eq!(
            changes,
            [
                ChangeKind::Disposition {
                    toward: old,
                    disposition: Disposition::Neutral,
                },
                ChangeKind::Disposition {
                    toward: new,
                    disposition,
                },
            ],
            "{answer:?}"
        );
    }
}

/// C33, spec 0005 S7, amendment 8: the count of a give-up time of 800 runs
/// from the later of the start of the intention and the last attack of the
/// creature. An attack before the intention began does not shorten it; an
/// attack after it began starts it again.
#[test]
fn a_pursuit_is_fruitless_past_the_give_up_time_from_the_later_of_its_start_and_the_last_attack() {
    let parameters = Species::BeingHostileByNature.parameters();
    for (began, last_attack, kept, fruitless_at) in
        [(1_000, 500, 1_800, 1_900), (0, 500, 1_300, 1_400)]
    {
        let intention = Intention {
            drive: Drive::AnswerAThreat,
            target: EntityId::new(1),
            began: Time::new(began),
            answer: Answer::Attack,
            target_species: Species::Character,
        };
        let own_state = OwnState::new(
            &parameters,
            &[],
            Some(intention),
            None,
            Some(Time::new(last_attack)),
            &[],
            // B15: the creatures of these tests have whole jaws, so they
            // strike.
            true,
        );
        let at = |now| fruitless(&own_state, intention, Time::new(now));

        assert!(!at(kept), "began {began}, last attack {last_attack}");
        assert!(at(fruitless_at), "began {began}, last attack {last_attack}");
    }
}

/// C33, spec 0005 S7, amendment 11: a give-up adds its target to the
/// ignored entities once. The being hostile by nature on (13, 6), with a
/// give-up time of 50 that the test authors (C2), targets the character
/// 2 moves away at 0 and gives it up at its turn at 100.
#[test]
fn a_give_up_adds_its_target_to_the_ignored_entities_once() {
    let at = |x| TilePosition { x, y: 6, z: 0 };
    for seed in 0..16 {
        let mut world = World::new(seed, Speed::new(1));
        let character =
            world.create_entity(Species::Character.parameters(), at(15), Controller::Player);
        let creature = world.create_entity(
            Species::BeingHostileByNature
                .parameters()
                .with_give_up_time(50),
            at(13),
            Controller::Simulation,
        );
        while world.clock() < Time::new(200) {
            assert_eq!(world.submit(Action::Wait), Ok(()));
        }

        let own_state = world.store().own_state(creature);
        assert_eq!(own_state.intention(), None, "seed {seed}");
        assert_eq!(own_state.ignored(), [character], "seed {seed}");
    }
}

/// C13, C31, C33, spec 0005, S8, amendment 7: the end by forgetting comes
/// before the give-up, and the creature does not ignore its target. A being
/// hostile by nature, authored to regard the characters as indifferent and
/// to forget a harm after 800, its give-up time (C2), holds at 900 an
/// intention to attack begun at 0 toward the character 2 moves away, in its
/// sight, with a memory of a harm by the characters at 0. Both ends hold at
/// 900. A memory that never fades leaves the give-up alone: it ignores the
/// character.
#[test]
fn a_creature_that_forgets_at_the_turn_of_its_give_up_ignores_nothing() {
    let at = |x| TilePosition { x, y: 6, z: 0 };
    let mut world = World::new(0, Speed::new(1));
    let character =
        world.create_entity(Species::Character.parameters(), at(15), Controller::Player);
    let indifferent = Species::BeingHostileByNature
        .parameters()
        .with_regard(Species::Character, Regard::Indifferent);
    let creature = world.create_entity(indifferent, at(13), Controller::Player);
    while world.clock() < Time::new(900) {
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
    let memories = [MemoryOfAHarm {
        species: Species::Character,
        time: Time::ZERO,
    }];
    let intention = Intention {
        drive: Drive::AnswerAThreat,
        target: character,
        began: Time::ZERO,
        answer: Answer::Attack,
        target_species: Species::Character,
    };
    let belief = Belief {
        tile: at(15),
        time: Time::new(800),
        target_died: false,
    };
    let perception = Perception::of(world.store(), creature);
    let offers = world.offers_of(creature);

    for (memory_duration, ignores) in [
        (Duration::TimeUnits(800), Vec::new()),
        (Duration::NeverFades, alloc::vec![character]),
    ] {
        let parameters = Parameters {
            memory_duration,
            ..indifferent
        };
        let own_state = OwnState::new(
            &parameters,
            &memories,
            Some(intention),
            Some(belief),
            None,
            &[],
            true,
        );
        let mut ignored = Vec::new();

        let chosen = answer_a_threat(
            &perception,
            &own_state,
            &mut ignored,
            &mut Draws::of_unit_test(0, creature),
            &offers,
        );

        assert_eq!(chosen, None, "{memory_duration:?}");
        assert_eq!(ignored, ignores, "{memory_duration:?}");
    }
}

/// C13, C31, C32, spec 0005, S8, amendment 7: the creature chooses again at
/// the turn it forgets. A neutral creature, authored to regard its own
/// species as a threat and to forget a harm after 800 (C2), holds at 900 an
/// intention to warn begun at 0 toward the character 2 moves away, with a
/// memory of a harm by the characters at 0. Another neutral creature stands
/// 3 moves away, in its band: the creature warns it at that turn.
#[test]
fn a_creature_that_forgets_its_target_warns_another_threat_in_its_band_at_that_turn() {
    let at = |x| TilePosition { x, y: 6, z: 0 };
    let mut world = World::new(0, Speed::new(1));
    let character =
        world.create_entity(Species::Character.parameters(), at(15), Controller::Player);
    let wary = Species::NeutralCreature
        .parameters()
        .with_regard(Species::NeutralCreature, Regard::Threat);
    let creature = world.create_entity(wary, at(13), Controller::Player);
    let other = world.create_entity(
        Species::NeutralCreature.parameters(),
        at(10),
        Controller::Player,
    );
    while world.clock() < Time::new(900) {
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
    let now = world.clock();
    let memories = [MemoryOfAHarm {
        species: Species::Character,
        time: Time::ZERO,
    }];
    let intention = Intention {
        drive: Drive::AnswerAThreat,
        target: character,
        began: Time::ZERO,
        answer: Answer::Warn,
        target_species: Species::Character,
    };
    let belief = Belief {
        tile: at(15),
        time: now,
        target_died: false,
    };
    let parameters = Parameters {
        memory_duration: Duration::TimeUnits(800),
        ..wary
    };
    let own_state = OwnState::new(
        &parameters,
        &memories,
        Some(intention),
        Some(belief),
        None,
        &[],
        true,
    );

    let chosen = answer_a_threat(
        &Perception::of(world.store(), creature),
        &own_state,
        &mut Vec::new(),
        &mut Draws::of_unit_test(0, creature),
        &world.offers_of(creature),
    );

    assert_eq!(
        chosen,
        Some((
            Action::Warn(other),
            Intention {
                drive: Drive::AnswerAThreat,
                target: other,
                began: now,
                answer: Answer::Warn,
                target_species: Species::NeutralCreature,
            }
        ))
    );
}

/// The world where a being hostile by nature with `parameters` stands on
/// (13, 6) under a player connection, so the test chooses for it. `target`
/// waits on `tile`. `other` waits on (12, 6), next to the creature, and at
/// 100 acts as `other_at_100` says. The world then awaits the creature at
/// 100, with the contact of that act.
fn struck_by_another(
    parameters: Parameters,
    tile: TilePosition,
    other_at_100: Action,
) -> (World, EntityId, EntityId, EntityId) {
    let mut world = World::new(0, Speed::new(1));
    let character = Species::Character.parameters();
    let target = world.create_entity(character, tile, Controller::Player);
    let other = world.create_entity(
        character,
        TilePosition { x: 12, y: 6, z: 0 },
        Controller::Player,
    );
    let creature = world.create_entity(
        parameters,
        TilePosition { x: 13, y: 6, z: 0 },
        Controller::Player,
    );
    while !(world.clock() == Time::new(100) && world.awaited() == other) {
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
    assert_eq!(world.submit(other_at_100), Ok(()));
    assert_eq!(world.awaited(), creature);
    (world, creature, target, other)
}

/// The intention to attack `target` begun at zero.
fn attacking(target: EntityId) -> Intention {
    Intention {
        drive: Drive::AnswerAThreat,
        target,
        began: Time::ZERO,
        answer: Answer::Attack,
        target_species: Species::Character,
    }
}

/// The choice of the creature of `struck_by_another` at 100, as if it held
/// the intention to attack `target` begun at zero, with its belief of
/// `target` on `tile` at 100 and `ignored`, and the draw indices it
/// consumed for the purpose step.
fn chosen_at_100(
    world: &World,
    parameters: &Parameters,
    creature: EntityId,
    (target, tile): (EntityId, TilePosition),
    ignored: &[EntityId],
) -> (Choice, Range<u64>) {
    let belief = Belief {
        tile,
        time: world.clock(),
        target_died: false,
    };
    let own_state = OwnState::new(
        parameters,
        &[],
        Some(attacking(target)),
        Some(belief),
        None,
        ignored,
        true,
    );
    let mut draws = Draws::of_unit_test(0, creature);
    let choice = controller::choose(
        &Perception::of(world.store(), creature),
        &own_state,
        &mut draws,
        &world.offers_of(creature),
    );
    let steps = draws
        .consumed()
        .find(|&(purpose, _)| purpose == Purpose::Step)
        .map(|(_, consumed)| consumed);
    (choice, steps.expect("every purpose has a range"))
}

/// The tile of the target in the tests of a take: 2 moves from the
/// creature on (13, 6), in its sight, with two shortest steps to it, so a
/// pursuit draws for the purpose step.
const TWO_STEPS_AWAY: TilePosition = TilePosition { x: 15, y: 5, z: 0 };

/// C28, C32, C33: a take ends the intention, and the creature forms one at
/// that turn. Its count of C33 starts at that turn.
#[test]
fn the_intention_that_a_take_forms_begins_at_the_turn_of_the_take() {
    let parameters = Species::BeingHostileByNature.parameters();
    let (world, creature, target, other) =
        struck_by_another(parameters, TWO_STEPS_AWAY, Action::attack(Direction::East));

    let (choice, _) = chosen_at_100(&world, &parameters, creature, (target, TWO_STEPS_AWAY), &[]);

    assert_eq!(
        choice.intention,
        Some(Intention {
            began: Time::new(100),
            ..attacking(other)
        })
    );
}

/// C27, C33: the ignoring of an entity that struck the creature ends before
/// the rule of the intention. It takes the target, in the same zone, which
/// did not strike.
#[test]
fn an_ignored_entity_that_struck_takes_the_target_from_one_in_the_same_zone_that_did_not() {
    let parameters = Species::BeingHostileByNature.parameters();
    let (world, creature, target, other) =
        struck_by_another(parameters, TWO_STEPS_AWAY, Action::attack(Direction::East));

    let (choice, _) = chosen_at_100(
        &world,
        &parameters,
        creature,
        (target, TWO_STEPS_AWAY),
        &[other],
    );

    assert_eq!(
        choice.intention.map(|intention| intention.target),
        Some(other)
    );
    assert_eq!(choice.ignored, []);
}

/// ADR 0006, clause 4: a take ends the intention before its pursuit draws.
/// Kept, the pursuit draws one step toward the target; taken, no step.
#[test]
fn a_take_draws_nothing_for_the_purpose_step() {
    let parameters = Species::BeingHostileByNature.parameters();
    for (other_at_100, steps) in [
        (Action::Wait, 0..1),
        (Action::attack(Direction::East), 0..0),
    ] {
        let (world, creature, target, _) =
            struck_by_another(parameters, TWO_STEPS_AWAY, other_at_100);

        let (_, consumed) =
            chosen_at_100(&world, &parameters, creature, (target, TWO_STEPS_AWAY), &[]);

        assert_eq!(consumed, steps, "{other_at_100:?}");
    }
}

/// C27: a bump is no strike. `other` bumps the creature from 1 move away,
/// nearer than the target: the creature keeps its target and pursues it.
#[test]
fn a_bump_does_not_take_the_target() {
    let parameters = Species::BeingHostileByNature.parameters();
    let (world, creature, target, other) =
        struck_by_another(parameters, TWO_STEPS_AWAY, Action::Move(Direction::East));
    let perception = Perception::of(world.store(), creature);
    assert_eq!(perception.contact(other), Some(ContactKind::Bump));

    let (choice, _) = chosen_at_100(&world, &parameters, creature, (target, TWO_STEPS_AWAY), &[]);

    assert_eq!(choice.intention, Some(attacking(target)));
    assert!(
        matches!(choice.action, Action::Move(_)),
        "{:?}",
        choice.action
    );
}

/// Spec 0007, reading 1: at 100 the pursuit is fruitless, with a give-up
/// time of 50 that the test authors (C2), and `other` struck. The give-up
/// comes first: the creature ignores its old target, then answers `other`.
#[test]
fn a_fruitless_pursuit_ignores_its_target_at_the_turn_another_threat_is_more_urgent() {
    let parameters = Species::BeingHostileByNature
        .parameters()
        .with_give_up_time(50);
    let (world, creature, target, other) =
        struck_by_another(parameters, TWO_STEPS_AWAY, Action::attack(Direction::East));

    let (choice, _) = chosen_at_100(&world, &parameters, creature, (target, TWO_STEPS_AWAY), &[]);

    assert_eq!(choice.ignored, [target]);
    assert_eq!(
        choice.intention.map(|intention| intention.target),
        Some(other)
    );
}

/// Spec 0007, reading 2: the creature sees no tile past its neighbors, so
/// it searches for its target on (15, 6), out of its senses. The target
/// holds the critical zone of its believed tile. `other`, next to the
/// creature in the same zone, takes it only with a strike.
#[test]
fn a_target_out_of_the_senses_is_taken_only_by_a_threat_that_struck() {
    let parameters = Species::BeingHostileByNature
        .parameters()
        .with_sight_reach(0);
    let tile = TilePosition { x: 15, y: 6, z: 0 };
    for (other_at_100, struck) in [
        (Action::Wait, false),
        (Action::attack(Direction::East), true),
    ] {
        let (world, creature, target, other) = struck_by_another(parameters, tile, other_at_100);
        let perception = Perception::of(world.store(), creature);
        assert!(!perception.perceives(target), "{other_at_100:?}");

        let (choice, _) = chosen_at_100(&world, &parameters, creature, (target, tile), &[]);

        let expected = if struck { other } else { target };
        assert_eq!(
            choice.intention.map(|intention| intention.target),
            Some(expected),
            "{other_at_100:?}"
        );
    }
}

/// C27, C28: the zone comes before the strike. A wary neutral creature at
/// speed 1 on (20, 6), under a player connection so the test chooses for
/// it, holds at 50 an intention to attack `target` next to it, begun at
/// zero; `target` did not strike. `other`, at speed 5, steps east from
/// (18, 6) at 0, strikes it at 20, and steps back west at 40: 2 moves away,
/// in the band, in its sight. The intention stays the same, its start
/// included, so the count of C33 does not restart.
#[test]
fn a_striker_in_the_band_leaves_the_intention_toward_a_critical_target_unchanged() {
    let at = |x| TilePosition { x, y: 6, z: 0 };
    let mut world = World::new(0, Speed::new(1));
    let character = Species::Character.parameters();
    let target = world.create_entity(character, at(21), Controller::Player);
    let fast = character.with_speed(Speed::new(5));
    let other = world.create_entity(fast, at(18), Controller::Player);
    let wary = Species::NeutralCreature
        .parameters()
        .with_regard(Species::Character, Regard::Threat)
        .with_speed(Speed::new(1));
    let creature = world.create_entity(wary, at(20), Controller::Player);
    while !(world.awaited() == creature && world.clock() == Time::new(50)) {
        let action = match (world.awaited() == other, world.clock().units()) {
            (true, 0) => Action::Move(Direction::East),
            (true, 20) => Action::attack(Direction::East),
            (true, 40) => Action::Move(Direction::West),
            _ => Action::Wait,
        };
        assert_eq!(world.submit(action), Ok(()), "{action:?}");
    }
    let perception = Perception::of(world.store(), creature);
    assert_eq!(perception.position(other), at(18));
    assert_eq!(perception.contact(other), Some(ContactKind::Strike));
    let belief = Belief {
        tile: at(21),
        time: world.clock(),
        target_died: false,
    };
    let own_state = OwnState::new(
        &wary,
        &[],
        Some(attacking(target)),
        Some(belief),
        None,
        &[],
        true,
    );

    let chosen = answer_a_threat(
        &perception,
        &own_state,
        &mut Vec::new(),
        &mut Draws::of_unit_test(0, creature),
        &world.offers_of(creature),
    );

    assert_eq!(
        chosen.map(|(_, intention)| intention),
        Some(attacking(target))
    );
}

/// The world where `a` on (`a_x`, 6) and `b` on (`b_x`, 6), both
/// characters at speed 10, take their acts in order at their turns from
/// zero, then wait. A creature with `parameters`, at speed 1, stands on
/// (`creature_x`, 6) under a player connection, so the test chooses for
/// it, and waits at zero. The world then awaits the creature at 50, with
/// the contacts of every act after its turn at zero.
fn acted_on_until_50(
    parameters: Parameters,
    creature_x: u32,
    (a_x, a_acts): (u32, &[Action]),
    (b_x, b_acts): (u32, &[Action]),
) -> (World, EntityId, EntityId, EntityId) {
    let at = |x| TilePosition { x, y: 6, z: 0 };
    let mut world = World::new(0, Speed::new(1));
    let fast = Species::Character.parameters().with_speed(Speed::new(10));
    let a = world.create_entity(fast, at(a_x), Controller::Player);
    let b = world.create_entity(fast, at(b_x), Controller::Player);
    let slow = parameters.with_speed(Speed::new(1));
    let creature = world.create_entity(slow, at(creature_x), Controller::Player);
    let (mut a_acts, mut b_acts) = (a_acts.iter().copied(), b_acts.iter().copied());
    while !(world.awaited() == creature && world.clock() == Time::new(50)) {
        let awaited = world.awaited();
        let act = if awaited == a {
            a_acts.next()
        } else if awaited == b {
            b_acts.next()
        } else {
            None
        };
        let action = act.unwrap_or(Action::Wait);
        assert_eq!(world.submit(action), Ok(()), "{awaited:?}: {action:?}");
    }
    assert_eq!((a_acts.next(), b_acts.next()), (None, None));
    (world, creature, a, b)
}

/// The intention that the creature of `acted_on_until_50` chooses at 50, as
/// if it held `intention`, with its belief of the target on its tile at 50,
/// and ignored `ignored`; with the draw indices it consumed for the purpose
/// target.
fn chosen_at_50(
    world: &World,
    parameters: &Parameters,
    creature: EntityId,
    intention: Option<Intention>,
    ignored: &[EntityId],
) -> (Option<Intention>, Range<u64>) {
    let belief = intention.map(|intention| Belief {
        tile: world.position(intention.target),
        time: world.clock(),
        target_died: false,
    });
    let own_state = OwnState::new(parameters, &[], intention, belief, None, &[], true);
    let mut draws = Draws::of_unit_test(0, creature);
    let chosen = answer_a_threat(
        &Perception::of(world.store(), creature),
        &own_state,
        &mut ignored.to_vec(),
        &mut draws,
        &world.offers_of(creature),
    );
    let targets = draws
        .consumed()
        .find(|&(purpose, _)| purpose == Purpose::Target)
        .map(|(_, consumed)| consumed);
    (
        chosen.map(|(_, intention)| intention),
        targets.expect("every purpose has a range"),
    )
}

/// The intention to warn `target` begun at zero.
fn warning(target: EntityId) -> Intention {
    Intention {
        answer: Answer::Warn,
        ..attacking(target)
    }
}

/// `b` steps east, strikes the creature east of it, then steps west.
const STRIKE_AND_STEP_BACK: [Action; 3] = [
    Action::Move(Direction::East),
    Action::attack(Direction::East),
    Action::Move(Direction::West),
];

/// The wary neutral creature of `warn.rs`: it regards the characters as a
/// threat.
fn wary() -> Parameters {
    Species::NeutralCreature
        .parameters()
        .with_regard(Species::Character, Regard::Threat)
}

/// C27: at a choice with no intention, the zone comes before the strike.
/// The wary creature on (20, 6) holds no intention. `a`, next to it, did
/// not strike; `b` struck it, then stepped back to (18, 6), 2 moves away, in
/// its band and in its sight. It attacks `a`.
#[test]
fn with_no_intention_a_target_in_the_critical_zone_comes_before_a_striker_in_the_band() {
    let (world, creature, a, b) =
        acted_on_until_50(wary(), 20, (21, &[]), (18, &STRIKE_AND_STEP_BACK));
    let perception = Perception::of(world.store(), creature);
    assert_eq!(perception.position(b), TilePosition { x: 18, y: 6, z: 0 });
    assert_eq!(perception.contact(b), Some(ContactKind::Strike));

    let (chosen, _) = chosen_at_50(&world, &wary(), creature, None, &[]);

    let answer = chosen.map(|intention| (intention.target, intention.answer));
    assert_eq!(answer, Some((a, Answer::Attack)));
}

/// C27, C28: a striker in the band takes the target of a warn in the band
/// that did not strike. The wary creature on (20, 6) warns `a` on (23, 6),
/// 3 moves away. `b` struck it, then stepped back to (18, 6), 2 moves away.
/// It turns to `b`, to warn it.
#[test]
fn a_striker_in_the_band_takes_the_target_of_a_warn() {
    let (world, creature, a, b) =
        acted_on_until_50(wary(), 20, (23, &[]), (18, &STRIKE_AND_STEP_BACK));

    let (chosen, _) = chosen_at_50(&world, &wary(), creature, Some(warning(a)), &[]);

    let answer = chosen.map(|intention| (intention.target, intention.answer));
    assert_eq!(answer, Some((b, Answer::Warn)));
}

/// C25, C28: a threat beyond the enter value of the alert distance is no
/// candidate, even when it struck. The
/// wary creature on (20, 6) warns `a` on (23, 6). `b` struck it, then
/// stepped back to (16, 6), 4 moves away, in its sight. The warn toward `a`
/// stays the same, its start included.
#[test]
fn a_striker_beyond_the_enter_value_of_the_alert_distance_does_not_take_the_target() {
    let west = Action::Move(Direction::West);
    let (world, creature, a, b) = acted_on_until_50(
        wary(),
        20,
        (23, &[]),
        (
            18,
            &[STRIKE_AND_STEP_BACK.as_slice(), &[west, west]].concat(),
        ),
    );
    let perception = Perception::of(world.store(), creature);
    assert_eq!(perception.position(b), TilePosition { x: 16, y: 6, z: 0 });
    assert_eq!(perception.contact(b), Some(ContactKind::Strike));

    let (chosen, _) = chosen_at_50(&world, &wary(), creature, Some(warning(a)), &[]);

    assert_eq!(chosen, Some(warning(a)));
}

/// C27: at a choice with no intention, the strike comes before the distance.
/// The being hostile by nature on (13, 6) holds no intention. `a`, next to
/// it, did not strike; `b` struck it, then stepped back to (11, 6), 2 moves
/// away. Both stand in its critical zone. It attacks `b`, and draws nothing
/// for the purpose target.
#[test]
fn with_no_intention_a_farther_striker_comes_before_a_nearer_threat_that_did_not_strike() {
    let hostile = Species::BeingHostileByNature.parameters();
    let (world, creature, _, b) =
        acted_on_until_50(hostile, 13, (14, &[]), (11, &STRIKE_AND_STEP_BACK));

    let (chosen, targets) = chosen_at_50(&world, &hostile, creature, None, &[]);

    let answer = chosen.map(|intention| (intention.target, intention.answer));
    assert_eq!(answer, Some((b, Answer::Attack)));
    assert_eq!(targets, 0..0);
}

/// C27, C42: at a choice with no intention, a bump is no strike. `a` and `b`
/// stand on either side of the being hostile by nature on (13, 6), 1 move
/// away; `b` bumped it at 10. They are equals, so it draws once for the
/// purpose target.
#[test]
fn with_no_intention_a_bump_leaves_two_threats_equal() {
    let hostile = Species::BeingHostileByNature.parameters();
    let bump = [Action::Wait, Action::Move(Direction::West)];
    let (world, creature, _, b) = acted_on_until_50(hostile, 13, (12, &[]), (14, &bump));
    let perception = Perception::of(world.store(), creature);
    assert_eq!(perception.contact(b), Some(ContactKind::Bump));

    let (_, targets) = chosen_at_50(&world, &hostile, creature, None, &[]);

    assert_eq!(targets, 0..1);
}

/// C27, C28: a bump by the target is no strike of the target. The being
/// hostile by nature on (13, 6) attacks `a` on (14, 6). At 10 `a` bumps it
/// and `b`, on (12, 6) in the same zone, strikes it. `b` takes the target.
#[test]
fn a_bump_by_the_target_does_not_keep_it_from_a_striker_in_the_same_zone() {
    let hostile = Species::BeingHostileByNature.parameters();
    let (world, creature, a, b) = acted_on_until_50(
        hostile,
        13,
        (14, &[Action::Wait, Action::Move(Direction::West)]),
        (12, &[Action::Wait, Action::attack(Direction::East)]),
    );
    let perception = Perception::of(world.store(), creature);
    assert_eq!(perception.contact(a), Some(ContactKind::Bump));
    assert_eq!(perception.contact(b), Some(ContactKind::Strike));

    let (chosen, _) = chosen_at_50(&world, &hostile, creature, Some(attacking(a)), &[]);

    assert_eq!(
        chosen,
        Some(Intention {
            began: Time::new(50),
            ..attacking(b)
        })
    );
}

/// A species the game does not hold yet (C2): the being hostile by nature,
/// with its give-up time, authored a band, an alert distance of 6 / 8 and a
/// critical distance of 1 / 2.
fn banded() -> Parameters {
    Parameters {
        alert_distance: Some(Distance::new(6, 8)),
        critical_distance: Some(Distance::new(1, 2)),
        ..Species::BeingHostileByNature.parameters()
    }
}

/// C28, C33: an ignored entity is no candidate. The creature of `banded`
/// on (13, 6) warns `a` on (16, 6), 3 moves away, and ignores `b` next to
/// it, which did not strike. The warn toward `a` stays the same, its start
/// included.
#[test]
fn an_ignored_entity_in_the_critical_zone_does_not_take_the_target_of_a_warn() {
    let (world, creature, a, b) = acted_on_until_50(banded(), 13, (16, &[]), (14, &[]));

    let (chosen, _) = chosen_at_50(&world, &banded(), creature, Some(warning(a)), &[b]);

    assert_eq!(chosen, Some(warning(a)));
}

/// C24, C28: a threat other than the target counts in a zone by the enter
/// values. The creature of `banded` on
/// (13, 6) warns `a` on (16, 6), 3 moves away. `b` on (11, 6), 2 moves away
/// and at the exit value of the critical distance, did not strike. It
/// stands in the band and does not take the target: the warn toward `a`
/// stays the same, its start included.
#[test]
fn a_threat_at_the_exit_value_of_the_critical_distance_does_not_take_the_target_of_a_warn() {
    let (world, creature, a, _) = acted_on_until_50(banded(), 13, (16, &[]), (11, &[]));

    let (chosen, _) = chosen_at_50(&world, &banded(), creature, Some(warning(a)), &[]);

    assert_eq!(chosen, Some(warning(a)));
}

/// C24, C25, C27: with no intention, the creature reads the zones by the
/// enter values. The creature of `banded` stands on (13, 6). Alone in its
/// zones, `b` on (11, 6), 2 moves away, is warned, not attacked. With `a`
/// there too, on (15, 6), 2 moves away, `b` that struck it and stepped back
/// to (10, 6), 3 moves away, is warned: both stand in the band, and `b`
/// struck.
#[test]
fn with_no_intention_a_threat_at_the_exit_value_of_the_critical_distance_stands_in_the_band() {
    let (world, creature, _, b) = acted_on_until_50(banded(), 13, (22, &[]), (11, &[]));

    let (chosen, _) = chosen_at_50(&world, &banded(), creature, None, &[]);

    let answer = chosen.map(|intention| (intention.target, intention.answer));
    assert_eq!(answer, Some((b, Answer::Warn)));

    let west = Action::Move(Direction::West);
    let (world, creature, _, b) = acted_on_until_50(
        banded(),
        13,
        (15, &[]),
        (11, &[STRIKE_AND_STEP_BACK.as_slice(), &[west]].concat()),
    );
    let perception = Perception::of(world.store(), creature);
    assert_eq!(perception.position(b), TilePosition { x: 10, y: 6, z: 0 });
    assert_eq!(perception.contact(b), Some(ContactKind::Strike));

    let (chosen, _) = chosen_at_50(&world, &banded(), creature, None, &[]);

    let answer = chosen.map(|intention| (intention.target, intention.answer));
    assert_eq!(answer, Some((b, Answer::Warn)));
}

/// C24: "The critical distance is never the larger of the two." Read for
/// both values: neither the enter value nor the exit value of the critical
/// distance is above that of the alert distance. Checked on the parameters
/// of every species, since no code refuses a species that breaks it.
#[test]
fn the_critical_distance_of_a_species_is_never_larger_than_its_alert_distance() {
    let every_species = [
        Species::Character,
        Species::BeingHostileByNature,
        Species::NeutralCreature,
    ];
    // A new species does not compile here until it joins the list above.
    for species in every_species {
        match species {
            Species::Character | Species::BeingHostileByNature | Species::NeutralCreature => {}
        }
    }

    let mut compared = 0;
    for species in every_species {
        let parameters = species.parameters();
        let (Some(alert), Some(critical)) =
            (parameters.alert_distance, parameters.critical_distance)
        else {
            continue;
        };
        compared += 1;
        assert!(
            critical.enter <= alert.enter && critical.exit <= alert.exit,
            "{species:?}: critical {critical:?} is larger than alert {alert:?}"
        );
    }
    assert_eq!(compared, 2, "the two creatures hold both distances (C34)");
}
