use super::*;

fn base(units: u64) -> CostFraction {
    CostFraction::of(ActionCost::new(units))
}

#[test]
#[should_panic(expected = "invariant violated")]
fn time_overflow_crashes() {
    let _ = Time::new(u64::MAX).after(ActionCost::new(1));
}

#[test]
fn a_fraction_the_speed_divides_keeps_its_whole_cost() {
    assert_eq!(base(100).rounded_up(Speed::new(2)), ActionCost::new(50));
}

#[test]
fn a_fraction_the_speed_leaves_inexact_rounds_up() {
    assert_eq!(base(50).rounded_up(Speed::new(3)), ActionCost::new(17));
}

#[test]
fn two_factors_round_once_and_not_one_by_one() {
    // The inexact factor comes first, so the two readings differ: rounding
    // after it gives 134, then 201.
    let cost = base(100).times(4, 3).times(3, 2).rounded_up(Speed::new(1));

    assert_eq!(cost, ActionCost::new(200));
}

#[test]
#[should_panic(expected = "invariant violated")]
fn a_numerator_that_overflows_crashes() {
    let _ = base(u64::MAX).times(2, 1);
}

#[test]
#[should_panic(expected = "invariant violated")]
fn a_fraction_that_rounds_to_zero_crashes() {
    let _ = base(100).times(0, 1).rounded_up(Speed::new(1));
}
