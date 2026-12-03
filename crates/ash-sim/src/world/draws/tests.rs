use super::*;

/// ADR 0006, clauses 3 to 5: a handle gives the draws of each purpose in
/// index order from its saved count, and reports the indices it
/// consumed. A draw at another index would consume a key twice.
#[test]
fn a_handle_gives_the_draws_of_a_purpose_in_index_order_from_its_saved_count() {
    let (seed, subject) = (0xa409_3822_299f_31d0, EntityId::new(7));
    let saved = |purpose: Purpose| purpose.code() * 10;
    for drawn in Purpose::ALL {
        let mut draws = Draws::new(seed, subject, saved);
        let values = [0, 1, 2].map(|_| draws.next(drawn));

        let from = saved(drawn);
        assert_eq!(
            values,
            [0, 1, 2].map(|ahead| draw(seed, drawn, subject, from + ahead)),
            "{drawn:?}"
        );
        let consumed: Vec<_> = draws.consumed().collect();
        let expected = Purpose::ALL.map(|purpose| {
            let count = saved(purpose);
            let taken = if purpose == drawn { 3 } else { 0 };
            (purpose, count..count + taken)
        });
        assert_eq!(consumed, expected, "{drawn:?}");
    }
}

/// ADR 0006, clause 5: no rule holds the seed. A rule can print the
/// handle it holds, so the debug form shows no seed, in any notation.
#[test]
fn the_debug_form_of_a_handle_shows_no_seed() {
    for seed in [u64::MAX, 0xa409_3822_299f_31d0] {
        let draws = Draws::new(seed, EntityId::new(7), |_| 0);
        for shown in [format!("{draws:?}"), format!("{draws:#?}")] {
            for notation in [format!("{seed}"), format!("{seed:x}"), format!("{seed:X}")] {
                assert!(!shown.contains(&notation), "{shown}");
            }
        }
    }
}
