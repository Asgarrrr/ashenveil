use super::*;

#[test]
fn an_issued_id_is_never_issued_again() {
    let mut ids = EntityIds::default();
    let mut issued = Vec::new();
    for _ in 0..5 {
        let before = ids.clone();
        let id = ids.issue();
        assert!(!before.has_issued(id), "{id:?} is issued before its turn");
        assert!(!issued.contains(&id), "{id:?} is issued twice");
        issued.push(id);
    }
    assert!(issued.iter().all(|&id| ids.has_issued(id)));
}

/// F2: the boundary of the id space. The counter holds how many ids
/// were issued, so it stops at `u32::MAX` ids, from 0 to `u32::MAX - 1`.
#[test]
fn the_last_id_issued_is_one_below_the_last_value_of_u32() {
    let mut ids = EntityIds {
        issued: u32::MAX - 1,
    };
    let last = ids.issue();
    assert_eq!(last, EntityId::new(u32::MAX - 1));
    assert!(ids.has_issued(last));
}

#[test]
#[should_panic(expected = "invariant violated")]
fn the_last_value_of_u32_is_never_issued() {
    let mut ids = EntityIds { issued: u32::MAX };
    let _ = ids.issue();
}

#[test]
#[should_panic(expected = "invariant violated")]
fn zero_speed_crashes() {
    let _ = Speed::new(0);
}
