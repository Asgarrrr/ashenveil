//! Acceptance of spec 0007, slice S1: a creature with several threats
//! answers the most urgent, and another threat takes its target only when
//! its zone or its strike makes it more urgent (C27, C28, C31, C32).
//!
//! The fixed map, with x to the east and y to the south
//! (`crates/ash-sim/tests/fixed_map.rs`). Rows 5 to 7 of the hall hold no
//! wall from x 9 to 28, and the column x 20 is floor from row 1 to row 7.
//!
//! The character every world starts with watches from the start tile
//! (1, 1), out of every zone, and waits. Every entity is due at zero, and
//! entities due at one time act in the order they became due (R8).

use ash_core::draw::Purpose;
use ash_core::entity::{EntityId, Speed};
use ash_core::tile::{Direction, TilePosition};
use ash_sim::action::Action;
use ash_sim::body::plan::{BodyPlan, Part};
use ash_sim::controller::Controller;
use ash_sim::perception::{ChangeKind, Disposition, Outcome, PerceivedChange};
use ash_sim::regard::Regard;
use ash_sim::species::{Parameters, Species};
use ash_sim::world::{Setup, World};

use Direction::{East, South, West};

#[path = "draw/aimed.rs"]
mod aimed;
#[path = "perception/attacks.rs"]
mod attacks;
#[path = "perception/change.rs"]
mod change;
#[path = "draw/location.rs"]
mod location;
#[path = "draw/seed.rs"]
#[expect(dead_code, reason = "this test needs several seeds, never one")]
mod seed;
#[path = "draw/strike.rs"]
mod strike;
#[path = "world/tile.rs"]
mod tile;

use aimed::aims_at;
use attacks::attacks;
use change::change;
use location::lands_on;
use seed::seeds_where;
use strike::strikes;
use tile::at;

/// The seeds of a claim that holds on every seed: whatever the draws pick,
/// hit or miss, the claim stands.
const ANY_SEEDS: core::ops::Range<u64> = 0..16;

/// The commands a run may take before it fails its test.
const COMMANDS: usize = 400;

/// The awaited character takes the action `act` gives it, until `done`.
/// A run that `done` does not end within `COMMANDS` fails the test.
fn play(
    world: &mut World,
    mut act: impl FnMut(&World, EntityId) -> Action,
    mut done: impl FnMut(&World) -> bool,
) {
    for _ in 0..COMMANDS {
        if done(world) {
            return;
        }
        let awaited = world.awaited();
        let action = act(world, awaited);
        assert_eq!(world.submit(action), Ok(()), "{awaited:?}: {action:?}");
    }
    assert!(
        done(world),
        "the run does not end within {COMMANDS} commands"
    );
}

/// Each character takes the action of `script` named for it at the time of
/// the clock, and waits at every other turn.
fn scripted(script: &[(EntityId, u64, Action)]) -> impl FnMut(&World, EntityId) -> Action + '_ {
    move |world, awaited| {
        let now = world.clock().units();
        script
            .iter()
            .find(|&&(entity, time, _)| entity == awaited && time == now)
            .map_or(Action::Wait, |&(_, _, action)| action)
    }
}

/// The acts of `entity`, in order, with their times.
fn acts_of(world: &World, entity: EntityId) -> Vec<(u64, Outcome)> {
    world
        .perceived_changes()
        .iter()
        .filter(|change| change.entity == entity)
        .filter_map(|change| match change.kind {
            ChangeKind::Act(outcome) => Some((change.time.units(), outcome)),
            _ => None,
        })
        .collect()
}

/// The changes of disposition `character` perceived, in order.
fn dispositions_perceived(world: &World, character: EntityId) -> Vec<PerceivedChange> {
    world
        .perceived_changes_of(character)
        .filter(|change| matches!(change.kind, ChangeKind::Disposition { .. }))
        .collect()
}

/// The change of disposition of `creature` toward `toward`, at `time`.
fn turned(
    time: u64,
    creature: EntityId,
    toward: EntityId,
    disposition: Disposition,
) -> PerceivedChange {
    change(
        time,
        creature,
        ChangeKind::Disposition {
            toward,
            disposition,
        },
    )
}

/// A neutral creature at speed 1 authored to regard the characters as a
/// threat (C2), as in `warn.rs`: its alert distance is 3 / 4 and its
/// critical distance 1 / 1 (C34).
fn wary() -> Parameters {
    Species::NeutralCreature
        .parameters()
        .with_regard(Species::Character, Regard::Threat)
        .with_speed(Speed::new(1))
}

/// The being hostile by nature: its alert and critical distances are both
/// 6 / 8, at speed 1 (C34).
fn hostile() -> Parameters {
    Species::BeingHostileByNature.parameters()
}

/// The world of a creature with `creature` parameters on `tile`, then the
/// characters `a` and `b`, each with its speed and its tile, created in
/// that order after it.
fn world_with(
    seed: u64,
    (creature, tile): (Parameters, TilePosition),
    a: (u64, TilePosition),
    b: (u64, TilePosition),
) -> (World, EntityId, EntityId, EntityId) {
    let mut setup = Setup::new(seed, Speed::new(1));
    let creature = setup.create_entity(creature, tile, Controller::Simulation);
    let [a, b] = [a, b].map(|(speed, tile)| {
        let character = Species::Character
            .parameters()
            .with_speed(Speed::new(speed));
        setup.create_entity(character, tile, Controller::Player)
    });
    (setup.start(), creature, a, b)
}

#[test]
fn a_wary_creature_that_warns_a_character_attacks_the_one_that_strikes_it_next_to_it() {
    // Issue #134. The creature warns `a`, 2 moves away, at zero. `b` steps
    // east at 0 and 20, to (19, 6), and strikes at 40. At 50 `b` stands in
    // the critical zone and struck it: the creature attacks `b`.
    for seed in ANY_SEEDS {
        let (mut world, creature, a, b) =
            world_with(seed, (wary(), at(20, 6)), (1, at(22, 6)), (5, at(17, 6)));
        let script = [
            (b, 0, Action::Move(East)),
            (b, 20, Action::Move(East)),
            (b, 40, Action::attack(East)),
        ];
        play(&mut world, scripted(&script), |world| {
            acts_of(world, creature).len() >= 2
        });

        assert_eq!(world.position(b), at(19, 6), "seed {seed}");
        let struck = acts_of(&world, b)[2];
        assert!(
            struck.0 == 40 && attacks(struck.1, creature),
            "seed {seed}: {struck:?}"
        );
        let acts = acts_of(&world, creature);
        assert_eq!(acts[0], (0, Outcome::Warned(a)), "seed {seed}");
        assert!(
            acts[1].0 == 50 && attacks(acts[1].1, b),
            "seed {seed}: {acts:?}"
        );
        assert_eq!(
            dispositions_perceived(&world, a),
            [
                turned(0, creature, a, Disposition::Warning),
                turned(50, creature, a, Disposition::Neutral),
            ],
            "seed {seed}"
        );
        assert_eq!(
            dispositions_perceived(&world, b),
            [turned(50, creature, b, Disposition::Hostile)],
            "seed {seed}"
        );
    }
}

/// The world where the being hostile by nature on (13, 6) attacks `a` on
/// (14, 6) at zero, and `b` on (11, 6), at speed 2, steps east at 0, to
/// (12, 6). `a` waits; `b` acts as `b_at_50` says at 50. Every character
/// then waits until the creature has acted `acts` times.
fn struck_at_50(
    seed: u64,
    a_at_50: Action,
    b_at_50: Action,
    acts: usize,
) -> (World, [EntityId; 3]) {
    let (mut world, creature, a, b) =
        world_with(seed, (hostile(), at(13, 6)), (1, at(14, 6)), (2, at(11, 6)));
    let script = [
        (b, 0, Action::Move(East)),
        (a, 50, a_at_50),
        (b, 50, b_at_50),
    ];
    play(&mut world, scripted(&script), |world| {
        acts_of(world, creature).len() >= acts
    });
    assert_eq!(world.position(b), at(12, 6), "seed {seed}");
    (world, [creature, a, b])
}

/// The acts of the creature that the two claims of the take await: its
/// strike at `a` at zero, then three at `b`.
const ACTS: usize = 4;

/// B27, R6, B43, B44: the times of the first `acts` attacks of `creature`, a
/// being hostile by nature at speed 1 whose body no blow changes the costs
/// of. The first comes at zero, and each comes one cost after the one
/// before: an aim at the head of a biped costs 300, one at its torso 250.
/// Every attack on a living character draws its aim (B13).
fn attack_times(seed: u64, creature: EntityId, acts: usize) -> Vec<u64> {
    let acts = u64::try_from(acts).expect("a count of acts");
    (0..acts)
        .scan(0, |time, attack| {
            let at = *time;
            *time += match aims_at(seed, creature, attack) {
                Part::Head => 300,
                _ => 250,
            };
            Some(at)
        })
        .collect()
}

/// B6, B8, B13: whether `b` of `struck_at_50` keeps the value of live
/// through the strikes of `creature` after its first. Two hits empty the
/// head of a biped and three its torso, and no other of its parts carries
/// live, so `b` acts again after the last unless the hits gather on one of
/// the two. Every attack names its part by its aim (B43, B44).
fn the_striker_lives(seed: u64, creature: EntityId) -> bool {
    let acts = u64::try_from(ACTS).expect("a count of acts");
    // The first strike of the creature answers `a`.
    let on_the_striker: Vec<Part> = (1..acts)
        .filter(|&attack| strikes(seed, creature, attack))
        .map(|attack| aims_at(seed, creature, attack))
        .collect();
    let landed = |part| on_the_striker.iter().filter(|&&on| on == part).count();
    landed(Part::Head) < 2 && landed(Part::Torso) < 3
}

/// B12 to B17: whether the blow of `b` at 50 leaves every cost of the
/// creature unchanged. The torso of a quadruped carries live and retain
/// alone: a hit on its jaws doubles what its attack costs, and one on its
/// head raises every cost by half, so the creature would answer at other
/// times than the ones `attack_times` gives.
fn the_creature_is_unchanged(seed: u64, b: EntityId) -> bool {
    !strikes(seed, b, 0) || lands_on(seed, b, 0, BodyPlan::Quadruped) == Part::Torso
}

/// The seeds of the two claims that await `ACTS` acts: those where `b`
/// stands next to the creature at the last of them, and where its blow
/// leaves the costs of the creature unchanged. Ids do not depend on the
/// seed, so any world names the entities a predicate reads.
fn seeds_of_the_take<const N: usize>() -> [u64; N] {
    let (_, creature, _, b) = world_with(0, (hostile(), at(13, 6)), (1, at(14, 6)), (2, at(11, 6)));
    seeds_where(|seed| the_striker_lives(seed, creature) && the_creature_is_unchanged(seed, b))
}

#[test]
fn the_being_hostile_by_nature_attacks_the_character_that_struck_it_over_its_target() {
    // C27, C28: both stand 1 move away, in the critical zone; `b` struck
    // since its last turn, its target did not.
    for seed in ANY_SEEDS {
        let (world, [creature, a, b]) = struck_at_50(seed, Action::Wait, Action::attack(East), 2);
        let [_, next] = attack_times(seed, creature, 2)[..] else {
            panic!("two attack times")
        };

        let acts = acts_of(&world, creature);
        assert!(
            attacks(acts[0].1, a) && acts[0].0 == 0,
            "seed {seed}: {acts:?}"
        );
        assert!(
            attacks(acts[1].1, b) && acts[1].0 == next,
            "seed {seed}: {acts:?}"
        );
        assert_eq!(
            dispositions_perceived(&world, a),
            [
                turned(0, creature, a, Disposition::Hostile),
                turned(next, creature, a, Disposition::Neutral),
            ],
            "seed {seed}"
        );
        assert_eq!(
            dispositions_perceived(&world, b),
            [turned(next, creature, b, Disposition::Hostile)],
            "seed {seed}"
        );
    }
}

#[test]
fn after_the_take_it_keeps_attacking_the_character_that_struck_it_when_neither_strikes() {
    // C28: at its third and fourth attacks `a` and `b` stand 1 move away and
    // neither struck it since its last turn. The distance alone never takes
    // the target. The claim needs `b` to stand there at the fourth, so the
    // seeds are those where the strikes of the creature leave it alive.
    let seeds: [u64; 16] = seeds_of_the_take();
    for seed in seeds {
        let (world, [creature, a, b]) =
            struck_at_50(seed, Action::Wait, Action::attack(East), ACTS);
        let times = attack_times(seed, creature, ACTS);

        assert_eq!(world.position(a), at(14, 6), "seed {seed}");
        let acts = acts_of(&world, creature);
        assert!(
            attacks(acts[2].1, b) && acts[2].0 == times[2],
            "seed {seed}: {acts:?}"
        );
        assert!(
            attacks(acts[3].1, b) && acts[3].0 == times[3],
            "seed {seed}: {acts:?}"
        );
        assert_eq!(
            dispositions_perceived(&world, b),
            [turned(times[1], creature, b, Disposition::Hostile)],
            "seed {seed}"
        );
    }
}

#[test]
fn a_kept_warn_keeps_its_target_when_another_character_steps_nearer_in_the_band() {
    // C28: `a` on (23, 6) stands 3 moves away. `b` steps south from (20, 2)
    // at 0 and at 100, to (20, 4), 2 moves away, nearer and in the band.
    for seed in ANY_SEEDS {
        let (mut world, creature, a, b) =
            world_with(seed, (wary(), at(20, 6)), (1, at(23, 6)), (1, at(20, 2)));
        let script = [(b, 0, Action::Move(South)), (b, 100, Action::Move(South))];
        play(&mut world, scripted(&script), |world| {
            acts_of(world, creature)
                .last()
                .is_some_and(|&(time, _)| time >= 200)
        });

        assert_eq!(world.position(b), at(20, 4), "seed {seed}");
        let warns: Vec<(u64, Outcome)> = (0..=200)
            .step_by(50)
            .map(|time| (time, Outcome::Warned(a)))
            .collect();
        assert_eq!(acts_of(&world, creature), warns, "seed {seed}");
        assert_eq!(dispositions_perceived(&world, b), [], "seed {seed}");
    }
}

#[test]
fn when_both_characters_strike_it_keeps_its_target() {
    // C27, C28: `a` and `b` strike at 50, both 1 move away. The target is as
    // urgent as `b`, so it keeps it. B8, B13: two hits can empty a carrier
    // of live and kill the creature, and one never does, so the claim holds
    // on the seeds where one strike at least misses. B17: a hit of the
    // creature on the head of `a` at zero would raise its wait to 75, so `a`
    // would strike at 75; the seeds are those where that first attack spares
    // the head (B43, B44).
    let (_, creature, a, b) = world_with(0, (hostile(), at(13, 6)), (1, at(14, 6)), (2, at(11, 6)));
    let seeds: [u64; 8] = seeds_where(|seed| {
        !(strikes(seed, a, 0) && strikes(seed, b, 0))
            && !(strikes(seed, creature, 0) && aims_at(seed, creature, 0) == Part::Head)
    });
    for seed in seeds {
        let (world, [creature, a, b]) =
            struck_at_50(seed, Action::attack(West), Action::attack(East), 2);

        for character in [a, b] {
            let struck = acts_of(&world, character)
                .into_iter()
                .find(|&(time, _)| time == 50);
            assert!(
                struck.is_some_and(|(_, outcome)| attacks(outcome, creature)),
                "seed {seed}: {struck:?}"
            );
        }
        let acts = acts_of(&world, creature);
        assert!(
            attacks(acts[1].1, a) && acts[1].0 == attack_times(seed, creature, 2)[1],
            "seed {seed}: {acts:?}"
        );
        assert_eq!(dispositions_perceived(&world, b), [], "seed {seed}");
    }
}

#[test]
fn a_character_that_enters_the_critical_zone_takes_the_target_of_a_warn_without_a_strike() {
    // C27, C28: `b` steps east from (17, 6) at 0 and 100, to (19, 6), next
    // to the creature, and never strikes. `a` on (22, 6) stands in the band.
    for seed in ANY_SEEDS {
        let (mut world, creature, a, b) =
            world_with(seed, (wary(), at(20, 6)), (1, at(22, 6)), (1, at(17, 6)));
        let script = [(b, 0, Action::Move(East)), (b, 100, Action::Move(East))];
        play(&mut world, scripted(&script), |world| {
            acts_of(world, creature).len() >= 3
        });

        assert_eq!(world.position(b), at(19, 6), "seed {seed}");
        assert!(
            acts_of(&world, b)
                .iter()
                .all(|&(_, outcome)| !attacks(outcome, creature)),
            "seed {seed}"
        );
        let acts = acts_of(&world, creature);
        assert_eq!(
            acts[..2],
            [(0, Outcome::Warned(a)), (50, Outcome::Warned(a))],
            "seed {seed}"
        );
        assert!(
            acts[2].0 == 100 && attacks(acts[2].1, b),
            "seed {seed}: {acts:?}"
        );
    }
}

#[test]
fn a_warn_target_between_the_enter_and_exit_values_of_the_band_keeps_the_target() {
    // C24, C28: `a` steps east from (23, 6) at 50, to (24, 6), 4 moves away:
    // past the enter value 3 of the band and at its exit value 4. `b` steps
    // south from (20, 2) at 0, to (20, 3), 3 moves away, in the band by the
    // enter values. The target still counts in the band, so `b` does not
    // take it.
    for seed in ANY_SEEDS {
        let (mut world, creature, a, b) =
            world_with(seed, (wary(), at(20, 6)), (1, at(23, 6)), (1, at(20, 2)));
        let script = [(a, 50, Action::Move(East)), (b, 0, Action::Move(South))];
        play(&mut world, scripted(&script), |world| {
            acts_of(world, creature)
                .last()
                .is_some_and(|&(time, _)| time >= 150)
        });

        assert_eq!(
            (world.position(a), world.position(b)),
            (at(24, 6), at(20, 3)),
            "seed {seed}"
        );
        let warns: Vec<(u64, Outcome)> = (0..=150)
            .step_by(50)
            .map(|time| (time, Outcome::Warned(a)))
            .collect();
        assert_eq!(acts_of(&world, creature), warns, "seed {seed}");
        assert_eq!(dispositions_perceived(&world, b), [], "seed {seed}");
    }
}

#[test]
fn a_striker_in_the_band_does_not_take_a_target_in_the_critical_zone() {
    // C27: the zone comes before the strike. The creature attacks `a` next
    // to it at zero. `b` steps east from (18, 6) at 0, strikes at 20, steps
    // back west at 40, and waits 2 moves away, in its sight.
    for seed in ANY_SEEDS {
        let (mut world, creature, a, b) =
            world_with(seed, (wary(), at(20, 6)), (1, at(21, 6)), (5, at(18, 6)));
        let script = [
            (b, 0, Action::Move(East)),
            (b, 20, Action::attack(East)),
            (b, 40, Action::Move(West)),
        ];
        play(&mut world, scripted(&script), |world| {
            acts_of(world, creature).len() >= 2
        });

        assert_eq!(world.position(b), at(18, 6), "seed {seed}");
        let struck = acts_of(&world, b)[1];
        assert!(
            struck.0 == 20 && attacks(struck.1, creature),
            "seed {seed}: {struck:?}"
        );
        let acts = acts_of(&world, creature);
        assert!(
            attacks(acts[0].1, a) && acts[0].0 == 0,
            "seed {seed}: {acts:?}"
        );
        assert!(
            attacks(acts[1].1, a) && acts[1].0 == 100,
            "seed {seed}: {acts:?}"
        );
        assert_eq!(dispositions_perceived(&world, b), [], "seed {seed}");
    }
}

/// The world where the being hostile by nature on (13, 6) stands between
/// `a` on (12, 6) and `b` on (14, 6), both created before it. At zero `a`
/// strikes it, and `b` does as `b_at_0` says. The creature then acts.
fn between(seed: u64, b_at_0: Action) -> (World, [EntityId; 3]) {
    let mut setup = Setup::new(seed, Speed::new(1));
    let character = Species::Character.parameters();
    let a = setup.create_entity(character, at(12, 6), Controller::Player);
    let b = setup.create_entity(character, at(14, 6), Controller::Player);
    let creature = setup.create_entity(hostile(), at(13, 6), Controller::Simulation);
    let mut world = setup.start();
    let script = [(a, 0, Action::attack(East)), (b, 0, b_at_0)];
    play(&mut world, scripted(&script), |world| {
        !acts_of(world, creature).is_empty()
    });
    (world, [creature, a, b])
}

#[test]
fn with_no_intention_it_attacks_the_one_that_struck_it_and_draws_no_target() {
    // C27, C42: both stand 1 move away. A strike makes `a` the most urgent
    // alone, so no draw picks; when both strike, a draw picks.
    for seed in ANY_SEEDS {
        let (world, [creature, a, _]) = between(seed, Action::Wait);
        let acts = acts_of(&world, creature);
        assert!(attacks(acts[0].1, a), "seed {seed}: {acts:?}");
        assert_eq!(
            world.draw_count(creature, Purpose::Target),
            0,
            "seed {seed}"
        );
    }

    // B8, B13: two hits can kill the creature and one never does, so it acts
    // on the seeds where one strike at least misses.
    let (_, [_, a, b]) = between(0, Action::Wait);
    let seeds: [u64; 8] = seeds_where(|seed| !(strikes(seed, a, 0) && strikes(seed, b, 0)));
    for seed in seeds {
        let (world, [creature, ..]) = between(seed, Action::attack(West));
        assert_eq!(
            world.draw_count(creature, Purpose::Target),
            1,
            "seed {seed}"
        );
    }
}

#[test]
fn a_striker_sensed_only_by_its_strike_takes_the_target_and_the_creature_steps_onto_its_tile() {
    // C14, C23, C27, spec 0005, S7, amendment 3: the creature sees no tile
    // past its neighbors. It attacks `a` next to it at zero. `b` steps east
    // from (18, 6) at 0, strikes from (19, 6) at 20, steps back west at 40
    // and waits, out of its senses but for its strike. To the creature `b`
    // stands on (19, 6), 1 move away, in the critical zone.
    for seed in ANY_SEEDS {
        let blind = wary().with_sight_reach(0);
        let (mut world, creature, a, b) =
            world_with(seed, (blind, at(20, 6)), (1, at(21, 6)), (5, at(18, 6)));
        let script = [
            (b, 0, Action::Move(East)),
            (b, 20, Action::attack(East)),
            (b, 40, Action::Move(West)),
        ];
        play(&mut world, scripted(&script), |world| {
            acts_of(world, creature).len() >= 2
        });

        assert_eq!(world.position(b), at(18, 6), "seed {seed}");
        let acts = acts_of(&world, creature);
        assert!(
            attacks(acts[0].1, a) && acts[0].0 == 0,
            "seed {seed}: {acts:?}"
        );
        assert_eq!(acts[1], (100, Outcome::Stepped(West)), "seed {seed}");
        assert_eq!(world.position(creature), at(19, 6), "seed {seed}");
        assert_eq!(
            dispositions_perceived(&world, a),
            [
                turned(0, creature, a, Disposition::Hostile),
                turned(100, creature, a, Disposition::Neutral),
            ],
            "seed {seed}"
        );
        assert_eq!(
            dispositions_perceived(&world, b),
            [turned(100, creature, b, Disposition::Hostile)],
            "seed {seed}"
        );
    }
}

#[test]
fn a_take_by_a_striker_replays_identically() {
    let seeds: [u64; 16] = seeds_of_the_take();
    for seed in seeds {
        let (world, _) = struck_at_50(seed, Action::Wait, Action::attack(East), ACTS);

        let (mut replay, ..) =
            world_with(seed, (hostile(), at(13, 6)), (1, at(14, 6)), (2, at(11, 6)));
        for &action in world.command_log() {
            assert_eq!(replay.submit(action), Ok(()), "seed {seed}: {action:?}");
        }
        assert_eq!(replay, world, "seed {seed}");
    }
}
