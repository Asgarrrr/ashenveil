//! Acceptance of spec 0008, slice S5: what a wound costs (B12, B14 to B17,
//! B45, readings 4 and 5). Every part out of use is reached by an aimed
//! attack, never by a seed search.
//!
//! The fixed map, with x to the east and y to the south
//! (`crates/ash-sim/tests/fixed_map.rs`). The first character of every world
//! starts at (1, 1), and a duel puts its target east of it, on (2, 1). Rows
//! 5 to 7 of the hall hold no wall from x 9 to 28, so the tiles from (9, 6)
//! to (28, 6) are floor.

use ash_core::entity::{EntityId, Speed};
use ash_core::tile::Direction;
use ash_sim::action::Action;
use ash_sim::body::plan::{BodyPlan, Part};
use ash_sim::controller::Controller;
use ash_sim::perception::{ChangeKind, Disposition, Outcome, PerceivedHealth};
use ash_sim::regard::Regard;
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

#[path = "world/aim.rs"]
mod aim;
#[path = "world/ambush.rs"]
mod ambush;
#[path = "perception/attacks.rs"]
mod attack;
#[path = "world/duel.rs"]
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
use attack::attacks;
use duel::{STRIKER_SPEED, TARGET_TILE, attacker_of_a_duel, duel, duel_with};
use location::lands_on;
use outcomes::outcomes_of;
use perceived::perceived;
use points::points;
use seed::seed_where;
use strike::strikes;
use tile::at;
use turns::{MOST_TURNS, act_as, next_turn_of};

/// The four legs of the quadruped plan, in plan order (B6).
const LEGS: [Part; 4] = [
    Part::FrontRightLeg,
    Part::FrontLeftLeg,
    Part::RearRightLeg,
    Part::RearLeftLeg,
];

/// Waits after which a test that rests for one point fails by assertion. A
/// character regains one point per 200 time units of waiting, and its blood
/// takes every point while it is below its maximum (B38, B39).
const MOST_WAITS: usize = 100;

/// H8, C1: every entity under a player's controller waits until `done` holds
/// of the world, the creatures acting on their own meanwhile.
#[track_caller]
fn wait_until(world: &mut World, done: impl Fn(&World) -> bool) {
    for _ in 0..MOST_TURNS {
        if done(world) {
            return;
        }
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
    panic!("{MOST_TURNS} turns of waiting reach no end")
}

/// R5, R9: the one cost every offered move of `entity` would pay. A direction
/// changes no cost, so one answer serves them all.
#[track_caller]
fn cost_of_a_move(world: &World, entity: EntityId) -> u64 {
    cost_of(world, entity, |action| matches!(action, Action::Move(_)))
}

/// A5, R9: the one cost every offered plain attack of `entity` would pay. An
/// aim prices an extra of its own, so the aimed ones are left out (B27).
#[track_caller]
fn cost_of_an_attack(world: &World, entity: EntityId) -> u64 {
    cost_of(world, entity, |action| {
        matches!(action, Action::Attack { aim: None, .. })
    })
}

/// R9: the cost the offered wait of `entity` would pay.
#[track_caller]
fn cost_of_a_wait(world: &World, entity: EntityId) -> u64 {
    cost_of(world, entity, |action| action == Action::Wait)
}

/// R9: the one cost of every offer of `entity` that `wanted` accepts. No such
/// offer, or two of them at two costs, fails by assertion.
#[track_caller]
fn cost_of(world: &World, entity: EntityId, wanted: impl Fn(Action) -> bool) -> u64 {
    let costs: Vec<u64> = world
        .offers_of(entity)
        .iter()
        .filter(|offer| wanted(offer.action))
        .map(|offer| offer.cost.units())
        .collect();
    let [first, rest @ ..] = &costs[..] else {
        panic!("no offer of {entity:?} answers the test")
    };
    assert!(rest.iter().all(|cost| cost == first), "{costs:?}");
    *first
}

/// C30: the entities `entity` is offered to warn, in the order of the offers.
fn warns_of(world: &World, entity: EntityId) -> Vec<EntityId> {
    world
        .offers_of(entity)
        .iter()
        .filter_map(|offer| match offer.action {
            Action::Warn(target) => Some(target),
            Action::Wait | Action::Move(_) | Action::Attack { .. } => None,
        })
        .collect()
}

/// B34, B45: whether `character` perceives that `entity` can strike. An
/// entity whose numbers `character` reads instead fails by assertion.
#[track_caller]
fn perceived_to_strike(world: &World, character: EntityId, entity: EntityId) -> bool {
    match perceived(world, character, entity).health {
        PerceivedHealth::Sensed(signs) => signs.can_strike,
        PerceivedHealth::Own(_) => panic!("{character:?} reads the numbers of {entity:?}"),
    }
}

/// C5: the time at which `character` perceived the disposition of `entity`
/// become neutral, when it did.
fn turned_neutral(world: &World, entity: EntityId, character: EntityId) -> Option<u64> {
    world
        .perceived_changes()
        .iter()
        .find(|change| {
            change.entity == entity
                && change.kind
                    == ChangeKind::Disposition {
                        toward: character,
                        disposition: Disposition::Neutral,
                    }
        })
        .map(|change| change.time.units())
}

/// A wary neutral creature on (12, 6) that regards the characters as a
/// threat, and three characters: one beside it on (11, 6), one two moves away
/// on (10, 6) and one two moves away on (14, 6). All three stand at the exit
/// value of its alert distance or less, so it is offered a warn at each
/// (C30). The creature acts at speed 1, so its offers read the base costs.
/// Every entity acts under a player's controller, so none acts on its own,
/// and the character the world starts with watches from (1, 1), out of the
/// sight of the creature. The creature, then the three characters in
/// creation order.
fn wary_crossroads(seed: u64) -> (World, EntityId, [EntityId; 3]) {
    let mut setup = Setup::new(seed, Speed::new(STRIKER_SPEED));
    let wary = Species::NeutralCreature
        .parameters()
        .with_speed(Speed::new(1))
        .with_regard(Species::Character, Regard::Threat);
    let creature = setup.create_entity(wary, at(12, 6), Controller::Player);
    let fast = Species::Character
        .parameters()
        .with_speed(Speed::new(STRIKER_SPEED));
    let characters = [at(11, 6), at(10, 6), at(14, 6)]
        .map(|tile| setup.create_entity(fast, tile, Controller::Player));
    (setup.start(), creature, characters)
}

/// A character on the start tile and a being hostile by nature east of it,
/// under the simulation (C1). The character acts ten times faster, so it
/// breaks the jaws of the creature between two of its turns. The character
/// and the creature.
fn broken_jaws(seed: u64) -> (World, EntityId, EntityId) {
    let mut setup = Setup::new(seed, Speed::new(STRIKER_SPEED));
    let character = setup.awaited();
    let creature = setup.create_entity(
        Species::BeingHostileByNature.parameters(),
        TARGET_TILE,
        Controller::Simulation,
    );
    (setup.start(), character, creature)
}

/// B14, B12, R6, reading 4: one hurt leg of a biped leaves three quarters of
/// walk, and its inverse prices a move at 134: 100 times 4 over 3, rounded up
/// once. The number the design names.
#[test]
fn a_move_of_a_biped_with_one_hurt_leg_costs_134() {
    let striker = attacker_of_a_duel();
    let seed = seed_where(|seed| strikes(seed, striker, 0));
    let (mut world, attacker, target) = duel(seed, STRIKER_SPEED, Species::Character, 1);
    // B14: a whole body pays the base cost.
    assert_eq!(cost_of_a_move(&world, target), 100);

    act_as(&mut world, attacker, aim_east(Part::RightLeg));

    // B6, B8, B9: a leg of a biped holds 4 points and a hit takes 3, so one
    // blow leaves it hurt.
    assert_eq!(points(&world, target, Part::RightLeg), 1);
    assert_eq!(cost_of_a_move(&world, target), 134);
}

/// B14, reading 5: a biped with both legs out of use has no walk at all, so
/// it crawls and its move costs five times its base cost.
#[test]
fn a_move_of_a_biped_with_both_legs_out_of_use_costs_a_crawl() {
    let striker = attacker_of_a_duel();
    let seed = seed_where(|seed| (0..4).all(|index| strikes(seed, striker, index)));
    let (mut world, attacker, target) = duel(seed, STRIKER_SPEED, Species::Character, 1);

    // B6, B8: a leg of a biped holds 4 points and a hit takes 3, so two blows
    // take one out of use.
    for part in [Part::RightLeg, Part::RightLeg, Part::LeftLeg, Part::LeftLeg] {
        act_as(&mut world, attacker, aim_east(part));
    }

    assert_eq!(
        [
            points(&world, target, Part::RightLeg),
            points(&world, target, Part::LeftLeg),
        ],
        [0, 0]
    );
    assert_eq!(cost_of_a_move(&world, target), 500);
    // B17: only think prices a wait, and the head of the target is whole.
    assert_eq!(cost_of_a_wait(&world, target), 50);
}

/// B14, reading 5: the crawl caps the walk factor, not the cost. A quadruped
/// with one leg hurt and three out of use keeps one eighth of walk, whose
/// inverse is 8: it pays a crawl of 500, not 800.
#[test]
fn a_move_of_a_quadruped_with_one_leg_left_pays_a_crawl_and_no_more() {
    let striker = attacker_of_a_duel();
    let seed = seed_where(|seed| (0..4).all(|index| strikes(seed, striker, index)));
    // C2: no species pairs the quadruped plan with the healing time of a
    // character. Its four legs hold 2 points each, so a hit takes one out of
    // use and only a rest brings one back to a single point (B6, B39).
    let four_legged = Species::Character
        .parameters()
        .with_body_plan(BodyPlan::Quadruped);
    let (mut world, attacker, target) = duel_with(seed, STRIKER_SPEED, four_legged);

    for part in LEGS {
        act_as(&mut world, attacker, aim_east(part));
    }
    assert_eq!(LEGS.map(|part| points(&world, target, part)), [0; 4]);

    // B39: a rest gives its points to the blood while the blood is below its
    // maximum, then to the part that misses the most, the first in plan order
    // among equals: the front right leg.
    for _ in 0..MOST_WAITS {
        if points(&world, target, Part::FrontRightLeg) > 0 {
            break;
        }
        act_as(&mut world, target, Action::Wait);
    }

    assert_eq!(LEGS.map(|part| points(&world, target, part)), [1, 0, 0, 0]);
    assert_eq!(cost_of_a_move(&world, target), 500);
}

/// B17, B12, reading 4: a hurt head leaves half of think, which raises every
/// cost by half, the wait included. The factors of one action make one
/// fraction, rounded up once.
#[test]
fn a_hurt_head_raises_the_cost_of_every_action_by_half() {
    let striker = attacker_of_a_duel();
    let seed = seed_where(|seed| (0..2).all(|index| strikes(seed, striker, index)));
    let (mut world, attacker, target) = duel(seed, STRIKER_SPEED, Species::Character, 1);

    act_as(&mut world, attacker, aim_east(Part::Head));

    // B6, B8, B9: the head of a biped holds 4 points and a hit takes 3, so
    // one blow leaves it hurt.
    assert_eq!(points(&world, target, Part::Head), 1);
    assert_eq!(
        [
            cost_of_a_move(&world, target),
            cost_of_a_wait(&world, target),
        ],
        [150, 75]
    );

    act_as(&mut world, attacker, aim_east(Part::RightLeg));

    // B12, reading 4: 100 times 3 over 2 times 4 over 3 is 200. Rounding the
    // two factors one by one would ask 201.
    assert_eq!(points(&world, target, Part::RightLeg), 1);
    assert_eq!(cost_of_a_move(&world, target), 200);
}

/// B15, B12: one hurt arm of a biped leaves three quarters of strike, so an
/// attack costs 134. The blow itself is unchanged: the same odds and the same
/// 3 points.
#[test]
fn an_attack_of_a_biped_with_one_hurt_arm_costs_134_and_strikes_as_hard() {
    // Ids do not depend on the seed, so a duel built from any seed names the
    // two entities a predicate reads.
    let (_, striker, answers) = duel(0, 1, Species::Character, 1);
    // A6, B25: the blow of the striker hits, and the answer of the target
    // hits its torso, so the damage of a hit is read on a part that holds
    // more points than a hit takes.
    let seed = seed_where(|seed| {
        strikes(seed, striker, 0)
            && strikes(seed, answers, 0)
            && lands_on(seed, answers, 0, BodyPlan::Biped) == Part::Torso
    });
    let (mut world, attacker, target) = duel(seed, STRIKER_SPEED, Species::Character, 1);
    assert_eq!(cost_of_an_attack(&world, target), 100);

    act_as(&mut world, attacker, aim_east(Part::RightArm));

    // B6, B8, B9: an arm of a biped holds 4 points and a hit takes 3.
    assert_eq!(points(&world, target, Part::RightArm), 1);
    assert_eq!(cost_of_an_attack(&world, target), 134);
    // B27, reading 4: the aim extra joins the base cost before strike prices
    // it, 100 plus 150 times 4 over 3, rounded up once.
    let aimed = Action::Attack {
        direction: Direction::West,
        aim: Some(Part::Torso),
    };
    assert_eq!(cost_of(&world, target, |action| action == aimed), 334);
    // B15: strike prices no move, and the legs of the target are whole.
    assert_eq!(cost_of_a_move(&world, target), 100);

    act_as(&mut world, target, Action::attack(Direction::West));

    assert_eq!(
        outcomes_of(&world, target),
        [Outcome::Hit {
            target: attacker,
            part: Part::Torso,
        }]
    );
    // B8: the torso of a biped holds 8 points and a hit takes 3.
    assert_eq!(points(&world, attacker, Part::Torso), 5);
}

/// B15, B45, A1: both arms of a biped carry strike, so a body with both out
/// of use strikes nothing and holds no attack at all. Its move into a
/// creature it perceives as hostile is a bump, and the bump pays the move
/// (R13, B32).
#[test]
fn a_character_that_strikes_nothing_bumps_the_hostile_creature_it_moves_into() {
    let (_, _, hostile_of, striker_of) = ambush(0);
    // A6: the four blows of the striker hit, and the creature misses while it
    // still strikes, so no other part of the character is harmed.
    let seed = seed_where(|seed| {
        (0..4).all(|index| strikes(seed, striker_of, index))
            && (0..2).all(|index| !strikes(seed, hostile_of, index))
    });
    let (mut world, disarmed, hostile, striker) = ambush(seed);

    for part in [Part::RightArm, Part::RightArm, Part::LeftArm, Part::LeftArm] {
        act_as(&mut world, striker, aim_east(part));
    }

    assert_eq!(
        [
            points(&world, disarmed, Part::RightArm),
            points(&world, disarmed, Part::LeftArm),
        ],
        [0, 0]
    );
    // A4, C5: the creature holds an intention to attack it, so A1 would make
    // the move an attack if the character could strike.
    assert_eq!(
        perceived(&world, disarmed, hostile).disposition,
        Some(Disposition::Hostile)
    );
    let offers = world.offers_of(disarmed);
    assert!(
        offers
            .iter()
            .all(|offer| !matches!(offer.action, Action::Attack { .. })),
        "{offers:?}"
    );

    let at = act_as(&mut world, disarmed, Action::Move(Direction::East));

    let acts = outcomes_of(&world, disarmed);
    assert_eq!(acts.last(), Some(&Outcome::Bumped(hostile)));
    // R6, R13: the character is whole below the arms, so the bump pays the
    // base cost of a move over its speed of 10.
    assert_eq!(next_turn_of(&mut world, disarmed), at.saturating_add(10));
}

/// B16, C14, C30: the eyes of a creature carry see, and see multiplies its
/// sight reach. With its eyes out of use the reach is nothing, so it senses
/// the entity adjacent to it and no other: its warns name that one alone.
#[test]
fn a_creature_with_its_eyes_out_of_use_senses_an_adjacent_entity_and_no_other() {
    let (_, _, [beside_of, ..]) = wary_crossroads(0);
    let seed = seed_where(|seed| strikes(seed, beside_of, 0));
    let (mut world, creature, [beside, behind, far]) = wary_crossroads(seed);
    assert_eq!(warns_of(&world, creature), [beside, behind, far]);

    act_as(&mut world, beside, aim_east(Part::Eyes));

    // B6, B8: the eyes of a quadruped hold 1 point, so one blow takes them
    // out of use.
    assert_eq!(points(&world, creature, Part::Eyes), 0);
    assert_eq!(warns_of(&world, creature), [beside]);
}

/// B17, C29, reading 4: the head of a creature carries think too, and a warn
/// pays think like every other action. A hurt head leaves half of think, so
/// the warn costs 75 in place of 50.
#[test]
fn a_creature_with_a_hurt_head_warns_at_75() {
    let (_, _, [beside_of, ..]) = wary_crossroads(0);
    let seed = seed_where(|seed| strikes(seed, beside_of, 0));
    let (mut world, creature, [beside, ..]) = wary_crossroads(seed);
    let warn = |action| action == Action::Warn(beside);
    assert_eq!(cost_of(&world, creature, warn), 50);

    act_as(&mut world, beside, aim_east(Part::Head));

    // B6, B8, B9: the head of a quadruped holds 4 points and a hit takes 3,
    // so one blow leaves it hurt.
    assert_eq!(points(&world, creature, Part::Head), 1);
    assert_eq!(cost_of(&world, creature, warn), 75);
}

/// B16, B37, C17: a character perceives the whole map, which no value of see
/// multiplies. Blinded, it still perceives every entity of the world, as the
/// character two moves from it does.
#[test]
fn a_character_with_its_eyes_out_of_use_still_perceives_every_entity() {
    let (_, _, [_, behind_of, _]) = wary_crossroads(0);
    let seed = seed_where(|seed| strikes(seed, behind_of, 0));
    let (mut world, _, [beside, behind, far]) = wary_crossroads(seed);

    act_as(&mut world, behind, aim_east(Part::Eyes));

    // B6, B8: the eyes of a biped hold 2 points and a hit takes 3.
    assert_eq!(points(&world, beside, Part::Eyes), 0);
    let perceives = |viewer| -> Vec<EntityId> {
        world
            .snapshot(viewer)
            .entities
            .iter()
            .map(|perceived| perceived.entity)
            .collect()
    };
    // The watcher, the creature and the three characters: the whole world.
    // No sight reach of the map joins the watcher to the crossroads, so a
    // reach in place of the whole map would drop it.
    assert_eq!(perceives(beside).len(), 5);
    assert_eq!(perceives(beside), perceives(far));
}

/// B45, C25, C30, C33: a creature that strikes nothing holds no attack.
/// Beside its target it warns in place of it, and a warn is no attack: its
/// pursuit becomes fruitless at its give-up time, and its target then
/// perceives it neutral.
#[test]
fn a_creature_whose_jaws_are_out_of_use_warns_until_its_pursuit_is_fruitless() {
    let (_, character_of, creature_of) = broken_jaws(0);
    // A6: the two blows of the character hit, and the one attack the creature
    // takes with its jaws hurt misses, so the character stays whole.
    let seed = seed_where(|seed| {
        (0..2).all(|index| strikes(seed, character_of, index)) && !strikes(seed, creature_of, 0)
    });
    let (mut world, character, creature) = broken_jaws(seed);

    // B6, B8: the jaws of a quadruped hold 4 points and a hit takes 3, so two
    // blows take them out of use.
    for _ in 0..2 {
        act_as(&mut world, character, aim_east(Part::Jaws));
    }
    assert_eq!(points(&world, creature, Part::Jaws), 0);
    let attacked = outcomes_of(&world, creature).len();

    wait_until(&mut world, |world| {
        turned_neutral(world, creature, character).is_some()
    });

    // C33, C34: the give-up time of a being hostile by nature is 800, counted
    // from the later of the time its intention began and its last attack,
    // both 0. Its first warn comes at 500 or 600, the cost of the aimed
    // attack it took with its jaws hurt: 250 or 300, doubled (B15, B27, B43).
    // Each warn costs 50: the first turn past 800 is the one at 850.
    assert_eq!(turned_neutral(&world, creature, character), Some(850));
    let acts = outcomes_of(&world, creature);
    let (attacks_taken, after) = acts.split_at(attacked);
    assert!(
        attacks_taken
            .iter()
            .all(|&outcome| attacks(outcome, character)),
        "{acts:?}"
    );
    // The last act is the one of the fruitless turn, which its drive to roam
    // chose: every act between is a warn (C21, C25).
    let [warns @ .., _] = after else {
        panic!("the creature did not act after its jaws broke")
    };
    assert!(!warns.is_empty(), "{acts:?}");
    assert!(
        warns
            .iter()
            .all(|&outcome| outcome == Outcome::Warned(character)),
        "{acts:?}"
    );
}

/// B45, H9, B34: a hostile creature that strikes nothing cannot attack, and
/// the character beside it perceives that sign. B34 gives what each part
/// carries but no combine, so the simulation derives the sign.
#[test]
fn a_hostile_creature_that_strikes_nothing_is_perceived_as_unable_to_strike() {
    let (_, character_of, _) = broken_jaws(0);
    let seed = seed_where(|seed| (0..2).all(|index| strikes(seed, character_of, index)));
    let (mut world, character, creature) = broken_jaws(seed);
    assert!(perceived_to_strike(&world, character, creature));

    for _ in 0..2 {
        act_as(&mut world, character, aim_east(Part::Jaws));
    }

    assert_eq!(points(&world, creature, Part::Jaws), 0);
    assert!(!perceived_to_strike(&world, character, creature));
    // C5: it holds its intention to attack, and the character perceives it
    // hostile: the sign the rest of a player reads is the strike, not the
    // disposition (H9).
    assert_eq!(
        perceived(&world, character, creature).disposition,
        Some(Disposition::Hostile)
    );
}

/// B45, B34, B39: the sign of strike is perceived when it changes, both
/// ways. The attacker puts the second arm of its target out of use, and
/// perceives that the target strikes nothing; the target then waits until a
/// point regained brings an arm back, and the attacker perceives that it
/// strikes again. A snapshot alone would leave the sign stale between the
/// two.
#[test]
fn the_sign_of_strike_is_perceived_when_a_hit_takes_it_and_when_a_wait_gives_it_back() {
    let striker = attacker_of_a_duel();
    let seed = seed_where(|seed| (0..4).all(|index| strikes(seed, striker, index)));
    let (mut world, attacker, target) = duel(seed, STRIKER_SPEED, Species::Character, 1);
    let signs_of_strike = |world: &World| -> Vec<(u64, bool)> {
        world
            .perceived_changes_of(attacker)
            .filter(|change| change.entity == target)
            .filter_map(|change| match change.kind {
                ChangeKind::Strikes(strikes) => Some((change.time.units(), strikes)),
                _ => None,
            })
            .collect()
    };

    // B6, B8: an arm of a biped holds 4 points and a hit takes 3, so two
    // blows take one out of use. Both arms carry strike, a share each.
    let mut last = 0;
    for part in [Part::RightArm, Part::RightArm, Part::LeftArm, Part::LeftArm] {
        last = act_as(&mut world, attacker, aim_east(part));
    }
    assert_eq!(signs_of_strike(&world), [(last, false)]);

    for _ in 0..MOST_WAITS {
        if perceived_to_strike(&world, attacker, target) {
            break;
        }
        act_as(&mut world, target, Action::Wait);
    }

    assert!(perceived_to_strike(&world, attacker, target));
    let signs = signs_of_strike(&world);
    let [(_, false), (healed, true)] = signs[..] else {
        panic!("the strike of the target is not perceived back: {signs:?}")
    };
    assert_eq!(signs[0], (last, false));
    assert!(healed > last, "{signs:?}");
}

/// ADR 0006: a run that wounds a body, and so changes what each of its
/// actions costs, replays from its seed and its command log.
#[test]
fn the_run_of_a_wounded_body_replays_identically() {
    let striker = attacker_of_a_duel();
    let seed = seed_where(|seed| (0..3).all(|index| strikes(seed, striker, index)));
    let duel_of = || duel(seed, STRIKER_SPEED, Species::Character, 1);
    let (mut world, attacker, target) = duel_of();
    for part in [Part::Head, Part::RightLeg, Part::RightArm] {
        act_as(&mut world, attacker, aim_east(part));
    }
    act_as(&mut world, target, Action::Move(Direction::South));

    let mut replay = duel_of().0;
    for &action in world.command_log() {
        assert_eq!(replay.submit(action), Ok(()), "{action:?}");
    }

    assert_eq!(replay.perceived_changes(), world.perceived_changes());
    assert_eq!(replay, world);
}
