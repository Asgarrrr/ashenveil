//! Acceptance of spec 0002, slice S1: the character strikes on purpose.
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
use ash_core::time::ActionCost;
use ash_sim::action::{Action, Offer, Refused};
use ash_sim::controller::Controller;
use ash_sim::perception::{ChangeKind, Outcome};
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

#[path = "perception/is_attack.rs"]
mod is_attack;
#[path = "perception/outcomes.rs"]
mod outcomes;
#[path = "draw/seed.rs"]
mod seed;
#[path = "draw/strike.rs"]
mod strike;
#[path = "world/tile.rs"]
mod tile;
#[path = "world/world_with_creature.rs"]
mod world_with_creature;

use is_attack::is_attack;
use outcomes::outcomes_of;
use seed::seed_where;
use strike::strikes;
use tile::at;
use world_with_creature::world_with_creature;

/// Any seed: the claims of the tests that use it hold on every seed.
const SEED: u64 = 17;

/// Character turns after which a fight that has not seen both a hit and a
/// miss fails.
const FIGHT_TURNS: usize = 2_000;

/// The first attack offered to the awaited character, clockwise from the
/// north.
fn offered_attack(world: &World) -> Option<Offer> {
    world
        .offers()
        .into_iter()
        .find(|offer| matches!(offer.action, Action::Attack { .. }))
}

/// A seed whose first two strikes of the character are a hit and a miss,
/// in either order (A6).
fn hit_and_miss() -> u64 {
    let (_, character, _) = world_with_creature(0, at(2, 1));
    seed_where(|seed| strikes(seed, character, 0) != strikes(seed, character, 1))
}

/// The character strikes whenever an attack is offered and waits
/// otherwise, until it has hit and missed. Every attack delays the next turn
/// of the character by the cost its offer named (R9), which a wound of an arm
/// raises above the 100 of a whole body (A5, B15).
///
/// The creature dies at its second hit (A6 to A8). A seed whose second hit
/// comes before its first miss cannot show a miss: the fight fails on it,
/// by name. `hit_and_miss` gives a seed that shows both.
fn fight(seed: u64) -> (World, EntityId, EntityId) {
    let (mut world, character, creature) = world_with_creature(seed, at(2, 1));
    let attacks = |world: &World| {
        outcomes_of(world, character)
            .into_iter()
            .filter(|&outcome| is_attack(outcome))
            .collect::<Vec<_>>()
    };
    for _ in 0..FIGHT_TURNS {
        let outcomes = attacks(&world);
        let hit = outcomes
            .iter()
            .any(|outcome| matches!(outcome, Outcome::Hit { .. }));
        let missed = outcomes
            .iter()
            .any(|outcome| matches!(outcome, Outcome::Missed(_)));
        if hit && missed {
            return (world, character, creature);
        }
        let died = world
            .perceived_changes()
            .iter()
            .any(|change| change.kind == ChangeKind::Death);
        assert!(
            !died,
            "seed {seed}: the creature died before the fight saw a miss"
        );
        let Some(offer) = offered_attack(&world) else {
            world.submit(Action::Wait).expect("a wait is never refused");
            continue;
        };
        let clock = world.clock();
        assert_eq!(world.submit(offer.action), Ok(()), "{offer:?}");
        assert_eq!(
            (world.awaited(), world.clock().units() - clock.units()),
            (character, offer.cost.units()),
            "after {offer:?}"
        );
    }
    panic!(
        "no hit and miss in {FIGHT_TURNS} turns: {:?}",
        attacks(&world)
    );
}

#[test]
fn an_adjacent_entity_can_be_attacked_for_100() {
    // The creature stands east of the character, which acts first (R8).
    let (world, ..) = world_with_creature(SEED, at(2, 1));
    // A3, A5: offered with its cost (R9) toward the adjacent entity only.
    // B26: an aimed attack is another action, at another cost.
    let attacks: Vec<_> = world
        .offers()
        .into_iter()
        .filter(|offer| matches!(offer.action, Action::Attack { aim: None, .. }))
        .collect();
    assert_eq!(
        attacks,
        [Offer {
            action: Action::attack(Direction::East),
            cost: ActionCost::new(100),
        }]
    );
}

#[test]
fn an_entity_past_a_single_wall_corner_cannot_be_attacked_either_way() {
    // A3, R11: (5, 2) is a wall and (4, 1) is floor. No move joins (4, 2)
    // and (5, 1), so they are not adjacent, in either direction (#37).
    for (from, direction, to) in [
        (at(4, 2), Direction::NorthEast, at(5, 1)),
        (at(5, 1), Direction::SouthWest, at(4, 2)),
    ] {
        let mut world = Setup::new(SEED, Speed::new(1));
        let attacker =
            world.create_entity(Species::Character.parameters(), from, Controller::Player);
        world.create_entity(
            Species::NeutralCreature.parameters(),
            to,
            Controller::Simulation,
        );
        let mut world = world.start();
        world.submit(Action::Wait).expect("a wait is never refused");
        assert_eq!(world.awaited(), attacker);
        let before = world.clone();

        assert_eq!(offered_attack(&world), None, "{direction:?}");
        assert_eq!(
            world.submit(Action::attack(direction)),
            Err(Refused),
            "{direction:?}"
        );
        assert_eq!(world, before, "{direction:?}");
    }
}

#[test]
fn an_attacker_of_speed_2_pays_50() {
    // A5: the base cost of 100 is divided by the attacker's speed.
    let mut world = Setup::new(SEED, Speed::new(2));
    let character = world.awaited();
    world.create_entity(
        Species::NeutralCreature.parameters(),
        at(2, 1),
        Controller::Simulation,
    );
    let mut world = world.start();

    let offer = offered_attack(&world).expect("the adjacent creature can be attacked");
    assert_eq!(offer.cost, ActionCost::new(50));
    let clock = world.clock();
    assert_eq!(world.submit(offer.action), Ok(()));
    assert_eq!(
        (world.awaited(), world.clock().units() - clock.units()),
        (character, 50)
    );
}

#[test]
fn explicit_attacks_on_the_creature_are_perceived_hits_and_misses() {
    let (world, character, creature) = fight(hit_and_miss());
    let outcomes: Vec<Outcome> = outcomes_of(&world, character)
        .into_iter()
        .filter(|&outcome| is_attack(outcome))
        .collect();
    // A11: each attack is perceived once, as a hit or a miss naming its
    // target.
    let attacks = world
        .command_log()
        .iter()
        .filter(|action| matches!(action, Action::Attack { .. }))
        .count();
    assert_eq!(outcomes.len(), attacks, "{outcomes:?}");
    for outcome in outcomes {
        assert!(
            matches!(outcome, Outcome::Hit { target, .. } | Outcome::Missed(target) if target == creature),
            "{outcome:?}"
        );
    }
}

#[test]
fn a_refused_attack_after_the_roam_has_drawn_changes_nothing() {
    let (mut world, character, creature) = world_with_creature(SEED, at(7, 4));
    world.submit(Action::Wait).expect("a wait is never refused");
    assert!(
        !outcomes_of(&world, creature).is_empty(),
        "the roam has not drawn yet"
    );
    let untouched = world.clone();
    let offers = world.offers();
    assert_eq!(offered_attack(&world), None);

    // East is floor and holds no entity; north is a wall (A3, R10).
    for direction in [Direction::East, Direction::North] {
        assert_eq!(world.submit(Action::attack(direction)), Err(Refused));
        // F4, R10: no draw, no clock, no write.
        assert_eq!(world.clock(), untouched.clock());
        assert_eq!(world.offers(), offers);
        assert_eq!(world.command_log(), untouched.command_log());
        assert_eq!(world.perceived_changes(), untouched.perceived_changes());
        assert_eq!(world, untouched);
    }

    // The run that follows is the run without the refusals.
    let script = [Action::Move(Direction::East), Action::Wait, Action::Wait];
    let mut without = untouched;
    for action in script {
        assert_eq!(world.submit(action), Ok(()));
        assert_eq!(without.submit(action), Ok(()));
    }
    assert_eq!(world, without);
    assert_eq!(world.position(character), at(2, 1));
}

#[test]
fn the_roam_draws_only_among_the_offers_that_are_not_attacks() {
    // The creature starts at (3, 1). Its first turn, after the character's
    // move, offers it the same moves either way: a move into the character
    // is a bump (R13). Next to the character, it is offered an attack too
    // (R3). The roam ignores that offer before it draws, so the same
    // seed gives the same first action.
    for seed in 0..64 {
        let first_creature_action = |character_move| {
            let (mut world, character, creature) = world_with_creature(seed, at(3, 1));
            world
                .submit(Action::Move(character_move))
                .expect("a move from the start is never refused");
            outcomes_of(&world, creature)
                .first()
                .map(|&outcome| match outcome {
                    // Next to the character, the move west bumps it.
                    Outcome::Bumped(bumped) if bumped == character => {
                        Outcome::Stepped(Direction::West)
                    }
                    outcome => outcome,
                })
        };
        // East to (2, 1), next to the creature; south to (1, 2), two tiles
        // away.
        assert_eq!(
            first_creature_action(Direction::East),
            first_creature_action(Direction::South),
            "seed {seed}"
        );
    }
}

#[test]
fn the_roam_never_attacks_the_character_next_to_it() {
    let after_waits = |seed| {
        let (mut world, character, creature) = world_with_creature(seed, at(2, 1));
        for _ in 0..500 {
            world.submit(Action::Wait).expect("a wait is never refused");
        }
        (world, character, creature)
    };
    // The first seed whose run shows the creature bump into an entity: a
    // predicate on the run. The character is the only other entity.
    let seed = seed_where(|seed| {
        let (world, _, creature) = after_waits(seed);
        outcomes_of(&world, creature)
            .iter()
            .any(|outcome| matches!(outcome, Outcome::Bumped(_)))
    });
    let (world, character, creature) = after_waits(seed);
    let creature_outcomes = outcomes_of(&world, creature);
    assert!(
        creature_outcomes.contains(&Outcome::Bumped(character)),
        "the seeded run never brings the creature next to the character"
    );
    assert!(
        creature_outcomes.iter().all(|&outcome| !is_attack(outcome)),
        "the roam chose an attack"
    );
}

#[test]
fn an_entity_of_another_controller_is_offered_the_same_attack() {
    // R3: the offers do not depend on the controller.
    let mut world = Setup::new(SEED, Speed::new(1));
    let other = world.create_entity(
        Species::Character.parameters(),
        at(2, 1),
        Controller::Player,
    );
    let mut world = world.start();
    world.submit(Action::Wait).expect("a wait is never refused");
    assert_eq!(world.awaited(), other);
    assert_eq!(
        offered_attack(&world).map(|offer| offer.action),
        Some(Action::attack(Direction::West))
    );
}

#[test]
fn the_fight_replays_identically() {
    let seed = hit_and_miss();
    let (first, ..) = fight(seed);
    assert!(
        first
            .command_log()
            .iter()
            .any(|action| matches!(action, Action::Attack { .. })),
        "the log holds no attack"
    );

    let (mut replay, ..) = world_with_creature(seed, at(2, 1));
    for &action in first.command_log() {
        assert_eq!(replay.submit(action), Ok(()), "{action:?}");
    }
    assert_eq!(replay.perceived_changes(), first.perceived_changes());
    assert_eq!(replay, first);
}
