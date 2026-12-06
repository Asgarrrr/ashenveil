//! Acceptance of spec 0004, slice S2: a death opens an ellipsis (D7 to
//! D12, D17 to D19).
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
use ash_sim::action::Action;
use ash_sim::body::Body;
use ash_sim::body::plan::{BodyPlan, Part};
use ash_sim::combat::Condition;
use ash_sim::controller::Controller;
use ash_sim::death::Died;
use ash_sim::perception::{
    ChangeKind, Disposition, Outcome, PerceivedChange, PerceivedCorpse, PerceivedHealth,
};
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

#[path = "perception/act.rs"]
mod act;
#[path = "perception/change.rs"]
mod change;
#[path = "chase/chase.rs"]
mod chase;
#[path = "perception/deaths.rs"]
mod deaths;
#[path = "draw/location.rs"]
mod location;
#[path = "chase/move_toward.rs"]
mod move_toward;
#[path = "perception/perceived.rs"]
mod perceived;
#[path = "draw/seed.rs"]
mod seed;
#[path = "draw/strike.rs"]
mod strike;
#[path = "chase/strike_or_chase.rs"]
mod strike_or_chase;
#[path = "world/tile.rs"]
mod tile;

use act::act;
use change::change;
use deaths::deaths;
use location::lands_on;
use move_toward::move_toward;
use perceived::perceived;
use seed::seed_where;
use strike::strikes;
use strike_or_chase::strike_or_chase;
use tile::at;

/// D18, B42: a stranger waiting would heal a whole body from nothing: its
/// 20 of blood plus the 30 of the maxima of a biped, times its healing time
/// of 200.
const ELLIPSIS: u64 = 10_000;

/// B27: the extra base cost of an action that names no part.
const NO_EXTRA: ActionCost = ActionCost::new(0);

/// B6: the plan of both creatures, whose costs this target prices.
const QUADRUPED: BodyPlan = BodyPlan::Quadruped;

/// Turns after which a play that has not ended fails.
const MOST_TURNS: usize = 2_000;

/// Where the first character of every world starts (D8).
const START: TilePosition = TilePosition { x: 1, y: 1, z: 0 };

/// The time of the death of `entity`.
fn death_time(world: &World, entity: EntityId) -> u64 {
    world
        .perceived_changes()
        .iter()
        .find(|change| change.entity == entity && change.kind == ChangeKind::Death)
        .map(|change| change.time.units())
        .unwrap_or_else(|| panic!("{entity:?} never died"))
}

/// R17, D11: the changes the controller of `first` perceived: those of
/// each character it drove, in turn.
fn controller(world: &World, first: EntityId) -> Vec<PerceivedChange> {
    std::iter::successors(Some(first), |&character| world.stranger_of(character))
        .flat_map(|character| world.perceived_changes_of(character))
        .collect()
}

/// Submits `choose` for the awaited entity, turn after turn, until `done`.
fn play(
    world: &mut World,
    mut choose: impl FnMut(&World) -> Action,
    done: impl Fn(&World) -> bool,
) {
    for _ in 0..MOST_TURNS {
        if done(world) {
            return;
        }
        let action = choose(world);
        assert_eq!(world.submit(action), Ok(()), "{action:?}");
    }
    panic!("not done after {MOST_TURNS} turns");
}

/// The awaited character strikes `target` when the rules offer that strike,
/// and walks toward it otherwise.
fn hunt(world: &World, target: EntityId) -> Action {
    strike_or_chase(world, world.position(target))
}

/// The changes of condition of `entity` the world perceived, in order.
fn conditions_of(world: &World, entity: EntityId) -> Vec<PerceivedChange> {
    world
        .perceived_changes()
        .iter()
        .filter(|change| change.entity == entity && matches!(change.kind, ChangeKind::Condition(_)))
        .copied()
        .collect()
}

/// The creature that `viewer` perceives on `tile`.
fn creature_on(world: &World, viewer: EntityId, tile: TilePosition) -> EntityId {
    world
        .snapshot(viewer)
        .entities
        .iter()
        .find(|perceived| perceived.position == tile)
        .map(|perceived| perceived.entity)
        .unwrap_or_else(|| panic!("{viewer:?} perceives no creature on {tile:?}"))
}

/// C38: the start tiles of the being hostile by nature and of the neutral
/// creature in the skeleton world (`fixed_map`).
const HOSTILE_START: TilePosition = TilePosition { x: 27, y: 2, z: 0 };
const NEUTRAL_START: TilePosition = TilePosition { x: 20, y: 9, z: 0 };

/// The skeleton world of `seed` after the death of its character: it walked
/// to the being hostile by nature, struck it until one strike hit, then
/// waited next to it until it died. Returns the world, the character and
/// the creature.
fn skeleton_death_on(seed: u64) -> (World, EntityId, EntityId) {
    let mut world = World::skeleton(seed);
    let character = world.awaited();
    let hostile = creature_on(&world, character, HOSTILE_START);
    play(
        &mut world,
        |world| {
            let struck = world.perceived_changes().iter().any(|change| {
                matches!(
                    change.kind,
                    ChangeKind::Act(Outcome::Hit { target, .. }) if target == hostile
                )
            });
            if struck {
                move_toward(world, world.position(hostile))
            } else {
                hunt(world, hostile)
            }
        },
        |world| !world.is_embodied(character),
    );
    (world, character, hostile)
}

/// The first seed of the skeleton world where the character lands a hit on
/// the torso of the hostile creature before it dies, and where a creature
/// acts at the time of the arrival: a predicate on the run. B25: the torso
/// is pinned so the creature misses a known count of points, 3 of the 6 of
/// a quadruped's torso, whatever the location draw.
fn skeleton_seed() -> u64 {
    // The ids do not depend on the seed (`draw/seed.rs`), so the character
    // of any skeleton world names the attacker of the draw.
    let attacker = World::skeleton(0).awaited();
    seed_where(|seed| {
        if lands_on(seed, attacker, 0, BodyPlan::Quadruped) != Part::Torso {
            return false;
        }
        let (world, character, hostile) = skeleton_death_on(seed);
        let arrival = death_time(&world, character) + ELLIPSIS;
        let changes = world.perceived_changes();
        changes
            .iter()
            .any(|change| change.entity == character && is_a_hit_on(change.kind, hostile))
            && changes.iter().any(|change| {
                change.time == Time::new(arrival) && matches!(change.kind, ChangeKind::Act(_))
            })
    })
}

/// A11, B36: whether `kind` is an act that hit `target`, on whatever part
/// its location draw named.
fn is_a_hit_on(kind: ChangeKind, target: EntityId) -> bool {
    matches!(kind, ChangeKind::Act(Outcome::Hit { target: struck, .. }) if struck == target)
}

/// The rank in the changes of the world of the one hit of `character` on
/// `hostile`.
fn the_hit(world: &World, character: EntityId, hostile: EntityId) -> usize {
    let changes = world.perceived_changes();
    let is_the_hit =
        |change: &PerceivedChange| change.entity == character && is_a_hit_on(change.kind, hostile);
    let hit = changes.iter().position(is_the_hit).expect("the hit");
    assert!(!changes[hit + 1..].iter().any(is_the_hit), "a second hit");
    hit
}

/// R6: the cost of the act of a creature at `speed` that had `outcome`. The
/// direction of a move or an attack changes no cost (R5, A5). B27, B43,
/// B44: a creature that aims names the part of its hit, a part of the biped
/// it strikes, and pays the extra base cost of that part; this target reads
/// no miss of a creature that aims. B14, B17: the seed pins every hit of
/// this run on a torso, which carries neither think nor walk, so no factor of
/// the body of either creature moves its costs and a whole body prices them.
fn cost_of(outcome: Outcome, speed: Speed, aims: bool) -> u64 {
    let (action, extra) = match outcome {
        Outcome::Hit { part, .. } if aims => {
            let Some(planned) = BodyPlan::Biped.planned(part) else {
                panic!("a biped holds no {part:?}")
            };
            (
                Action::Attack {
                    direction: Direction::North,
                    aim: Some(part),
                },
                planned.extra_base_cost(),
            )
        }
        Outcome::Missed(_) if aims => panic!("a missed aim names no part"),
        Outcome::Waited => (Action::Wait, NO_EXTRA),
        Outcome::Stepped(direction) => (Action::Move(direction), NO_EXTRA),
        Outcome::Bumped(_) => (Action::Move(Direction::North), NO_EXTRA),
        Outcome::Hit { .. } | Outcome::Missed(_) => (Action::attack(Direction::North), NO_EXTRA),
        Outcome::Warned(target) => (Action::Warn(target), NO_EXTRA),
    };
    action
        .cost(QUADRUPED, Body::whole(QUADRUPED, 0), speed, extra)
        .units()
}

/// `skeleton_death_on` the first seed of `skeleton_seed`.
fn skeleton_death() -> (World, EntityId, EntityId) {
    skeleton_death_on(skeleton_seed())
}

#[test]
fn in_the_skeleton_world_the_controller_perceives_the_hit_the_death_then_the_arrival_10_000_later()
{
    let (world, character, hostile) = skeleton_death();
    let stranger = world.stranger_of(character).expect("the stranger arrived");
    let died = death_time(&world, character);
    let arrival = died + ELLIPSIS;

    // D10, D17: the lethal hit, the death, then the arrival, stamped at the
    // end of the ellipsis, and nothing from inside it. D9: the creatures due
    // then act after the arrival; then the world awaits the stranger.
    let seen = controller(&world, character);
    let lethal = seen
        .iter()
        .rposition(|change| is_a_hit_on(change.kind, character))
        .expect("the lethal hit");
    let neutral = creature_on(&World::skeleton(0), character, NEUTRAL_START);
    // B36: the part of the lethal hit is the one its location draw named,
    // which this test does not pin: the order and the times are the claim.
    assert_eq!(
        (seen[lethal].time, seen[lethal].entity),
        (Time::new(died), hostile)
    );
    assert_eq!(
        seen.get(lethal + 1..lethal + 3),
        Some(
            &[
                change(died, character, ChangeKind::Death),
                change(arrival, stranger, ChangeKind::Arrival(START)),
            ][..]
        )
    );
    let after = &seen[lethal + 3..];
    assert!(
        after.iter().all(|change| {
            change.time == Time::new(arrival) && [hostile, neutral].contains(&change.entity)
        }),
        "{after:?}"
    );
    assert_eq!(world.awaited(), stranger);
    assert_eq!(world.clock(), Time::new(arrival));
    // D9: a creature due at the time of the arrival acts after it. The seed
    // has one.
    let changes = world.perceived_changes();
    let arrived = changes
        .iter()
        .position(|change| change.entity == stranger)
        .expect("the arrival");
    let due_then: Vec<usize> = changes
        .iter()
        .enumerate()
        .filter(|(_, change)| {
            change.time == Time::new(arrival) && matches!(change.kind, ChangeKind::Act(_))
        })
        .map(|(rank, _)| rank)
        .collect();
    assert!(!due_then.is_empty(), "no creature acts at {arrival}");
    assert!(
        due_then.iter().all(|&rank| rank > arrived),
        "{:?}",
        &changes[arrived..]
    );

    // D19: the world ran meanwhile. Only the creatures changed, each
    // acting when due through the ellipsis: from the cost of a move after
    // the death at the latest, or of the lethal blow for its striker, never
    // more than the cost of a move apart, at its speed (R6, B27).
    let inside = |entity| -> Vec<u64> {
        world
            .perceived_changes()
            .iter()
            .filter(|change| change.entity == entity)
            .map(|change| change.time.units())
            .filter(|time| (died + 1..arrival).contains(time))
            .collect()
    };
    let span = |entity| {
        let times = inside(entity);
        let longest = times
            .windows(2)
            .map(|pair| match pair[1].checked_sub(pair[0]) {
                Some(gap) => gap,
                None => panic!("the time went back: {pair:?}"),
            })
            .max();
        (times.first().copied(), times.last().copied(), longest)
    };
    // C34, B44: the being hostile by nature acts at speed 1 and aims, the
    // neutral creature at speed 2 with no aim.
    let speeds = [
        (hostile, Speed::new(1), true),
        (neutral, Speed::new(2), false),
    ];
    let ChangeKind::Act(blow) = seen[lethal].kind else {
        panic!("the lethal hit is an act")
    };
    for (entity, speed, aims) in speeds {
        let (first, _, longest) = span(entity);
        let most = Action::Move(Direction::North)
            .cost(QUADRUPED, Body::whole(QUADRUPED, 0), speed, NO_EXTRA)
            .units();
        let reach = if entity == hostile {
            cost_of(blow, speed, aims)
        } else {
            most
        };
        assert!(
            first.is_some_and(|first| first <= died + reach)
                && longest.is_some_and(|longest| longest <= most),
            "{entity:?}: {:?}",
            span(entity)
        );
    }
    // R6: across the whole ellipsis, from its last act at the death at the
    // latest, each act of a creature follows the one before it by the cost
    // of that one. Its last act before the arrival leaves it due at the
    // arrival or later, so it lost no turn before the arrival.
    for (entity, speed, aims) in speeds {
        let acts: Vec<(u64, Outcome)> = world
            .perceived_changes()
            .iter()
            .filter(|change| change.entity == entity)
            .filter_map(|change| match change.kind {
                ChangeKind::Act(outcome) => Some((change.time.units(), outcome)),
                _ => None,
            })
            .collect();
        let from = acts
            .iter()
            .rposition(|&(time, _)| time <= died)
            .expect("an act before the death");
        for pair in acts[from..].windows(2) {
            let [(time, outcome), (next, _)] = [pair[0], pair[1]];
            assert_eq!(
                next - time,
                cost_of(outcome, speed, aims),
                "{entity:?}: {pair:?}"
            );
        }
        let &(last, outcome) = acts
            .iter()
            .rev()
            .find(|&&(time, _)| time < arrival)
            .expect("an act before the arrival");
        assert!(
            last + cost_of(outcome, speed, aims) >= arrival,
            "{entity:?}: {:?}",
            (last, outcome)
        );
    }
    let others: Vec<PerceivedChange> = world
        .perceived_changes()
        .iter()
        .filter(|change| (died + 1..arrival).contains(&change.time.units()))
        .filter(|change| ![hostile, neutral].contains(&change.entity))
        .copied()
        .collect();
    assert_eq!(others, []);
}

#[test]
fn a_creature_wounded_before_the_death_heals_during_the_ellipsis() {
    let (world, character, hostile) = skeleton_death();
    let stranger = world.stranger_of(character).expect("the stranger arrived");

    // D12, A11, B35: the hit left the creature wounded, at the time of the
    // hit, before the death. H4, B38, B40: its waits during the ellipsis
    // made it whole again, so unhurt, before the arrival, at its 4th wait
    // after the hit. The hit removed 3 of the 6 points of the torso the
    // seed pinned (B37), and the wound it opened drained 6 blood: the hurt
    // torso halves retain, so the wound drains 2 per 100 over its 300 time
    // units (B18, B20, B21). A creature regains one point for each 20 of
    // waiting (H3, C34), and a wait costs 50 at speed 1 (R6), so its waits
    // give 2 points, then 3 with the remainder, and the 4th reaches the 9
    // the body misses. It roams between them, which heals nothing (H1).
    let died = death_time(&world, character);
    let conditions = conditions_of(&world, hostile);
    let changes = world.perceived_changes();
    let hit = the_hit(&world, character, hostile);
    let healed = changes[hit..]
        .iter()
        .filter(|change| {
            change.entity == hostile && change.kind == ChangeKind::Act(Outcome::Waited)
        })
        .nth(3)
        .expect("4 waits of the creature after the hit");
    assert_eq!(
        conditions
            .iter()
            .map(|change| change.kind)
            .collect::<Vec<_>>(),
        [
            ChangeKind::Condition(Condition::Wounded),
            ChangeKind::Condition(Condition::Unhurt),
        ]
    );
    assert!(conditions[0].time.units() < died, "{conditions:?}");
    assert_eq!(conditions[0].time, changes[hit].time);
    assert_eq!(conditions[1].time, healed.time);
    assert!(
        (died + 1..died + ELLIPSIS).contains(&conditions[1].time.units()),
        "{conditions:?}"
    );
    // A precondition, not the claim: at the arrival it stands more than 6
    // tiles from the stranger, so beyond its critical zone (C25). Its
    // disposition toward the stranger is neutral by C5: a disposition is
    // toward one character. The end of its intention is proved in
    // `pursuit.rs::the_death_of_its_target_ends_the_intention_at_its_next_turn_where_it_chooses_again`.
    let (from, to) = (world.position(hostile), world.position(stranger));
    assert!(from.x.abs_diff(to.x).max(from.y.abs_diff(to.y)) > 6);
    let seen = perceived(&world, stranger, hostile);
    // R18, B34: the stranger reads the signs of the creature, never its
    // numbers.
    let PerceivedHealth::Sensed(sensed) = seen.health else {
        panic!("{stranger:?} reads the numbers of {hostile:?}")
    };
    assert_eq!(
        (seen.disposition, sensed.condition),
        (Some(Disposition::Neutral), Condition::Unhurt)
    );
}

#[test]
fn the_skeleton_run_through_an_ellipsis_replays_identically() {
    let (world, _, _) = skeleton_death();
    let mut replay = World::skeleton(skeleton_seed());
    for &action in world.command_log() {
        assert_eq!(replay.submit(action), Ok(()), "{action:?}");
    }
    assert_eq!(replay, world);
}

/// The victim stands on the start tile and waits. The striker stands east
/// of it and strikes it. Both have speed 1, the victim is due first (R8),
/// and every strike hits its torso: the torso of a biped runs out of points
/// at the third, which takes live from the body and kills it (B13, B37).
struct Duel {
    world: World,
    victim: EntityId,
    striker: EntityId,
}

/// B37: the hits on one torso the victim of a duel takes. Its 8 points fall
/// by 3 at each, and its waits give one back at the third (H3).
const HITS: u64 = 3;

/// The time of the victim's death in a duel.
const DIED: u64 = 200;

fn duel() -> Duel {
    duel_with(|_| ()).0
}

/// The duel, on a world where `extras` creates more entities after the
/// striker, before the first turn.
fn duel_with<T>(extras: impl Fn(&mut Setup) -> T) -> (Duel, T) {
    let cast = |seed| {
        let mut world = Setup::new(seed, Speed::new(1));
        let victim = world.awaited();
        let striker = world.create_entity(
            Species::Character.parameters(),
            at(2, 1),
            Controller::Player,
        );
        let extra = extras(&mut world);
        (world.start(), victim, striker, extra)
    };
    let (_, _, striker, _) = cast(0);
    // B25: the location of each of the striker's first seven hits is pinned.
    // Three kill the victim, a biped, on its torso. The four next kill the
    // two creatures that `a_stranger_recognizes_no_corpse_of_a_death_during_the_ellipsis`
    // hunts, two hits per quadruped torso: a provoked creature strikes back
    // (C31), so a hunt whose locations the draws leave open could kill the
    // striker instead. B15: its wounds would then raise what each of its
    // attacks costs, and it would lose a trade it wins whole. The other tests
    // of the duel reach no fourth hit.
    let (mut world, victim, striker, extra) = cast(seed_where(|seed| {
        (0..HITS).all(|index| {
            strikes(seed, striker, index)
                && lands_on(seed, striker, index, BodyPlan::Biped) == Part::Torso
        }) && (HITS..HITS + 4)
            .all(|index| lands_on(seed, striker, index, BodyPlan::Quadruped) == Part::Torso)
    }));
    play(
        &mut world,
        |world| {
            if world.awaited() == striker {
                Action::attack(Direction::West)
            } else {
                Action::Wait
            }
        },
        |world| !world.is_embodied(victim),
    );
    assert_eq!(death_time(&world, victim), DIED);
    (
        Duel {
            world,
            victim,
            striker,
        },
        extra,
    )
}

#[test]
fn with_no_entity_due_at_the_arrival_the_stranger_takes_its_first_turn_then() {
    let Duel {
        mut world,
        victim,
        striker,
    } = duel();

    // R6: the striker waits for 50 up to 9950 after the death, then moves
    // east for 100, past the arrival.
    play(
        &mut world,
        |_| Action::Wait,
        |world| world.clock() == Time::new(DIED + ELLIPSIS - 50),
    );
    assert_eq!(world.awaited(), striker);
    assert_eq!(world.submit(Action::Move(Direction::East)), Ok(()));

    let stranger = world.stranger_of(victim).expect("the stranger arrived");
    assert_eq!(world.awaited(), stranger);
    assert_eq!(world.clock(), Time::new(DIED + ELLIPSIS));
    assert_eq!(
        world.perceived_changes_of(stranger).collect::<Vec<_>>(),
        [change(
            DIED + ELLIPSIS,
            stranger,
            ChangeKind::Arrival(START)
        )]
    );
}

#[test]
fn time_stops_at_each_turn_of_the_living_character_until_its_waits_reach_the_arrival() {
    let Duel {
        mut world,
        victim,
        striker,
    } = duel();

    // D7, D19, R2: the striker struck for 100. The world awaits it at each
    // of its waits, and the stranger does not exist until the clock reaches
    // the end of the ellipsis.
    let mut turns = Vec::new();
    while world.stranger_of(victim).is_none() {
        assert_eq!(world.awaited(), striker);
        turns.push(world.clock().units());
        assert_eq!(world.submit(Action::Wait), Ok(()));
        assert!(turns.len() < MOST_TURNS, "no arrival in {MOST_TURNS} turns");
    }
    let expected: Vec<u64> = (DIED + 100..DIED + ELLIPSIS).step_by(50).collect();
    assert_eq!(turns, expected);
    assert_eq!(world.clock(), Time::new(DIED + ELLIPSIS));
}

#[test]
fn the_arrival_comes_before_the_living_character_due_then_and_the_stranger_after_it() {
    let Duel {
        mut world,
        victim,
        striker,
    } = duel();
    play(
        &mut world,
        |_| Action::Wait,
        |world| world.stranger_of(victim).is_some(),
    );
    let stranger = world.stranger_of(victim).expect("the stranger arrived");

    // D9: the striker became due at the arrival time after the death. The
    // arrival comes first, then the striker, then the stranger.
    assert_eq!(world.awaited(), striker);
    assert_eq!(world.submit(Action::Wait), Ok(()));
    assert_eq!(world.awaited(), stranger);
    let arrived = DIED + ELLIPSIS;
    let changes = world.perceived_changes();
    assert_eq!(
        changes[changes.len() - 3..],
        [
            act(arrived - 50, striker, Outcome::Waited),
            change(arrived, stranger, ChangeKind::Arrival(START)),
            act(arrived, striker, Outcome::Waited),
        ]
    );
}

#[test]
fn the_tile_of_the_arrival_is_chosen_at_the_arrival_not_at_the_death() {
    let Duel {
        mut world,
        victim,
        striker,
    } = duel();

    // D8: the victim left the start tile free at its death. The striker
    // steps onto it, so the stranger takes the nearest free tile: east of
    // it, where the striker stood.
    assert_eq!(world.awaited(), striker);
    assert_eq!(world.submit(Action::Move(Direction::West)), Ok(()));
    play(
        &mut world,
        |_| Action::Wait,
        |world| world.stranger_of(victim).is_some(),
    );
    let stranger = world.stranger_of(victim).expect("the stranger arrived");
    assert_eq!(world.position(striker), START);
    assert_eq!(world.position(stranger), at(2, 1));
    assert_eq!(
        world.perceived_changes_of(stranger).next(),
        Some(change(
            DIED + ELLIPSIS,
            stranger,
            ChangeKind::Arrival(at(2, 1))
        ))
    );
}

#[test]
fn a_stranger_recognizes_no_corpse_of_a_death_during_the_ellipsis() {
    // Two neutral creatures at speed 1, which live through the death. The
    // striker hunts the first during the ellipsis, the second after the
    // arrival.
    let neutral = Species::NeutralCreature
        .parameters()
        .with_speed(Speed::new(1));
    let (
        Duel {
            mut world,
            victim,
            striker,
        },
        [early, late],
    ) = duel_with(|world| {
        [at(7, 1), at(7, 4)].map(|tile| world.create_entity(neutral, tile, Controller::Simulation))
    });
    let hunter = |target| {
        move |world: &World| {
            if world.awaited() == striker {
                hunt(world, target)
            } else {
                Action::Wait
            }
        }
    };
    play(&mut world, hunter(early), |world| !world.is_embodied(early));
    let early_died = death_time(&world, early);
    assert!(early_died < DIED + ELLIPSIS, "{early_died}");
    play(
        &mut world,
        |_| Action::Wait,
        |world| world.stranger_of(victim).is_some(),
    );
    let stranger = world.stranger_of(victim).expect("the stranger arrived");
    play(&mut world, hunter(late), |world| !world.is_embodied(late));
    assert_eq!(deaths(&world), [victim, early, late]);

    // D4, D11: the stranger perceived alive only the late creature. The
    // striker perceived all three.
    let corpses = |viewer| {
        world
            .snapshot(viewer)
            .corpses
            .into_iter()
            .map(|corpse: PerceivedCorpse| (corpse.died, corpse.entity))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        corpses(stranger),
        [
            (Died::Character, None),
            (Died::Creature, None),
            (Died::Creature, Some(late)),
        ]
    );
    assert_eq!(
        corpses(striker),
        [
            (Died::Character, Some(victim)),
            (Died::Creature, Some(early)),
            (Died::Creature, Some(late)),
        ]
    );
}
