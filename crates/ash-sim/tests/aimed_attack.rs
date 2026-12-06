//! Acceptance of spec 0008, slice S4: the player aims (B26 to B32, B46).
//!
//! The fixed map, with x to the east and y to the south
//! (`crates/ash-sim/tests/fixed_map.rs`). The first character of every world
//! starts at (1, 1), and a duel puts its target east of it, on (2, 1). Rows
//! 5 to 7 of the hall hold no wall from x 9 to 28, so the eight tiles around
//! (12, 6) are floor.

use ash_core::draw::Purpose;
use ash_core::entity::{EntityId, Speed};
use ash_core::tile::Direction;
use ash_core::time::ActionCost;
use ash_sim::action::{Action, Offer, Refused};
use ash_sim::body::plan::{BodyPlan, Part};
use ash_sim::controller::Controller;
use ash_sim::perception::{ChangeKind, Outcome, OwnHealth};
use ash_sim::regard::Regard;
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

#[path = "perception/attacks.rs"]
mod attacks;
#[path = "world/duel.rs"]
mod duel;
#[path = "draw/location.rs"]
mod location;
#[path = "perception/outcomes.rs"]
mod outcomes;
#[path = "perception/perceived.rs"]
mod perceived;
#[path = "draw/seed.rs"]
mod seed;
#[path = "draw/strike.rs"]
mod strike;
#[path = "world/tile.rs"]
mod tile;

use attacks::attacks;
use duel::{STRIKER_SPEED, attacker_of_a_duel, duel, own};
use location::lands_on;
use outcomes::outcomes_of;
use seed::{seed_where, seeds_where};
use strike::strikes;
use tile::at;

/// Any seed: the claims of the tests that use it hold on every seed.
const SEED: u64 = 7;

/// The seeds a claim on an aimed blow reads, one blow per seed.
const AIMED_SEEDS: usize = 8;

/// Turns after which a test that waits for the turn of one entity fails.
const MOST_TURNS: usize = 400;

/// The part the tests of one blow name. Its weight is the smallest of the
/// quadruped plan, so a draw rarely lands on it (B25).
const AIMED: Part = Part::Jaws;

/// B6, B27, R6: the parts of the quadruped plan, in plan order, each with
/// the cost of an aimed attack at it at speed 1.
const QUADRUPED_AIMS: [(Part, u64); 8] = [
    (Part::Head, 300),
    (Part::Eyes, 350),
    (Part::Jaws, 350),
    (Part::Torso, 250),
    (Part::FrontRightLeg, 300),
    (Part::FrontLeftLeg, 300),
    (Part::RearRightLeg, 300),
    (Part::RearLeftLeg, 300),
];

/// B6, B27, R6: the same for the biped plan.
const BIPED_AIMS: [(Part, u64); 7] = [
    (Part::Head, 300),
    (Part::Eyes, 350),
    (Part::Torso, 250),
    (Part::RightArm, 300),
    (Part::LeftArm, 300),
    (Part::RightLeg, 250),
    (Part::LeftLeg, 250),
];

/// B26: the aimed attack at `part` of the entity east of the actor.
fn aim_east(part: Part) -> Action {
    Action::Attack {
        direction: Direction::East,
        aim: Some(part),
    }
}

/// H8: every entity waits until the turn of `actor`; the time that turn
/// opens at. The bound fails by assertion instead of hanging when a death
/// leaves no turn of `actor` to come (B22, D1).
#[track_caller]
fn next_turn_of(world: &mut World, actor: EntityId) -> u64 {
    for _ in 0..MOST_TURNS {
        if world.awaited() == actor {
            return world.clock().units();
        }
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
    panic!("{MOST_TURNS} turns bring no turn of {actor:?}")
}

/// `actor` takes `action` at its next turn, every other entity waiting until
/// then. The time it acted at.
#[track_caller]
fn act_as(world: &mut World, actor: EntityId, action: Action) -> u64 {
    let time = next_turn_of(world, actor);
    assert_eq!(world.submit(action), Ok(()), "{action:?}");
    time
}

/// B2: the current points of `part` of `entity`, which reads its own numbers
/// (B33).
fn points(world: &World, entity: EntityId, part: Part) -> u32 {
    match own(world, entity).body.part(part) {
        Some(points) => points.current,
        None => panic!("the plan of {entity:?} holds no {part:?}"),
    }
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

/// A wary neutral creature of speed 1 on (12, 6), a neutral creature east of
/// it on (13, 6) and a character south of it on (12, 7). Every entity acts
/// under a player's controller, so no one acts on its own, and the character
/// the world starts with watches from (1, 1), out of the band of the wary
/// creature (C5). The wary creature and its character neighbour.
fn watched_crossroads() -> (World, EntityId, EntityId) {
    let mut setup = Setup::new(SEED, Speed::new(1));
    let wary = Species::NeutralCreature
        .parameters()
        .with_speed(Speed::new(1))
        .with_regard(Species::Character, Regard::Threat);
    let actor = setup.create_entity(wary, at(12, 6), Controller::Player);
    setup.create_entity(
        Species::NeutralCreature.parameters(),
        at(13, 6),
        Controller::Player,
    );
    let character = setup.create_entity(
        Species::Character.parameters(),
        at(12, 7),
        Controller::Player,
    );
    (setup.start(), actor, character)
}

/// A character on (12, 6), a being hostile by nature east of it on (13, 6)
/// under the simulation (C1), and a striker two moves from the creature, on
/// (11, 6), under a player's controller. The character the world starts with
/// watches from (1, 1), far from the creature, and waits. The character of
/// (12, 6) is the nearest to the creature, so the creature targets it at its
/// first turn and holds an intention toward it: the character perceives it
/// hostile from then on (C5, C25, C27). Both characters act ten times faster
/// than the creature (C34), so each takes several turns between two of its
/// turns. The character, the creature and the striker.
fn ambush(seed: u64) -> (World, EntityId, EntityId, EntityId) {
    let mut setup = Setup::new(seed, Speed::new(STRIKER_SPEED));
    let fast = Species::Character
        .parameters()
        .with_speed(Speed::new(STRIKER_SPEED));
    let character = setup.create_entity(fast, at(12, 6), Controller::Player);
    let hostile = setup.create_entity(
        Species::BeingHostileByNature.parameters(),
        at(13, 6),
        Controller::Simulation,
    );
    let striker = setup.create_entity(fast, at(11, 6), Controller::Player);
    (setup.start(), character, hostile, striker)
}

/// R14, C30, B27, B30, B32: the declared order of the offers of one turn,
/// with the cost of each: the wait, the eight moves clockwise from the
/// north, the plain attacks clockwise, the aimed attacks clockwise by tile
/// and in plan order within a tile, then the warn (C29, C37). One aimed
/// attack per part of the plan of each neighbour.
#[test]
fn the_offers_of_a_turn_name_every_part_of_each_neighbour_in_the_declared_order() {
    let (world, actor, character) = watched_crossroads();
    let offer = |action, cost| Offer {
        action,
        cost: ActionCost::new(cost),
    };
    let aimed = |direction| {
        move |(part, cost): (Part, u64)| {
            offer(
                Action::Attack {
                    direction,
                    aim: Some(part),
                },
                cost,
            )
        }
    };

    let mut expected = vec![offer(Action::Wait, 50)];
    expected.extend(Direction::ALL.map(|direction| offer(Action::Move(direction), 100)));
    expected.push(offer(Action::attack(Direction::East), 100));
    expected.push(offer(Action::attack(Direction::South), 100));
    expected.extend(QUADRUPED_AIMS.map(aimed(Direction::East)));
    expected.extend(BIPED_AIMS.map(aimed(Direction::South)));
    expected.push(offer(Action::Warn(character), 50));

    assert_eq!(world.offers_of(actor), expected);
}

/// B12, B27, R6, reading 4: the base cost and the extra make one fraction,
/// rounded up once. An attacker of speed 3 that names a part of weight 1
/// pays 117: the 350 of the two costs divided by 3, rounded up. Rounding the
/// base and the extra one by one would ask 118.
#[test]
fn the_base_cost_and_the_extra_round_up_once_together() {
    let (world, attacker, _) = duel(SEED, 3, Species::NeutralCreature, 1);
    let aimed = aim_east(Part::Eyes);

    assert_eq!(
        world
            .offers_of(attacker)
            .into_iter()
            .find(|offer| offer.action == aimed),
        Some(Offer {
            action: aimed,
            cost: ActionCost::new(117),
        })
    );
}

/// B26, B29, B46: an aimed attack hits on the draw of a plain one, lands on
/// the part it names and draws no hit location. The seeds are the ones whose
/// blow hits and whose plain hit would have landed on another part, so a
/// rule that kept the draw would name that other part.
#[test]
fn an_aimed_hit_lands_on_the_part_it_names_and_draws_no_location() {
    let striker = attacker_of_a_duel();
    let seeds: [u64; AIMED_SEEDS] = seeds_where(|seed| {
        strikes(seed, striker, 0) && lands_on(seed, striker, 0, BodyPlan::Quadruped) != AIMED
    });
    for seed in seeds {
        let (mut world, attacker, target) = duel(seed, 1, Species::NeutralCreature, 1);

        assert_eq!(world.submit(aim_east(AIMED)), Ok(()), "seed {seed}");

        assert_eq!(
            outcomes_of(&world, attacker),
            [Outcome::Hit {
                target,
                part: AIMED,
            }],
            "seed {seed}"
        );
        // ADR 0006, clause 4: one draw for the purpose attack and none for
        // the purpose hit location.
        assert_eq!(
            [
                world.draw_count(attacker, Purpose::Attack),
                world.draw_count(attacker, Purpose::HitLocation),
            ],
            [1, 0],
            "seed {seed}"
        );
    }
}

/// B29, B46: an aimed attack misses on the draw of a plain one. The miss
/// takes no point, names no part and draws no hit location.
#[test]
fn an_aimed_attack_that_misses_takes_no_point_and_draws_no_location() {
    let striker = attacker_of_a_duel();
    let seed = seed_where(|seed| !strikes(seed, striker, 0));
    let (mut world, attacker, target) = duel(seed, 1, Species::NeutralCreature, 1);
    let whole: OwnHealth = own(&world, target);

    assert_eq!(world.submit(aim_east(AIMED)), Ok(()));

    assert_eq!(outcomes_of(&world, attacker), [Outcome::Missed(target)]);
    assert_eq!(own(&world, target), whole);
    assert_eq!(world.draw_count(attacker, Purpose::HitLocation), 0);
}

/// B30, B10: an aimed attack can name a part out of use, and its hit takes
/// no point from it.
#[test]
fn an_aimed_attack_names_a_part_out_of_use_and_takes_no_point_from_it() {
    const LEG: Part = Part::FrontRightLeg;
    let striker = attacker_of_a_duel();
    let seed = seed_where(|seed| (0..2).all(|index| strikes(seed, striker, index)));
    // B38: a creature regains a point after 20 of waiting time, so the
    // target acts at the speed of the attacker and regains none between the
    // two blows.
    let (mut world, attacker, target) =
        duel(seed, STRIKER_SPEED, Species::NeutralCreature, STRIKER_SPEED);

    act_as(&mut world, attacker, aim_east(LEG));
    // B6, B8: a leg of a quadruped holds 2 points and a hit takes 3.
    assert_eq!(points(&world, target, LEG), 0);

    assert!(
        world
            .offers_of(attacker)
            .iter()
            .any(|offer| offer.action == aim_east(LEG)),
        "no offer names the leg out of use"
    );
    act_as(&mut world, attacker, aim_east(LEG));

    assert_eq!(points(&world, target, LEG), 0);
    let hit = Outcome::Hit { target, part: LEG };
    assert_eq!(outcomes_of(&world, attacker), [hit, hit]);
    assert_eq!(world.draw_count(attacker, Purpose::HitLocation), 0);
}

/// B28, R7: the cost of an aimed attack is paid after the blow. The blow is
/// perceived at the time of the turn it was taken in, and the next turn of
/// the attacker comes one cost later.
#[test]
fn the_cost_of_an_aimed_attack_is_paid_after_the_blow() {
    let striker = attacker_of_a_duel();
    let seed = seed_where(|seed| strikes(seed, striker, 0));
    let (mut world, attacker, target) = duel(seed, 1, Species::NeutralCreature, 1);

    assert_eq!(world.submit(aim_east(Part::Torso)), Ok(()));

    assert_eq!(
        outcomes_of(&world, attacker),
        [Outcome::Hit {
            target,
            part: Part::Torso,
        }]
    );
    assert_eq!(acted_at(&world, attacker), [0]);
    // B27: the torso of a quadruped weighs 8, so the aim adds 150 to the
    // base cost of 100 of the attack.
    assert_eq!(next_turn_of(&mut world, attacker), 250);
}

/// B30, ADR 0006, clause 6: an aimed attack at a part the plan of its target
/// does not hold is refused, and a refusal writes nothing and draws nothing.
#[test]
fn an_aimed_attack_at_a_part_the_plan_of_the_target_does_not_hold_is_refused() {
    let (mut world, ..) = duel(SEED, 1, Species::Character, 1);
    let before = world.clone();

    // B6: the plan of a biped holds no jaws.
    assert_eq!(world.submit(aim_east(Part::Jaws)), Err(Refused));

    assert_eq!(world, before);
}

/// B15, B31, B37: a character whose eyes are out of use holds no offer of an
/// aimed attack, and the rules refuse the one it submits anyway. Its move
/// into a creature it perceives as hostile is still the plain attack on it
/// (A1, B32).
#[test]
fn a_character_with_its_eyes_out_of_use_holds_no_aimed_offer_and_attacks_by_moving() {
    let (_, _, hostile, striker) = ambush(0);
    // The blow of the striker takes the eyes, and the one the creature
    // strikes first misses: no other part of the character is harmed.
    let seed = seed_where(|seed| strikes(seed, striker, 0) && !strikes(seed, hostile, 0));
    let (mut world, blinded, hostile, striker) = ambush(seed);
    act_as(&mut world, striker, aim_east(Part::Eyes));
    // B6, B8, B9: the eyes of a biped hold 2 points and a hit takes 3, so
    // one blow leaves them out of use.
    assert_eq!(points(&world, blinded, Part::Eyes), 0);

    let offers = world.offers_of(blinded);
    assert!(
        offers
            .iter()
            .all(|offer| !matches!(offer.action, Action::Attack { aim: Some(_), .. })),
        "{offers:?}"
    );
    // B31, ADR 0006, clause 6: the plan of the creature east holds the jaws,
    // so the sight of the blinded character is the one reason left to refuse
    // its aim. A refusal writes nothing and draws nothing.
    next_turn_of(&mut world, blinded);
    let before = world.clone();
    assert_eq!(world.submit(aim_east(Part::Jaws)), Err(Refused));
    assert_eq!(world, before);

    act_as(&mut world, blinded, Action::Move(Direction::East));
    let acts = outcomes_of(&world, blinded);
    assert!(
        acts.last()
            .is_some_and(|&outcome| attacks(outcome, hostile)),
        "{acts:?}"
    );
}

/// B15, B31: a character whose value of strike is nothing holds no offer of
/// an aimed attack either, and the rules refuse the one it submits anyway.
/// Both arms of a biped carry strike, a share each, so a body with both out
/// of use strikes nothing. It is still offered the plain attack: what a wound
/// costs an attack is the slice after this one.
#[test]
fn a_character_with_no_value_of_strike_holds_no_aimed_offer() {
    let striker = attacker_of_a_duel();
    let seed = seed_where(|seed| (0..4).all(|index| strikes(seed, striker, index)));
    let (mut world, attacker, target) =
        duel(seed, STRIKER_SPEED, Species::Character, STRIKER_SPEED);

    // B6, B8: an arm of a biped holds 4 points and a hit takes 3, so two
    // blows take one out of use.
    for part in [Part::RightArm, Part::RightArm, Part::LeftArm, Part::LeftArm] {
        act_as(&mut world, attacker, aim_east(part));
    }

    assert_eq!(
        [
            points(&world, target, Part::RightArm),
            points(&world, target, Part::LeftArm),
        ],
        [0, 0]
    );
    let offers = world.offers_of(target);
    assert!(
        offers
            .iter()
            .any(|offer| offer.action == Action::attack(Direction::West)),
        "{offers:?}"
    );
    assert!(
        offers
            .iter()
            .all(|offer| !matches!(offer.action, Action::Attack { aim: Some(_), .. })),
        "{offers:?}"
    );
    // B15, ADR 0006, clause 6: the attacker west is a biped whose plan holds
    // the torso, so the strike of the target is the one reason left to refuse
    // its aim. A refusal writes nothing and draws nothing.
    next_turn_of(&mut world, target);
    let before = world.clone();
    let aimed = Action::Attack {
        direction: Direction::West,
        aim: Some(Part::Torso),
    };
    assert_eq!(world.submit(aimed), Err(Refused));
    assert_eq!(world, before);
}

/// ADR 0006: a run of aimed attacks replays from its seed and its command
/// log, its draw counts included.
#[test]
fn the_aimed_run_replays_identically() {
    let duel_of = || duel(SEED, STRIKER_SPEED, Species::NeutralCreature, STRIKER_SPEED);
    let (mut world, attacker, _) = duel_of();
    for part in [Part::Jaws, Part::Eyes, Part::Torso] {
        act_as(&mut world, attacker, aim_east(part));
    }

    let mut replay = duel_of().0;
    for &action in world.command_log() {
        assert_eq!(replay.submit(action), Ok(()), "{action:?}");
    }

    assert_eq!(replay.perceived_changes(), world.perceived_changes());
    assert_eq!(replay, world);
}
