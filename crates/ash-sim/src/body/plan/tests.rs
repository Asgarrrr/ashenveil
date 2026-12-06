use core::ops::Range;

use alloc::vec::Vec;

use ash_core::draw::{self, Purpose};
use ash_core::entity::EntityId;

use super::*;
use crate::body::Body;

/// Any seed and any subject: the aims of these tests read their draws.
const SEED: u64 = 7;
const SUBJECT: EntityId = EntityId::new(3);

/// B19: the blood of a biped, which no aim reads.
const BLOOD: u32 = 20;

/// The aim of `aim` in `body`, a biped, and the indices it consumed for the
/// purpose aim.
fn aimed_in(body: Body, aim: Function) -> (Option<Part>, Range<u64>) {
    let plan = BodyPlan::Biped;
    let mut draws = Draws::of_unit_test(SEED, SUBJECT);
    let named = plan.aimed(aim, |part| body.state(plan, part), &mut draws);
    let consumed = draws
        .consumed()
        .find(|&(purpose, _)| purpose == Purpose::Aim)
        .map(|(_, consumed)| consumed);
    (named, consumed.expect("every purpose has a range"))
}

/// B6, B8: a biped whose head took two hits: 4 points less 3 twice, so out
/// of use.
fn without_a_head() -> Body {
    Body::whole(BodyPlan::Biped, BLOOD)
        .hit(BodyPlan::Biped, Part::Head)
        .hit(BodyPlan::Biped, Part::Head)
}

/// B43, spec 0005, readings: the head alone carries think on a biped, so an
/// aim at think names it, and a pick among one consumes no index. No world
/// reaches this through live, whose two carriers always both qualify.
#[test]
fn an_aim_that_one_part_qualifies_for_names_it_and_draws_nothing() {
    let whole = Body::whole(BodyPlan::Biped, BLOOD);

    assert_eq!(aimed_in(whole, Function::Think), (Some(Part::Head), 0..0));
}

/// B43, B46: the head and the torso carry live on a biped. Whole, both
/// qualify, and one draw for the purpose aim picks between them in plan
/// order.
#[test]
fn an_aim_that_two_parts_qualify_for_draws_once_and_picks_in_plan_order() {
    let whole = Body::whole(BodyPlan::Biped, BLOOD);
    let two = NonZeroU64::new(2).expect("2 is not zero");
    let picked = draw::below(draw::draw(SEED, Purpose::Aim, SUBJECT, 0), two);
    let expected = [Part::Head, Part::Torso][usize::try_from(picked).expect("below 2")];

    assert_eq!(aimed_in(whole, Function::Live), (Some(expected), 0..1));
}

/// B43: an aim never names a part out of use. With the head out of use the
/// torso alone carries live, so it is named with no draw.
#[test]
fn an_aim_never_names_a_part_out_of_use() {
    assert_eq!(
        aimed_in(without_a_head(), Function::Live),
        (Some(Part::Torso), 0..0)
    );
}

/// B43: with no part that carries the aim and is in use, the aim names
/// nothing and draws nothing: the creature attacks plainly.
#[test]
fn an_aim_with_no_part_that_qualifies_names_none_and_draws_nothing() {
    assert_eq!(aimed_in(without_a_head(), Function::Think), (None, 0..0));
}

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
