use ash_core::entity::Speed;
use ash_core::time::ActionCost;

use super::*;
use crate::body::PartState;
use crate::body::plan::Part;

/// The hits and the points regained a part of either plan takes to pass
/// every state it can hold: 8 points at the most, 3 points a hit (B8) and
/// one point regained (B38).
const STEPS: usize = 8;

/// B8, B9, B38: the body of a whole `plan` whose `part` alone holds `state`,
/// reached by hits and by points regained, as a run reaches it: a hit takes
/// 3 points, and a point regained climbs back from out of use, where it goes
/// to the one part that misses any (B39). `None` when no run brings that
/// part to that state.
fn brought_to(plan: BodyPlan, part: Part, state: PartState) -> Option<Body> {
    let mut body = Body::whole(plan, 0);
    for _ in 0..STEPS {
        if body.state(plan, part) == state {
            return Some(body);
        }
        body = body.hit(plan, part);
    }
    for _ in 0..STEPS {
        if body.state(plan, part) == state {
            return Some(body);
        }
        body = body.healed(plan);
    }
    None
}

/// B4, B14: both legs of a biped carry walk, a share each. A leg of 4
/// points is hurt after one hit, so one unhurt leg and one hurt leave 2
/// halves and 1 over the denominator 4: three quarters.
#[test]
fn the_walk_of_a_biped_with_one_leg_hurt_is_three_quarters() {
    let plan = BodyPlan::Biped;
    let limping = Body::whole(plan, 0).hit(plan, Part::RightLeg);

    assert_eq!(limping.state(plan, Part::RightLeg), PartState::Hurt);
    let walk = value(plan, limping, Function::Walk);
    assert_eq!((walk.numerator(), walk.denominator()), (3, 4));
}

/// B4, B14: the four legs of a quadruped carry walk, a share each. A leg of
/// 2 points goes straight out of use under a hit (B9), so the hurt leg here
/// has regained one point. Three unhurt legs and one hurt leave 7 over 8.
#[test]
fn the_walk_of_a_quadruped_with_one_leg_hurt_is_seven_eighths() {
    let plan = BodyPlan::Quadruped;
    let limping = Body::whole(plan, 0)
        .hit(plan, Part::FrontRightLeg)
        .healed(plan);

    assert_eq!(limping.state(plan, Part::FrontRightLeg), PartState::Hurt);
    let walk = value(plan, limping, Function::Walk);
    assert_eq!((walk.numerator(), walk.denominator()), (7, 8));
}

/// B4, B13: the head and the torso carry live in both plans, all of them,
/// so the value follows the worse of the two. A hurt torso halves it, and
/// the body still lives.
#[test]
fn the_live_of_a_body_with_one_carrier_hurt_is_a_half() {
    // B8: a hit removes 3 points, and the torso of a biped holds 8 against
    // the 6 of a quadruped, so it takes two hits to leave it hurt.
    for (plan, hits) in [(BodyPlan::Biped, 2), (BodyPlan::Quadruped, 1)] {
        let mut wounded = Body::whole(plan, 0);
        for _ in 0..hits {
            wounded = wounded.hit(plan, Part::Torso);
        }

        assert_eq!(
            wounded.state(plan, Part::Torso),
            PartState::Hurt,
            "{plan:?}"
        );
        assert_eq!(
            wounded.state(plan, Part::Head),
            PartState::Unhurt,
            "{plan:?}"
        );
        let live = value(plan, wounded, Function::Live);
        assert_eq!((live.numerator(), live.denominator()), (2, 4), "{plan:?}");
        assert!(!live.is_nothing(), "{plan:?}");
    }
}

/// B9, B16: the eyes of a quadruped hold one point, so a hit takes them
/// from unhurt straight out of use, and see, which they alone carry, goes
/// to nothing.
#[test]
fn the_see_of_a_quadruped_goes_to_nothing_with_its_eyes() {
    let plan = BodyPlan::Quadruped;
    let blinded = Body::whole(plan, 0).hit(plan, Part::Eyes);

    assert_eq!(blinded.state(plan, Part::Eyes), PartState::OutOfUse);
    let see = value(plan, blinded, Function::See);
    assert!(see.is_nothing());
    assert_eq!((see.numerator(), see.denominator()), (0, 2));
}

/// B4, B9, reading 3: for each function of each plan, the numerator of its
/// value with one carrier hurt, then with one carrier out of use, and the
/// denominator of both, twice the count of its carriers. The rows hold the
/// fractions of the tables of B4 and B6: a combine that picked the wrong
/// carrier, or a plan that moved a function to another part, moves one of
/// them. A hurt carrier is `None` where no run hurts one: the eyes of a
/// quadruped hold one point, which a hit takes whole (B9). A whole body is
/// the claim of `a_whole_body_gives_every_function_its_whole_value`.
const WOUNDED: [(BodyPlan, Function, Option<u32>, u32, u32); 12] = [
    (BodyPlan::Biped, Function::Live, Some(2), 0, 4),
    (BodyPlan::Biped, Function::Walk, Some(3), 2, 4),
    (BodyPlan::Biped, Function::Strike, Some(3), 2, 4),
    (BodyPlan::Biped, Function::See, Some(1), 0, 2),
    (BodyPlan::Biped, Function::Think, Some(1), 0, 2),
    (BodyPlan::Biped, Function::Retain, Some(1), 0, 2),
    (BodyPlan::Quadruped, Function::Live, Some(2), 0, 4),
    (BodyPlan::Quadruped, Function::Walk, Some(7), 6, 8),
    (BodyPlan::Quadruped, Function::Strike, Some(1), 0, 2),
    (BodyPlan::Quadruped, Function::See, None, 0, 2),
    (BodyPlan::Quadruped, Function::Think, Some(1), 0, 2),
    (BodyPlan::Quadruped, Function::Retain, Some(1), 0, 2),
];

/// B4, B9: the value of every function of both plans at every state one of
/// its carriers reaches, the others whole. Every carrier of one function
/// stands for the same share of it, so the fraction is the same whichever of
/// them the wound takes.
#[test]
fn the_value_of_every_function_follows_the_state_of_each_of_its_carriers() {
    for (plan, function, hurt, out_of_use, denominator) in WOUNDED {
        let carriers: Vec<Part> = plan
            .parts()
            .iter()
            .filter(|planned| planned.carries().holds(function))
            .map(|planned| planned.part())
            .collect();
        assert!(!carriers.is_empty(), "{plan:?} carries no {function:?}");

        for part in carriers {
            for (state, wanted) in [
                (PartState::Hurt, hurt),
                (PartState::OutOfUse, Some(out_of_use)),
            ] {
                let reached = brought_to(plan, part, state);
                let (Some(wanted), Some(wounded)) = (wanted, reached) else {
                    assert_eq!(
                        (wanted, reached),
                        (None, None),
                        "{plan:?}, {function:?}, {part:?} {state:?}"
                    );
                    continue;
                };
                let value = value(plan, wounded, function);
                assert_eq!(
                    (value.numerator(), value.denominator()),
                    (wanted, denominator),
                    "{plan:?}, {function:?}, {part:?} {state:?}"
                );
            }
        }
    }
}

/// B14, reading 5: the factor of a walk below one fifth is the crawl, and no
/// more. One hit takes a leg of a quadruped out of use, and the one point
/// regained goes to the leg that misses the most, the first in plan order
/// (B38, B39): walk is then one eighth, whose inverse alone would price a
/// move 800 in place of 500. A walk of nothing crawls as well, and no
/// inverse of nothing divides.
#[test]
fn the_walk_factor_of_a_walk_below_one_fifth_is_the_crawl() {
    let plan = BodyPlan::Quadruped;
    let legless = plan
        .parts()
        .iter()
        .filter(|planned| planned.carries().holds(Function::Walk))
        .fold(Body::whole(plan, 0), |body, planned| {
            body.hit(plan, planned.part())
        });
    let crawling = legless.healed(plan);

    let one_eighth = value(plan, crawling, Function::Walk);
    assert_eq!((one_eighth.numerator(), one_eighth.denominator()), (1, 8));
    assert!(value(plan, legless, Function::Walk).is_nothing());
    for body in [crawling, legless] {
        let moved = walk(plan, body).applied_to(CostFraction::of(ActionCost::new(100)));
        assert_eq!(moved.rounded_up(Speed::new(1)), ActionCost::new(500));
    }
}

/// B4: a whole body gives every function its whole value, in both plans. A
/// combine that scaled the lowest or the highest wrongly would show it on a
/// function of several carriers.
#[test]
fn a_whole_body_gives_every_function_its_whole_value() {
    for plan in BodyPlan::ALL {
        let whole = Body::whole(plan, 0);
        for function in Function::ALL {
            let value = value(plan, whole, function);
            assert_eq!(
                value.numerator(),
                value.denominator(),
                "{plan:?}, {function:?}"
            );
        }
    }
}
