use super::*;
use crate::body::PartState;
use crate::body::plan::Part;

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
