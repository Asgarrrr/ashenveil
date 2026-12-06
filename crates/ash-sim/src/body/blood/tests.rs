use super::*;

use crate::body::Body;
use crate::body::bleeding::Drain;
use crate::body::plan::{BodyPlan, Part};
use crate::body::wound::Wound;

/// A bleeding of `per_hundred` blood per 100 time units: that many wounds
/// that bleed on a biped whose retain is whole (B20).
fn bleeding(per_hundred: u64) -> Bleeding {
    let plan = BodyPlan::Biped;
    let wounds = (0..per_hundred).map(|_| Wound::opened(Part::Torso, Time::new(0)));
    let at = Time::new(0);
    Drain::of(
        plan,
        Body::whole(plan, 20),
        wounds,
        Remainder::none_at(at),
        at,
    )
    .bleeding()
}

fn reserve(current: u32) -> Blood {
    Blood { current, max: 20 }
}

/// B21: the loss is the bleeding times the time elapsed, and a point leaves
/// the reserve as soon as it is whole. At 1 blood per 100 time units, one
/// point leaves at each 100.
#[test]
fn a_whole_point_leaves_the_reserve_at_each_hundred_time_units() {
    let mut remainder = Remainder::none_at(Time::new(0));
    let mut blood = reserve(20);

    for (at, left) in [(100, 19), (200, 18), (300, 17)] {
        (blood, remainder) = remainder.lost(blood, bleeding(1), Time::new(at));
        assert_eq!(blood.current, left, "at {at}");
        assert_eq!(remainder.counted(), Time::new(at));
    }
}

/// B21: the loss of a bleeding that no whole number of time units brings to
/// a point keeps its remainder. At 3 blood per 100 time units the first
/// point leaves at 34, two hundredths past whole.
#[test]
fn a_loss_short_of_a_point_keeps_its_remainder() {
    let fresh = Remainder::none_at(Time::new(0));

    let (blood, remainder) = fresh.lost(reserve(20), bleeding(3), Time::new(33));
    assert_eq!((blood.current, remainder.hundredths), (20, 99));

    let (blood, remainder) = fresh.lost(reserve(20), bleeding(3), Time::new(34));
    assert_eq!((blood.current, remainder.hundredths), (19, 2));
}

/// B21, B47: the result is the same at any step size. The loss counted step
/// by step reaches the same reserve and the same remainder as the loss
/// counted in one jump, whatever the step.
#[test]
fn the_same_result_at_any_step_size() {
    const END: u64 = 300;
    for per_hundred in 1..=7 {
        let bleeding = bleeding(per_hundred);
        let (whole, once) =
            Remainder::none_at(Time::new(0)).lost(reserve(20), bleeding, Time::new(END));
        for step in [1, 7, 50, 100] {
            let mut blood = reserve(20);
            let mut remainder = Remainder::none_at(Time::new(0));
            let mut at = 0;
            while at < END {
                at = (at + step).min(END);
                (blood, remainder) = remainder.lost(blood, bleeding, Time::new(at));
            }
            assert_eq!(
                (blood, remainder),
                (whole, once),
                "{per_hundred} per hundred in steps of {step}"
            );
        }
    }
}

/// B22: a loss above the whole reserve empties it and never goes below
/// zero; the entity dies then.
#[test]
fn a_loss_above_the_reserve_empties_it() {
    let (blood, _) =
        Remainder::none_at(Time::new(0)).lost(reserve(2), bleeding(6), Time::new(10_000));

    assert_eq!(blood.current, 0);
}

/// B21, reading 8: the next whole point leaves as soon as the remainder
/// reaches a whole point, so the time units it needs are rounded up. It is
/// always later than the time the loss is counted to.
#[test]
fn the_next_whole_point_leaves_as_soon_as_it_is_whole() {
    let fresh = Remainder::none_at(Time::new(500));

    assert_eq!(fresh.next_point(bleeding(1)), Some(Time::new(600)));
    assert_eq!(fresh.next_point(bleeding(2)), Some(Time::new(550)));
    assert_eq!(fresh.next_point(bleeding(3)), Some(Time::new(534)));
    assert_eq!(fresh.next_point(bleeding(300)), Some(Time::new(501)));

    let short = Remainder {
        hundredths: 98,
        counted: Time::new(500),
    };
    assert_eq!(short.next_point(bleeding(1)), Some(Time::new(502)));
    assert_eq!(short.next_point(bleeding(3)), Some(Time::new(501)));
}

/// B21: a body that bleeds no blood loses no point, so its reserve holds no
/// next event (reading 8).
#[test]
fn a_body_that_does_not_bleed_holds_no_next_point() {
    let remainder = Remainder {
        hundredths: 99,
        counted: Time::new(0),
    };

    assert_eq!(remainder.next_point(bleeding(0)), None);
    let (blood, kept) = remainder.lost(reserve(20), bleeding(0), Time::new(10_000));
    assert_eq!((blood.current, kept.hundredths), (20, 99));
}
