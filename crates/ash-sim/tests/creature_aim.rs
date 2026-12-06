//! Acceptance of spec 0008, slice S6: a creature aims (B27, B31, B43, B44,
//! B46).
//!
//! The fixed map, with x to the east and y to the south
//! (`crates/ash-sim/tests/fixed_map.rs`). The first character of every world
//! starts at (1, 1). `world/ambush.rs` puts a being hostile by nature beside
//! a character in the open hall, under the simulation (C1).

use core::num::NonZeroU64;

use ash_core::draw::{self, Purpose};
use ash_core::entity::{EntityId, Speed};
use ash_core::tile::Direction;
use ash_sim::action::Action;
use ash_sim::body::plan::{BodyPlan, Part};
use ash_sim::controller::Controller;
use ash_sim::perception::{ChangeKind, Outcome};
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

#[path = "world/aim.rs"]
mod aim;
#[path = "world/ambush.rs"]
mod ambush;
#[path = "perception/attacks.rs"]
mod attacks;
#[path = "world/duel.rs"]
#[expect(
    dead_code,
    reason = "`ambush` and `points` read it, and this test builds no duel"
)]
mod duel;
#[path = "draw/location.rs"]
mod location;
#[path = "perception/outcomes.rs"]
mod outcomes;
#[path = "perception/perceived.rs"]
mod perceived;
#[path = "perception/points.rs"]
mod points;
#[path = "draw/seed.rs"]
mod seed;
#[path = "draw/strike.rs"]
mod strike;
#[path = "world/tile.rs"]
mod tile;
#[path = "world/turns.rs"]
mod turns;

use aim::aim_east;
use ambush::ambush;
use attacks::attacks;
use location::lands_on;
use outcomes::outcomes_of;
use points::points;
use seed::{seed_where, seeds_where};
use strike::strikes;
use tile::at;
use turns::act_as;

/// Any seed: the claims of the tests that use it hold on every seed.
const SEED: u64 = 7;

/// The seeds a claim on the part a creature names reads, for each part.
const SEEDS_PER_PART: usize = 4;

/// B6, B44: the parts of a biped that carry live, in plan order. Both are
/// unhurt in a whole body, so the aim of the being hostile by nature picks
/// between the two.
const LIVE_OF_A_BIPED: [Part; 2] = [Part::Head, Part::Torso];

/// The attacks of the being hostile by nature that the run of many attacks
/// reads.
const ATTACKS: usize = 4;

/// Waits after which a test that waits for the acts of a creature fails by
/// assertion. Three characters wait 5 each at speed 10, and an aimed attack
/// of the creature costs 250 or 300.
const MOST_WAITS: usize = 2_000;

/// B43, B46: the part of a biped the aim draw number `index` of `creature`
/// names on the world of `seed`, when both carriers of live qualify: the
/// draw mapped below two picks among them in plan order.
fn aims_at(seed: u64, creature: EntityId, index: u64) -> Part {
    const TWO: NonZeroU64 = NonZeroU64::new(2).expect("2 is not zero");
    let drawn = draw::below(draw::draw(seed, Purpose::Aim, creature, index), TWO);
    match drawn {
        0 => LIVE_OF_A_BIPED[0],
        _ => LIVE_OF_A_BIPED[1],
    }
}

/// The attacks `entity` made, hit or miss, on any target.
fn attacks_of(world: &World, entity: EntityId) -> Vec<Outcome> {
    outcomes_of(world, entity)
        .into_iter()
        .filter(|outcome| matches!(outcome, Outcome::Hit { .. } | Outcome::Missed(_)))
        .collect()
}

/// R7: the times at which the acts of `entity` were perceived, in order.
fn acted_at(world: &World, entity: EntityId) -> Vec<u64> {
    world
        .perceived_changes()
        .iter()
        .filter(|change| change.entity == entity && matches!(change.kind, ChangeKind::Act(_)))
        .map(|change| change.time.units())
        .collect()
}

/// H8, C1: every entity under a player's controller waits until `done`
/// holds of the world, the creatures acting on their own meanwhile.
#[track_caller]
fn wait_until(world: &mut World, done: impl Fn(&World) -> bool) {
    for _ in 0..MOST_WAITS {
        if done(world) {
            return;
        }
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
    panic!("{MOST_WAITS} waits reach no end")
}

/// A character on the start tile at speed 10 and a neutral creature east of
/// it under the simulation (C1). The neutral creature regards a character as
/// indifferent until it remembers a harm (C34). The character and the
/// creature.
fn beside_a_neutral_creature(seed: u64) -> (World, EntityId, EntityId) {
    let mut setup = Setup::new(seed, Speed::new(10));
    let character = setup.awaited();
    let creature = setup.create_entity(
        Species::NeutralCreature.parameters(),
        at(2, 1),
        Controller::Simulation,
    );
    (setup.start(), character, creature)
}

/// B43, B44, B46: the being hostile by nature names the head or the torso of
/// the character beside it, as its aim draw picks between the two in plan
/// order. The seeds are four on which the draw names the head and four on
/// which it names the torso, each with a first attack that hits, so the
/// outcome names the part. Its aimed hit draws no hit location.
#[test]
fn the_being_hostile_by_nature_names_the_head_or_the_torso_as_its_draw_picks() {
    let (_, _, hostile_of, _) = ambush(0);
    for part in LIVE_OF_A_BIPED {
        let seeds: [u64; SEEDS_PER_PART] = seeds_where(|seed| {
            strikes(seed, hostile_of, 0) && aims_at(seed, hostile_of, 0) == part
        });
        for seed in seeds {
            let (mut world, character, hostile, _) = ambush(seed);

            wait_until(&mut world, |world| !attacks_of(world, hostile).is_empty());

            assert_eq!(
                attacks_of(&world, hostile),
                [Outcome::Hit {
                    target: character,
                    part,
                }],
                "seed {seed}"
            );
            assert_eq!(
                [
                    world.draw_count(hostile, Purpose::Aim),
                    world.draw_count(hostile, Purpose::HitLocation),
                ],
                [1, 0],
                "seed {seed}"
            );
        }
    }
}

/// B43, B46: the draw count of the being for the purpose aim grows by one at
/// each of its attacks, hit or miss: a living character holds both carriers
/// of live, and neither is out of use (B13). Every hit lands on one of them,
/// never on another part.
#[test]
fn the_aim_draw_count_grows_by_one_at_each_attack_and_every_hit_lands_on_live() {
    let (mut world, _, hostile, _) = ambush(SEED);

    wait_until(&mut world, |world| {
        attacks_of(world, hostile).len() >= ATTACKS
    });

    let made = attacks_of(&world, hostile);
    assert_eq!(made.len(), ATTACKS, "{made:?}");
    assert_eq!(
        world.draw_count(hostile, Purpose::Aim),
        u64::try_from(ATTACKS).expect("a count of attacks fits a draw count")
    );
    assert_eq!(world.draw_count(hostile, Purpose::HitLocation), 0);
    assert!(
        made.iter().all(|outcome| match outcome {
            Outcome::Hit { part, .. } => LIVE_OF_A_BIPED.contains(part),
            _ => true,
        }),
        "{made:?}"
    );
}

/// B44, B25, B46: the neutral creature has no aim. Provoked by a blow, it
/// attacks the character plainly: its hit draws a hit location and lands
/// where that draw says, and it never draws for the purpose aim.
#[test]
fn the_provoked_neutral_creature_attacks_plainly() {
    let (_, _, creature_of) = beside_a_neutral_creature(0);
    let seed = seed_where(|seed| strikes(seed, creature_of, 0));
    let (mut world, character, creature) = beside_a_neutral_creature(seed);

    act_as(&mut world, character, Action::attack(Direction::East));
    wait_until(&mut world, |world| !attacks_of(world, creature).is_empty());

    assert_eq!(
        attacks_of(&world, creature),
        [Outcome::Hit {
            target: character,
            part: lands_on(seed, creature, 0, BodyPlan::Biped),
        }]
    );
    assert_eq!(
        [
            world.draw_count(creature, Purpose::HitLocation),
            world.draw_count(creature, Purpose::Aim),
        ],
        [1, 0]
    );
}

/// B31, B43: a creature with its eyes out of use names no part, so it
/// attacks plainly: its hit draws a hit location, it draws nothing for the
/// purpose aim, and its attack pays the plain cost of 100.
#[test]
fn a_creature_with_its_eyes_out_of_use_attacks_plainly() {
    let (_, character_of, hostile_of, _) = ambush(0);
    let seed = seed_where(|seed| strikes(seed, character_of, 0) && strikes(seed, hostile_of, 0));
    let (mut world, character, hostile, _) = ambush(seed);

    // The character acts before the creature at time 0: it was created first
    // (R8). B6, B8: the eyes of a quadruped hold 1 point, so the blow takes
    // them out of use.
    act_as(&mut world, character, aim_east(Part::Eyes));
    assert_eq!(points(&world, hostile, Part::Eyes), 0);
    wait_until(&mut world, |world| acted_at(world, hostile).len() >= 2);

    assert_eq!(
        attacks_of(&world, hostile).first(),
        Some(&Outcome::Hit {
            target: character,
            part: lands_on(seed, hostile, 0, BodyPlan::Biped),
        })
    );
    assert_eq!(
        [
            world.draw_count(hostile, Purpose::HitLocation),
            world.draw_count(hostile, Purpose::Aim),
        ],
        [1, 0]
    );
    // R6, A5: the creature acts at speed 1, and its eyes carry neither think
    // nor strike, so its plain attack costs the base cost.
    assert_eq!(acted_at(&world, hostile)[..2], [0, 100]);
}

/// B27, B12: a creature pays the extra base cost of its aim like a
/// character. The torso of a biped weighs 7, so an attack at it costs 100
/// plus 150, and the creature acts again 250 after it.
#[test]
fn a_creature_pays_the_extra_base_cost_of_its_aim() {
    let (_, _, hostile_of, _) = ambush(0);
    let seed = seed_where(|seed| aims_at(seed, hostile_of, 0) == Part::Torso);
    let (mut world, character, hostile, _) = ambush(seed);

    wait_until(&mut world, |world| acted_at(world, hostile).len() >= 2);

    assert!(
        attacks_of(&world, hostile)
            .first()
            .is_some_and(|&outcome| attacks(outcome, character)),
        "{:?}",
        outcomes_of(&world, hostile)
    );
    assert_eq!(acted_at(&world, hostile)[..2], [0, 250]);
}

/// ADR 0006: a run of aimed attacks by a creature replays from its seed and
/// its command log, its draw counts included.
#[test]
fn the_run_of_a_creature_that_aims_replays_identically() {
    let (mut world, _, hostile, _) = ambush(SEED);
    wait_until(&mut world, |world| {
        attacks_of(world, hostile).len() >= ATTACKS
    });

    let mut replay = ambush(SEED).0;
    for &action in world.command_log() {
        assert_eq!(replay.submit(action), Ok(()), "{action:?}");
    }

    assert_eq!(replay.perceived_changes(), world.perceived_changes());
    assert_eq!(replay, world);
}
