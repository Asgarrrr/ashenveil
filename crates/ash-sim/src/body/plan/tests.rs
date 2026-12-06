use alloc::vec::Vec;

use super::*;

/// B6, B25: the weights of each plan add up to 20, the range of a hit
/// location draw.
#[test]
fn the_weights_of_each_plan_add_up_to_20() {
    for plan in BodyPlan::ALL {
        assert_eq!(plan.total_weight().get(), 20, "{plan:?}");
    }
}

/// B6: the maxima of the biped add up to 30 and those of the quadruped to
/// 23. The ellipsis of a dead character reads the sum (B42, D18).
#[test]
fn the_maxima_add_up_to_30_for_the_biped_and_23_for_the_quadruped() {
    for (plan, total) in [(BodyPlan::Biped, 30), (BodyPlan::Quadruped, 23)] {
        let sum = plan.parts().iter().fold(0_u32, |sum, planned| {
            sum.checked_add(planned.maximum())
                .expect("the maxima of a plan fit a count")
        });
        assert_eq!(sum, total, "{plan:?}");
    }
}

/// B25: the draw maps the 20 values to the parts, each part taking exactly
/// its weight of them, in plan order.
#[test]
fn the_draw_of_a_hit_location_maps_every_value_in_plan_order() {
    for plan in BodyPlan::ALL {
        let landed: Vec<Part> = (0..plan.total_weight().get())
            .map(|value| plan.part_of_a_hit(value))
            .collect();
        let mut by_weight = Vec::new();
        for planned in plan.parts() {
            let weight = usize::try_from(planned.weight()).expect("a weight fits a length");
            by_weight.extend(core::iter::repeat_n(planned.part(), weight));
        }
        assert_eq!(landed, by_weight, "{plan:?}");
    }
}

/// B27: the extra base cost of a part reads its weight, for every part of
/// every plan: the smaller the part, the dearer the aim. A plan that held a
/// part of no weight would fail here, where B27 prices no such part, instead
/// of crashing at the turn that names it.
#[test]
fn the_extra_base_cost_of_every_part_reads_its_weight() {
    for plan in BodyPlan::ALL {
        for planned in plan.parts() {
            let expected = match planned.weight() {
                0 => panic!("{plan:?} holds {:?} of no weight", planned.part()),
                1 => 250,
                2 => 200,
                3.. => 150,
            };
            assert_eq!(
                planned.extra_base_cost(),
                ActionCost::new(expected),
                "{plan:?}, {:?}",
                planned.part()
            );
        }
    }
}

/// B5: every part of a plan carries a function, and every function has a
/// carrier in both plans. A function with no carrier crashes a value
/// instead of giving nothing.
#[test]
fn every_part_carries_a_function_and_every_function_has_a_carrier() {
    for plan in BodyPlan::ALL {
        for planned in plan.parts() {
            assert!(
                Function::ALL
                    .into_iter()
                    .any(|function| planned.carries().holds(function)),
                "{plan:?}, {:?}",
                planned.part()
            );
        }
        for function in Function::ALL {
            assert!(
                plan.parts()
                    .iter()
                    .any(|planned| planned.carries().holds(function)),
                "{plan:?}, {function:?}"
            );
        }
    }
}

/// B2: a plan holds each of its parts once, and names a part it does not
/// hold. A body addresses a part by its id, so a second row of one part
/// would hold points no rule ever reads.
#[test]
fn a_plan_holds_each_of_its_parts_once() {
    for plan in BodyPlan::ALL {
        for part in Part::ALL {
            let rows = plan
                .parts()
                .iter()
                .filter(|planned| planned.part() == part)
                .count();
            assert!(rows <= 1, "{plan:?} holds {part:?} {rows} times");
            assert_eq!(
                plan.planned(part).map(PlannedPart::part),
                (rows == 1).then_some(part),
                "{plan:?}, {part:?}"
            );
        }
    }
}

/// Reading 12: each part owns one slot among the points of a body, so no
/// part shares its points with another.
#[test]
fn each_part_owns_one_slot_of_a_body() {
    let mut slots: Vec<usize> = Part::ALL.into_iter().map(Part::slot).collect();
    slots.sort_unstable();
    assert_eq!(slots, (0..PARTS).collect::<Vec<usize>>());
}
