use super::*;

/// A body of `plan` with `part` at `points` and everything else whole. B9
/// grades states a run cannot reach, such as a leg of a quadruped at one
/// point, so the test writes the count instead of playing a run.
fn with_part(plan: BodyPlan, part: Part, points: u32) -> Body {
    let mut body = Body::whole(plan, 0);
    body.points[part.slot()] = points;
    body
}

/// B9: for each maximum of points the two plans give a part, the lowest
/// count that leaves it unhurt. Below it and above zero the part is hurt.
/// The numbers are the design's: a changed threshold must fail here.
const LOWEST_UNHURT: [(u32, u32); 5] = [(1, 1), (2, 2), (4, 3), (6, 4), (8, 5)];

/// B9: the state of a part at every count of points of both plans. A part
/// of 2 points is never hurt on its way down, and the eyes of a quadruped
/// never are.
#[test]
fn the_state_of_a_part_at_every_count_of_points() {
    for plan in BodyPlan::ALL {
        for planned in plan.parts() {
            let (part, maximum) = (planned.part(), planned.maximum());
            let &(_, lowest) = LOWEST_UNHURT
                .iter()
                .find(|&&(listed, _)| listed == maximum)
                .unwrap_or_else(|| panic!("{plan:?} gives {part:?} the maximum {maximum}"));
            for points in 0..=maximum {
                let wanted = match points {
                    0 => PartState::OutOfUse,
                    points if points >= lowest => PartState::Unhurt,
                    _ => PartState::Hurt,
                };
                assert_eq!(
                    with_part(plan, part, points).state(plan, part),
                    wanted,
                    "{plan:?}, {part:?}, {points} of {maximum}"
                );
            }
        }
    }
}

/// B8, B10: a hit removes 3 points and stops at zero, and a part already
/// out of use loses none. The counts here are the ones a run of hits cannot
/// reach on a torso.
#[test]
fn a_hit_removes_three_points_and_stops_at_zero() {
    let plan = BodyPlan::Biped;
    for (before, after) in [(8, 5), (4, 1), (3, 0), (2, 0), (1, 0)] {
        let body = with_part(plan, Part::Torso, before);
        assert_eq!(
            body.hit(plan, Part::Torso).points(plan, Part::Torso),
            after,
            "{before} points"
        );
    }
    let out_of_use = with_part(plan, Part::Torso, 0);
    assert_eq!(out_of_use.hit(plan, Part::Torso), out_of_use);
}

/// B38, B39: the point goes to the blood while the blood is below its
/// maximum, and to a part only once the blood is full.
#[test]
fn a_regained_point_goes_to_the_blood_before_a_part() {
    let plan = BodyPlan::Biped;
    let mut bled = with_part(plan, Part::Torso, 5);
    bled.blood = Blood { current: 1, max: 3 };

    let first = bled.healed(plan);
    assert_eq!(first.blood(), Blood { current: 2, max: 3 });
    assert_eq!(first.points(plan, Part::Torso), 5);

    let second = first.healed(plan);
    assert_eq!(second.blood(), Blood { current: 3, max: 3 });
    assert_eq!(second.points(plan, Part::Torso), 5);

    let third = second.healed(plan);
    assert_eq!(third.blood(), Blood { current: 3, max: 3 });
    assert_eq!(third.points(plan, Part::Torso), 6);
}

/// B39: the point goes to the part that misses the most, and the first in
/// plan order wins a tie. The four legs of a quadruped are four rows, so
/// the order among them is observable.
#[test]
fn a_regained_point_goes_to_the_part_that_misses_the_most_then_by_plan_order() {
    let plan = BodyPlan::Quadruped;
    // The rear right leg misses 2 points of 2, the front left leg 1.
    let mut hurt = with_part(plan, Part::RearRightLeg, 0);
    hurt.points[Part::FrontLeftLeg.slot()] = 1;

    let first = hurt.healed(plan);
    assert_eq!(first.points(plan, Part::RearRightLeg), 1);
    assert_eq!(first.points(plan, Part::FrontLeftLeg), 1);

    // Both miss one point now, and the front left leg comes first.
    let second = first.healed(plan);
    assert_eq!(second.points(plan, Part::FrontLeftLeg), 2);
    assert_eq!(second.points(plan, Part::RearRightLeg), 1);

    let third = second.healed(plan);
    assert_eq!(third.points(plan, Part::RearRightLeg), 2);
    assert!(third.is_whole(plan));
}

/// B38: a created body is whole, every part at its planned maximum and the
/// blood at its own; any hit leaves it short; and a whole body is unchanged
/// by a regained point.
#[test]
fn a_created_body_is_whole_and_a_hit_on_any_part_leaves_it_short() {
    for plan in BodyPlan::ALL {
        let whole = Body::whole(plan, 7);

        assert!(whole.is_whole(plan), "{plan:?}");
        assert_eq!(whole.blood(), Blood { current: 7, max: 7 }, "{plan:?}");
        for planned in plan.parts() {
            assert_eq!(
                whole.points(plan, planned.part()),
                planned.maximum(),
                "{plan:?}, {:?}",
                planned.part()
            );
        }
        assert_eq!(whole.healed(plan), whole, "{plan:?}");
        for planned in plan.parts() {
            assert!(
                !whole.hit(plan, planned.part()).is_whole(plan),
                "{plan:?}, {:?}",
                planned.part()
            );
        }
    }
}

/// B38: a body whose blood is below its maximum is not whole, however
/// untouched its parts.
#[test]
fn a_body_short_of_blood_is_not_whole() {
    let plan = BodyPlan::Quadruped;
    let mut bled = Body::whole(plan, 16);
    bled.blood = Blood {
        current: 15,
        max: 16,
    };

    assert!(!bled.is_whole(plan));
    assert!(bled.healed(plan).is_whole(plan));
}
