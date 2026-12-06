use super::*;

/// B20: a wound bleeds for 300 time units from its hit, then stops by
/// itself. The interval is half-open (reading 10): the wound of a hit at
/// zero still bleeds at 299 and no longer at its stop.
#[test]
fn a_wound_bleeds_from_its_hit_until_its_stop() {
    let wound = Wound::opened(Part::Torso, Time::new(0));

    assert_eq!(wound.stops(), Time::new(300));
    assert!(wound.bleeds_at(Time::new(0)));
    assert!(wound.bleeds_at(Time::new(299)));
    assert!(!wound.bleeds_at(Time::new(300)));
    assert!(!wound.bleeds_at(Time::new(301)));
}

/// B20: a wound of a later hit stops 300 time units after it, and it bleeds
/// at no time before its hit.
#[test]
fn a_wound_bleeds_at_no_time_before_its_hit() {
    let wound = Wound::opened(Part::Head, Time::new(450));

    assert_eq!(wound.stops(), Time::new(750));
    assert!(!wound.bleeds_at(Time::new(449)));
    assert!(wound.bleeds_at(Time::new(450)));
    assert!(wound.bleeds_at(Time::new(749)));
    assert!(!wound.bleeds_at(Time::new(750)));
}

/// B33: the time units a wound will still bleed after a time, which the
/// blood its wounds will still drain reads. None once it has stopped.
#[test]
fn a_wound_still_bleeds_for_the_time_left_to_its_stop() {
    let wound = Wound::opened(Part::Torso, Time::new(100));

    assert_eq!(wound.bleeds_for(Time::new(100)), 300);
    assert_eq!(wound.bleeds_for(Time::new(250)), 150);
    assert_eq!(wound.bleeds_for(Time::new(399)), 1);
    assert_eq!(wound.bleeds_for(Time::new(400)), 0);
    assert_eq!(wound.bleeds_for(Time::new(900)), 0);
}

/// B11: a wound names the part its hit landed on.
#[test]
fn a_wound_names_the_part_of_its_hit() {
    assert_eq!(Wound::opened(Part::Jaws, Time::new(7)).part(), Part::Jaws);
}
