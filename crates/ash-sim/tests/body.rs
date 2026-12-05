//! Acceptance of spec 0008, slice S2: parts replace the hit points.
//!
//! The signatures commit is additive (S2, amendment 1): the hit points still
//! run the simulation, so no hit and no wait reaches a body yet. This target
//! claims the model and the hit location draw, which that commit does reach.
//! The swap commit plays the same claims through the world, where a hit
//! names its part and the struck character perceives its numbers.

use ash_core::entity::Speed;
use ash_sim::body::function::{self, Function};
use ash_sim::body::plan::{BodyPlan, Part};
use ash_sim::body::{Body, PartState};
use ash_sim::world::Setup;

#[path = "draw/location.rs"]
mod location;
#[path = "draw/seed.rs"]
mod seed;
#[path = "draw/strike.rs"]
mod strike;

use location::lands_on;
use seed::seed_where;
use strike::strikes;

/// B19: the blood of a character (B6). No rule of this slice lowers it, so
/// every body here keeps it whole.
const BLOOD: u32 = 20;

/// B25, B46: the attacker whose draws name the parts its hits land on. Ids
/// do not depend on the seed.
fn striker() -> ash_core::entity::EntityId {
    Setup::new(0, Speed::new(1)).awaited()
}

/// B25, B8: the first hit of an attacker lands on the part its draw names,
/// and takes 3 points from it alone.
#[test]
fn a_plain_hit_removes_three_points_from_the_part_its_draw_names() {
    let plan = BodyPlan::Biped;
    let seed = seed_where(|seed| {
        strikes(seed, striker(), 0) && lands_on(seed, striker(), 0, plan) == Part::Torso
    });
    let whole = Body::whole(plan, BLOOD);

    let struck = whole.hit(plan, lands_on(seed, striker(), 0, plan));

    // B6, B8: the torso of a biped holds 8 points, and a hit removes 3.
    assert_eq!(struck.points(plan, Part::Torso), 5);
    for planned in plan.parts() {
        if planned.part() != Part::Torso {
            assert_eq!(
                struck.points(plan, planned.part()),
                planned.maximum(),
                "{:?}",
                planned.part()
            );
        }
    }
    assert_eq!(struck.blood(), whole.blood());
}

/// B10: a hit on a part out of use removes no points. A leg of a quadruped
/// holds 2 points, so one hit takes it out of use.
#[test]
fn a_hit_on_a_part_out_of_use_removes_no_points() {
    const LEGS: [Part; 4] = [
        Part::FrontRightLeg,
        Part::FrontLeftLeg,
        Part::RearRightLeg,
        Part::RearLeftLeg,
    ];
    let plan = BodyPlan::Quadruped;
    let seed = seed_where(|seed| {
        let first = lands_on(seed, striker(), 0, plan);
        (0..2).all(|index| strikes(seed, striker(), index))
            && LEGS.contains(&first)
            && lands_on(seed, striker(), 1, plan) == first
    });
    let leg = lands_on(seed, striker(), 0, plan);

    let once = Body::whole(plan, BLOOD).hit(plan, leg);
    let twice = once.hit(plan, leg);

    assert_eq!(once.points(plan, leg), 0);
    assert_eq!(once.state(plan, leg), PartState::OutOfUse);
    assert_eq!(twice, once);
}

/// B13: an entity dies when the value of live is nothing. The head carries
/// live in both plans, all of them, so a head out of use kills.
#[test]
fn the_value_of_live_is_nothing_once_a_carrier_of_it_is_out_of_use() {
    for plan in BodyPlan::ALL {
        // B6, B8: the head holds 4 points in both plans, and a hit removes 3.
        let dead = Body::whole(plan, BLOOD)
            .hit(plan, Part::Head)
            .hit(plan, Part::Head);

        assert_eq!(
            dead.state(plan, Part::Head),
            PartState::OutOfUse,
            "{plan:?}"
        );
        assert!(
            function::value(plan, dead, Function::Live).is_nothing(),
            "{plan:?}"
        );
    }
}

/// B5: no single hit kills an unhurt body, in either plan.
#[test]
fn no_single_hit_kills_an_unhurt_body_in_either_plan() {
    for plan in BodyPlan::ALL {
        let whole = Body::whole(plan, BLOOD);
        for planned in plan.parts() {
            let hit = whole.hit(plan, planned.part());
            assert!(
                !function::value(plan, hit, Function::Live).is_nothing(),
                "{plan:?}, {:?}",
                planned.part()
            );
        }
    }
}

/// B39: each regained point goes to the part that misses the most, the first
/// in plan order among equals. The blood is whole here, so no point goes to
/// it.
#[test]
fn a_regained_point_goes_to_the_part_that_misses_the_most_first_in_plan_order() {
    let plan = BodyPlan::Biped;
    // B8: the torso falls from 8 to 5 and a leg from 4 to 1, so the leg
    // misses 3 and the torso 2.
    let mut body = Body::whole(plan, BLOOD)
        .hit(plan, Part::Torso)
        .hit(plan, Part::RightLeg);
    assert_eq!(
        (
            body.points(plan, Part::Torso),
            body.points(plan, Part::RightLeg)
        ),
        (5, 1)
    );

    let mut regained = Vec::new();
    for _ in 0..6 {
        body = body.healed(plan);
        regained.push((
            body.points(plan, Part::Torso),
            body.points(plan, Part::RightLeg),
        ));
    }

    // The leg takes the first point; then the torso wins the tie at 2 and 2
    // by plan order, and so on until the body is whole.
    assert_eq!(regained, [(6, 1), (6, 2), (7, 2), (7, 3), (8, 3), (8, 4)]);
    assert!(body.is_whole(plan));
}
