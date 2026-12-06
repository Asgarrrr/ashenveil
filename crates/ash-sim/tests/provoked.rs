//! Acceptance of spec 0003, slice S2: an attacked neutral creature becomes
//! hostile.
//!
//! The old room of the fixed map, with x to the east and y to the south;
//! the character starts at (1, 1). The doors at (8, 4) and (4, 5) lead to
//! the rest of the 30 by 20 map (`crates/ash-sim/tests/fixed_map.rs`):
//!
//! ```text
//!   012345678
//! 0 #########
//! 1 #.......#
//! 2 #....#..#
//! 3 #.....#.#
//! 4 #........
//! 5 ####.####
//! ```

use ash_core::entity::{EntityId, Speed};
use ash_core::tile::Direction;
use ash_sim::action::{Action, Refused};
use ash_sim::body::PartState;
use ash_sim::body::plan::{BodyPlan, Part};
use ash_sim::combat::Condition;
use ash_sim::controller::Controller;
use ash_sim::perception::{ChangeKind, Disposition, Outcome, PerceivedChange};
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

#[path = "perception/disposition.rs"]
mod disposition;
#[path = "draw/location.rs"]
mod location;
#[path = "draw/seed.rs"]
mod seed;
#[path = "draw/strike.rs"]
mod strike;
#[path = "world/tile.rs"]
mod tile;

use disposition::disposition;
use location::lands_on;
use seed::seed_where;
use strike::strikes;
use tile::at;

/// Turns after which a fight that has not ended fails.
const MOST_TURNS: usize = 2_000;

/// The narrow passage at (7, 3) holds a neutral creature. A wall stands on
/// both of its sides, and R11 refuses each diagonal out of it. The hunter
/// stands north of it and the blocker south: the creature can only bump or
/// wait, so the hunter can always strike it to the south. The watcher is
/// the character every world starts with, far away.
struct Passage {
    world: World,
    watcher: EntityId,
    hunter: EntityId,
    creature: EntityId,
    blocker: EntityId,
}

fn passage(seed: u64) -> Passage {
    let mut world = Setup::new(seed, Speed::new(1));
    let watcher = world.awaited();
    let hunter = world.create_entity(
        Species::Character.parameters(),
        at(7, 2),
        Controller::Player,
    );
    let creature = world.create_entity(
        Species::NeutralCreature.parameters(),
        at(7, 3),
        Controller::Simulation,
    );
    let blocker = world.create_entity(
        Species::Character.parameters(),
        at(7, 4),
        Controller::Player,
    );
    Passage {
        world: world.start(),
        watcher,
        hunter,
        creature,
        blocker,
    }
}

/// A6: whether the first strike of the hunter of `passage(seed)` hits. Ids
/// do not depend on the seed.
fn first_strike_hits(seed: u64) -> bool {
    strikes(seed, passage(0).hunter, 0)
}

/// The first seed whose first strike of the hunter misses.
fn miss_seed() -> u64 {
    seed_where(|seed| !first_strike_hits(seed))
}

/// The first seed whose first strike of the hunter hits, on the torso of
/// the creature (B25): the part it lands on decides what the hit changes.
fn hit_seed() -> u64 {
    let hunter = passage(0).hunter;
    seed_where(|seed| {
        first_strike_hits(seed) && lands_on(seed, hunter, 0, BodyPlan::Quadruped) == Part::Torso
    })
}

/// Every other character waits until the world awaits the hunter. A wait
/// draws nothing, so the hunter's first strike takes its first index.
fn to_hunter(world: &mut World, hunter: EntityId) {
    for _ in 0..MOST_TURNS {
        if world.awaited() == hunter {
            return;
        }
        world.submit(Action::Wait).expect("a wait is never refused");
    }
    panic!("the hunter had no turn in {MOST_TURNS} turns");
}

/// The change at `seen`, then every change up to the next act (A11). When
/// the next entity due is a creature, that includes its change of
/// disposition at its turn (C6).
fn changes_of_the_action(world: &World, seen: usize) -> Vec<PerceivedChange> {
    let changes = &world.perceived_changes()[seen..];
    let rest = changes[1..]
        .iter()
        .take_while(|change| !matches!(change.kind, ChangeKind::Act(_)));
    changes[..1].iter().chain(rest).copied().collect()
}

/// The changes of disposition every character perceived, in order.
fn changes_of_disposition(world: &World) -> Vec<PerceivedChange> {
    world
        .perceived_changes()
        .iter()
        .filter(|change| matches!(change.kind, ChangeKind::Disposition { .. }))
        .copied()
        .collect()
}

/// The hunter submits `action` once: the changes of that action, then every
/// change up to the next act, which includes the creature's change of
/// disposition at its turn when it falls due next (C6).
fn strike(world: &mut World, hunter: EntityId, action: Action) -> Vec<PerceivedChange> {
    to_hunter(world, hunter);
    let seen = world.perceived_changes().len();
    assert_eq!(world.submit(action), Ok(()), "{action:?}");
    changes_of_the_action(world, seen)
}

#[test]
fn a_missed_attack_on_the_neutral_creature_is_followed_by_its_change_of_disposition() {
    let Passage {
        mut world,
        hunter,
        creature,
        ..
    } = passage(miss_seed());
    to_hunter(&mut world, hunter);
    let time = world.clock();

    let changes = strike(&mut world, hunter, Action::attack(Direction::South));

    // A11: the miss, then the change of disposition. The creature is due
    // right after the attack and at the same time, so this list cannot tell
    // the attack from the creature's turn: C7 is proved in
    // `pursuit.rs::a_struck_neutral_creature_shows_no_change_between_the_attack_and_its_next_turn`.
    assert_eq!(
        changes,
        [
            PerceivedChange {
                time,
                entity: hunter,
                kind: ChangeKind::Act(Outcome::Missed(creature)),
            },
            PerceivedChange {
                time,
                entity: creature,
                kind: ChangeKind::Disposition {
                    toward: hunter,
                    disposition: Disposition::Hostile,
                },
            },
        ]
    );
}

#[test]
fn a_hit_on_the_neutral_creature_is_followed_by_the_state_of_the_part_its_bleeding_its_condition_then_its_disposition()
 {
    let Passage {
        mut world,
        hunter,
        creature,
        ..
    } = passage(hit_seed());
    to_hunter(&mut world, hunter);
    let time = world.clock();

    let changes = strike(&mut world, hunter, Action::attack(Direction::South));

    // B36: the hit, then what the hit does to the creature. 3 of the 6
    // points of a quadruped torso is hurt, the wound makes it bleed, and the
    // body is no longer whole (B9, B20, B22, B35). Then the change of
    // disposition. The creature is due right
    // after the attack and at the same time, so this list cannot tell the
    // attack from the creature's turn: C7 is proved in
    // `pursuit.rs::a_struck_neutral_creature_shows_no_change_between_the_attack_and_its_next_turn`.
    assert_eq!(
        changes,
        [
            PerceivedChange {
                time,
                entity: hunter,
                kind: ChangeKind::Act(Outcome::Hit {
                    target: creature,
                    part: Part::Torso,
                }),
            },
            PerceivedChange {
                time,
                entity: creature,
                kind: ChangeKind::PartState {
                    part: Part::Torso,
                    state: PartState::Hurt,
                },
            },
            PerceivedChange {
                time,
                entity: creature,
                kind: ChangeKind::Bleeds(true),
            },
            PerceivedChange {
                time,
                entity: creature,
                kind: ChangeKind::Condition(Condition::Wounded),
            },
            PerceivedChange {
                time,
                entity: creature,
                kind: ChangeKind::Disposition {
                    toward: hunter,
                    disposition: Disposition::Hostile,
                },
            },
        ]
    );
}

#[test]
fn only_the_character_the_provoked_creature_targets_perceives_it_hostile() {
    for seed in [miss_seed(), hit_seed()] {
        let Passage {
            mut world,
            watcher,
            hunter,
            creature,
            blocker,
        } = passage(seed);
        let characters = [watcher, hunter, blocker];
        let dispositions =
            |world: &World| characters.map(|viewer| disposition(world, viewer, creature));
        assert_eq!(
            dispositions(&world),
            [Some(Disposition::Neutral); 3],
            "seed {seed}"
        );

        strike(&mut world, hunter, Action::attack(Direction::South));

        // C5: a disposition is toward one character, the target of the
        // intention that the creature forms at its turn and strikes.
        let target = world
            .perceived_changes()
            .iter()
            .filter(|change| change.entity == creature)
            .find_map(|change| match change.kind {
                ChangeKind::Act(Outcome::Hit { target, .. } | Outcome::Missed(target)) => {
                    Some(target)
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("seed {seed}: the creature strikes no character"));
        assert_eq!(
            dispositions(&world),
            characters.map(|viewer| Some(if viewer == target {
                Disposition::Hostile
            } else {
                Disposition::Neutral
            })),
            "seed {seed}"
        );
    }
}

#[test]
fn the_next_move_into_the_provoked_creature_is_an_attack_that_adds_no_change_of_disposition() {
    for seed in [miss_seed(), hit_seed()] {
        let Passage {
            mut world,
            hunter,
            creature,
            ..
        } = passage(seed);
        // The control: before the attack, the move into the neutral creature
        // is a bump and nothing else (A2). A bump provokes nothing.
        let mut neutral = world.clone();
        let bump = strike(&mut neutral, hunter, Action::Move(Direction::South));
        assert_eq!(
            bump.iter().map(|change| change.kind).collect::<Vec<_>>(),
            [ChangeKind::Act(Outcome::Bumped(creature))],
            "seed {seed}"
        );

        strike(&mut world, hunter, Action::attack(Direction::South));
        let changes = strike(&mut world, hunter, Action::Move(Direction::South));

        // A1: a hit or a miss of the creature, now hostile.
        assert!(
            matches!(
                changes[0].kind,
                ChangeKind::Act(Outcome::Hit { target, .. } | Outcome::Missed(target))
                    if target == creature
            ),
            "seed {seed}: {changes:?}"
        );
        // A4: it stays hostile. The second attack adds no change of
        // disposition; the only one came at the creature's turn after the
        // first (C7).
        assert!(
            changes
                .iter()
                .all(|change| !matches!(change.kind, ChangeKind::Disposition { .. })),
            "seed {seed}: {changes:?}"
        );
        assert_eq!(changes_of_disposition(&world).len(), 1, "seed {seed}");
    }
}

#[test]
fn an_attack_into_an_empty_direction_is_refused_and_changes_no_disposition() {
    let Passage {
        mut world,
        watcher,
        hunter,
        creature,
        ..
    } = passage(miss_seed());
    to_hunter(&mut world, hunter);
    let before = world.clone();
    // (7, 1) is floor, and no entity stands there (A3).
    let empty = Action::attack(Direction::North);
    assert!(
        world.offers().iter().all(|offer| offer.action != empty),
        "an attack toward no entity is offered"
    );

    assert_eq!(world.submit(empty), Err(Refused));

    // R10, F4: no disposition, draw count or perceived change moves.
    assert_eq!(
        disposition(&world, watcher, creature),
        Some(Disposition::Neutral)
    );
    assert_eq!(world.perceived_changes(), before.perceived_changes());
    assert_eq!(world, before);
    // The index the refusal left is the one the attack that follows takes:
    // the first of the hunter, a miss.
    let changes = strike(&mut world, hunter, Action::attack(Direction::South));
    assert_eq!(changes[0].kind, ChangeKind::Act(Outcome::Missed(creature)));
}

#[test]
fn the_run_replays_identically() {
    for seed in [miss_seed(), hit_seed()] {
        let Passage {
            mut world,
            hunter,
            creature,
            ..
        } = passage(seed);
        // The hunter strikes until the creature dies, and no snapshot shows
        // it: by an attack first, then by moves into it.
        let mut action = Action::attack(Direction::South);
        for _ in 0..MOST_TURNS {
            if disposition(&world, hunter, creature).is_none() {
                break;
            }
            strike(&mut world, hunter, action);
            action = Action::Move(Direction::South);
        }
        assert!(
            world
                .perceived_changes()
                .iter()
                .any(|change| change.entity == creature && change.kind == ChangeKind::Death),
            "seed {seed}: the creature lives after {MOST_TURNS} turns"
        );
        assert_eq!(changes_of_disposition(&world).len(), 1, "seed {seed}");

        let mut replay = passage(seed).world;
        for &action in world.command_log() {
            assert_eq!(replay.submit(action), Ok(()), "seed {seed}: {action:?}");
        }
        assert_eq!(replay.perceived_changes(), world.perceived_changes());
        assert_eq!(replay, world, "seed {seed}");
    }
}
