//! The seed of a test that needs an outcome of the draws of its world. The
//! test finds it by a predicate on the draws or on the run, never by a
//! literal chosen for its outcome. Ids do not depend on the seed, so a world
//! built from any seed names the entities a predicate reads.

/// The seeds a search tries. A predicate that too few of them accept fails
/// the test by name instead of hanging it. A hit draws its location as well
/// as its outcome (B25, B46), so a predicate that pins both over several
/// blows accepts one seed in a few thousand.
const SEARCHED: u64 = 10_000;

/// The first `N` seeds that `wanted` accepts, in order.
#[track_caller]
pub fn seeds_where<const N: usize>(mut wanted: impl FnMut(u64) -> bool) -> [u64; N] {
    let found: Vec<u64> = (0..SEARCHED).filter(|&seed| wanted(seed)).take(N).collect();
    let count = found.len();
    // A `match`, not a closure: a closure would report its own line in
    // place of the test that asked for the seeds.
    match found.try_into() {
        Ok(seeds) => seeds,
        Err(_) => panic!("{count} of the seeds below {SEARCHED} serve the test, not {N}"),
    }
}

/// The first seed that `wanted` accepts.
#[track_caller]
pub fn seed_where(wanted: impl FnMut(u64) -> bool) -> u64 {
    let [seed] = seeds_where(wanted);
    seed
}
