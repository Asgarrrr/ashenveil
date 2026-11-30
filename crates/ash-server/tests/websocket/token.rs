//! The resume token of a test that needs an outcome of the draws of its
//! world. The world a token starts draws from `world_seed(token)`, so the
//! test finds its token by a predicate on that seed (spec 0005, amendment
//! 3), never by a literal chosen for its outcome.

use ash_protocol::message::ResumeToken;

/// The tokens a search tries. A predicate that none of them accepts fails
/// the test by name, in under a minute for a predicate on a run, instead
/// of hanging it.
const SEARCHED: u128 = 10_000;

/// The first token whose world seed `wanted` accepts.
pub fn token_where(wanted: impl Fn(u64) -> bool) -> ResumeToken {
    (0..SEARCHED)
        .map(ResumeToken)
        .find(|&token| wanted(ash_server::world_seed(token)))
        .unwrap_or_else(|| panic!("no token below {SEARCHED} starts the world the test needs"))
}
