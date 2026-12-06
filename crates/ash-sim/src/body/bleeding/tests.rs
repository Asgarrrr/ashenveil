use super::*;

use crate::body::PartState;
use crate::body::plan::Part;

/// The hits each plan needs on its torso to leave it hurt (B9): a biped
/// torso of 8 points is still unhurt at 5, a quadruped torso of 6 is hurt
/// at 3.
const HITS_TO_A_HURT_TORSO: [(BodyPlan, u32); 2] = [(BodyPlan::Biped, 2), (BodyPlan::Quadruped, 1)];

/// A whole body of `plan`, then `hits` hits on its torso.
fn struck(plan: BodyPlan, hits: u32) -> Body {
    (0..hits).fold(Body::whole(plan, 20), |body, _| body.hit(plan, Part::Torso))
}

/// `count` wounds, all opened at time zero.
fn wounds(count: u64) -> impl Iterator<Item = Wound> {
    (0..count).map(|_| Wound::opened(Part::Torso, Time::new(0)))
}

/// What `count` wounds drain from a body of `plan` at `at`, the body
/// carrying nothing: the wounds alone answer for the whole number.
fn nothing(plan: BodyPlan, body: Body, count: u64, at: u64) -> Drain {
    let at = Time::new(at);
    Drain::of(plan, body, wounds(count), Remainder::none_at(at), at)
}

/// B18, B20: the bleeding is one blood per 100 time units for each wound
/// that bleeds, divided by the value of retain. The torso carries retain in
/// both plans, so a hurt torso doubles the bleeding.
#[test]
fn the_bleeding_of_each_count_of_wounds_at_each_value_of_retain() {
    for (plan, hits) in HITS_TO_A_HURT_TORSO {
        let whole = Body::whole(plan, 20);
        let hurt = struck(plan, hits);
        assert_eq!(
            whole.state(plan, Part::Torso),
            PartState::Unhurt,
            "{plan:?}"
        );
        assert_eq!(hurt.state(plan, Part::Torso), PartState::Hurt, "{plan:?}");

        for count in 0..=5 {
            let at = Time::new(0);
            assert_eq!(
                Drain::of(plan, whole, wounds(count), Remainder::none_at(at), at)
                    .bleeding()
                    .per_hundred(),
                count,
                "{plan:?}, {count} wounds, a whole torso"
            );
            assert_eq!(
                Drain::of(plan, hurt, wounds(count), Remainder::none_at(at), at)
                    .bleeding()
                    .per_hundred(),
                count.checked_mul(2).expect("a bleeding"),
                "{plan:?}, {count} wounds, a hurt torso"
            );
        }
    }
}

/// B20, B34: a body bleeds while one of its wounds does, and no longer once
/// the last of them has stopped.
#[test]
fn a_body_bleeds_while_one_of_its_wounds_does() {
    let plan = BodyPlan::Biped;
    let body = Body::whole(plan, 20);

    assert!(!nothing(plan, body, 0, 0).bleeds());
    assert!(nothing(plan, body, 1, 299).bleeds());
    assert!(!nothing(plan, body, 1, 300).bleeds());
}

/// B33: the blood the wounds of a body will still drain, at its present
/// value of retain: three for a fresh wound, six while the torso is hurt,
/// and less as each wound runs out of time.
#[test]
fn the_blood_the_wounds_will_still_drain() {
    for (plan, hits) in HITS_TO_A_HURT_TORSO {
        let whole = Body::whole(plan, 20);
        let hurt = struck(plan, hits);
        let still = |body, count, at| nothing(plan, body, count, at).still();

        assert_eq!(still(whole, 0, 0), 0, "{plan:?}");
        assert_eq!(still(whole, 1, 0), 3, "{plan:?}");
        assert_eq!(still(whole, 1, 150), 1, "{plan:?}");
        assert_eq!(still(whole, 1, 300), 0, "{plan:?}");
        assert_eq!(still(whole, 3, 0), 9, "{plan:?}");
        assert_eq!(still(hurt, 1, 0), 6, "{plan:?}");
        assert_eq!(still(hurt, 1, 150), 3, "{plan:?}");
        assert_eq!(still(hurt, 3, 100), 12, "{plan:?}");
    }
}

/// B21, B33: the hundredths the body already carries count toward the blood
/// it will still lose. One wound on a biped drains one blood per 100, so at
/// 250 the body carries 50 hundredths and the wound has 50 time units left
/// to its stop: together they make the point that leaves at 300.
#[test]
fn the_remainder_the_body_carries_counts_toward_the_still_to_drain() {
    let plan = BodyPlan::Biped;
    let body = Body::whole(plan, 20);
    let at = Time::new(250);
    let (blood, remainder) = Remainder::none_at(Time::new(0)).lost(
        body.blood(),
        nothing(plan, body, 1, 0).bleeding(),
        at,
    );

    let drain = Drain::of(plan, body.with_blood(blood), wounds(1), remainder, at);

    assert_eq!(drain.still(), 1);
}

/// B20: the wounds that have stopped count for nothing, however many of
/// them a body held.
#[test]
fn a_wound_that_stopped_drains_nothing() {
    let plan = BodyPlan::Quadruped;
    let body = Body::whole(plan, 16);
    let stopped = (0..4).map(|_| Wound::opened(Part::Jaws, Time::new(0)));
    let bleeding = Wound::opened(Part::Torso, Time::new(250));

    let drain = Drain::of(
        plan,
        body,
        stopped.chain([bleeding]),
        Remainder::none_at(Time::new(400)),
        Time::new(400),
    );

    assert_eq!(drain.bleeding().per_hundred(), 1);
    assert_eq!(drain.still(), 1);
}
