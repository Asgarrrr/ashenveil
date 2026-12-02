use super::*;

#[test]
#[should_panic(expected = "invariant violated")]
fn time_overflow_crashes() {
    let _ = Time::new(u64::MAX).after(ActionCost::new(1));
}

#[test]
#[should_panic(expected = "invariant violated")]
fn inexact_division_by_speed_crashes() {
    let _ = ActionCost::new(50).divided_by(Speed::new(3));
}
