//! Acceptance of spec 0003, slice S3: a character dies and a stranger
//! arrives, in the simulation.
//!
//! The old room of the fixed map, with x to the east and y to the south;
//! the first character of every world starts at (1, 1), the start tile.
//! The doors at (8, 4) and (4, 5) lead to the rest of the 30 by 20 map
//! (`crates/ash-sim/tests/fixed_map.rs`):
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
use ash_core::tile::{Direction, TilePosition};
use ash_core::time::{ActionCost, Time};
use ash_sim::action::{Action, Offer};
use ash_sim::body::PartState;
use ash_sim::body::plan::{BodyPlan, Part};
use ash_sim::combat::Condition;
use ash_sim::controller::Controller;
use ash_sim::death::Died;
use ash_sim::perception::{
    ChangeKind, Disposition, Outcome, PerceivedChange, PerceivedCorpse, PerceivedHealth, Snapshot,
};
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

#[path = "perception/change.rs"]
mod change;
#[path = "perception/deaths.rs"]
mod deaths;
#[path = "draw/location.rs"]
mod location;
#[path = "perception/perceived.rs"]
mod perceived;
#[path = "draw/seed.rs"]
mod seed;
#[path = "world/stranger_after.rs"]
mod stranger_after;
#[path = "draw/strike.rs"]
mod strike;
#[path = "world/tile.rs"]
mod tile;

use change::change;
use deaths::deaths;
use location::lands_on;
use perceived::perceived;
use seed::seed_where;
use stranger_after::stranger_after;
use strike::strikes;
use tile::at;

/// Turns after which a fight that has not ended fails.
const MOST_TURNS: usize = 2_000;

/// Where the first character of every world starts (D8).
const START: TilePosition = TilePosition { x: 1, y: 1, z: 0 };

/// B8, B13, B37: the hits on one torso that kill a character. Three of them
/// take the 8 points of a torso, and a body whose torso holds nothing is
/// dead.
const HITS: u64 = 3;

/// The first seed whose first `HITS` strikes of `striker` all hit, each on
/// the torso of a biped: the location of a hit is drawn (B25), so a seed
/// that leaves it free leaves the time of the death free as well.
fn seed_of_hits(striker: EntityId) -> u64 {
    seed_where(|seed| {
        (0..HITS).all(|index| {
            strikes(seed, striker, index)
                && lands_on(seed, striker, index, BodyPlan::Biped) == Part::Torso
        })
    })
}

/// The world, its victim and its striker that `build` makes from the first
/// seed whose first `HITS` strikes of that striker all hit one torso.
fn on_lethal_hits(
    build: impl Fn(u64) -> (World, EntityId, EntityId),
) -> (World, EntityId, EntityId) {
    let (_, _, striker) = build(0);
    build(seed_of_hits(striker))
}

fn corpse(died: Died, entity: EntityId, position: TilePosition) -> PerceivedCorpse {
    PerceivedCorpse {
        position,
        died,
        entity: Some(entity),
    }
}

/// B34, B35: the condition `viewer` perceives of the body of `entity`. No
/// test builds what a viewer senses of a body: the perception alone fills
/// it (R18).
fn condition_of(world: &World, viewer: EntityId, entity: EntityId) -> Condition {
    match perceived(world, viewer, entity).health {
        PerceivedHealth::Sensed(sensed) => sensed.condition,
        PerceivedHealth::Own(_) => panic!("{viewer:?} reads the numbers of {entity:?}"),
    }
}

/// B33, B38: whether `entity` reads its own body whole, every part and its
/// blood at the maximum. Only its own controller reads those numbers (R18).
fn reads_itself_whole(world: &World, entity: EntityId) -> bool {
    match perceived(world, entity, entity).health {
        PerceivedHealth::Own(own) => {
            own.blood.current >= own.blood.max
                && own
                    .body
                    .parts()
                    .all(|(_, points)| points.current >= points.max)
        }
        PerceivedHealth::Sensed(_) => panic!("{entity:?} reads no numbers of its own"),
    }
}

/// B33: the time, the points of the torso and its maximum of each change of
/// numbers of `changes`. A test reads them here and leaves the change out of
/// the list it expects: it cannot build one.
fn torso_numbers(changes: &[PerceivedChange]) -> Vec<(u64, u32, u32)> {
    changes
        .iter()
        .filter_map(|change| match change.kind {
            ChangeKind::Health(own) => {
                let points = own.body.part(Part::Torso).expect("a biped has a torso");
                Some((change.time.units(), points.current, points.max))
            }
            _ => None,
        })
        .collect()
}

/// `changes` without the changes of numbers that `torso_numbers` reads.
fn signs(changes: &[PerceivedChange]) -> Vec<PerceivedChange> {
    changes
        .iter()
        .filter(|change| !matches!(change.kind, ChangeKind::Health(_)))
        .copied()
        .collect()
}

/// Submits `choose` for the awaited entity, turn after turn, until `done`.
fn play(world: &mut World, choose: impl FnMut(&World) -> Action, done: impl Fn(&World) -> bool) {
    assert!(
        play_at_most(world, choose, done),
        "not done after {MOST_TURNS} turns"
    );
}

/// `play` for `MOST_TURNS` turns at most: whether `done` came.
fn play_at_most(
    world: &mut World,
    mut choose: impl FnMut(&World) -> Action,
    done: impl Fn(&World) -> bool,
) -> bool {
    for _ in 0..MOST_TURNS {
        if done(world) {
            return true;
        }
        let action = choose(world);
        assert_eq!(world.submit(action), Ok(()), "{action:?}");
    }
    false
}

/// D18, D19: every character waits, turn after turn, until the stranger of
/// the dead character `dead` arrives, 10 000 after the death. Each
/// character waits 200 times at most: 50 each, at speed 1.
fn through_the_ellipsis(world: &mut World, dead: EntityId) {
    for _ in 0..10_000 {
        if world.stranger_of(dead).is_some() {
            return;
        }
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
    panic!("no stranger follows {dead:?} after 10 000 waits");
}

/// `striker` attacks toward `direction` on each of its turns, and every
/// other character waits, until `target` dies.
fn strike_to_death(world: &mut World, striker: EntityId, direction: Direction, target: EntityId) {
    play(
        world,
        |world| {
            if world.awaited() == striker {
                Action::attack(direction)
            } else {
                Action::Wait
            }
        },
        |world| deaths(world).contains(&target),
    );
}

/// The first character stands on the start tile and waits. The second
/// stands east of it and strikes it. Both have speed 1, and the first is
/// due first (R8).
struct Duel {
    world: World,
    victim: EntityId,
    striker: EntityId,
}

fn duel(seed: u64) -> Duel {
    let mut world = Setup::new(seed, Speed::new(1));
    let victim = world.awaited();
    let striker = world.create_entity(
        Species::Character.parameters(),
        at(2, 1),
        Controller::Player,
    );
    Duel {
        world: world.start(),
        victim,
        striker,
    }
}

#[test]
fn a_character_struck_to_death_leaves_a_character_corpse_and_a_stranger_on_the_start_tile() {
    // The three strikes of the striker hit one torso: 8, 5, 2, then 0 points
    // (B8, B13).
    let seed = seed_of_hits(duel(0).striker);
    let Duel {
        mut world,
        victim,
        striker,
    } = duel(seed);

    strike_to_death(&mut world, striker, Direction::West, victim);
    through_the_ellipsis(&mut world, victim);
    let stranger = stranger_after(&world, victim);

    // A6, A9 to A11, R8: the victim waits for 50 and the striker strikes for
    // 100. At a tie, the entity due first acts first. Each hit the victim
    // survives is followed by the numbers of its body, then by the state the
    // part reached and the condition the body shows. The lethal hit is
    // followed by the death. D10, D19: the striker waits through the
    // ellipsis, then the stranger arrives 10 000 after the death, and
    // nothing comes after.
    let hit = ChangeKind::Act(Outcome::Hit {
        target: victim,
        part: Part::Torso,
    });
    let waited = ChangeKind::Act(Outcome::Waited);
    let through_the_ellipsis = (300..10_200)
        .step_by(50)
        .map(|time| change(time, striker, waited));
    // B9: twice 5 is more than 8, so the first hit leaves the torso unhurt;
    // twice 2 is 8 or less, so the second leaves it hurt. B20, B35: the body
    // is wounded and bleeding from the first hit on, so neither sign changes
    // again. H6: the victim waits three times before it dies and accumulates
    // 150 of the 200 that one point costs a character, so it regains none.
    let expected: Vec<PerceivedChange> = [
        change(0, victim, waited),
        change(0, striker, hit),
        change(0, victim, ChangeKind::Bleeds(true)),
        change(0, victim, ChangeKind::Condition(Condition::Wounded)),
        change(50, victim, waited),
        change(100, striker, hit),
        change(
            100,
            victim,
            ChangeKind::PartState {
                part: Part::Torso,
                state: PartState::Hurt,
            },
        ),
        change(100, victim, waited),
        change(150, victim, waited),
        change(200, striker, hit),
        change(200, victim, ChangeKind::Death),
    ]
    .into_iter()
    .chain(through_the_ellipsis)
    .chain([change(10_200, stranger, ChangeKind::Arrival(START))])
    .collect();
    let changes = world.perceived_changes().to_vec();
    assert_eq!(signs(&changes), expected, "seed {seed}");
    // B6, B8, B33: the torso of a biped holds 8 points and a hit takes 3.
    // B20, B21: the wound of the first hit drains 1 blood per 100 time
    // units, so a point leaves at 100; the second hit leaves the torso hurt,
    // which halves retain, so the two wounds then drain 4 per 100 and a
    // point leaves every 25, up to the death.
    assert_eq!(
        torso_numbers(&changes),
        [
            (0, 5, 8),
            (100, 5, 8),
            (100, 2, 8),
            (125, 2, 8),
            (150, 2, 8),
            (175, 2, 8),
            (200, 2, 8),
        ],
        "seed {seed}"
    );

    // D6, F2, D9: the world awaits a stranger, at the time of the arrival,
    // after the striker due then, with an id it never issued before.
    assert_eq!(world.awaited(), striker);
    assert_eq!(world.submit(Action::Wait), Ok(()));
    assert_eq!(world.awaited(), stranger);
    assert!(![victim, striker].contains(&stranger), "{stranger:?}");
    assert_eq!(world.clock(), Time::new(10_200));

    // D2, D4: the corpse of the victim says a character, in the snapshot of
    // the striker. D8: the victim died on the start tile and left it free,
    // so the stranger stands there.
    let seen_by_striker = world.snapshot(striker);
    assert_eq!(
        seen_by_striker.corpses,
        [corpse(Died::Character, victim, START)]
    );
    assert_eq!(
        seen_by_striker
            .entities
            .iter()
            .map(|perceived| (perceived.entity, perceived.position, perceived.disposition))
            .collect::<Vec<_>>(),
        [(striker, at(2, 1), None), (stranger, START, None)]
    );
    // B33, B34, R18: the striker reads the numbers of its own body, whole as
    // the world began, and of the stranger the signs alone. A7, B35, D6: the
    // stranger arrives unhurt, and reads its own body whole. R6: at speed 1,
    // its wait costs 50.
    assert!(reads_itself_whole(&world, striker));
    assert_eq!(condition_of(&world, striker, stranger), Condition::Unhurt);
    assert!(reads_itself_whole(&world, stranger));
    assert!(
        world.offers().contains(&Offer {
            action: Action::Wait,
            cost: ActionCost::new(50),
        }),
        "{:?}",
        world.offers()
    );
}

#[test]
fn the_entities_due_at_the_time_of_the_arrival_act_before_the_stranger() {
    // The first character strikes at speed 2, for 50. The victim, east of
    // it, bumps into it for 100. A third character waits for 50. All are due
    // at time zero in creation order (R8).
    let seed = seed_of_hits(World::new(0, Speed::new(2)).awaited());
    let mut world = Setup::new(seed, Speed::new(2));
    let striker = world.awaited();
    let victim = world.create_entity(
        Species::Character.parameters(),
        at(2, 1),
        Controller::Player,
    );
    let third = world.create_entity(
        Species::Character.parameters(),
        at(4, 1),
        Controller::Player,
    );
    let mut world = world.start();

    let mut seen = 0;
    play(
        &mut world,
        |world| {
            seen = world.perceived_changes().len();
            match world.awaited() {
                awaited if awaited == striker => Action::attack(Direction::East),
                awaited if awaited == victim => Action::Move(Direction::West),
                _ => Action::Wait,
            }
        },
        |world| deaths(world).contains(&victim),
    );

    // The third hit lands at 100, after the bump the victim is due for then.
    // The victim bumped last at 100, so its own entry is due at 200: a
    // stranger that took that entry would come early.
    assert_eq!(
        world.perceived_changes()[seen..],
        [
            change(
                100,
                striker,
                ChangeKind::Act(Outcome::Hit {
                    target: victim,
                    part: Part::Torso,
                })
            ),
            change(100, victim, ChangeKind::Death),
        ]
    );
    assert!(
        world.perceived_changes().contains(&change(
            100,
            victim,
            ChangeKind::Act(Outcome::Bumped(striker))
        )),
        "{:?}",
        world.perceived_changes()
    );

    // D9, R8: the third character, then the striker, waited during the
    // ellipsis and became due at the time of the arrival, 10 000 after the
    // death. The arrival comes first, then each of them, in that order.
    through_the_ellipsis(&mut world, victim);
    let stranger = stranger_after(&world, victim);
    let seen = world.perceived_changes().len() - 1;
    for _ in 0..2 {
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
    let waited = ChangeKind::Act(Outcome::Waited);
    assert_eq!(
        world.perceived_changes()[seen..],
        [
            change(10_100, stranger, ChangeKind::Arrival(at(2, 1))),
            change(10_100, third, waited),
            change(10_100, striker, waited),
        ]
    );

    // R2: the world then awaits the stranger, still at the time of the
    // arrival.
    assert_eq!(
        (world.awaited(), world.clock()),
        (stranger, Time::new(10_100))
    );
}

#[test]
fn with_no_other_entity_due_at_the_time_of_the_arrival_the_world_awaits_the_stranger_at_once() {
    // The striker strikes at speed 2, for 50. The victim, east of it, bumps
    // into it for 100. After the third hit, at 100, the striker is due at
    // 150 and the entry of the victim at 200.
    let seed = seed_of_hits(World::new(0, Speed::new(2)).awaited());
    let mut world = Setup::new(seed, Speed::new(2));
    let striker = world.awaited();
    let victim = world.create_entity(
        Species::Character.parameters(),
        at(2, 1),
        Controller::Player,
    );
    let mut world = world.start();

    play(
        &mut world,
        |world| {
            if world.awaited() == striker {
                Action::attack(Direction::East)
            } else {
                Action::Move(Direction::West)
            }
        },
        |world| deaths(world).contains(&victim),
    );
    let changes = world.perceived_changes();
    assert_eq!(
        changes[changes.len() - 1..],
        [change(100, victim, ChangeKind::Death)]
    );

    // R6: the striker waits for 25 up to 25 before the arrival, then moves
    // for 50, past it. It leaves the start tile, where the stranger then
    // arrives (D8).
    play(
        &mut world,
        |_| Action::Wait,
        |world| world.clock() == Time::new(10_075),
    );
    assert_eq!(world.submit(Action::Move(Direction::South)), Ok(()));
    let stranger = stranger_after(&world, victim);
    let changes = world.perceived_changes();
    assert_eq!(
        changes[changes.len() - 2..],
        [
            change(
                10_075,
                striker,
                ChangeKind::Act(Outcome::Stepped(Direction::South))
            ),
            change(10_100, stranger, ChangeKind::Arrival(START)),
        ]
    );

    // D9, R2: the stranger is due at the time of the arrival, before the
    // striker, and before the entry of the victim at 200 would have been.
    assert_eq!(
        (world.awaited(), world.clock()),
        (stranger, Time::new(10_100))
    );
}

#[test]
fn a_stranger_has_the_speed_of_a_character_whatever_the_speed_of_the_dead_or_the_striker() {
    // The victim and the striker both have speed 2.
    let (mut world, victim, striker) = on_lethal_hits(|seed| {
        let mut world = Setup::new(seed, Speed::new(2));
        let victim = world.awaited();
        let striker = world.create_entity(
            Species::Character.parameters().with_speed(Speed::new(2)),
            at(2, 1),
            Controller::Player,
        );
        (world.start(), victim, striker)
    });

    strike_to_death(&mut world, striker, Direction::West, victim);
    through_the_ellipsis(&mut world, victim);
    let stranger = stranger_after(&world, victim);
    play(
        &mut world,
        |_| Action::Wait,
        |world| world.awaited() == stranger,
    );

    // D6, R6: at speed 1, the wait of the stranger costs 50.
    let wait = world
        .offers()
        .into_iter()
        .find(|offer| offer.action == Action::Wait)
        .map(|offer| offer.cost);
    assert_eq!(wait, Some(ActionCost::new(50)));
}

/// Six characters and three creatures, each creature walled in by
/// characters, walls and R11: a creature can only wait. The victim, on
/// the start tile, stands west of the striker. A third character stands
/// west of a creature, a fourth east of it. A fifth stands north of a
/// second creature, in the narrow passage; a third creature south of the
/// passage is walled in by the second and by a sixth character west of it.
/// The second creature senses by contact alone.
struct Crowd {
    world: World,
    victim: EntityId,
    striker: EntityId,
    west_of_first: EntityId,
    east_of_first: EntityId,
    north_of_second: EntityId,
    west_of_third: EntityId,
    first: EntityId,
    second: EntityId,
    third: EntityId,
}

fn crowd(seed: u64) -> Crowd {
    let mut world = Setup::new(seed, Speed::new(1));
    let character = |world: &mut Setup, x, y| {
        world.create_entity(
            Species::Character.parameters(),
            at(x, y),
            Controller::Player,
        )
    };
    let creature = |world: &mut Setup, x, y| {
        world.create_entity(
            Species::NeutralCreature.parameters(),
            at(x, y),
            Controller::Simulation,
        )
    };
    let victim = world.awaited();
    let striker = character(&mut world, 2, 1);
    let west_of_first = character(&mut world, 4, 1);
    let first = creature(&mut world, 5, 1);
    let east_of_first = character(&mut world, 6, 1);
    let north_of_second = character(&mut world, 7, 2);
    // Spec 0005, S6: it senses by contact alone. A character it sensed in
    // its band would keep it in place, warning, as the waiting crowd never
    // leaves (C25): it roams instead, and strikes whom it meets.
    let contact_only = Species::NeutralCreature.parameters().with_sight_reach(0);
    let second = world.create_entity(contact_only, at(7, 3), Controller::Simulation);
    let third = creature(&mut world, 7, 4);
    let west_of_third = character(&mut world, 6, 4);
    Crowd {
        world: world.start(),
        victim,
        striker,
        west_of_first,
        east_of_first,
        north_of_second,
        west_of_third,
        first,
        second,
        third,
    }
}

/// What a character perceived before the death of `victim`, with the death
/// written in: the victim gone and its corpse on `tile`, after the earlier
/// ones (D2). The stranger has not arrived (D7).
fn with_death(mut before: Snapshot, victim: EntityId, tile: TilePosition) -> Snapshot {
    before
        .entities
        .retain(|perceived| perceived.entity != victim);
    before.corpses.push(corpse(Died::Character, victim, tile));
    before
}

/// What each character perceived just before the last strike of the
/// striker, and the count of perceived changes then.
type Before = (Vec<(EntityId, Snapshot)>, usize);

/// The crowd of `seed`, played up to the death of the victim. `None` when
/// the victim still lives after `MOST_TURNS` turns, or when the first
/// creature kills the character west of it.
///
/// Before the death, the world holds an earlier corpse, a wounded
/// character, a wounded hostile creature and an untouched neutral one: the
/// victim hits the striker once, a character kills the first creature, and
/// another hits the second creature once (A4, A6). Then the striker strikes
/// the victim.
fn crowd_to_the_death(seed: u64) -> Option<(Crowd, Before)> {
    let mut crowd = crowd(seed);
    let Crowd {
        victim,
        striker,
        west_of_first,
        north_of_second,
        first,
        second,
        ..
    } = crowd;
    let living = |world: &World, entity| !deaths(world).contains(&entity);
    let struck = |world: &World, by, struck| {
        world.perceived_changes().iter().any(|change| {
            change.entity == by
                && matches!(
                    change.kind,
                    ChangeKind::Act(Outcome::Hit { target, .. }) if target == struck
                )
        })
    };
    let ready = |world: &World| {
        struck(world, victim, striker)
            && !living(world, first)
            && struck(world, north_of_second, second)
    };
    let mut before = Vec::new();
    let mut seen = 0;
    let died = play_at_most(
        &mut crowd.world,
        |world| {
            let awaited = world.awaited();
            let strike = if (awaited == victim && !struck(world, victim, striker))
                || (awaited == west_of_first && living(world, first))
            {
                Some(Direction::East)
            } else if awaited == north_of_second && !struck(world, north_of_second, second) {
                Some(Direction::South)
            } else if awaited == striker && ready(world) {
                Some(Direction::West)
            } else {
                None
            };
            // B15, B45: a character whose arms the creatures took out of use
            // holds no attack. It waits instead, and its run reaches no
            // scenario: the search moves on to the next seed.
            let Some(direction) = strike.filter(|&direction| {
                world
                    .offers()
                    .iter()
                    .any(|offer| offer.action == Action::attack(direction))
            }) else {
                return Action::Wait;
            };
            if awaited == striker {
                // Every character, as it perceives the world before this
                // strike, which may be the lethal one.
                seen = world.perceived_changes().len();
                before = world
                    .snapshot(striker)
                    .entities
                    .iter()
                    .filter(|perceived| perceived.disposition.is_none())
                    .map(|perceived| (perceived.entity, world.snapshot(perceived.entity)))
                    .collect();
            }
            Action::attack(direction)
        },
        // A run where the first creature kills the character that strikes
        // it never makes the striker ready: it ends there.
        |world| !living(world, victim) || (!living(world, west_of_first) && living(world, first)),
    );
    // B13, B22: a victim that bleeds out dies between two turns, several
    // turns after the last strike, where the claims of the test below find
    // no lethal hit and stale snapshots. This run serves only when a hit
    // empties a carrier of live, the death right behind it.
    let by_a_hit = matches!(
        crowd.world.perceived_changes().get(seen + 1),
        Some(change) if change.entity == victim && change.kind == ChangeKind::Death
    );
    // D12: the claims below read the world as the death left it, so the run
    // serves only when the clock stops at the death and no change comes at a
    // later time. The wounds of the crowd move what its actions cost (B12),
    // and with them the turn the lethal blow ends on.
    let changes = crowd.world.perceived_changes();
    let at_the_death = changes[seen..].first().is_some_and(|lethal| {
        crowd.world.clock() == lethal.time
            && changes[seen..]
                .iter()
                .all(|change| change.time == lethal.time)
    });
    let died = died && !living(&crowd.world, victim) && by_a_hit && at_the_death;
    died.then_some((crowd, (before, seen)))
}

/// The first seed whose crowd run is the scenario of the test below: a
/// predicate on the run. The hostile creature kills the characters north of
/// it and west of the third creature before the victim dies, then every
/// other character of the crowd, and the strangers of those three outlive
/// the ellipsis. At each arrival, no entity but a stranger holds one of the
/// three tiles nearest the start tile: the arrivals choose among free tiles
/// (D8).
fn crowd_seed() -> u64 {
    let nearest = [START, at(2, 1), at(1, 2)];
    seed_where(|seed| {
        let Some((mut crowd, _)) = crowd_to_the_death(seed) else {
            return false;
        };
        let killed = [crowd.north_of_second, crowd.west_of_third, crowd.victim];
        if deaths(&crowd.world) != [crowd.first, killed[0], killed[1], killed[2]] {
            return false;
        }
        let holders = [crowd.striker, crowd.second, crowd.third];
        while crowd.world.stranger_of(crowd.victim).is_none() {
            let seen = crowd.world.perceived_changes().len();
            assert_eq!(crowd.world.submit(Action::Wait), Ok(()));
            let arrived = crowd.world.perceived_changes()[seen..]
                .iter()
                .any(|change| matches!(change.kind, ChangeKind::Arrival(_)));
            let held = holders.iter().any(|&holder| {
                crowd.world.is_embodied(holder) && nearest.contains(&crowd.world.position(holder))
            });
            if arrived && held {
                return false;
            }
        }
        let [Some(north), Some(west), Some(last)] =
            killed.map(|dead| crowd.world.stranger_of(dead))
        else {
            return false;
        };
        let crowd_characters = [
            crowd.victim,
            crowd.striker,
            crowd.west_of_first,
            crowd.east_of_first,
            crowd.north_of_second,
            crowd.west_of_third,
        ];
        !crowd_characters
            .into_iter()
            .any(|character| crowd.world.is_embodied(character))
            && [north, west, last]
                .into_iter()
                .all(|stranger| crowd.world.is_embodied(stranger))
    })
}

#[test]
fn the_death_of_a_character_changes_nothing_else() {
    let (
        Crowd {
            mut world,
            victim,
            striker,
            north_of_second,
            west_of_third,
            first,
            second,
            third,
            ..
        },
        (before, seen),
    ) = crowd_to_the_death(crowd_seed()).expect("the victim dies");
    let time = world.perceived_changes()[seen].time;

    // The lethal hit and the death, then only the waits of the walled-in
    // creatures due at that time. D7: no stranger has arrived yet. The seed
    // of this crowd leaves the location of a hit free, so the part the
    // lethal one names is not a claim here (B25).
    let after = &world.perceived_changes()[seen..];
    let lethal = after.first().copied();
    assert!(
        matches!(
            lethal,
            Some(PerceivedChange {
                time: at,
                entity,
                kind: ChangeKind::Act(Outcome::Hit { target, .. }),
            }) if (at, entity, target) == (time, striker, victim)
        ),
        "{lethal:?}"
    );
    assert_eq!(
        after.get(1),
        Some(&change(time.units(), victim, ChangeKind::Death))
    );
    assert!(
        after[2..].iter().all(|change| {
            [second, third].contains(&change.entity)
                && change.kind == ChangeKind::Act(Outcome::Waited)
        }),
        "{after:?}"
    );
    assert_eq!(world.stranger_of(victim), None);

    // D12: the clock, every other entity, the numbers of its body or its
    // signs, its disposition and the earlier corpse stay as each character
    // perceived them.
    assert_eq!(world.clock(), time);
    let viewers: Vec<EntityId> = before.iter().map(|&(viewer, _)| viewer).collect();
    // The hostile creature killed the characters north of it and across
    // the corner west of the third creature (A3). Their strangers have not
    // arrived yet (D7): four characters perceive the world.
    assert_eq!(
        deaths(&world),
        [first, north_of_second, west_of_third, victim]
    );
    assert_eq!(viewers.len(), 4, "{viewers:?}");
    for (viewer, seen_before) in before {
        if viewer == victim {
            continue;
        }
        assert_eq!(
            world.snapshot(viewer),
            with_death(seen_before, victim, START),
            "seen by {viewer:?}"
        );
    }
    // The preconditions of that claim: what stays is not what a world
    // begins with.
    let seen_by_striker = world.snapshot(striker);
    assert_eq!(
        seen_by_striker.corpses[0],
        corpse(Died::Creature, first, at(5, 1))
    );
    let disposition = |entity| {
        seen_by_striker
            .entities
            .iter()
            .find(|perceived| perceived.entity == entity)
            .map(|perceived| perceived.disposition)
    };
    // B33, R18: the striker reads the numbers of its own body. The victim
    // hit it once, so that body is no longer whole.
    assert_eq!(disposition(striker), Some(None));
    assert!(!reads_itself_whole(&world, striker));
    // C5: the striker is not the target of the creature that killed two
    // characters, so it perceives it neutral. B38: the creature no blow
    // touched shows a whole body. How far the healing of the other one has
    // gone by the death depends on the run: its points go to the blood its
    // wound drained first (B20, B39), and the snapshots above already hold
    // its condition to what the striker perceived before the death.
    for creature in [second, third] {
        assert_eq!(disposition(creature), Some(Some(Disposition::Neutral)));
    }
    assert_eq!(condition_of(&world, striker, third), Condition::Unhurt);

    // D6: no other entity has a stranger, living or dead.
    for other in viewers.into_iter().chain([first, second, third]) {
        if other != victim {
            assert_eq!(world.stranger_of(other), None, "{other:?}");
        }
    }

    // D8: during the ellipsis, the strangers of the two characters the
    // hostile creature killed before the victim arrive first, on the start
    // tile and east of it. The victim's stranger takes the next free tile in
    // row order, south of the start tile. The three are the only characters
    // left, and each perceives the three so.
    through_the_ellipsis(&mut world, victim);
    let strangers =
        [north_of_second, west_of_third, victim].map(|dead| stranger_after(&world, dead));
    let characters: Vec<EntityId> = world
        .snapshot(strangers[2])
        .entities
        .iter()
        .filter(|perceived| perceived.disposition.is_none())
        .map(|perceived| perceived.entity)
        .collect();
    assert_eq!(characters, strangers);
    let expected = [START, at(2, 1), at(1, 2)];
    for viewer in characters {
        let snapshot = world.snapshot(viewer);
        let positions = strangers.map(|stranger| {
            snapshot
                .entities
                .iter()
                .find(|perceived| perceived.entity == stranger)
                .map(|perceived| perceived.position)
        });
        assert_eq!(positions, expected.map(Some), "seen by {viewer:?}");
    }
}

/// D8: the start tile, then the floor tiles one move from it, in row order
/// from the north, each row from the west. Then a tile two moves away,
/// reached through tiles that entities hold: moves ignore every entity.
#[test]
fn the_stranger_takes_the_nearest_free_floor_tile_in_row_order() {
    let held_around_the_start = [at(2, 1), at(1, 2), at(2, 2)];
    for held in 0..=held_around_the_start.len() {
        // The first character holds the start tile. The victim dies far
        // from it, south of the striker.
        let (mut world, victim, striker) = on_lethal_hits(|seed| {
            let mut world = Setup::new(seed, Speed::new(1));
            for &tile in &held_around_the_start[..held] {
                world.create_entity(Species::Character.parameters(), tile, Controller::Player);
            }
            let victim = world.create_entity(
                Species::Character.parameters(),
                at(4, 4),
                Controller::Player,
            );
            let striker = world.create_entity(
                Species::Character.parameters(),
                at(4, 3),
                Controller::Player,
            );
            (world.start(), victim, striker)
        });

        strike_to_death(&mut world, striker, Direction::South, victim);
        through_the_ellipsis(&mut world, victim);

        let stranger = stranger_after(&world, victim);
        let expected = [at(2, 1), at(1, 2), at(2, 2), at(3, 1)][held];
        assert_eq!(world.position(stranger), expected, "{held} held");
        // D2: the corpse lies where the victim died, not where its stranger
        // arrives.
        assert_eq!(
            world.snapshot(striker).corpses,
            [corpse(Died::Character, victim, at(4, 4))],
            "{held} held"
        );
    }
}

/// D8: the dead character holds no tile, so its own tile may be the
/// nearest free one.
#[test]
fn the_stranger_takes_the_tile_of_the_death_when_it_is_the_nearest_free_one() {
    // The first character holds the start tile. The victim stands east of
    // it, the first tile one move away in row order, and is struck from
    // the east.
    let (mut world, victim, striker) = on_lethal_hits(|seed| {
        let mut world = Setup::new(seed, Speed::new(1));
        let victim = world.create_entity(
            Species::Character.parameters(),
            at(2, 1),
            Controller::Player,
        );
        let striker = world.create_entity(
            Species::Character.parameters(),
            at(3, 1),
            Controller::Player,
        );
        (world.start(), victim, striker)
    });

    strike_to_death(&mut world, striker, Direction::West, victim);
    through_the_ellipsis(&mut world, victim);

    let stranger = stranger_after(&world, victim);
    assert_eq!(world.position(stranger), at(2, 1));
}

/// D8: the search starts from the tile where the first character started,
/// not from where it stands.
#[test]
fn the_stranger_arrives_on_the_start_tile_after_the_first_character_walked_away() {
    // From (3, 1), the first free tile one move away in row order would be
    // (2, 1).
    let away = at(3, 1);
    let (mut world, victim, striker) = on_lethal_hits(|seed| {
        let mut world = Setup::new(seed, Speed::new(1));
        let victim = world.create_entity(
            Species::Character.parameters(),
            at(4, 4),
            Controller::Player,
        );
        let striker = world.create_entity(
            Species::Character.parameters(),
            at(4, 3),
            Controller::Player,
        );
        (world.start(), victim, striker)
    });
    let first = world.awaited();

    play(
        &mut world,
        |world| match world.awaited() {
            awaited if awaited == first && world.position(first) != away => {
                Action::Move(Direction::East)
            }
            awaited if awaited == striker && world.is_embodied(victim) => {
                Action::attack(Direction::South)
            }
            _ => Action::Wait,
        },
        |world| world.stranger_of(victim).is_some(),
    );

    assert_eq!(world.position(first), away);
    let stranger = stranger_after(&world, victim);
    assert_eq!(world.position(stranger), START);
}

/// R4, R11, D8: the tiles rank by the count of moves, not by the distance
/// in a straight line.
#[test]
fn the_stranger_takes_the_tile_fewest_moves_away_not_the_nearest_in_a_straight_line() {
    // With the first character, characters hold every floor tile within 5
    // moves of the start tile.
    let within_five_moves = [
        at(2, 1),
        at(3, 1),
        at(4, 1),
        at(5, 1),
        at(6, 1),
        at(1, 2),
        at(2, 2),
        at(3, 2),
        at(4, 2),
        at(1, 3),
        at(2, 3),
        at(3, 3),
        at(4, 3),
        at(5, 3),
        at(1, 4),
        at(2, 4),
        at(3, 4),
        at(4, 4),
        at(5, 4),
        at(6, 4),
        at(4, 5),
        at(4, 6),
    ];
    let (mut world, victim, striker) = on_lethal_hits(|seed| {
        let mut world = Setup::new(seed, Speed::new(1));
        for tile in within_five_moves {
            world.create_entity(Species::Character.parameters(), tile, Controller::Player);
        }
        let striker = world.create_entity(
            Species::Character.parameters(),
            at(7, 2),
            Controller::Player,
        );
        let victim = world.create_entity(
            Species::Character.parameters(),
            at(7, 3),
            Controller::Player,
        );
        (world.start(), victim, striker)
    });

    strike_to_death(&mut world, striker, Direction::South, victim);
    through_the_ellipsis(&mut world, victim);

    // (6, 2) is the nearest free tile in a straight line. R11 forbids the
    // diagonal past the wall at (5, 2), so it is 6 moves away, as (7, 1)
    // is, and (7, 1) comes first in row order.
    let stranger = stranger_after(&world, victim);
    assert_eq!(world.position(stranger), at(7, 1));
}

#[test]
fn a_stranger_dies_in_turn_and_a_second_stranger_arrives() {
    let seed = seed_of_hits(duel(0).striker);
    let run = || {
        let Duel {
            mut world,
            victim,
            striker,
        } = duel(seed);
        strike_to_death(&mut world, striker, Direction::West, victim);
        through_the_ellipsis(&mut world, victim);
        let first = stranger_after(&world, victim);
        let seen = world.perceived_changes().len();
        strike_to_death(&mut world, striker, Direction::West, first);
        through_the_ellipsis(&mut world, first);
        (world, victim, striker, first, seen)
    };
    let (mut world, victim, striker, first, seen) = run();

    // D13: the stranger dies like any character. Its lethal hit is followed
    // by its death, the waits of the striker through the ellipsis, then the
    // arrival of its own stranger, 10 000 after the death.
    let second = stranger_after(&world, first);
    // B25: the strikes that kill a stranger come after the three the seed
    // pins, so their location is free. B22: what runs out of the stranger
    // first, a carrier of live or its blood, is free with them, so the
    // death is read from the list and not from the hit before it.
    let died = world
        .perceived_changes()
        .iter()
        .position(|change| change.entity == first && change.kind == ChangeKind::Death)
        .expect("the stranger died");
    let changes = world.perceived_changes().to_vec();
    let time = changes[died].time.units();
    let waited = ChangeKind::Act(Outcome::Waited);
    // A8, B22: what killed it came at the time of the death, right before.
    assert_eq!(changes[died - 1].time, changes[died].time);
    // D19: the striker waits through the ellipsis, for 50 at a time (R6),
    // and nothing else happens until the arrival of the second stranger,
    // 10 000 after the death (D18).
    let (waits, arrival) = changes[died + 1..].split_at(changes.len() - died - 2);
    assert!(
        waits
            .iter()
            .all(|change| (change.entity, change.kind) == (striker, waited)),
        "{waits:?}"
    );
    assert!(
        waits
            .windows(2)
            .all(|pair| pair[1].time.units() - pair[0].time.units() == 50),
        "{waits:?}"
    );
    assert_eq!(
        arrival,
        [change(time + 10_000, second, ChangeKind::Arrival(START))]
    );
    assert!(died >= seen);
    assert_eq!(deaths(&world), [victim, first]);

    // F3, D6: `stranger_of` answers each one. F2: every id is new.
    assert_eq!(world.stranger_of(victim), Some(first));
    assert_eq!(world.stranger_of(first), Some(second));
    assert_eq!(world.stranger_of(second), None);
    assert_eq!(world.stranger_of(striker), None);
    let ids = [victim, striker, first, second];
    for (index, id) in ids.iter().enumerate() {
        assert!(!ids[..index].contains(id), "{id:?} is issued twice");
    }
    assert_eq!(world.position(second), START);
    // D9: the striker, due at the arrival, comes before the second stranger.
    assert_eq!(
        (world.awaited(), world.clock()),
        (striker, Time::new(time + 10_000))
    );
    assert_eq!(world.submit(Action::Wait), Ok(()));
    assert_eq!(
        (world.awaited(), world.clock()),
        (second, Time::new(time + 10_000))
    );

    // D2, D4: both corpses say a character, in the order of the deaths, in
    // the snapshot of the striker.
    assert_eq!(
        world.snapshot(striker).corpses,
        [
            corpse(Died::Character, victim, START),
            corpse(Died::Character, first, START),
        ]
    );

    // Issue #40: the seed and the command log replay both strangers.
    let mut replay = duel(seed).world;
    for &action in world.command_log() {
        assert_eq!(replay.submit(action), Ok(()), "{action:?}");
    }
    assert_eq!(replay.stranger_of(first), Some(second));
    assert_eq!(replay, world);
}
